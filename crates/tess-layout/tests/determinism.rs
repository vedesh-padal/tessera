//! The layout contract: same inputs, same hash; an edit moves as little as possible.

use std::collections::BTreeMap;

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};
use tess_graph::Graph;
use tess_layout::{LayoutOptions, Rect, layout};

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

        for index in 0..5 {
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

fn children(graph: &Graph) -> BTreeMap<NodeId, Vec<NodeId>> {
    let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for edge in graph.edges() {
        if edge.kind == EdgeKind::Contains {
            children
                .entry(edge.from.clone())
                .or_default()
                .push(edge.to.clone());
        }
    }
    children
}

fn bbox(rects: impl Iterator<Item = Rect>) -> Rect {
    let mut left = f64::INFINITY;
    let mut top = f64::INFINITY;
    let mut right = f64::NEG_INFINITY;
    let mut bottom = f64::NEG_INFINITY;
    for rect in rects {
        left = left.min(rect.x);
        top = top.min(rect.y);
        right = right.max(rect.x + rect.w);
        bottom = bottom.max(rect.y + rect.h);
    }
    Rect::new(left, top, right - left, bottom - top)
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
fn adding_a_node_keeps_every_existing_leaf_position_and_places_it_inside() {
    let before_graph = graph(false, false, false);
    let before = layout(&before_graph, &BTreeMap::new(), &options());
    let after = layout(&graph(false, true, false), &before.positions, &options());
    let children = children(&before_graph);

    for (id, rect) in &before.positions {
        if children.contains_key(id) {
            continue;
        }
        let now = after
            .positions
            .get(id)
            .unwrap_or_else(|| panic!("{} disappeared", id.as_str()));
        assert_eq!(
            (now.x, now.y),
            (rect.x, rect.y),
            "a leaf present before the edit moved: {}",
            id.as_str()
        );
    }

    for (parent_id, kids) in &children {
        let parent = after
            .positions
            .get(parent_id)
            .unwrap_or_else(|| panic!("{} disappeared", parent_id.as_str()));
        for kid in kids {
            let child = after
                .positions
                .get(kid)
                .unwrap_or_else(|| panic!("{} disappeared", kid.as_str()));
            assert!(
                child.x >= parent.x + 10.0 - 0.5
                    && child.y >= parent.y + 24.0 - 0.5
                    && child.x + child.w <= parent.x + parent.w - 10.0 + 0.5
                    && child.y + child.h <= parent.y + parent.h - 10.0 + 0.5,
                "{} is outside {}'s inner rect: {child:?} vs {parent:?}",
                kid.as_str(),
                parent_id.as_str()
            );
        }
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
        parent.x + 10.0,
        parent.y + 24.0,
        parent.x + parent.w - 10.0,
        parent.y + parent.h - 10.0,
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
fn removing_and_adding_one_node_keeps_at_least_95_percent_of_leaf_positions() {
    let before_graph = graph(false, false, false);
    let before = layout(&before_graph, &BTreeMap::new(), &options());
    let after = layout(&graph(true, false, false), &before.positions, &options());
    let children = children(&before_graph);

    let mut common = 0;
    let mut unchanged = 0;
    let mut leaves = 0;
    for (id, rect) in &after.positions {
        if children.contains_key(id) {
            continue;
        }
        leaves += 1;
        if let Some(previous) = before.positions.get(id) {
            common += 1;
            if previous == rect {
                unchanged += 1;
            }
        }
    }
    assert_eq!(
        unchanged, common,
        "every leaf present in both layouts must keep its position"
    );
    assert!(
        common * 100 >= leaves * 95,
        "{common} of {leaves} leaves survived the edit"
    );
}

#[test]
fn siblings_do_not_overlap_after_quench() {
    let graph = graph(false, false, false);
    let children = children(&graph);
    let result = layout(&graph, &BTreeMap::new(), &options());

    for (parent, kids) in &children {
        for i in 0..kids.len() {
            for j in (i + 1)..kids.len() {
                let left = result.positions[&kids[i]];
                let right = result.positions[&kids[j]];
                let (left_x, left_y) = (left.x + left.w / 2.0, left.y + left.h / 2.0);
                let (right_x, right_y) = (right.x + right.w / 2.0, right.y + right.h / 2.0);
                let overlap_x = (left.w + right.w) / 2.0 - (left_x - right_x).abs();
                let overlap_y = (left.h + right.h) / 2.0 - (left_y - right_y).abs();
                assert!(
                    overlap_x <= 0.5 || overlap_y <= 0.5,
                    "{} and {} overlap under {}",
                    kids[i].as_str(),
                    kids[j].as_str(),
                    parent.as_str()
                );
            }
        }
    }
}

#[test]
fn leaf_sizes_follow_the_label_content() {
    let file = node("src/lib.rs", NodeKind::File);
    let short = node("rust_small::f", NodeKind::Function);
    let long = node(
        "rust_small::a_really_long_function_name_that_exceeds_the_maximum_leaf_width",
        NodeKind::Function,
    );
    let graph = Graph::with_edges(
        vec![file.clone(), short.clone(), long.clone()],
        vec![
            edge(&file, &short, EdgeKind::Contains),
            edge(&file, &long, EdgeKind::Contains),
        ],
    );
    let result = layout(&graph, &BTreeMap::new(), &options());

    let short_rect = result.positions[&short.id];
    assert_eq!((short_rect.w, short_rect.h), (120.0, 36.0));
    let long_rect = result.positions[&long.id];
    let long_name = long.name.chars().count() as f64;
    let expected_width = (44.0 + 11.5 * long_name).max(120.0);
    assert_eq!((long_rect.w, long_rect.h), (expected_width, 36.0));
    assert!(long_rect.w > 240.0, "the old 240 px cap is gone");
}

#[test]
fn containers_wrap_their_children_after_quench() {
    let graph = graph(false, false, false);
    let children = children(&graph);
    let result = layout(&graph, &BTreeMap::new(), &options());

    for (parent, kids) in &children {
        let rect = result.positions[parent];
        let child_bbox = bbox(kids.iter().map(|kid| result.positions[kid]));
        assert!(
            (rect.x - (child_bbox.x - 10.0)).abs() <= 0.5,
            "{} left edge does not wrap its children",
            parent.as_str()
        );
        assert!(
            (rect.y - (child_bbox.y - 34.0)).abs() <= 0.5,
            "{} top edge does not leave the 24 px header and 10 px padding",
            parent.as_str()
        );
        assert!(
            (rect.w - (child_bbox.w + 20.0).max(120.0)).abs() <= 0.5,
            "{} width does not wrap its children",
            parent.as_str()
        );
        assert!(
            (rect.h - (child_bbox.h + 44.0).max(36.0)).abs() <= 0.5,
            "{} height does not wrap its children",
            parent.as_str()
        );
    }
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
