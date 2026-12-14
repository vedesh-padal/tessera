//! Shelf packing, packed container bounds and conservative label fit (`TASK-044`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};
use tess_graph::Graph;
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile, attach_crate, attach_workspace};
use tess_layout::{LayoutOptions, Rect, layout};

const PADDING: f64 = 10.0;
const HEADER: f64 = 24.0;

fn node(package: &str, name: &str, qualified_name: &str, kind: NodeKind) -> CodeNode {
    CodeNode {
        id: NodeId::derive("rust", package, qualified_name, kind, ""),
        kind,
        name: name.to_owned(),
        qualified_name: qualified_name.to_owned(),
        file: "src/lib.rs".to_owned(),
        range: ByteRange::new(0, 0),
        visibility: Visibility::Public,
        flags: NodeFlags::default(),
    }
}

fn edge(from: &CodeNode, to: &CodeNode, kind: EdgeKind) -> CodeEdge {
    CodeEdge {
        id: EdgeId::derive(&from.id, &to.id, kind, &snippet_hash(b"shelf-test")),
        kind,
        from: from.id.clone(),
        to: to.id.clone(),
        confidence: Confidence::Resolved,
        evidence: ByteRange::new(0, 0),
        count: 1,
    }
}

fn options() -> LayoutOptions {
    LayoutOptions {
        workspace_fingerprint: "fixture:shelf@1".to_owned(),
        canvas_root: None,
        layout_version: 1,
    }
}

