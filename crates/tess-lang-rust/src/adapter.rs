//! Parses one Rust file into declarations and the edges between them (`03 §5.1`).
//!
//! Emitted: `file`, `module`, `struct`, `trait`, `enum`, `variant`, `function`,
//! `method`, `constructor`, `field`; edges `calls`, `references`, `imports`,
//! `re_exports`, `implements`. No macro expansion, no cross-crate resolution,
//! no layout.

use std::collections::{BTreeMap, HashMap, HashSet};

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, short_hash, snippet_hash,
};
use tree_sitter::{Node, Parser};

use crate::ParseError;

const LANGUAGE: &str = "rust";

const TYPE_KINDS: &[NodeKind] = &[
    NodeKind::Struct,
    NodeKind::Enum,
    NodeKind::Trait,
    NodeKind::Union,
    NodeKind::TypeAlias,
];

/// One source file to parse.
pub struct SourceFile<'a> {
    /// Workspace-relative POSIX path, used in the node and in diagnostics.
    pub path: &'a str,
    pub source: &'a str,
}

/// The package the file belongs to. `key()` is the UID `packageKey` (`03 §4.1`).
pub struct PackageContext<'a> {
    /// Manifest path, workspace-relative POSIX.
    pub manifest: &'a str,
    /// Package name as declared in the manifest.
    pub name: &'a str,
}

impl PackageContext<'_> {
    pub fn key(&self) -> String {
        format!("{}::{}", self.manifest, self.name)
    }

    /// The Rust identifier for the crate: `rust-small` is `rust_small` in code.
    fn root(&self) -> String {
        self.name.replace('-', "_")
    }
}

/// Nodes and edges from one parse.
#[derive(Debug)]
pub struct ParsedFile {
    pub nodes: Vec<CodeNode>,
    pub edges: Vec<CodeEdge>,
}

/// The source text and module scope of one file parsed by a crate load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedFileSource {
    /// Workspace-relative POSIX path.
    pub path: String,
    pub source: String,
    /// Adapter module scope, e.g. `my_crate::inner`.
    pub scope: String,
}

/// A parsed crate root tree plus every source file the loader reached.
#[derive(Debug)]
pub struct ParsedCrate {
    pub parsed: ParsedFile,
    pub sources: Vec<ParsedFileSource>,
}

pub struct RustAdapter {
    parser: Parser,
}

