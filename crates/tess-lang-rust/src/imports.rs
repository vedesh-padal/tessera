//! Cross-crate Rust `use` resolution (`03 §3.3`, `03 §5.1`, `03 §6.5`).
//!
//! Runs after every workspace crate has been parsed and its crate/file
//! containment attached. It only emits `imports`/`re_exports` edges for paths
//! that name another workspace crate and land on a known node (directly or
//! through a `pub use` re-export). External crates and unknown items are
//! dropped; no edge is fabricated.

use std::collections::{BTreeMap, BTreeSet};

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeId, NodeKind, snippet_hash,
};
use tree_sitter::{Node, Parser};

use crate::adapter::ParsedFileSource;

/// One workspace crate's parsed files, for the workspace-wide import pass.
pub struct WorkspaceCrate<'a> {
    /// Manifest path, workspace-relative POSIX.
    pub manifest: &'a str,
    /// `[package] name`.
    pub package_name: &'a str,
    /// Rust identifier used in `use` paths: `[lib] name` or the package name
    /// with `-` replaced by `_`.
    pub crate_root: &'a str,
    /// Primary crate root path (`src/lib.rs` preferred, else `src/main.rs`).
    pub root: &'a str,
    /// Parsed files with source text and adapter module scope, sorted by path.
    pub files: &'a [ParsedFileSource],
}

/// The Rust crate identifier for a manifest: `[lib] name` when present,
/// otherwise the package name with `-` → `_`.
pub fn rust_crate_name(manifest: &str, package_name: &str) -> String {
    let mut section = "";
    for raw in manifest.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = header.trim();
            continue;
        }
        if section != "lib" {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "name" {
            continue;
        }
        if let Some(name) = quoted_scalar(value.trim())
            && !name.is_empty()
        {
            return name;
        }
    }
    package_name.replace('-', "_")
}

fn strip_comment(line: &str) -> &str {
    let mut quote = None;
    for (index, character) in line.char_indices() {
        match (quote, character) {
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), close) if open == close => quote = None,
            (None, '#') => return &line[..index],
            _ => {}
        }
    }
    line
}

fn quoted_scalar(value: &str) -> Option<String> {
    let value = value.trim();
    let quote = value.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &value[quote.len_utf8()..];
    let end = rest.find(quote)?;
    Some(rest[..end].to_owned())
}

// ---------------------------------------------------------------- use trees

struct UseItem {
    /// Path segments as written in the `use` tree, including group prefixes.
    segments: Vec<String>,
    is_glob: bool,
    alias: Option<String>,
}

struct UseStatement {
    range: ByteRange,
    is_pub: bool,
    scope: Vec<String>,
    items: Vec<UseItem>,
}

struct FileUses<'a> {
    file: &'a ParsedFileSource,
    file_node: Option<NodeId>,
    statements: Vec<UseStatement>,
}

struct CrateIndex {
    direct: BTreeMap<Vec<String>, (u8, NodeId)>,
    re_exports: BTreeMap<Vec<String>, Vec<String>>,
}

struct RawImport {
    from: NodeId,
    kind: EdgeKind,
    to: NodeId,
    confidence: Confidence,
    evidence: ByteRange,
    snippet_hash: String,
}