fn children(graph: &Graph) -> BTreeMap<NodeId, Vec<NodeId>> {
    let mut out: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for edge in graph.edges() {
        if edge.kind == EdgeKind::Contains {
            out.entry(edge.from.clone())
                .or_default()
                .push(edge.to.clone());
        }
    }
    out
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

fn separation(left: Rect, right: Rect) -> f64 {
    let dx = if left.x + left.w <= right.x {
        right.x - (left.x + left.w)
    } else if right.x + right.w <= left.x {
        left.x - (right.x + right.w)
    } else {
        0.0
    };
    let dy = if left.y + left.h <= right.y {
        right.y - (left.y + left.h)
    } else if right.y + right.h <= left.y {
        left.y - (right.y + right.h)
    } else {
        0.0
    };
    dx + dy
}

/// A workspace with a tiny crate (one short leaf) and a large crate (four long leaves).
fn tiny_and_large_crates() -> Graph {
    let workspace = node("ws", "demo", "workspace::demo", NodeKind::Workspace);
    let small = node("small", "small", "small", NodeKind::Crate);
    let small_fn = node("small", "f", "small::f", NodeKind::Function);
    let large = node("large", "large", "large", NodeKind::Crate);
    let mut nodes = vec![
        workspace.clone(),
        small.clone(),
        small_fn.clone(),
        large.clone(),
    ];
    let mut edges = vec![
        edge(&workspace, &small, EdgeKind::Contains),
        edge(&workspace, &large, EdgeKind::Contains),
        edge(&small, &small_fn, EdgeKind::Contains),
    ];
    for index in 0..4 {
        let name = format!("long_leaf_{index}");
        let leaf = node(
            "large",
            &name,
            &format!("large::{name}"),
            NodeKind::Function,
        );
        edges.push(edge(&large, &leaf, EdgeKind::Contains));
        nodes.push(leaf);
    }
    Graph::with_edges(nodes, edges)
}

#[test]
fn a_tiny_crate_sits_next_to_a_large_crate_without_a_max_sized_cell() {
    let graph = tiny_and_large_crates();
    let result = layout(&graph, &BTreeMap::new(), &options());
    let by_name = |name: &str| {
        let node = graph
            .nodes()
            .iter()
            .find(|node| node.kind == NodeKind::Crate && node.name == name)
            .unwrap();
        result.positions[&node.id]
    };
    let small = by_name("small");
    let large = by_name("large");

    assert_eq!(small.w, 120.0 + 2.0 * PADDING, "small crate wraps its leaf");
    assert!(
        large.w > small.w,
        "large crate is sized by its own children"
    );
    assert!(
        separation(small, large) <= 2.0 * PADDING,
        "crates are not adjacent: {small:?} vs {large:?}"
    );
}

#[test]
fn every_container_is_its_packed_children_bounds_plus_padding() {
    let graph = tiny_and_large_crates();
    let result = layout(&graph, &BTreeMap::new(), &options());
    let children = children(&graph);
    for (parent, kids) in &children {
        let rect = result.positions[parent];
        let bounds = bbox(kids.iter().map(|kid| result.positions[kid]));
        assert!((rect.x - (bounds.x - PADDING)).abs() <= 0.5, "{parent:?} x");
        assert!(
            (rect.y - (bounds.y - HEADER - PADDING)).abs() <= 0.5,
            "{parent:?} y"
        );
        assert!(
            (rect.w - (bounds.w + 2.0 * PADDING).max(120.0)).abs() <= 0.5,
            "{parent:?} width"
        );
        assert!(
            (rect.h - (bounds.h + HEADER + 2.0 * PADDING).max(36.0)).abs() <= 0.5,
            "{parent:?} height"
        );
    }
}

#[test]
fn a_two_crate_forest_shelf_packs_without_a_max_sized_cell() {
    let file_a = node(
        "crates/a/Cargo.toml::a",
        "a/src/lib.rs",
        "a/src/lib.rs",
        NodeKind::File,
    );
    let leaf_a = node("crates/a/Cargo.toml::a", "f", "a::f", NodeKind::Function);
    let file_b = node(
        "crates/b/Cargo.toml::b",
        "b/src/lib.rs",
        "b/src/lib.rs",
        NodeKind::File,
    );
    let mut nodes = vec![file_a.clone(), leaf_a.clone(), file_b.clone()];
    let mut edges = vec![edge(&file_a, &leaf_a, EdgeKind::Contains)];
    for index in 0..5 {
        let name = format!("long_forest_leaf_{index}");
        let leaf = node(
            "crates/b/Cargo.toml::b",
            &name,
            &format!("b::{name}"),
            NodeKind::Function,
        );
        edges.push(edge(&file_b, &leaf, EdgeKind::Contains));
        nodes.push(leaf);
    }
    let graph = Graph::with_edges(nodes, edges);
    let result = layout(&graph, &BTreeMap::new(), &options());
    assert_eq!(result.positions.len(), graph.nodes().len());
    let left = result.positions[&file_a.id];
    let right = result.positions[&file_b.id];
    assert!(right.w > left.w);
    assert!(
        separation(left, right) <= 2.0 * PADDING,
        "forest roots are not adjacent: {left:?} vs {right:?}"
    );
}

fn font_for(zoom: f64) -> f64 {
    (10.0 * zoom.sqrt()).round().clamp(9.0, 13.0)
}

/// Conservative mono width: one glyph symbol + space + name chars at 0.62 em.
fn conservative_label_width(name: &str, zoom: f64) -> f64 {
    let characters = name.chars().count() as f64 + 2.0;
    characters * 0.62 * font_for(zoom)
}

fn assert_label_fits(name: &str, width: f64, zoom: f64) {
    let available = width * zoom - 16.0;
    let needed = conservative_label_width(name, zoom);
    assert!(
        needed <= available,
        "{name:?} needs {needed:.2} px but {width} wide leaves {available:.2} px at zoom {zoom}"
    );
}

#[test]
fn leaf_widths_fit_the_conservative_label_metric_up_to_32_chars() {
    let root = node("pkg", "root.rs", "src/root.rs", NodeKind::File);
    let mut nodes = vec![root.clone()];
    let mut edges = Vec::new();
    let mut leaves = Vec::new();
    for length in 1..=32 {
        let name = "x".repeat(length);
        let leaf = node("pkg", &name, &format!("pkg::{name}"), NodeKind::Function);
        edges.push(edge(&root, &leaf, EdgeKind::Contains));
        nodes.push(leaf.clone());
        leaves.push(leaf);
    }
    let graph = Graph::with_edges(nodes, edges);
    let result = layout(&graph, &BTreeMap::new(), &options());

    for leaf in &leaves {
        let rect = result.positions[&leaf.id];
        let expected_width = (44.0 + 11.5 * leaf.name.chars().count() as f64).max(120.0);
        assert_eq!(rect.w, expected_width, "leaf width formula");
        for zoom in [0.55, 1.0] {
            assert_label_fits(&leaf.name, rect.w, zoom);
        }
    }
    let longest = result.positions[&leaves.last().unwrap().id];
    assert_eq!(longest.w, 412.0);
    assert_eq!(longest.h, 36.0);
}

fn fixture_graph() -> Graph {
    let fixture_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small");
    let source = fs::read_to_string(fixture_root.join("src/lib.rs")).unwrap();
    let mut adapter = RustAdapter::new().unwrap();
    let package = PackageContext {
        manifest: "fixtures/rust-small/Cargo.toml",
        name: "rust-small",
    };
    let mut parsed = adapter
        .parse_crate(
            &SourceFile {
                path: "src/lib.rs",
                source: &source,
            },
            &package,
            |path| fs::read_to_string(fixture_root.join(path)).ok(),
        )
        .unwrap();
    attach_crate(&mut parsed, &package, "");
    attach_workspace(&mut parsed, "rust-small");
    Graph::with_edges(parsed.nodes, parsed.edges)
}

#[test]
fn every_fixture_leaf_label_fits_at_zoom_055_and_1() {
    let graph = fixture_graph();
    let result = layout(&graph, &BTreeMap::new(), &options());
    let parents: BTreeSet<NodeId> = graph
        .edges()
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Contains)
        .map(|edge| edge.from.clone())
        .collect();
    for node in graph.nodes() {
        if parents.contains(&node.id) {
            continue;
        }
        let rect = result.positions[&node.id];
        for zoom in [0.55, 1.0] {
            assert_label_fits(&node.name, rect.w, zoom);
        }
    }
}