impl RustAdapter {
    pub fn new() -> Result<Self, ParseError> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .map_err(|error| ParseError::Language(error.to_string()))?;
        Ok(Self { parser })
    }

    /// Parses one file. A syntax error is a reported value, never a panic.
    pub fn parse_file(
        &mut self,
        file: &SourceFile<'_>,
        package: &PackageContext<'_>,
    ) -> Result<ParsedFile, ParseError> {
        let mut parsed = self.parse_source(file, package, &package.root())?.parsed;
        let mut sources = HashMap::new();
        sources.insert(file.path.to_owned(), file.source.to_owned());
        parsed.edges.extend(structural_edges(
            &parsed.nodes,
            &HashMap::new(),
            &sources,
            &package.root(),
        ));
        Ok(parsed)
    }

    /// Parses a crate root and every `mod x;` file the loader can supply.
    ///
    /// Candidates come from `#[path = "..."]` when present, otherwise
    /// `<dir>/<name>.rs` then `<dir>/<name>/mod.rs`. A module whose file is not
    /// found still produces its declaration and nothing else.
    pub fn parse_crate<F>(
        &mut self,
        root: &SourceFile<'_>,
        package: &PackageContext<'_>,
        load: F,
    ) -> Result<ParsedFile, ParseError>
    where
        F: Fn(&str) -> Option<String>,
    {
        self.parse_crate_with_sources(root, package, load)
            .map(|parsed| parsed.parsed)
    }

    /// Parses a crate root and every `mod x;` file, returning the source text
    /// and module scope of each reached file for the workspace-wide import pass.
    pub fn parse_crate_with_sources<F>(
        &mut self,
        root: &SourceFile<'_>,
        package: &PackageContext<'_>,
        load: F,
    ) -> Result<ParsedCrate, ParseError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut sources: HashMap<String, String> = HashMap::new();
        let mut file_scopes: HashMap<String, String> = HashMap::new();
        let mut file_parents: HashMap<String, String> = HashMap::new();
        let mut seen = HashSet::new();
        let mut queue = vec![(root.path.to_owned(), root.source.to_owned(), package.root())];

        while let Some((path, source, scope)) = queue.pop() {
            if !seen.insert(path.clone()) {
                continue;
            }
            let file = SourceFile {
                path: &path,
                source: &source,
            };
            let parsed = self.parse_source(&file, package, &scope)?;
            nodes.extend(parsed.parsed.nodes);
            edges.extend(parsed.parsed.edges);
            sources.insert(path.clone(), source);
            file_scopes.insert(path, scope);
            for module in parsed.modules {
                for candidate in module.candidates {
                    if let Some(child) = load(&candidate) {
                        file_parents.insert(candidate.clone(), module.scope.clone());
                        queue.push((candidate, child, module.scope.clone()));
                        break;
                    }
                }
            }
        }

        edges.extend(structural_edges(
            &nodes,
            &file_parents,
            &sources,
            &package.root(),
        ));

        let mut parsed_files: Vec<ParsedFileSource> = sources
            .into_iter()
            .map(|(path, source)| ParsedFileSource {
                scope: file_scopes.remove(&path).unwrap_or_default(),
                path,
                source,
            })
            .collect();
        parsed_files.sort_by(|left, right| left.path.cmp(&right.path));

        Ok(ParsedCrate {
            parsed: ParsedFile { nodes, edges },
            sources: parsed_files,
        })
    }

    fn parse_source(
        &mut self,
        file: &SourceFile<'_>,
        package: &PackageContext<'_>,
        scope: &str,
    ) -> Result<ParsedSource, ParseError> {
        let tree = self
            .parser
            .parse(file.source, None)
            .ok_or(ParseError::TreeUnavailable)?;
        let root = tree.root_node();

        if root.has_error() {
            let byte = first_error(root).map_or(root.start_byte(), |node| node.start_byte());
            return Err(ParseError::Syntax {
                path: file.path.to_owned(),
                byte,
            });
        }

        let (nodes, modules) = collect_nodes(root, file, package, scope);
        let edges = collect_edges(root, file.source, &nodes);

        Ok(ParsedSource {
            parsed: ParsedFile { nodes, edges },
            modules,
        })
    }
}

// ---------------------------------------------------------------- nodes

/// A module declared as `mod x;` and the files that may hold it.
struct FileModule {
    candidates: Vec<String>,
    scope: String,
}

struct ParsedSource {
    parsed: ParsedFile,
    modules: Vec<FileModule>,
}

fn collect_nodes(
    root: Node<'_>,
    file: &SourceFile<'_>,
    package: &PackageContext<'_>,
    scope: &str,
) -> (Vec<CodeNode>, Vec<FileModule>) {
    let mut walker = Walker {
        source: file.source,
        file: file.path,
        candidates: Vec::new(),
        modules: Vec::new(),
    };
    walker.push(
        NodeKind::File,
        file_stem(file.path),
        file.path,
        root,
        Visibility::Public,
        false,
    );
    walker.walk_children(root, scope, Visibility::Module, false);

    let package_key = package.key();
    let disambiguators = disambiguators(&walker.candidates);
    let nodes = walker
        .candidates
        .into_iter()
        .zip(disambiguators)
        .map(|(candidate, disambiguator)| CodeNode {
            id: NodeId::derive(
                LANGUAGE,
                &package_key,
                &candidate.qualified_name,
                candidate.kind,
                &disambiguator,
            ),
            kind: candidate.kind,
            name: candidate.name,
            qualified_name: candidate.qualified_name,
            file: candidate.file,
            range: candidate.range,
            visibility: candidate.visibility,
            flags: NodeFlags {
                is_test: candidate.is_test,
                ..NodeFlags::default()
            },
        })
        .collect();
    (nodes, walker.modules)
}

