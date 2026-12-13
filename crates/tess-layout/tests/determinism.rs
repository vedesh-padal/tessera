//! The layout contract: same inputs, same hash; an edit moves as little as possible.

use std::collections::BTreeMap;

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};
use tess_graph::Graph;
use tess_layout::{LayoutOptions, Positions, Rect, layout};

const PACKAGE: &str = "fixtures/rust-small/Cargo.toml::rust-small";

fn node(qualified_name: &str, kind: NodeKind) -> CodeNode {
    CodeNode {
        id: NodeId::derive("rust", PACKAGE, qualified_name, kind, ""),
        kind,
        name: qualified_name
            .rsplit("::")
            .next()
            .unwrap_or(qualified_name)
            .to_owned(),
        qualified_name: qualified_name.to_owned(),
        file: "src/lib.rs".to_owned(),
        range: ByteRange::new(0, 0),
        visibility: Visibility::Public,
        flags: NodeFlags::default(),
    }
}

fn edge(from: &CodeNode, to: &CodeNode, kind: EdgeKind) -> CodeEdge {
    CodeEdge {
        id: EdgeId::derive(&from.id, &to.id, kind, &snippet_hash(b"layout-test")),
        kind,
        from: from.id.clone(),
        to: to.id.clone(),
        confidence: Confidence::Resolved,
        evidence: ByteRange::new(0, 0),
        count: 1,
    }
}

/// A containment tree: one file, three structs, four fields and two methods each.
fn graph(rename_a_field: bool, extra_field: bool, reverse: bool) -> Graph {
    let file = node("src/lib.rs", NodeKind::File);
    let mut nodes = vec![file.clone()];
    let mut edges = Vec::new();
    let mut structs = Vec::new();
    let mut methods = Vec::new();

    for letter in ["A", "B", "C"] {
        let struct_node = node(&format!("rust_small::{letter}"), NodeKind::Struct);
        nodes.push(struct_node.clone());
        edges.push(edge(&file, &struct_node, EdgeKind::Contains));
        structs.push(struct_node.clone());

        if extra_field && letter == "A" {
            let extra = node("rust_small::A::extra", NodeKind::Field);
            nodes.push(extra.clone());
            edges.push(edge(&struct_node, &extra, EdgeKind::Contains));
        }

        for index in 0..4 {
            let qualified_name = if rename_a_field && letter == "A" && index == 0 {
                "rust_small::A::width".to_owned()
            } else {
                format!("rust_small::{letter}::f{index}")
            };
            let field = node(&qualified_name, NodeKind::Field);
            nodes.push(field.clone());
            edges.push(edge(&struct_node, &field, EdgeKind::Contains));
        }

        for index in 0..2 {
            let method = node(
                &format!("rust_small::{letter}::run{index}"),
                NodeKind::Method,
            );
            nodes.push(method.clone());
            edges.push(edge(&struct_node, &method, EdgeKind::Contains));
            methods.push(method);
        }
    }

    edges.push(edge(&methods[0], &methods[2], EdgeKind::Calls));
    edges.push(edge(&methods[0], &structs[1], EdgeKind::References));

    if reverse {
        nodes.reverse();
        edges.reverse();
    }
    Graph::with_edges(nodes, edges)
}

fn options() -> LayoutOptions {
    LayoutOptions {
        workspace_fingerprint: "fixture:rust-small@1".to_owned(),
        canvas_root: None,
        layout_version: 1,
    }
}

fn common_unchanged(before: &Positions, after: &Positions) -> (usize, usize) {
    let mut common = 0;
    let mut unchanged = 0;
    for (id, rect) in after {
        if let Some(previous) = before.get(id) {
            common += 1;
            if previous == rect {
                unchanged += 1;
            }
        }
    }
    (common, unchanged)
}

#[test]
fn two_runs_produce_the_identical_hash() {
    let first = layout(&graph(false, false, false), &BTreeMap::new(), &options());
    let second = layout(&graph(false, false, false), &BTreeMap::new(), &options());

    assert_eq!(first.hash, second.hash);
    assert_eq!(first.positions, second.positions);
    assert!(!first.positions.is_empty());
}

#[test]
fn input_order_does_not_change_the_result() {
    let ordered = layout(&graph(false, false, false), &BTreeMap::new(), &options());
    let reversed = layout(&graph(false, false, true), &BTreeMap::new(), &options());

    assert_eq!(ordered.hash, reversed.hash);
    assert_eq!(ordered.positions, reversed.positions);
}

#[test]
fn adding_a_node_keeps_every_existing_position_and_places_it_inside() {
    let before = layout(&graph(false, false, false), &BTreeMap::new(), &options());
    let after = layout(&graph(false, true, false), &before.positions, &options());

    for (id, rect) in &before.positions {
        let now = after
            .positions
            .get(id)
            .unwrap_or_else(|| panic!("{} disappeared", id.as_str()));
        // Containers may grow around their content; the position must not move.
        assert_eq!(
            (now.x, now.y),
            (rect.x, rect.y),
            "a node present before the edit moved: {}",
            id.as_str()
        );
    }

    let new_id = NodeId::derive("rust", PACKAGE, "rust_small::A::extra", NodeKind::Field, "");
    let placed = after
        .positions
        .get(&new_id)
        .expect("the new field is placed");
    let parent_id = NodeId::derive("rust", PACKAGE, "rust_small::A", NodeKind::Struct, "");
    let parent = after
        .positions
        .get(&parent_id)
        .expect("the parent is placed");

    assert!(placed.x >= parent.x && placed.y >= parent.y);
    assert!(placed.x + placed.w <= parent.x + parent.w);
    assert!(placed.y + placed.h <= parent.y + parent.h);

    let inner = (
        parent.x + 14.0,
        parent.y + 24.0,
        parent.x + parent.w - 14.0,
        parent.y + parent.h - 14.0,
    );
    assert!(
        placed.x >= inner.0 && placed.y >= inner.1,
        "new node is outside the parent's inner rect: {placed:?} vs {inner:?}"
    );
    assert!(
        placed.x + placed.w <= inner.2 && placed.y + placed.h <= inner.3,
        "new node overflows the parent's inner rect: {placed:?} vs {inner:?}"
    );
}

#[test]
fn removing_and_adding_one_node_keeps_at_least_95_percent_of_positions() {
    let before = layout(&graph(false, false, false), &BTreeMap::new(), &options());
    let after = layout(&graph(true, false, false), &before.positions, &options());

    let (common, unchanged) = common_unchanged(&before.positions, &after.positions);
    assert_eq!(
        unchanged, common,
        "every node present in both layouts must keep its position"
    );
    assert!(
        common * 100 >= after.positions.len() * 95,
        "{common} of {} nodes survived the edit",
        after.positions.len()
    );
}

#[test]
fn positions_are_snapped_to_half_units() {
    let result = layout(&graph(false, false, false), &BTreeMap::new(), &options());
    for rect in result.positions.values() {
        assert_eq!(rect.x * 2.0, (rect.x * 2.0).round(), "x off grid: {rect:?}");
        assert_eq!(rect.y * 2.0, (rect.y * 2.0).round(), "y off grid: {rect:?}");
    }
    let _ = Rect::new(0.0, 0.0, 1.0, 1.0);
}
