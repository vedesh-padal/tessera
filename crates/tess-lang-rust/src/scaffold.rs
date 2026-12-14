//! Workspace, crate and directory containment around the Rust adapter output
//! (`03 §2.1`, `04 §3.1`).
//!
//! These helpers only add new nodes and `contains` edges. Existing adapter
//! nodes, edges and IDs stay untouched.

use std::collections::{BTreeMap, BTreeSet};

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};

use crate::adapter::{PackageContext, ParsedFile};

const RUST_LANGUAGE: &str = "rust";
const WORKSPACE_LANGUAGE: &str = "tessera";

fn structural_node(
    id: NodeId,
    kind: NodeKind,
    name: String,
    qualified_name: String,
    file: String,
) -> CodeNode {
    CodeNode {
        id,
        kind,
        name,
        qualified_name,
        file,
        range: ByteRange::new(0, 0),
        visibility: Visibility::Public,
        flags: NodeFlags::default(),
    }
}

fn contains_edge(parent: &CodeNode, child: &CodeNode) -> CodeEdge {
    let hash = snippet_hash(child.qualified_name.as_bytes());
    CodeEdge {
        id: EdgeId::derive(&parent.id, &child.id, EdgeKind::Contains, &hash),
        kind: EdgeKind::Contains,
        from: parent.id.clone(),
        to: child.id.clone(),
        confidence: Confidence::Resolved,
        evidence: child.range,
        count: 1,
    }
}

fn join_dir(crate_dir: &str, relative: &str) -> String {
    if crate_dir.is_empty() {
        relative.to_owned()
    } else {
        format!("{crate_dir}/{relative}")
    }
}

fn crate_relative<'a>(file_path: &'a str, crate_dir: &str) -> &'a str {
    if crate_dir.is_empty() {
        return file_path;
    }
    let prefix = format!("{crate_dir}/");
    file_path.strip_prefix(&prefix).unwrap_or(file_path)
}

/// Adds the crate node, directory nodes for the files' parent paths, and the
/// `contains` edges crate -> directory -> file. Returns the new crate node.
pub fn attach_crate(
    parsed: &mut ParsedFile,
    package: &PackageContext<'_>,
    crate_dir: &str,
) -> CodeNode {
    let crate_dir = crate_dir.trim_matches('/');
    let package_key = package.key();
    let crate_node = structural_node(
        NodeId::derive(
            RUST_LANGUAGE,
            &package_key,
            package.name,
            NodeKind::Crate,
            "",
        ),
        NodeKind::Crate,
        package.name.to_owned(),
        package.name.to_owned(),
        package.manifest.to_owned(),
    );

    let files: Vec<CodeNode> = parsed
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::File)
        .cloned()
        .collect();
    let existing_parents: BTreeSet<NodeId> = parsed
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Contains)
        .map(|edge| edge.to.clone())
        .collect();
    let mut directories: BTreeMap<String, CodeNode> = BTreeMap::new();
    let mut file_directories: Vec<(NodeId, String)> = Vec::new();

    for file in &files {
        let relative = crate_relative(&file.qualified_name, crate_dir);
        let Some((parent, _)) = relative.rsplit_once('/') else {
            continue;
        };
        if parent.is_empty() {
            continue;
        }
        let mut current = String::new();
        for part in parent.split('/') {
            if !current.is_empty() {
                current.push('/');
            }
            current.push_str(part);
            let directory_path = join_dir(crate_dir, &current);
            directories
                .entry(directory_path.clone())
                .or_insert_with(|| {
                    structural_node(
                        NodeId::derive(
                            RUST_LANGUAGE,
                            &package_key,
                            &directory_path,
                            NodeKind::Directory,
                            "",
                        ),
                        NodeKind::Directory,
                        part.to_owned(),
                        directory_path.clone(),
                        directory_path.clone(),
                    )
                });
        }
        // A module-body file already has a `contains` parent (the module), so
        // only unattached crate-root files get the directory parent; the tree
        // keeps exactly one incoming `contains` per non-root node.
        if !existing_parents.contains(&file.id) {
            file_directories.push((file.id.clone(), join_dir(crate_dir, parent)));
        }
    }

    let mut edges = Vec::new();
    for (directory_path, directory) in &directories {
        let parent = match directory_path.rsplit_once('/') {
            Some((parent_path, _)) if directories.contains_key(parent_path) => {
                directories[parent_path].clone()
            }
            _ => crate_node.clone(),
        };
        edges.push(contains_edge(&parent, directory));
    }
    for (file_id, directory_path) in &file_directories {
        let Some(file) = parsed.nodes.iter().find(|node| &node.id == file_id) else {
            continue;
        };
        if let Some(directory) = directories.get(directory_path) {
            edges.push(contains_edge(directory, file));
        } else {
            edges.push(contains_edge(&crate_node, file));
        }
    }

    parsed.nodes.push(crate_node.clone());
    parsed.nodes.extend(directories.into_values());
    parsed.edges.extend(edges);
    crate_node
}