struct Candidate {
    kind: NodeKind,
    name: String,
    qualified_name: String,
    file: String,
    range: ByteRange,
    signature: String,
    visibility: Visibility,
    is_test: bool,
}

/// Empty when the `(kind, qualified name)` pair is unique; a signature hash when
/// two declarations collide; `hash#n` when the signatures tie as well.
fn disambiguators(candidates: &[Candidate]) -> Vec<String> {
    let mut out = vec![String::new(); candidates.len()];
    let mut groups: BTreeMap<(NodeKind, &str), Vec<usize>> = BTreeMap::new();
    for (index, candidate) in candidates.iter().enumerate() {
        groups
            .entry((candidate.kind, candidate.qualified_name.as_str()))
            .or_default()
            .push(index);
    }

    for indexes in groups.values().filter(|indexes| indexes.len() > 1) {
        let hashes: Vec<String> = indexes
            .iter()
            .map(|&index| short_hash(&candidates[index].signature))
            .collect();
        let mut totals: HashMap<&str, usize> = HashMap::new();
        for hash in &hashes {
            *totals.entry(hash.as_str()).or_default() += 1;
        }
        let mut seen: HashMap<&str, usize> = HashMap::new();
        for (position, &index) in indexes.iter().enumerate() {
            let hash = hashes[position].as_str();
            let ordinal = seen.entry(hash).or_insert(0);
            out[index] = if totals[hash] == 1 {
                hash.to_owned()
            } else {
                format!("{hash}#{ordinal}")
            };
            *ordinal += 1;
        }
    }
    out
}

