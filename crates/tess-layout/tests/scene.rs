//! The Module-LOD scene: counts, viewport culling and level refusal.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use tess_core::{EdgeKind, NodeId, NodeKind};
use tess_graph::Graph;
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile, attach_crate, attach_workspace};
use tess_layout::{LayoutOptions, build_scene, layout, layout_for_level};
use tess_protocol::{
    CameraState, CameraViewport, CanvasFilters, DiffFilter, Heatmap, SceneLevel, SceneRequest,
    VisibilityFilter,
};

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small")
}

fn fixture() -> Graph {
    let root = fixture_root();
    let source = fs::read_to_string(root.join("src/lib.rs")).expect("fixture source");
    let mut adapter = RustAdapter::new().expect("grammar");
    let package = PackageContext {
        manifest: "fixtures/rust-small/Cargo.toml",
        name: "rust-small",
    };
    let parsed = adapter
        .parse_crate(
            &SourceFile {
                path: "src/lib.rs",
                source: &source,
            },
            &package,
            |module| fs::read_to_string(root.join(module)).ok(),
        )
        .expect("fixture parses");
    Graph::with_edges(parsed.nodes, parsed.edges)
}

fn two_crate_fixture() -> Graph {
    let root = fixture_root();
    let source = fs::read_to_string(root.join("src/lib.rs")).expect("fixture source");
    let mut adapter = RustAdapter::new().expect("grammar");
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (manifest, name) in [("crates/a/Cargo.toml", "a"), ("crates/b/Cargo.toml", "b")] {
        let package = PackageContext { manifest, name };
        let parsed = adapter
            .parse_crate(
                &SourceFile {
                    path: "src/lib.rs",
                    source: &source,
                },
                &package,
                |module| fs::read_to_string(root.join(module)).ok(),
            )
            .expect("fixture parses");
        nodes.extend(parsed.nodes);
        edges.extend(parsed.edges);
    }
    Graph::with_edges(nodes, edges)
}

fn positions(graph: &Graph) -> BTreeMap<tess_core::NodeId, tess_layout::Rect> {
    layout(
        graph,
        &BTreeMap::new(),
        &LayoutOptions {
            workspace_fingerprint: "fixture:rust-small@1".to_owned(),
            canvas_root: None,
            layout_version: 1,
        },
    )
    .positions
}

fn filters() -> CanvasFilters {
    CanvasFilters {
        kinds: None,
        edge_kinds: Vec::new(),
        visibility: VisibilityFilter::All,
        languages: Vec::new(),
        tests: true,
        external: true,
        diff: DiffFilter::All,
        heatmap: Heatmap::None,
    }
}

fn camera(x: f64, y: f64, width: f64, height: f64) -> CameraState {
    CameraState {
        x,
        y,
        zoom: 1.0,
        viewport: CameraViewport { width, height },
        dpr: 1.0,
    }
}

fn request(canvas: &str, camera: Option<CameraState>, margin: Option<f64>) -> SceneRequest {
    SceneRequest {
        canvas_id: canvas.to_owned(),
        revision: None,
        camera,
        level: Some(SceneLevel::Module),
        filters: filters(),
        margin,
    }
}

fn intersects(x: f64, y: f64, w: f64, h: f64, view: (f64, f64, f64, f64)) -> bool {
    x < view.0 + view.2 && view.0 < x + w && y < view.1 + view.3 && view.1 < y + h
}

#[test]
fn module_scene_has_every_visible_node_and_every_reference_edge() {
    let graph = fixture();
    let positions = positions(&graph);
    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &request(
            "canvas_root",
            Some(camera(0.0, 0.0, 10_000.0, 10_000.0)),
            Some(200.0),
        ),
    )
    .expect("module scene");

    assert_eq!(scene.api_version, 1);
    assert_eq!(scene.level, SceneLevel::Module);
    assert_eq!(
        scene.nodes.len(),
        graph.nodes().len() - 1,
        "only the childless file is hidden"
    );
    assert_eq!(scene.nodes.len(), 35);
    assert_eq!(
        scene.edges.len(),
        12,
        "calls + references + imports + re_exports + implements"
    );
    assert!(scene.extent.w > 0.0 && scene.extent.h > 0.0);
    assert!(
        scene
            .edges
            .iter()
            .all(|edge| !matches!(edge.kind, EdgeKind::Contains | EdgeKind::Declares))
    );
    assert_eq!(scene.nodes.iter().filter(|node| node.depth == 0).count(), 1);
}