/// Resolves cross-crate `use` statements into `imports`/`re_exports` edges.
///
/// `nodes` and `edges` must include the attached crate nodes and `contains`
/// edges so target crate descendants and importing file nodes can be found.
pub fn cross_crate_import_edges(
    crates: &[WorkspaceCrate<'_>],
    nodes: &[CodeNode],
    edges: &[CodeEdge],
) -> Vec<CodeEdge> {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .is_err()
    {
        return Vec::new();
    }

    let mut crate_order: Vec<usize> = (0..crates.len()).collect();
    crate_order.sort_by(|&left, &right| {
        let a = &crates[left];
        let b = &crates[right];
        a.manifest
            .cmp(b.manifest)
            .then_with(|| a.package_name.cmp(b.package_name))
            .then_with(|| a.crate_root.cmp(b.crate_root))
    });
    let sorted_crates: Vec<&WorkspaceCrate<'_>> =
        crate_order.iter().map(|&index| &crates[index]).collect();

    let mut all_nodes_sorted: Vec<&CodeNode> = nodes.iter().collect();
    all_nodes_sorted.sort_by(|left, right| left.id.as_str().cmp(right.id.as_str()));

    let mut children: BTreeMap<&NodeId, Vec<&NodeId>> = BTreeMap::new();
    for edge in edges.iter().filter(|edge| edge.kind == EdgeKind::Contains) {
        children.entry(&edge.from).or_default().push(&edge.to);
    }

    let mut indices: Vec<CrateIndex> = Vec::with_capacity(sorted_crates.len());
    let mut files_uses: Vec<Vec<FileUses<'_>>> = Vec::with_capacity(sorted_crates.len());

    for krate in &sorted_crates {
        let package_root = krate.package_name.replace('-', "_");
        let crate_node = all_nodes_sorted
            .iter()
            .copied()
            .find(|node| {
                node.kind == NodeKind::Crate
                    && node.name == krate.package_name
                    && node.file == krate.manifest
            })
            .map(|node| node.id.clone());

        let mut descendants: BTreeSet<&NodeId> = BTreeSet::new();
        if let Some(crate_id) = &crate_node {
            let mut stack = vec![crate_id];
            while let Some(id) = stack.pop() {
                if !descendants.insert(id) {
                    continue;
                }
                if let Some(kids) = children.get(id) {
                    stack.extend(kids.iter().copied());
                }
            }
        }

        let mut direct: BTreeMap<Vec<String>, (u8, NodeId)> = BTreeMap::new();
        let mut file_nodes: BTreeMap<String, NodeId> = BTreeMap::new();

        let mut sorted_files: Vec<&ParsedFileSource> = krate.files.iter().collect();
        sorted_files.sort_by(|left, right| left.path.cmp(&right.path));

        for file in &sorted_files {
            let file_id = all_nodes_sorted
                .iter()
                .copied()
                .find(|node| node.kind == NodeKind::File && node.file == file.path)
                .map(|node| node.id.clone());
            let relative = relative_scope(&package_root, &file.scope);
            if let Some(file_id) = file_id {
                file_nodes.insert(file.path.clone(), file_id.clone());
                if file.path == krate.root {
                    insert_direct(&mut direct, Vec::new(), 2, file_id);
                } else if !relative.is_empty() {
                    // File cards rank below modules at the same path.
                    insert_direct(&mut direct, relative, 2, file_id);
                }
            }
        }
        if !file_nodes.contains_key(krate.root)
            && let Some(node) = all_nodes_sorted
                .iter()
                .copied()
                .find(|node| node.kind == NodeKind::File && node.file == krate.root)
        {
            insert_direct(&mut direct, Vec::new(), 2, node.id.clone());
        }

        for node in &all_nodes_sorted {
            if !descendants.contains(&node.id) {
                continue;
            }
            match node.kind {
                NodeKind::Crate => insert_direct(&mut direct, Vec::new(), 3, node.id.clone()),
                NodeKind::Module => {
                    if let Some(relative) = relative_path(&package_root, &node.qualified_name) {
                        insert_direct(&mut direct, relative, 1, node.id.clone());
                    }
                }
                NodeKind::File | NodeKind::Directory | NodeKind::Workspace => {}
                _ => {
                    if let Some(relative) = relative_path(&package_root, &node.qualified_name) {
                        insert_direct(&mut direct, relative, 0, node.id.clone());
                    }
                }
            }
        }

        let mut crate_files: Vec<FileUses<'_>> = Vec::with_capacity(sorted_files.len());
        for file in sorted_files {
            let initial_scope = relative_scope(&package_root, &file.scope);
            let mut statements = Vec::new();
            if let Some(tree) = parser.parse(file.source.as_str(), None) {
                collect_use_statements(
                    tree.root_node(),
                    &file.source,
                    &initial_scope,
                    &mut statements,
                );
            }
            statements.sort_by_key(|statement| statement.range.start);
            crate_files.push(FileUses {
                file,
                file_node: file_nodes.get(&file.path).cloned(),
                statements,
            });
        }
        files_uses.push(crate_files);
        indices.push(CrateIndex {
            direct,
            re_exports: BTreeMap::new(),
        });
    }

    // Build public re-export aliases inside each target crate.
    for rank in 0..sorted_crates.len() {
        let mut aliases: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
        for file_uses in &files_uses[rank] {
            for statement in &file_uses.statements {
                if !statement.is_pub {
                    continue;
                }
                for item in &statement.items {
                    // shortcut: glob `pub use m::*` re-exports are not expanded
                    // for cross-crate lookup; upgrade when a crate re-exports
                    // through a glob and another workspace crate imports it.
                    if item.is_glob || item.segments.is_empty() {
                        continue;
                    }
                    let alias = item.alias.clone().or_else(|| item.segments.last().cloned());
                    let Some(alias) = alias else {
                        continue;
                    };
                    let Some(target) = normalize_internal_path(&item.segments, &statement.scope)
                    else {
                        continue;
                    };
                    let mut key = statement.scope.clone();
                    key.push(alias);
                    aliases.entry(key).or_insert(target);
                }
            }
        }
        indices[rank].re_exports = aliases;
    }

    let mut crate_roots: BTreeMap<String, Option<usize>> = BTreeMap::new();
    for (rank, krate) in sorted_crates.iter().enumerate() {
        crate_roots
            .entry(krate.crate_root.to_owned())
            .and_modify(|entry| *entry = None)
            .or_insert(Some(rank));
    }

    let mut raw: Vec<RawImport> = Vec::new();
    for (source_rank, crate_files) in files_uses.iter().enumerate() {
        for file_uses in crate_files {
            let Some(file_node) = &file_uses.file_node else {
                continue;
            };
            let source = file_uses.file.source.as_str();
            for statement in &file_uses.statements {
                let kind = if statement.is_pub {
                    EdgeKind::ReExports
                } else {
                    EdgeKind::Imports
                };
                let snippet = &source[statement.range.start..statement.range.end];
                let hash = snippet_hash(snippet.as_bytes());
                for item in &statement.items {
                    let Some(first) = item.segments.first() else {
                        continue;
                    };
                    // Intra-crate resolution stays with the adapter pass.
                    if matches!(first.as_str(), "crate" | "self" | "super") {
                        continue;
                    }
                    let Some(Some(target_rank)) = crate_roots.get(first) else {
                        continue;
                    };
                    if *target_rank == source_rank {
                        continue;
                    }
                    let remainder: Vec<String> = item.segments[1..].to_vec();
                    let mut visited = BTreeSet::new();
                    let Some(target) =
                        resolve_path(*target_rank, &remainder, &indices, &mut visited)
                    else {
                        continue;
                    };
                    raw.push(RawImport {
                        from: file_node.clone(),
                        kind,
                        to: target,
                        confidence: Confidence::Resolved,
                        evidence: statement.range,
                        snippet_hash: hash.clone(),
                    });
                }
            }
        }
    }

    aggregate_imports(raw)
}

fn insert_direct(
    map: &mut BTreeMap<Vec<String>, (u8, NodeId)>,
    path: Vec<String>,
    rank: u8,
    id: NodeId,
) {
    match map.get(&path) {
        Some((existing_rank, _)) if *existing_rank <= rank => {}
        _ => {
            map.insert(path, (rank, id));
        }
    }
}

fn relative_path(package_root: &str, qualified_name: &str) -> Option<Vec<String>> {
    let prefix = format!("{package_root}::");
    let rest = qualified_name.strip_prefix(&prefix)?;
    if rest.is_empty() {
        return None;
    }
    Some(rest.split("::").map(str::to_owned).collect())
}

fn relative_scope(package_root: &str, scope: &str) -> Vec<String> {
    if scope == package_root {
        return Vec::new();
    }
    let prefix = format!("{package_root}::");
    scope
        .strip_prefix(&prefix)
        .filter(|rest| !rest.is_empty())
        .map(|rest| rest.split("::").map(str::to_owned).collect())
        .unwrap_or_default()
}

fn normalize_internal_path(segments: &[String], scope: &[String]) -> Option<Vec<String>> {
    if segments.is_empty() {
        return None;
    }
    let mut path: Vec<String> = Vec::new();
    let mut index = 0;
    match segments[0].as_str() {
        "crate" => index = 1,
        "self" => {
            path.extend_from_slice(scope);
            index = 1;
        }
        "super" => {
            path.extend_from_slice(scope);
            while index < segments.len() && segments[index] == "super" {
                path.pop()?;
                index += 1;
            }
        }
        _ => path.extend_from_slice(scope),
    }
    path.extend_from_slice(&segments[index..]);
    Some(path)
}

fn resolve_path(
    rank: usize,
    path: &[String],
    indices: &[CrateIndex],
    visited: &mut BTreeSet<Vec<String>>,
) -> Option<NodeId> {
    if let Some((_, id)) = indices[rank].direct.get(path) {
        return Some(id.clone());
    }
    if !visited.insert(path.to_vec()) {
        return None;
    }
    let aliases = &indices[rank].re_exports;
    for prefix_len in (1..=path.len()).rev() {
        let key = &path[..prefix_len];
        if let Some(target) = aliases.get(key) {
            let mut combined = target.clone();
            combined.extend_from_slice(&path[prefix_len..]);
            if let Some(id) = resolve_path(rank, &combined, indices, visited) {
                return Some(id);
            }
        }
    }
    None
}

type MergedImport = (Confidence, ByteRange, usize, String);

fn aggregate_imports(raw: Vec<RawImport>) -> Vec<CodeEdge> {
    let mut merged: BTreeMap<(NodeId, EdgeKind, NodeId), MergedImport> = BTreeMap::new();
    for edge in raw {
        let key = (edge.from, edge.kind, edge.to);
        match merged.get_mut(&key) {
            Some((confidence, _evidence, count, _hash)) => {
                *confidence = confidence.weaker(edge.confidence);
                *count += 1;
            }
            None => {
                merged.insert(key, (edge.confidence, edge.evidence, 1, edge.snippet_hash));
            }
        }
    }

    merged
        .into_iter()
        .map(
            |((from, kind, to), (confidence, evidence, count, hash))| CodeEdge {
                id: EdgeId::derive(&from, &to, kind, &hash),
                kind,
                from,
                to,
                confidence,
                evidence,
                count,
            },
        )
        .collect()
}

// ---------------------------------------------------------------- tree walk

fn collect_use_statements(
    root: Node<'_>,
    source: &str,
    scope: &[String],
    out: &mut Vec<UseStatement>,
) {
    walk_uses(root, source, scope, out);
}

fn walk_uses(node: Node<'_>, source: &str, scope: &[String], out: &mut Vec<UseStatement>) {
    match node.kind() {
        "use_declaration" => {
            if let Some(statement) = parse_use_statement(node, source, scope) {
                out.push(statement);
            }
            return;
        }
        "mod_item" => {
            // `#[cfg(test)]`/`#[test]` modules are not production dependencies;
            // skip their imports so duplicate test imports don't inflate counts.
            if is_test_only(node, source) {
                return;
            }
            let Some(body) = node.child_by_field_name("body") else {
                return;
            };
            let Some(name) = node.child_by_field_name("name") else {
                walk_uses(body, source, scope, out);
                return;
            };
            let mut child_scope = scope.to_vec();
            child_scope.push(node_text(name, source).to_owned());
            walk_uses(body, source, &child_scope, out);
            return;
        }
        _ => {}
    }
    for child in named_children(node) {
        walk_uses(child, source, scope, out);
    }
}

fn parse_use_statement(node: Node<'_>, source: &str, scope: &[String]) -> Option<UseStatement> {
    let argument = node.child_by_field_name("argument")?;
    let is_pub = named_children(node)
        .into_iter()
        .find(|child| child.kind() == "visibility_modifier")
        .is_some_and(|child| node_text(child, source).trim() == "pub");
    let mut items = Vec::new();
    flatten_use(argument, &[], source, &mut items);
    if items.is_empty() {
        return None;
    }
    Some(UseStatement {
        range: ByteRange::new(node.start_byte(), node.end_byte()),
        is_pub,
        scope: scope.to_vec(),
        items,
    })
}

fn flatten_use(node: Node<'_>, base: &[String], source: &str, out: &mut Vec<UseItem>) {
    match node.kind() {
        "use_list" => {
            for child in named_children(node) {
                flatten_use(child, base, source, out);
            }
        }
        "scoped_use_list" => {
            let mut next = base.to_vec();
            if let Some(path) = node.child_by_field_name("path") {
                next.extend(path_segments(path, source));
            }
            if let Some(list) = node.child_by_field_name("list") {
                flatten_use(list, &next, source, out);
            }
        }
        "use_as_clause" => {
            let Some(path) = node.child_by_field_name("path") else {
                return;
            };
            let alias = node
                .child_by_field_name("alias")
                .map(|alias| node_text(alias, source).trim().to_owned());
            let segments = combine_use_path(base, &path_segments(path, source));
            out.push(UseItem {
                segments,
                is_glob: false,
                alias,
            });
        }
        "use_wildcard" => {
            let mut segments = base.to_vec();
            if let Some(path) = named_children(node)
                .into_iter()
                .find(|child| child.kind() != "*")
            {
                segments.extend(path_segments(path, source));
            }
            out.push(UseItem {
                segments,
                is_glob: true,
                alias: None,
            });
        }
        "identifier" | "scoped_identifier" | "metavariable" | "self" | "super" | "crate" => {
            let segments = combine_use_path(base, &path_segments(node, source));
            out.push(UseItem {
                segments,
                is_glob: false,
                alias: None,
            });
        }
        _ => {}
    }
}

fn combine_use_path(base: &[String], raw: &[String]) -> Vec<String> {
    if !base.is_empty() && raw.len() == 1 && raw[0] == "self" {
        return base.to_vec();
    }
    let mut segments = base.to_vec();
    segments.extend_from_slice(raw);
    segments
}

fn path_segments(node: Node<'_>, source: &str) -> Vec<String> {
    match node.kind() {
        "identifier" | "self" | "super" | "crate" | "metavariable" => {
            vec![node_text(node, source).to_owned()]
        }
        "scoped_identifier" => {
            let mut out = Vec::new();
            if let Some(path) = node.child_by_field_name("path") {
                out.extend(path_segments(path, source));
            }
            if let Some(name) = node.child_by_field_name("name") {
                out.push(node_text(name, source).to_owned());
            }
            out
        }
        _ => Vec::new(),
    }
}

fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .filter(|child| child.is_named())
        .collect()
}

fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    &source[node.byte_range()]
}

fn is_test_only(node: Node<'_>, source: &str) -> bool {
    let mut current = node.prev_sibling();
    while let Some(previous) = current {
        if previous.kind() != "attribute_item" {
            break;
        }
        let compact: String = node_text(previous, source)
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        if compact.contains("#[test]") || compact.contains("cfg(test)") {
            return true;
        }
        current = previous.prev_sibling();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_name_prefers_lib_name_and_normalizes_hyphens() {
        assert_eq!(
            rust_crate_name("[package]\nname = \"my-pkg\"\n", "my-pkg"),
            "my_pkg"
        );
        assert_eq!(
            rust_crate_name(
                "[package]\nname = \"my-pkg\"\n\n[lib]\nname = \"custom_api\" # note\n",
                "my-pkg"
            ),
            "custom_api"
        );
        assert_eq!(
            rust_crate_name(
                "[package]\nname = \"my-pkg\"\n[lib]\npath = \"src/lib.rs\"\n",
                "my-pkg"
            ),
            "my_pkg"
        );
    }

    #[test]
    fn internal_paths_resolve_crate_self_super_and_scope() {
        let scope = vec!["outer".to_owned(), "inner".to_owned()];
        assert_eq!(
            normalize_internal_path(&["crate".into(), "model".into(), "Thing".into()], &scope),
            Some(vec!["model".into(), "Thing".into()])
        );
        assert_eq!(
            normalize_internal_path(&["self".into(), "Thing".into()], &scope),
            Some(vec!["outer".into(), "inner".into(), "Thing".into()])
        );
        assert_eq!(
            normalize_internal_path(&["super".into(), "Thing".into()], &scope),
            Some(vec!["outer".into(), "Thing".into()])
        );
        assert_eq!(
            normalize_internal_path(&["local".into(), "Thing".into()], &scope),
            Some(vec![
                "outer".into(),
                "inner".into(),
                "local".into(),
                "Thing".into()
            ])
        );
    }
}