fn file_stem(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn first_error(node: Node<'_>) -> Option<Node<'_>> {
    if node.is_error() || node.is_missing() {
        return Some(node);
    }
    let mut cursor = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
    for child in children {
        if child.has_error()
            && let Some(error) = first_error(child)
        {
            return Some(error);
        }
    }
    None
}

fn join_path(dir: &str, relative: &str) -> String {
    let relative = relative.strip_prefix("./").unwrap_or(relative);
    if dir.is_empty() {
        relative.to_owned()
    } else {
        format!("{dir}/{relative}")
    }
}

struct Walker<'a> {
    source: &'a str,
    file: &'a str,
    candidates: Vec<Candidate>,
    modules: Vec<FileModule>,
}

impl<'a> Walker<'a> {
    fn text(&self, node: Node<'_>) -> &'a str {
        &self.source[node.byte_range()]
    }

    fn field(&self, node: Node<'_>, name: &str) -> Option<&'a str> {
        node.child_by_field_name(name).map(|child| self.text(child))
    }

    fn push(
        &mut self,
        kind: NodeKind,
        name: &str,
        qualified_name: &str,
        node: Node<'_>,
        visibility: Visibility,
        is_test: bool,
    ) {
        self.candidates.push(Candidate {
            kind,
            name: name.to_owned(),
            qualified_name: qualified_name.to_owned(),
            file: self.file.to_owned(),
            range: ByteRange::new(node.start_byte(), node.end_byte()),
            signature: self.signature(node),
            visibility,
            is_test,
        });
    }

    /// Declaration text up to the body, whitespace-normalized, for hashing only.
    fn signature(&self, node: Node<'_>) -> String {
        let end = node
            .child_by_field_name("body")
            .map_or(node.end_byte(), |body| body.start_byte());
        self.source[node.start_byte()..end]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Attributes are siblings that precede the declaration in tree-sitter-rust.
    fn attributes(&self, node: Node<'_>) -> Vec<String> {
        let mut out = Vec::new();
        let mut current = node.prev_sibling();
        while let Some(previous) = current {
            if previous.kind() != "attribute_item" {
                break;
            }
            out.push(self.text(previous).to_owned());
            current = previous.prev_sibling();
        }
        out
    }

    fn is_test(&self, node: Node<'_>) -> bool {
        self.attributes(node).iter().any(|attribute| {
            let compact: String = attribute.chars().filter(|c| !c.is_whitespace()).collect();
            compact.contains("#[test]") || compact.contains("#[cfg(test)]")
        })
    }

    fn path_attribute(&self, node: Node<'_>) -> Option<String> {
        for attribute in self.attributes(node) {
            let compact: String = attribute.chars().filter(|c| !c.is_whitespace()).collect();
            if let Some(rest) = compact.strip_prefix("#[path=\"")
                && let Some(end) = rest.find('"')
            {
                return Some(rest[..end].to_owned());
            }
        }
        None
    }

    /// Explicit modifier, otherwise the inherited tier. `03 §5.1` maps
    /// `pub(super)` and `pub(in path)` to the crate tier.
    fn visibility(&self, node: Node<'_>, inherited: Visibility) -> Visibility {
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        for child in children {
            if child.kind() != "visibility_modifier" {
                continue;
            }
            let text = self.text(child).trim();
            return match text {
                "pub" => Visibility::Public,
                "pub(crate)" => Visibility::Crate,
                "pub(self)" => Visibility::Module,
                text if text.starts_with("pub(super)") => Visibility::Crate,
                text if text.starts_with("pub(in ") => Visibility::Crate,
                _ => Visibility::Unknown,
            };
        }
        inherited
    }

    fn walk_children(&mut self, node: Node<'_>, scope: &str, inherited: Visibility, in_test: bool) {
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        for child in children {
            self.walk(child, scope, inherited, in_test);
        }
    }

    fn walk(&mut self, node: Node<'_>, scope: &str, inherited: Visibility, in_test: bool) {
        let visibility = self.visibility(node, inherited);
        let is_test = in_test || self.is_test(node);

        match node.kind() {
            "mod_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(
                    NodeKind::Module,
                    name,
                    &qualified_name,
                    node,
                    visibility,
                    is_test,
                );
                match node.child_by_field_name("body") {
                    Some(body) => {
                        self.walk_children(body, &qualified_name, Visibility::Module, is_test)
                    }
                    None => {
                        let directory = self
                            .file
                            .rsplit_once('/')
                            .map_or("", |(directory, _)| directory);
                        let candidates = match self.path_attribute(node) {
                            Some(path) => vec![join_path(directory, &path)],
                            None => vec![
                                join_path(directory, &format!("{name}.rs")),
                                join_path(directory, &format!("{name}/mod.rs")),
                            ],
                        };
                        self.modules.push(FileModule {
                            candidates,
                            scope: qualified_name,
                        });
                    }
                }
            }
            "struct_item" | "union_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let kind = if node.kind() == "struct_item" {
                    NodeKind::Struct
                } else {
                    NodeKind::Union
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(kind, name, &qualified_name, node, visibility, is_test);
                if let Some(body) = node.child_by_field_name("body") {
                    let mut cursor = body.walk();
                    let children: Vec<Node<'_>> = body.children(&mut cursor).collect();
                    for child in children {
                        if child.kind() != "field_declaration" {
                            continue;
                        }
                        let Some(field) = self.field(child, "name") else {
                            continue;
                        };
                        let field_visibility = self.visibility(child, Visibility::Module);
                        self.push(
                            NodeKind::Field,
                            field,
                            &format!("{qualified_name}::{field}"),
                            child,
                            field_visibility,
                            is_test,
                        );
                    }
                }
            }
            "enum_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(
                    NodeKind::Enum,
                    name,
                    &qualified_name,
                    node,
                    visibility,
                    is_test,
                );
                if let Some(body) = node.child_by_field_name("body") {
                    let mut cursor = body.walk();
                    let children: Vec<Node<'_>> = body.children(&mut cursor).collect();
                    for child in children {
                        if child.kind() != "enum_variant" {
                            continue;
                        }
                        let Some(variant) = self.field(child, "name") else {
                            continue;
                        };
                        self.push(
                            NodeKind::Variant,
                            variant,
                            &format!("{qualified_name}::{variant}"),
                            child,
                            visibility,
                            is_test,
                        );
                    }
                }
            }
            "trait_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(
                    NodeKind::Trait,
                    name,
                    &qualified_name,
                    node,
                    visibility,
                    is_test,
                );
                if let Some(body) = node.child_by_field_name("body") {
                    self.walk_methods(body, &qualified_name, true, visibility, is_test);
                }
            }
            "impl_item" => {
                let Some(target) = node
                    .child_by_field_name("type")
                    .and_then(|ty| self.base_type(ty))
                else {
                    return;
                };
                let qualified_name = format!("{scope}::{target}");
                if let Some(body) = node.child_by_field_name("body") {
                    self.walk_methods(body, &qualified_name, false, Visibility::Module, is_test);
                }
            }
            "function_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                self.push(
                    NodeKind::Function,
                    name,
                    &format!("{scope}::{name}"),
                    node,
                    visibility,
                    is_test,
                );
            }
            "type_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                self.push(
                    NodeKind::TypeAlias,
                    name,
                    &format!("{scope}::{name}"),
                    node,
                    visibility,
                    is_test,
                );
            }
            "const_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                self.push(
                    NodeKind::Constant,
                    name,
                    &format!("{scope}::{name}"),
                    node,
                    visibility,
                    is_test,
                );
            }
            "static_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                self.push(
                    NodeKind::Static,
                    name,
                    &format!("{scope}::{name}"),
                    node,
                    visibility,
                    is_test,
                );
            }
            "macro_definition" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                self.push(
                    NodeKind::Macro,
                    name,
                    &format!("{scope}::{name}"),
                    node,
                    visibility,
                    is_test,
                );
            }
            _ => {}
        }
    }

    /// Methods under an `impl` (bodies required) or a `trait` (signatures allowed).
    fn walk_methods(
        &mut self,
        body: Node<'_>,
        scope: &str,
        signatures_allowed: bool,
        inherited: Visibility,
        in_test: bool,
    ) {
        let mut cursor = body.walk();
        let children: Vec<Node<'_>> = body.children(&mut cursor).collect();
        for child in children {
            let is_method = child.kind() == "function_item"
                || (signatures_allowed && child.kind() == "function_signature_item");
            if !is_method {
                continue;
            }
            let Some(name) = self.field(child, "name") else {
                continue;
            };
            // 03 §5.1: a method returning `Self` is a constructor.
            let kind = if !signatures_allowed
                && self
                    .field(child, "return_type")
                    .is_some_and(|ty| ty.trim() == "Self")
            {
                NodeKind::Constructor
            } else {
                NodeKind::Method
            };
            let visibility = self.visibility(child, inherited);
            let is_test = in_test || self.is_test(child);
            self.push(
                kind,
                name,
                &format!("{scope}::{name}"),
                child,
                visibility,
                is_test,
            );
        }
    }

    /// `impl Foo` and `impl Foo<T>` both yield `Foo`.
    fn base_type(&self, node: Node<'_>) -> Option<&'a str> {
        if node.kind() == "type_identifier" {
            return Some(self.text(node));
        }
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        children.iter().find_map(|child| self.base_type(*child))
    }
}

