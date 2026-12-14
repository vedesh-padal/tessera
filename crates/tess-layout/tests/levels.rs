//! Per-level layout, sizing, origin alignment and header/label fit (`TASK-034`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};
use tess_graph::Graph;
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile, attach_crate, attach_workspace};
use tess_layout::{LayoutOptions, build_scene, layout, layout_for_level, level_includes_kind};
use tess_protocol::{
    CanvasFilters, DiffFilter, Heatmap, SceneLevel, SceneRequest, VisibilityFilter,
};

fn options() -> LayoutOptions {
    LayoutOptions {
        workspace_fingerprint: "fixture:rust-small@1".to_owned(),
        canvas_root: None,
        layout_version: 1,
    }
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small")
}

fn scaffolded_fixture(reverse: bool) -> Graph {
    let root = fixture_root();
    let source = fs::read_to_string(root.join("src/lib.rs")).expect("fixture source");
    let mut adapter = RustAdapter::new().expect("grammar");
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
            |module| fs::read_to_string(root.join(module)).ok(),
        )
        .expect("fixture parses");
    attach_crate(&mut parsed, &package, "");
    attach_workspace(&mut parsed, "rust-small");
    let mut nodes = parsed.nodes;
    let mut edges = parsed.edges;
    if reverse {
        nodes.reverse();
        edges.reverse();
    }
    Graph::with_edges(nodes, edges)
}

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
        id: EdgeId::derive(&from.id, &to.id, kind, &snippet_hash(b"levels-test")),
        kind,
        from: from.id.clone(),
        to: to.id.clone(),
        confidence: Confidence::Resolved,
        evidence: ByteRange::new(0, 0),
        count: 1,
    }
}

fn visible_children(graph: &Graph, level: SceneLevel) -> BTreeMap<NodeId, Vec<NodeId>> {
    let visible: BTreeSet<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| level_includes_kind(level, node.kind))
        .map(|node| node.id.clone())
        .collect();
    let mut out: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for edge in graph.edges() {
        if edge.kind == EdgeKind::Contains
            && visible.contains(&edge.from)
            && visible.contains(&edge.to)
        {
            out.entry(edge.from.clone())
                .or_default()
                .push(edge.to.clone());
        }
    }
    out
}

#[test]
fn architecture_and_package_layouts_are_deterministic_and_order_independent() {
    for level in [SceneLevel::Architecture, SceneLevel::Package] {
        let graph = scaffolded_fixture(false);
        let first = layout_for_level(&graph, &BTreeMap::new(), &options(), level);
        let second = layout_for_level(&graph, &BTreeMap::new(), &options(), level);
        let reversed = layout_for_level(
            &scaffolded_fixture(true),
            &BTreeMap::new(),
            &options(),
            level,
        );
        assert_eq!(first.hash, second.hash, "{level:?} hash changed");
        assert_eq!(first.positions, second.positions);
        assert_eq!(first.hash, reversed.hash, "{level:?} order changed hash");
        assert_eq!(first.positions, reversed.positions);
        let expected: BTreeSet<NodeId> = graph
            .nodes()
            .iter()
            .filter(|node| level_includes_kind(level, node.kind))
            .map(|node| node.id.clone())
            .collect();
        assert_eq!(
            first.positions.keys().cloned().collect::<BTreeSet<_>>(),
            expected
        );
    }
}

#[test]
fn code_shares_module_positions_and_all_levels_align_the_workspace_center() {
    let graph = scaffolded_fixture(false);
    let module = layout(&graph, &BTreeMap::new(), &options());
    let code = layout_for_level(&graph, &BTreeMap::new(), &options(), SceneLevel::Code);
    assert_eq!(code.hash, module.hash);
    assert_eq!(code.positions, module.positions);

    let workspace = graph
        .nodes()
        .iter()
        .find(|node| node.kind == NodeKind::Workspace)
        .unwrap();
    let module_rect = module.positions[&workspace.id];
    let module_center = (
        module_rect.x + module_rect.w / 2.0,
        module_rect.y + module_rect.h / 2.0,
    );
    for level in [
        SceneLevel::Architecture,
        SceneLevel::Package,
        SceneLevel::Module,
        SceneLevel::Code,
    ] {
        let positions = layout_for_level(&graph, &BTreeMap::new(), &options(), level).positions;
        let rect = positions[&workspace.id];
        let center = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
        assert!(
            (center.0 - module_center.0).abs() <= 0.5 && (center.1 - module_center.1).abs() <= 0.5,
            "{level:?} workspace centre drifted: {center:?} vs {module_center:?}"
        );
    }
}