#[test]
fn scene_siblings_do_not_overlap() {
    let graph = fixture();
    let positions = positions(&graph);
    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &request(
            "canvas_root",
            Some(camera(0.0, 0.0, 10_000.0, 10_000.0)),
            Some(200.0),
        ),
    )
    .expect("module scene");

    let mut siblings: BTreeMap<&str, Vec<&tess_protocol::SceneNode>> = BTreeMap::new();
    for node in &scene.nodes {
        if let Some(parent) = node.parent_id.as_deref() {
            siblings.entry(parent).or_default().push(node);
        }
    }
    for (parent, nodes) in siblings {
        for i in 0..nodes.len() {
            for j in (i + 1)..nodes.len() {
                let left = nodes[i];
                let right = nodes[j];
                let (left_x, left_y) = (left.x + left.w / 2.0, left.y + left.h / 2.0);
                let (right_x, right_y) = (right.x + right.w / 2.0, right.y + right.h / 2.0);
                let overlap_x = (left.w + right.w) / 2.0 - (left_x - right_x).abs();
                let overlap_y = (left.h + right.h) / 2.0 - (left_y - right_y).abs();
                assert!(
                    overlap_x <= 0.5 || overlap_y <= 0.5,
                    "{} and {} overlap under {}",
                    left.name,
                    right.name,
                    parent
                );
            }
        }
    }
}

#[test]
fn a_childless_file_is_hidden_but_its_siblings_remain() {
    let graph = fixture();
    let positions = positions(&graph);
    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &request(
            "canvas_root",
            Some(camera(0.0, 0.0, 10_000.0, 10_000.0)),
            Some(200.0),
        ),
    )
    .expect("module scene");

    assert!(
        scene
            .nodes
            .iter()
            .all(|node| !(node.kind == NodeKind::File && node.name == "other.rs")),
        "the childless other.rs card should not be in the scene"
    );
    assert!(
        scene.nodes.iter().any(|node| node.name == "Handle"),
        "the declarations that hang off the module still render"
    );
    assert!(
        scene.nodes.iter().any(|node| node.name == "external"),
        "the containing module still renders"
    );
}

#[test]
fn a_request_without_a_camera_returns_the_whole_scene() {
    let graph = fixture();
    let positions = positions(&graph);
    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &request("canvas_root", None, None),
    )
    .expect("whole scene");

    assert_eq!(scene.nodes.len(), 35);
    assert_eq!(scene.edges.len(), 12);
    assert!(scene.extent.w > 0.0 && scene.extent.h > 0.0);
    assert_eq!(
        scene.camera.x,
        scene.extent.x + scene.extent.w / 2.0,
        "the whole-scene camera is centred on the extent"
    );
    assert_eq!(scene.camera.zoom, 1.0);
}

#[test]
fn a_small_viewport_returns_only_blocks_that_intersect_it() {
    let graph = fixture();
    let positions = positions(&graph);

    let target = graph
        .nodes()
        .iter()
        .find(|node| node.name == "Point")
        .expect("Point node");
    let rect = positions[&target.id];
    let center = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let margin = 0.0;
    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &request(
            "canvas_root",
            Some(camera(center.0, center.1, 120.0, 80.0)),
            Some(margin),
        ),
    )
    .expect("scene");

    assert!(scene.nodes.len() < 35, "the viewport should cull something");
    let view = (center.0 - 60.0, center.1 - 40.0, 120.0, 80.0);
    for node in &scene.nodes {
        assert!(
            intersects(node.x, node.y, node.w, node.h, view),
            "{} is outside the viewport",
            node.qualified_name
        );
    }

    let has_children: BTreeSet<&str> = graph
        .edges()
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Contains)
        .map(|edge| edge.from.as_str())
        .collect();
    let included: Vec<&str> = scene.nodes.iter().map(|node| node.id.as_str()).collect();
    let excluded = graph
        .nodes()
        .iter()
        .find(|node| {
            !included.contains(&node.id.as_str())
                && !(node.kind == NodeKind::File && !has_children.contains(node.id.as_str()))
        })
        .expect("some visible node is outside");
    let rect = positions[&excluded.id];
    assert!(!intersects(rect.x, rect.y, rect.w, rect.h, view));
}