// ---------------------------------------------------------------- edges

/// `contains` for every non-root node, plus `declares` from files and modules.
/// Both are structural: the adapter's own tree, `resolved`, not inferred.
fn structural_edges(
    nodes: &[CodeNode],
    file_parents: &HashMap<String, String>,
    sources: &HashMap<String, String>,
    package_root: &str,
) -> Vec<CodeEdge> {
    let mut files_by_path: HashMap<&str, &CodeNode> = HashMap::new();
    let mut by_qname: HashMap<&str, &CodeNode> = HashMap::new();
    for node in nodes {
        if node.kind == NodeKind::File {
            files_by_path.insert(node.qualified_name.as_str(), node);
        } else {
            by_qname.entry(node.qualified_name.as_str()).or_insert(node);
        }
    }

    let mut out = Vec::new();
    for node in nodes {
        let parent = if node.kind == NodeKind::File {
            file_parents
                .get(&node.qualified_name)
                .and_then(|module| by_qname.get(module.as_str()).copied())
        } else {
            let Some((prefix, _)) = node.qualified_name.rsplit_once("::") else {
                continue;
            };
            if prefix == package_root {
                files_by_path.get(node.file.as_str()).copied()
            } else {
                by_qname.get(prefix).copied()
            }
        };
        let Some(parent) = parent else {
            continue;
        };
        let Some(source) = sources.get(&node.file) else {
            continue;
        };
        let snippet = &source[node.range.start..node.range.end];
        let hash = snippet_hash(snippet.as_bytes());

        out.push(CodeEdge {
            id: EdgeId::derive(&parent.id, &node.id, EdgeKind::Contains, &hash),
            kind: EdgeKind::Contains,
            from: parent.id.clone(),
            to: node.id.clone(),
            confidence: Confidence::Resolved,
            evidence: node.range,
            count: 1,
        });

        if matches!(parent.kind, NodeKind::File | NodeKind::Module) && node.kind != NodeKind::File {
            out.push(CodeEdge {
                id: EdgeId::derive(&parent.id, &node.id, EdgeKind::Declares, &hash),
                kind: EdgeKind::Declares,
                from: parent.id.clone(),
                to: node.id.clone(),
                confidence: Confidence::Resolved,
                evidence: node.range,
                count: 1,
            });
        }
    }
    out
}