fn font_for(level: SceneLevel, zoom: f64) -> f64 {
    let minimum = if level == SceneLevel::Package {
        11.0
    } else {
        9.0
    };
    (10.0 * zoom.sqrt()).round().clamp(minimum, 13.0)
}

fn glyph_chars(kind: NodeKind) -> f64 {
    match kind {
        NodeKind::Package | NodeKind::Crate | NodeKind::Module => 2.0,
        _ => 1.0,
    }
}

fn anchor(level: SceneLevel) -> f64 {
    match level {
        SceneLevel::Architecture => 0.12,
        SceneLevel::Package => 0.40,
        SceneLevel::Module => 1.0,
        SceneLevel::Code => 1.6,
    }
}

#[test]
fn every_fixture_container_header_fits_at_its_band_anchor() {
    let graph = scaffolded_fixture(false);
    for level in [
        SceneLevel::Architecture,
        SceneLevel::Package,
        SceneLevel::Module,
        SceneLevel::Code,
    ] {
        let positions = layout_for_level(&graph, &BTreeMap::new(), &options(), level).positions;
        let children = visible_children(&graph, level);
        let zoom = anchor(level);
        let font = font_for(level, zoom);
        let count_font = (font - 1.0).max(9.0);
        let by_id: BTreeMap<&NodeId, &CodeNode> =
            graph.nodes().iter().map(|node| (&node.id, node)).collect();
        for (parent, kids) in &children {
            if !positions.contains_key(parent) {
                continue;
            }
            let node = by_id[parent];
            let rect = positions[parent];
            let label_chars = node.name.chars().count() as f64 + 1.0 + glyph_chars(node.kind);
            let count_digits = kids.len().to_string().len() as f64;
            let needed = label_chars * 0.62 * font + count_digits * 0.62 * count_font + 6.0;
            let available = rect.w * zoom - 16.0;
            assert!(
                needed <= available + 0.01,
                "{level:?} container {} header overflows: needs {needed:.2}, has {available:.2} (w={})",
                node.name,
                rect.w
            );
        }
    }
}

#[test]
fn a_long_container_header_is_widened_for_every_level_anchor() {
    let workspace = node("ws", "ws", "workspace::ws", NodeKind::Workspace);
    let crate_node = node(
        "crate",
        "a_thirty_two_character_crate_name",
        "a_thirty_two_character_crate_name",
        NodeKind::Crate,
    );
    let directory = node("crate", "src", "src", NodeKind::Directory);
    let file = node("crate", "lib.rs", "src/lib.rs", NodeKind::File);
    let leaf = node("crate", "leaf", "crate::leaf", NodeKind::Function);
    let graph = Graph::with_edges(
        vec![
            workspace.clone(),
            crate_node.clone(),
            directory.clone(),
            file.clone(),
            leaf.clone(),
        ],
        vec![
            edge(&workspace, &crate_node, EdgeKind::Contains),
            edge(&crate_node, &directory, EdgeKind::Contains),
            edge(&directory, &file, EdgeKind::Contains),
            edge(&file, &leaf, EdgeKind::Contains),
        ],
    );
    for level in [
        SceneLevel::Architecture,
        SceneLevel::Package,
        SceneLevel::Module,
        SceneLevel::Code,
    ] {
        let positions = layout_for_level(&graph, &BTreeMap::new(), &options(), level).positions;
        let zoom = anchor(level);
        let font = font_for(level, zoom);
        let count_font = (font - 1.0).max(9.0);
        let rect = positions[&crate_node.id];
        let needed = (crate_node.name.chars().count() as f64 + 1.0 + 2.0) * 0.62 * font
            + 0.62 * count_font
            + 6.0;
        assert!(
            needed <= rect.w * zoom - 16.0 + 0.01,
            "{level:?} long container header overflows: needs {needed:.2}, has {:.2}",
            rect.w * zoom - 16.0
        );
    }
}