/// Adds the one workspace node for the indexed folder and `contains` edges to
/// every crate node already in `parsed`. Returns the new workspace node.
pub fn attach_workspace(parsed: &mut ParsedFile, workspace_name: &str) -> CodeNode {
    let qualified_name = format!("workspace::{workspace_name}");
    let workspace = structural_node(
        NodeId::derive(
            WORKSPACE_LANGUAGE,
            &qualified_name,
            &qualified_name,
            NodeKind::Workspace,
            "",
        ),
        NodeKind::Workspace,
        workspace_name.to_owned(),
        qualified_name,
        String::new(),
    );

    let mut crates: BTreeMap<NodeId, CodeNode> = BTreeMap::new();
    for node in parsed
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Crate)
    {
        crates
            .entry(node.id.clone())
            .or_insert_with(|| node.clone());
    }
    for crate_node in crates.values() {
        parsed.edges.push(contains_edge(&workspace, crate_node));
    }
    parsed.nodes.push(workspace.clone());
    workspace
}

#[cfg(test)]
mod tests {
    use super::*;
    use tess_core::{CodeNode, NodeId};

    fn file(package: &str, qualified_name: &str, kind: NodeKind) -> CodeNode {
        let id = NodeId::derive(RUST_LANGUAGE, package, qualified_name, kind, "");
        structural_node(
            id,
            kind,
            qualified_name
                .rsplit("::")
                .next()
                .unwrap_or(qualified_name)
                .to_owned(),
            qualified_name.to_owned(),
            qualified_name.to_owned(),
        )
    }

    #[test]
    fn attach_crate_builds_directory_nodes_for_src_and_tests_without_changing_existing_ids() {
        let package_key = "crates/demo/Cargo.toml::demo";
        let root_file = file(package_key, "crates/demo/src/lib.rs", NodeKind::File);
        let test_file = file(
            package_key,
            "crates/demo/tests/integration.rs",
            NodeKind::File,
        );
        let existing_id = root_file.id.clone();
        let mut parsed = ParsedFile {
            nodes: vec![root_file.clone(), test_file.clone()],
            edges: Vec::new(),
        };
        let package = PackageContext {
            manifest: "crates/demo/Cargo.toml",
            name: "demo",
        };

        let crate_node = attach_crate(&mut parsed, &package, "crates/demo");

        assert_eq!(parsed.nodes[0].id, existing_id);
        let directories: Vec<&CodeNode> = parsed
            .nodes
            .iter()
            .filter(|node| node.kind == NodeKind::Directory)
            .collect();
        assert_eq!(
            directories
                .iter()
                .map(|node| (node.name.as_str(), node.qualified_name.as_str()))
                .collect::<Vec<_>>(),
            [("src", "crates/demo/src"), ("tests", "crates/demo/tests"),]
        );
        let directory_id = |qname: &str| {
            directories
                .iter()
                .find(|node| node.qualified_name == qname)
                .unwrap()
                .id
                .clone()
        };
        let has_edge = |from: &NodeId, to: &NodeId| {
            parsed
                .edges
                .iter()
                .any(|edge| edge.kind == EdgeKind::Contains && &edge.from == from && &edge.to == to)
        };
        assert!(has_edge(&crate_node.id, &directory_id("crates/demo/src")));
        assert!(has_edge(&crate_node.id, &directory_id("crates/demo/tests")));
        assert!(has_edge(&directory_id("crates/demo/src"), &root_file.id));
        assert!(has_edge(&directory_id("crates/demo/tests"), &test_file.id));
    }
}