/// Name → node lookups for one file. Everything here resolves locally; a name
/// that matches nothing, or several things, yields no edge.
struct Symbols<'a> {
    nodes: &'a [CodeNode],
}

impl Symbols<'_> {
    fn unique(&self, name: &str, kinds: &[NodeKind]) -> Option<&CodeNode> {
        let mut matches = self
            .nodes
            .iter()
            .filter(|node| node.name == name && kinds.contains(&node.kind));
        let first = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        Some(first)
    }

    fn unique_type(&self, name: &str) -> Option<&CodeNode> {
        self.unique(name, TYPE_KINDS)
    }

    /// `Prefix::member`, where `Prefix` is one local type or module.
    fn member(&self, prefix_name: &str, member: &str) -> Option<&CodeNode> {
        let mut kinds = TYPE_KINDS.to_vec();
        kinds.push(NodeKind::Module);
        let prefix = self.unique(prefix_name, &kinds)?;
        let qualified = format!("{}::{member}", prefix.qualified_name);
        self.nodes.iter().find(|node| {
            node.qualified_name == qualified
                && matches!(
                    node.kind,
                    NodeKind::Method | NodeKind::Constructor | NodeKind::Function
                )
        })
    }

    /// A method resolved only by name; used when the receiver type is unknown.
    fn method_by_name(&self, name: &str) -> Option<&CodeNode> {
        self.unique(name, &[NodeKind::Method, NodeKind::Constructor])
    }

    fn any_unique(&self, name: &str) -> Option<&CodeNode> {
        let mut matches = self.nodes.iter().filter(|node| {
            node.name == name
                && !matches!(
                    node.kind,
                    NodeKind::File | NodeKind::Directory | NodeKind::Workspace
                )
        });
        let first = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        Some(first)
    }
}

struct RawEdge {
    from: NodeId,
    kind: EdgeKind,
    to: NodeId,
    confidence: Confidence,
    evidence: ByteRange,
}

struct EdgeWalker<'a> {
    source: &'a str,
    ids: &'a HashMap<usize, NodeId>,
    symbols: Symbols<'a>,
    file_id: NodeId,
    raw: Vec<RawEdge>,
}