#[test]
fn package_file_cards_fit_eleven_px_labels_up_to_32_chars() {
    let workspace = node("ws", "ws", "workspace::ws", NodeKind::Workspace);
    let crate_node = node("pkg", "pkg", "pkg", NodeKind::Crate);
    let mut nodes = vec![workspace.clone(), crate_node.clone()];
    let mut edges = vec![edge(&workspace, &crate_node, EdgeKind::Contains)];
    let mut files = Vec::new();
    for length in 1..=32 {
        let name = "x".repeat(length);
        let file = node("pkg", &name, &format!("pkg::{name}"), NodeKind::Module);
        edges.push(edge(&crate_node, &file, EdgeKind::Contains));
        nodes.push(file.clone());
        files.push(file);
    }
    let graph = Graph::with_edges(nodes, edges);
    let positions =
        layout_for_level(&graph, &BTreeMap::new(), &options(), SceneLevel::Package).positions;
    for file in &files {
        let rect = positions[&file.id];
        for zoom in [0.40, 1.0] {
            let font = font_for(SceneLevel::Package, zoom);
            let needed = (file.name.chars().count() as f64 + 1.0 + 2.0) * 0.62 * font;
            let available = rect.w * zoom - 16.0;
            assert!(
                needed <= available + 0.01,
                "package label {:?} needs {needed:.2}, has {available:.2} at {zoom}",
                file.name
            );
            assert!(font >= 11.0);
        }
    }
}

fn scene_request(level: SceneLevel) -> SceneRequest {
    SceneRequest {
        canvas_id: "canvas_root".to_owned(),
        revision: None,
        camera: None,
        level: Some(level),
        filters: CanvasFilters {
            kinds: None,
            edge_kinds: Vec::new(),
            visibility: VisibilityFilter::All,
            languages: Vec::new(),
            tests: true,
            external: true,
            diff: DiffFilter::All,
            heatmap: Heatmap::None,
        },
        margin: None,
    }
}

#[test]
fn architecture_statistics_count_files_ticks_and_dependencies() {
    let workspace = node("ws", "ws", "workspace::ws", NodeKind::Workspace);
    let crate_a = node("a", "a", "crate_a", NodeKind::Crate);
    let crate_b = node("b", "b", "crate_b", NodeKind::Crate);
    let dir_a = node("a", "src", "a/src", NodeKind::Directory);
    let file_a = node("a", "lib.rs", "a/src/lib.rs", NodeKind::File);
    let fn_a = node("a", "caller", "a::caller", NodeKind::Function);
    let file_b = node("b", "lib.rs", "b/src/lib.rs", NodeKind::File);
    let struct_b = node("b", "Target", "b::Target", NodeKind::Struct);
    let graph = Graph::with_edges(
        vec![
            workspace.clone(),
            crate_a.clone(),
            crate_b.clone(),
            dir_a.clone(),
            file_a.clone(),
            fn_a.clone(),
            file_b.clone(),
            struct_b.clone(),
        ],
        vec![
            edge(&workspace, &crate_a, EdgeKind::Contains),
            edge(&workspace, &crate_b, EdgeKind::Contains),
            edge(&crate_a, &dir_a, EdgeKind::Contains),
            edge(&dir_a, &file_a, EdgeKind::Contains),
            edge(&file_a, &fn_a, EdgeKind::Contains),
            edge(&crate_b, &file_b, EdgeKind::Contains),
            edge(&file_b, &struct_b, EdgeKind::Contains),
            edge(&fn_a, &struct_b, EdgeKind::Calls),
        ],
    );
    let positions = layout_for_level(
        &graph,
        &BTreeMap::new(),
        &options(),
        SceneLevel::Architecture,
    )
    .positions;
    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &scene_request(SceneLevel::Architecture),
    )
    .unwrap();
    let crate_a_node = scene
        .nodes
        .iter()
        .find(|node| node.id == crate_a.id.as_str())
        .unwrap();
    assert_eq!(crate_a_node.file_count, Some(1));
    assert_eq!(
        crate_a_node.density.as_deref(),
        Some(&[NodeKind::Function][..])
    );
    assert_eq!(crate_a_node.metrics.fan_out, 1);
    assert_eq!(crate_a_node.metrics.fan_in, 0);
    let crate_b_node = scene
        .nodes
        .iter()
        .find(|node| node.id == crate_b.id.as_str())
        .unwrap();
    assert_eq!(crate_b_node.metrics.fan_in, 1);
    assert_eq!(crate_b_node.metrics.fan_out, 0);
}
