//! A forest of crate roots gets a synthetic workspace root and a complete map.

use std::collections::BTreeMap;

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};
use tess_graph::Graph;
use tess_layout::{LayoutOptions, layout};

fn node(package: &str, file: &str, qualified_name: &str, kind: NodeKind) -> CodeNode {
    CodeNode {
        id: NodeId::derive("rust", package, qualified_name, kind, ""),
        kind,
        name: qualified_name
            .rsplit("::")
            .next()
            .unwrap_or(qualified_name)
            .to_owned(),
        qualified_name: qualified_name.to_owned(),
        file: file.to_owned(),
        range: ByteRange::new(0, 0),
        visibility: Visibility::Public,
        flags: NodeFlags::default(),
    }
}

fn edge(from: &CodeNode, to: &CodeNode, kind: EdgeKind) -> CodeEdge {
    CodeEdge {
        id: EdgeId::derive(&from.id, &to.id, kind, &snippet_hash(b"forest-test")),
        kind,
        from: from.id.clone(),
        to: to.id.clone(),
        confidence: Confidence::Resolved,
        evidence: ByteRange::new(0, 0),
        count: 1,
    }
}

/// Two crates, each a file root with declarations, plus one cross-crate call.
fn two_crates(reverse: bool) -> Graph {
    let file_a = node(
        "crates/a/Cargo.toml::a",
        "a/src/lib.rs",
        "a/src/lib.rs",
        NodeKind::File,
    );
    let function_a = node(
        "crates/a/Cargo.toml::a",
        "a/src/lib.rs",
        "a::run_a",
        NodeKind::Function,
    );
    let file_b = node(
        "crates/b/Cargo.toml::b",
        "b/src/lib.rs",
        "b/src/lib.rs",
        NodeKind::File,
    );
    let function_b = node(
        "crates/b/Cargo.toml::b",
        "b/src/lib.rs",
        "b::run_b",
        NodeKind::Function,
    );

    let mut nodes = vec![
        file_a.clone(),
        function_a.clone(),
        file_b.clone(),
        function_b.clone(),
    ];
    let mut edges = vec![
        edge(&file_a, &function_a, EdgeKind::Contains),
        edge(&file_b, &function_b, EdgeKind::Contains),
        edge(&function_a, &function_b, EdgeKind::Calls),
    ];
    if reverse {
        nodes.reverse();
        edges.reverse();
    }
    Graph::with_edges(nodes, edges)
}

fn options() -> LayoutOptions {
    LayoutOptions {
        workspace_fingerprint: "fixture:two-crates@1".to_owned(),
        canvas_root: None,
        layout_version: 1,
    }
}

#[test]
fn a_two_crate_graph_positions_every_node_deterministically_and_order_independently() {
    let graph = two_crates(false);
    let first = layout(&graph, &BTreeMap::new(), &options());
    let second = layout(&graph, &BTreeMap::new(), &options());
    let reversed = layout(&two_crates(true), &BTreeMap::new(), &options());

    assert_eq!(first.hash, second.hash);
    assert_eq!(first.positions, second.positions);
    assert_eq!(first.hash, reversed.hash);
    assert_eq!(first.positions, reversed.positions);

    assert_eq!(first.positions.len(), graph.nodes().len());
    for node in graph.nodes() {
        assert!(
            first.positions.contains_key(&node.id),
            "{} was not positioned",
            node.qualified_name
        );
    }

    let file_a = graph
        .nodes()
        .iter()
        .find(|node| node.qualified_name == "a/src/lib.rs")
        .unwrap();
    let function_a = graph
        .nodes()
        .iter()
        .find(|node| node.qualified_name == "a::run_a")
        .unwrap();
    let parent = first.positions[&file_a.id];
    let child = first.positions[&function_a.id];
    assert!(child.x >= parent.x && child.y >= parent.y);
    assert!(child.x + child.w <= parent.x + parent.w);
    assert!(child.y + child.h <= parent.y + parent.h);
}