impl<'a> EdgeWalker<'a> {
    fn text(&self, node: Node<'_>) -> &'a str {
        &self.source[node.byte_range()]
    }

    fn range(&self, node: Node<'_>) -> ByteRange {
        ByteRange::new(node.start_byte(), node.end_byte())
    }

    fn walk_children(&mut self, node: Node<'_>, current: Option<&NodeId>) {
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        for child in children {
            self.walk(child, current);
        }
    }

    fn walk(&mut self, node: Node<'_>, current: Option<&NodeId>) {
        match node.kind() {
            // Macro arguments are a token tree, not expressions: never descend.
            "macro_invocation" => return,
            "use_declaration" => {
                self.use_edge(node);
                return;
            }
            "impl_item" => {
                self.implements_edge(node);
                self.walk_children(node, None);
                return;
            }
            "function_item" | "function_signature_item" => {
                let id = self.ids.get(&node.start_byte()).cloned();
                if let Some(id) = &id {
                    self.type_refs(node, id);
                    self.walk_children(node, Some(id));
                } else {
                    self.walk_children(node, current);
                }
                return;
            }
            "field_declaration" => {
                if let Some(id) = self.ids.get(&node.start_byte()).cloned() {
                    self.type_refs(node, &id);
                }
            }
            "call_expression" => {
                if let Some(from) = current {
                    self.call_edge(node, from);
                }
            }
            _ => {}
        }
        self.walk_children(node, current);
    }

    fn call_edge(&mut self, node: Node<'_>, from: &NodeId) {
        let Some(function) = node.child_by_field_name("function") else {
            return;
        };
        let target = match function.kind() {
            "identifier" => self
                .symbols
                .unique(self.text(function), &[NodeKind::Function]),
            "scoped_identifier" => {
                let path = self.text(function);
                path.rsplit_once("::").and_then(|(prefix, member)| {
                    let type_name = prefix.rsplit("::").next()?;
                    self.symbols.member(type_name, member)
                })
            }
            "field_expression" => function
                .child_by_field_name("field")
                .and_then(|field| self.symbols.method_by_name(self.text(field))),
            _ => None,
        };

        let Some(target) = target else {
            return;
        };
        self.raw.push(RawEdge {
            from: from.clone(),
            kind: EdgeKind::Calls,
            to: target.id.clone(),
            confidence: Confidence::Syntactic,
            evidence: self.range(node),
        });
    }

    fn implements_edge(&mut self, node: Node<'_>) {
        let (Some(trait_node), Some(type_node)) = (
            node.child_by_field_name("trait"),
            node.child_by_field_name("type"),
        ) else {
            return;
        };
        let trait_name = last_segment(self.text(trait_node));
        let Some(type_name) = first_type_identifier(type_node, self.source) else {
            return;
        };
        let (Some(target_trait), Some(source_type)) = (
            self.symbols.unique(trait_name, &[NodeKind::Trait]),
            self.symbols.unique_type(type_name),
        ) else {
            return;
        };
        let end = node
            .child_by_field_name("body")
            .map_or(node.end_byte(), |body| body.start_byte());
        self.raw.push(RawEdge {
            from: source_type.id.clone(),
            kind: EdgeKind::Implements,
            to: target_trait.id.clone(),
            confidence: Confidence::Syntactic,
            evidence: ByteRange::new(node.start_byte(), end),
        });
    }

    fn use_edge(&mut self, node: Node<'_>) {
        let text = self.text(node);
        let Some(name) = imported_name(text) else {
            return;
        };
        let Some(target) = self.symbols.any_unique(name) else {
            return;
        };
        let kind = if text.trim_start().starts_with("pub ") {
            EdgeKind::ReExports
        } else {
            EdgeKind::Imports
        };
        self.raw.push(RawEdge {
            from: self.file_id.clone(),
            kind,
            to: target.id.clone(),
            confidence: Confidence::Resolved,
            evidence: self.range(node),
        });
    }

    fn type_refs(&mut self, declaration: Node<'_>, from: &NodeId) {
        let mut names = Vec::new();
        if let Some(parameters) = declaration.child_by_field_name("parameters") {
            let mut cursor = parameters.walk();
            let children: Vec<Node<'_>> = parameters.children(&mut cursor).collect();
            for parameter in children {
                if let Some(ty) = parameter.child_by_field_name("type") {
                    collect_type_names(ty, self.source, &mut names);
                }
            }
        }
        if let Some(return_type) = declaration.child_by_field_name("return_type") {
            collect_type_names(return_type, self.source, &mut names);
        }
        if declaration.kind() == "field_declaration"
            && let Some(ty) = declaration.child_by_field_name("type")
        {
            collect_type_names(ty, self.source, &mut names);
        }

        for (name, range) in names {
            if name == "Self" {
                continue;
            }
            if let Some(target) = self.symbols.unique_type(&name) {
                self.raw.push(RawEdge {
                    from: from.clone(),
                    kind: EdgeKind::References,
                    to: target.id.clone(),
                    confidence: Confidence::Syntactic,
                    evidence: range,
                });
            }
        }
    }
}

fn collect_edges(root: Node<'_>, source: &str, nodes: &[CodeNode]) -> Vec<CodeEdge> {
    let mut ids = HashMap::new();
    for node in nodes {
        ids.insert(node.range.start, node.id.clone());
    }
    let Some(file_id) = ids.get(&root.start_byte()).cloned() else {
        return Vec::new();
    };

    let mut walker = EdgeWalker {
        source,
        ids: &ids,
        symbols: Symbols { nodes },
        file_id,
        raw: Vec::new(),
    };
    walker.walk(root, None);

    aggregate(walker.raw, source)
}

/// One `(from, kind, to)` edge may represent several sites; keep the first and
/// the weakest confidence.
fn aggregate(raw: Vec<RawEdge>, source: &str) -> Vec<CodeEdge> {
    let mut merged: BTreeMap<(NodeId, EdgeKind, NodeId), (Confidence, ByteRange, usize)> =
        BTreeMap::new();
    for edge in raw {
        let key = (edge.from, edge.kind, edge.to);
        match merged.get_mut(&key) {
            Some((confidence, _evidence, count)) => {
                *confidence = confidence.weaker(edge.confidence);
                *count += 1;
            }
            None => {
                merged.insert(key, (edge.confidence, edge.evidence, 1));
            }
        }
    }

    merged
        .into_iter()
        .map(|((from, kind, to), (confidence, evidence, count))| {
            let snippet = &source[evidence.start..evidence.end];
            CodeEdge {
                id: EdgeId::derive(&from, &to, kind, &snippet_hash(snippet.as_bytes())),
                kind,
                from,
                to,
                confidence,
                evidence,
                count,
            }
        })
        .collect()
}

fn collect_type_names(node: Node<'_>, source: &str, out: &mut Vec<(String, ByteRange)>) {
    if node.kind() == "type_identifier" {
        out.push((
            source[node.byte_range()].to_owned(),
            ByteRange::new(node.start_byte(), node.end_byte()),
        ));
        return;
    }
    let mut cursor = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
    for child in children {
        collect_type_names(child, source, out);
    }
}

fn first_type_identifier<'a>(node: Node<'_>, source: &'a str) -> Option<&'a str> {
    if node.kind() == "type_identifier" {
        return Some(&source[node.byte_range()]);
    }
    let mut cursor = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
    children
        .iter()
        .find_map(|child| first_type_identifier(*child, source))
}

fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// `use crate::inner::Mode;` and `pub use crate::inner::Mode as Alias;` both
/// name `Mode`. Globs and brace groups are not resolved here.
fn imported_name(statement: &str) -> Option<&str> {
    let body = statement.trim().trim_end_matches(';').trim();
    let body = body.strip_prefix("pub ").unwrap_or(body);
    let body = body.strip_prefix("use ").unwrap_or(body);
    let body = body.split(" as ").next()?;
    let name = body.rsplit("::").next()?.trim();
    if name.is_empty() || name.contains('{') || name.contains('*') {
        return None;
    }
    Some(name)
}