fn scaffolded_fixture() -> Graph {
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
    Graph::with_edges(parsed.nodes, parsed.edges)
}

fn level_positions(
    graph: &Graph,
    level: SceneLevel,
) -> BTreeMap<tess_core::NodeId, tess_layout::Rect> {
    layout_for_level(
        graph,
        &BTreeMap::new(),
        &LayoutOptions {
            workspace_fingerprint: "fixture:rust-small@1".to_owned(),
            canvas_root: None,
            layout_version: 1,
        },
        level,
    )
    .positions
}

#[test]
fn all_four_levels_build_scenes_without_kind_leaks() {
    let graph = scaffolded_fixture();
    let build = |level: SceneLevel| {
        let positions = level_positions(&graph, level);
        let mut req = request("canvas_root", None, None);
        req.level = Some(level);
        build_scene(&graph, &positions, 1, "canvas_root", &req).expect("scene")
    };

    let architecture = build(SceneLevel::Architecture);
    assert_eq!(architecture.level, SceneLevel::Architecture);
    assert_eq!(
        architecture.nodes.len(),
        3,
        "workspace, crate and src directory"
    );
    assert!(architecture.edges.is_empty());
    assert!(architecture.nodes.iter().all(|node| matches!(
        node.kind,
        NodeKind::Workspace | NodeKind::Crate | NodeKind::Directory
    )));
    assert!(
        architecture
            .nodes
            .iter()
            .all(|node| node.file_count.is_some())
    );
    assert!(architecture.nodes.iter().all(|node| node.density.is_some()));

    let package = build(SceneLevel::Package);
    assert_eq!(package.level, SceneLevel::Package);
    assert!(package.nodes.iter().any(|node| node.kind == NodeKind::File));
    assert!(
        package
            .nodes
            .iter()
            .any(|node| node.kind == NodeKind::Module)
    );
    assert!(package.nodes.iter().any(|node| node.name == "other.rs"));
    assert!(package.edges.is_empty());
    assert!(package.nodes.iter().all(|node| matches!(
        node.kind,
        NodeKind::Workspace
            | NodeKind::Crate
            | NodeKind::Directory
            | NodeKind::File
            | NodeKind::Module
    )));

    let module = build(SceneLevel::Module);
    let code = build(SceneLevel::Code);
    assert_eq!(module.nodes.len(), 38);
    assert_eq!(module.edges.len(), 12);
    assert_eq!(code.nodes.len(), module.nodes.len());
    assert_eq!(code.edges.len(), module.edges.len());
    let module_ids: BTreeSet<&str> = module.nodes.iter().map(|node| node.id.as_str()).collect();
    let code_ids: BTreeSet<&str> = code.nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(module_ids, code_ids);
    assert!(code.nodes.iter().all(|node| node.code_lines.is_none()));
    assert!(module.nodes.iter().all(|node| node.file_count.is_none()));
    assert!(module.nodes.iter().all(|node| node.density.is_none()));
    assert_eq!(build(SceneLevel::Code).extent, module.extent);
}

#[test]
fn a_multi_root_graph_returns_a_non_empty_scene_with_null_root_parents() {
    let graph = two_crate_fixture();
    let positions = positions(&graph);
    assert_eq!(positions.len(), graph.nodes().len());

    let scene = build_scene(
        &graph,
        &positions,
        1,
        "canvas_root",
        &request("canvas_root", None, None),
    )
    .expect("multi-root scene");

    assert_eq!(scene.nodes.len(), 70, "35 visible nodes per crate");
    assert_eq!(scene.edges.len(), 24, "12 reference wires per crate");
    assert!(scene.extent.w > 0.0 && scene.extent.h > 0.0);
    let roots: Vec<_> = scene
        .nodes
        .iter()
        .filter(|node| node.parent_id.is_none())
        .collect();
    assert_eq!(roots.len(), 2, "one visible root per crate");
    assert!(roots.iter().all(|node| node.depth == 0));
    let synthetic = NodeId::derive(
        "tessera",
        "__workspace__",
        "__workspace_root__",
        NodeKind::Workspace,
        "",
    );
    assert!(!positions.contains_key(&synthetic));
    assert!(
        scene.nodes.iter().all(|node| node.id != synthetic.as_str()),
        "the synthetic root must never appear in the scene"
    );
}
