//! Parses one Rust file into declarations (`03 §5.1`).
//!
//! Scope of this adapter today: `file`, `module`, `struct`, `trait`, `enum`,
//! `function`, `method`, `field`, with byte ranges and stable IDs. No edges, no
//! resolution, no watcher.

use std::collections::{BTreeMap, HashMap};

use tess_core::{ByteRange, CodeNode, NodeId, NodeKind, short_hash};
use tree_sitter::{Node, Parser};

use crate::ParseError;

const LANGUAGE: &str = "rust";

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
    ) -> Result<Vec<CodeNode>, ParseError> {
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

        let mut walker = Walker {
            source: file.source,
            candidates: Vec::new(),
        };
        walker.candidates.push(Candidate {
            kind: NodeKind::File,
            name: file_stem(file.path).to_owned(),
            qualified_name: file.path.to_owned(),
            range: ByteRange::new(root.start_byte(), root.end_byte()),
            signature: String::new(),
        });
        walker.walk_children(root, &package.root());

        let package_key = package.key();
        let disambiguators = disambiguators(&walker.candidates);
        Ok(walker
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
                file: file.path.to_owned(),
                range: candidate.range,
            })
            .collect())
    }
}

struct Candidate {
    kind: NodeKind,
    name: String,
    qualified_name: String,
    range: ByteRange,
    signature: String,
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

struct Walker<'a> {
    source: &'a str,
    candidates: Vec<Candidate>,
}

impl<'a> Walker<'a> {
    fn text(&self, node: Node<'_>) -> &'a str {
        &self.source[node.byte_range()]
    }

    fn field(&self, node: Node<'_>, name: &str) -> Option<&'a str> {
        node.child_by_field_name(name).map(|child| self.text(child))
    }

    fn push(&mut self, kind: NodeKind, name: &str, qualified_name: &str, node: Node<'_>) {
        self.candidates.push(Candidate {
            kind,
            name: name.to_owned(),
            qualified_name: qualified_name.to_owned(),
            range: ByteRange::new(node.start_byte(), node.end_byte()),
            signature: self.signature(node),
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

    fn walk_children(&mut self, node: Node<'_>, scope: &str) {
        let mut cursor = node.walk();
        let children: Vec<Node<'_>> = node.children(&mut cursor).collect();
        for child in children {
            self.walk(child, scope);
        }
    }

    fn walk(&mut self, node: Node<'_>, scope: &str) {
        match node.kind() {
            "mod_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(NodeKind::Module, name, &qualified_name, node);
                if let Some(body) = node.child_by_field_name("body") {
                    self.walk_children(body, &qualified_name);
                }
            }
            "struct_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(NodeKind::Struct, name, &qualified_name, node);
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
                        self.push(
                            NodeKind::Field,
                            field,
                            &format!("{qualified_name}::{field}"),
                            child,
                        );
                    }
                }
            }
            "enum_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(NodeKind::Enum, name, &qualified_name, node);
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
                        );
                    }
                }
            }
            "trait_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                let qualified_name = format!("{scope}::{name}");
                self.push(NodeKind::Trait, name, &qualified_name, node);
                if let Some(body) = node.child_by_field_name("body") {
                    self.walk_methods(body, &qualified_name, true);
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
                    self.walk_methods(body, &qualified_name, false);
                }
            }
            "function_item" => {
                let Some(name) = self.field(node, "name") else {
                    return;
                };
                self.push(NodeKind::Function, name, &format!("{scope}::{name}"), node);
            }
            _ => {}
        }
    }

    /// Methods under an `impl` (bodies required) or a `trait` (signatures allowed).
    fn walk_methods(&mut self, body: Node<'_>, scope: &str, signatures_allowed: bool) {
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
            self.push(kind, name, &format!("{scope}::{name}"), child);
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
