//! Aggregate and per-level edge filtering (`04 §7.2`, `04 §6.4`, TASK-045).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use tess_core::{
    ByteRange, CodeEdge, CodeNode, Confidence, EdgeId, EdgeKind, NodeFlags, NodeId, NodeKind,
    Visibility, snippet_hash,
};
use tess_graph::Graph;
use tess_lang_rust::{
    PackageContext, ParsedFile, ParsedFileSource, RustAdapter, SourceFile, WorkspaceCrate,
    attach_crate, attach_workspace, cross_crate_import_edges, rust_crate_name,
};
use tess_layout::{LayoutOptions, build_scene, layout_for_level};
use tess_protocol::{
    AggregateEdge, CameraState, CameraViewport, CanvasFilters, DiffFilter, GraphScene, Heatmap,
    SceneLevel, SceneRequest, VisibilityFilter,
};

fn options() -> LayoutOptions {
    LayoutOptions {
        workspace_fingerprint: "fixture:aggregates@1".to_owned(),
        canvas_root: None,
        layout_version: 1,
    }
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

fn request(level: SceneLevel, camera: Option<CameraState>) -> SceneRequest {
    SceneRequest {
        canvas_id: "canvas_root".to_owned(),
        revision: None,
        camera,
        level: Some(level),
        filters: filters(),
        margin: Some(200.0),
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
    edge_with(from, to, kind, Confidence::Resolved, 1)
}

fn edge_with(
    from: &CodeNode,
    to: &CodeNode,
    kind: EdgeKind,
    confidence: Confidence,
    count: usize,
) -> CodeEdge {
    CodeEdge {
        id: EdgeId::derive(
            &from.id,
            &to.id,
            kind,
            &snippet_hash(format!("{}:{}:{count}", from.name, to.name).as_bytes()),
        ),
        kind,
        from: from.id.clone(),
        to: to.id.clone(),
        confidence,
        evidence: ByteRange::new(0, 0),
        count,
    }
}

struct Synthetic {
    graph: Graph,
    crate_a: CodeNode,
    crate_b: CodeNode,
    module_a: CodeNode,
    module_ext: CodeNode,
    module_b: CodeNode,
    file_a: CodeNode,
}

fn synthetic(reverse: bool) -> Synthetic {
    let workspace = node("ws", "ws", "workspace::ws", NodeKind::Workspace);
    let crate_a = node("a", "a", "a", NodeKind::Crate);
    let crate_b = node("b", "b", "b", NodeKind::Crate);
    let file_a = node("a", "lib.rs", "crates/a/src/lib.rs", NodeKind::File);
    let module_a = node("a", "inner", "a::inner", NodeKind::Module);
    let fn_a = node("a", "call", "a::inner::call", NodeKind::Function);
    let fn_leaf = node("a", "callee", "a::inner::callee", NodeKind::Function);
    let module_ext = node("a", "external", "a::external", NodeKind::Module);
    let fn_ext = node("a", "helper", "a::external::helper", NodeKind::Function);
    let file_other = node("a", "other.rs", "crates/a/src/other.rs", NodeKind::File);
    let file_b = node("b", "lib.rs", "crates/b/src/lib.rs", NodeKind::File);
    let module_b = node("b", "target", "b::target", NodeKind::Module);
    let struct_b = node("b", "Target", "b::target::Target", NodeKind::Struct);

    let nodes = vec![
        workspace.clone(),
        crate_a.clone(),
        crate_b.clone(),
        file_a.clone(),
        module_a.clone(),
        fn_a.clone(),
        fn_leaf.clone(),
        module_ext.clone(),
        fn_ext.clone(),
        file_other.clone(),
        file_b.clone(),
        module_b.clone(),
        struct_b.clone(),
    ];
    let edges = vec![
        edge(&workspace, &crate_a, EdgeKind::Contains),
        edge(&workspace, &crate_b, EdgeKind::Contains),
        edge(&crate_a, &file_a, EdgeKind::Contains),
        edge(&file_a, &module_a, EdgeKind::Contains),
        edge(&module_a, &fn_a, EdgeKind::Contains),
        edge(&module_a, &fn_leaf, EdgeKind::Contains),
        edge(&file_a, &module_ext, EdgeKind::Contains),
        edge(&module_ext, &fn_ext, EdgeKind::Contains),
        edge(&module_ext, &file_other, EdgeKind::Contains),
        edge(&crate_b, &file_b, EdgeKind::Contains),
        edge(&file_b, &module_b, EdgeKind::Contains),
        edge(&module_b, &struct_b, EdgeKind::Contains),
        edge_with(&fn_a, &struct_b, EdgeKind::Calls, Confidence::Resolved, 2),
        edge_with(&fn_a, &struct_b, EdgeKind::Calls, Confidence::Heuristic, 3),
        edge(&fn_a, &fn_leaf, EdgeKind::References),
        edge_with(
            &fn_ext,
            &struct_b,
            EdgeKind::Imports,
            Confidence::Resolved,
            4,
        ),
        edge_with(
            &file_other,
            &struct_b,
            EdgeKind::Imports,
            Confidence::Syntactic,
            2,
        ),
        edge(&file_a, &struct_b, EdgeKind::ReExports),
        edge(&fn_ext, &fn_leaf, EdgeKind::Calls),
        edge_with(
            &fn_a,
            &struct_b,
            EdgeKind::Implements,
            Confidence::Syntactic,
            7,
        ),
    ];
    let mut nodes = nodes;
    let mut edges = edges;
    if reverse {
        nodes.reverse();
        edges.reverse();
    }
    Synthetic {
        graph: Graph::with_edges(nodes, edges),
        crate_a,
        crate_b,
        module_a,
        module_ext,
        module_b,
        file_a,
    }
}

fn build(
    graph: &Graph,
    level: SceneLevel,
    camera_state: Option<CameraState>,
) -> (BTreeMap<NodeId, tess_layout::Rect>, GraphScene) {
    let positions = layout_for_level(graph, &BTreeMap::new(), &options(), level).positions;
    let scene = build_scene(
        graph,
        &positions,
        1,
        "canvas_root",
        &request(level, camera_state),
    )
    .expect("scene builds");
    (positions, scene)
}

fn build_precise(
    graph: &Graph,
    level: SceneLevel,
    camera_state: CameraState,
) -> (BTreeMap<NodeId, tess_layout::Rect>, GraphScene) {
    let positions = layout_for_level(graph, &BTreeMap::new(), &options(), level).positions;
    let mut scene_request = request(level, Some(camera_state));
    scene_request.margin = Some(0.0);
    let scene =
        build_scene(graph, &positions, 1, "canvas_root", &scene_request).expect("scene builds");
    (positions, scene)
}

fn aggregate<'a>(
    scene: &'a GraphScene,
    from: &NodeId,
    to: &NodeId,
    kind: EdgeKind,
) -> Option<&'a AggregateEdge> {
    scene
        .aggregates
        .iter()
        .find(|item| item.from == from.as_str() && item.to == to.as_str() && item.kind == kind)
}

fn assert_sorted(scene: &GraphScene) {
    for pair in scene.aggregates.windows(2) {
        let left = (pair[0].from.as_str(), pair[0].to.as_str(), pair[0].kind);
        let right = (pair[1].from.as_str(), pair[1].to.as_str(), pair[1].kind);
        assert!(
            left <= right,
            "aggregates are not sorted: {left:?} > {right:?}"
        );
    }
}

#[test]
fn architecture_aggregates_sum_counts_use_weakest_confidence_and_sort() {
    let fixture = synthetic(false);
    let (_, scene) = build(&fixture.graph, SceneLevel::Architecture, None);

    assert!(scene.edges.is_empty());
    assert_eq!(scene.aggregates.len(), 3);
    assert_sorted(&scene);
    assert!(scene.aggregates.iter().all(|item| item.from != item.to));
    assert!(
        scene
            .aggregates
            .iter()
            .all(|item| item.kind != EdgeKind::Implements),
        "implements is not an aggregate kind"
    );
    let calls = aggregate(
        &scene,
        &fixture.crate_a.id,
        &fixture.crate_b.id,
        EdgeKind::Calls,
    )
    .expect("crate A -> crate B calls");
    assert_eq!(calls.count, 5, "2 + 3 call sites");
    assert_eq!(calls.confidence, Confidence::Heuristic, "weakest tier wins");
    let imports = aggregate(
        &scene,
        &fixture.crate_a.id,
        &fixture.crate_b.id,
        EdgeKind::Imports,
    )
    .expect("crate A -> crate B imports");
    assert_eq!(imports.count, 6, "4 + 2 imports");
    assert_eq!(imports.confidence, Confidence::Syntactic);
    let re_exports = aggregate(
        &scene,
        &fixture.crate_a.id,
        &fixture.crate_b.id,
        EdgeKind::ReExports,
    )
    .expect("crate A -> crate B re-exports");
    assert_eq!(re_exports.count, 1);
    assert_eq!(re_exports.confidence, Confidence::Resolved);
    assert_eq!(
        scene.aggregates.iter().map(|item| item.count).sum::<u32>(),
        12,
        "self-container references/calls and implements never contribute"
    );

    let reversed = synthetic(true);
    let (_, again) = build(&reversed.graph, SceneLevel::Architecture, None);
    assert_eq!(again.aggregates, scene.aggregates);
}

#[test]
fn package_aggregates_prefer_modules_over_their_files_and_stay_consistent() {
    let fixture = synthetic(false);
    let (_, scene) = build(&fixture.graph, SceneLevel::Package, None);
    assert!(scene.edges.is_empty());
    assert!(!scene.aggregates.is_empty());
    assert_sorted(&scene);
    assert!(scene.aggregates.iter().all(|item| item.from != item.to));
    let kinds: BTreeMap<&str, NodeKind> = scene
        .nodes
        .iter()
        .map(|item| (item.id.as_str(), item.kind))
        .collect();
    for item in &scene.aggregates {
        assert!(matches!(
            kinds.get(item.from.as_str()),
            Some(NodeKind::File | NodeKind::Module)
        ));
        assert!(matches!(
            kinds.get(item.to.as_str()),
            Some(NodeKind::File | NodeKind::Module)
        ));
    }

    let calls = aggregate(
        &scene,
        &fixture.module_a.id,
        &fixture.module_b.id,
        EdgeKind::Calls,
    )
    .expect("module inner -> module target calls");
    assert_eq!(calls.count, 5);
    assert_eq!(calls.confidence, Confidence::Heuristic);
    let imports = aggregate(
        &scene,
        &fixture.module_ext.id,
        &fixture.module_b.id,
        EdgeKind::Imports,
    )
    .expect("module external -> module target imports");
    assert_eq!(imports.count, 6);
    assert_eq!(imports.confidence, Confidence::Syntactic);
    let re_exports = aggregate(
        &scene,
        &fixture.file_a.id,
        &fixture.module_b.id,
        EdgeKind::ReExports,
    )
    .expect("file lib.rs -> module target re-exports");
    assert_eq!(re_exports.count, 1);
    let intra_crate = aggregate(
        &scene,
        &fixture.module_ext.id,
        &fixture.module_a.id,
        EdgeKind::Calls,
    )
    .expect("module external -> module inner calls");
    assert_eq!(intra_crate.count, 1);
    assert_eq!(intra_crate.confidence, Confidence::Resolved);
    assert_eq!(
        scene.aggregates.iter().map(|item| item.count).sum::<u32>(),
        13,
        "Package counts include intra-crate calls; self references stay skipped"
    );
}

#[test]
fn architecture_and_package_prune_aggregates_when_a_container_is_outside_the_viewport() {
    let fixture = synthetic(false);
    let (architecture_positions, _) = build(&fixture.graph, SceneLevel::Architecture, None);
    let crate_b = architecture_positions[&fixture.crate_b.id];
    let (_, pruned_architecture) = build_precise(
        &fixture.graph,
        SceneLevel::Architecture,
        camera(
            crate_b.x + crate_b.w / 2.0,
            crate_b.y + crate_b.h / 2.0,
            crate_b.w,
            crate_b.h,
        ),
    );
    assert!(
        pruned_architecture
            .nodes
            .iter()
            .all(|node| node.id != fixture.crate_a.id.as_str()),
        "crate A should be outside the pruned viewport"
    );
    assert!(
        pruned_architecture.aggregates.is_empty(),
        "no aggregate can include a pruned source crate"
    );

    let (package_positions, _) = build(&fixture.graph, SceneLevel::Package, None);
    let file_b = package_positions[&find_node(&fixture.graph, "crates/b/src/lib.rs").id];
    let (_, pruned_package) = build_precise(
        &fixture.graph,
        SceneLevel::Package,
        camera(
            file_b.x + file_b.w / 2.0,
            file_b.y + file_b.h / 2.0,
            file_b.w,
            file_b.h,
        ),
    );
    assert!(pruned_package.edges.is_empty());
    for item in &pruned_package.aggregates {
        assert!(
            pruned_package.nodes.iter().any(|node| node.id == item.from)
                && pruned_package.nodes.iter().any(|node| node.id == item.to),
            "aggregate endpoints must both be included in the scene"
        );
    }
}

fn find_node<'a>(graph: &'a Graph, qualified_name: &str) -> &'a CodeNode {
    graph
        .nodes()
        .iter()
        .find(|node| node.qualified_name == qualified_name)
        .unwrap_or_else(|| panic!("missing {qualified_name}"))
}

fn fixture_graph() -> Graph {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small");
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

#[test]
fn module_and_code_keep_base_edges_and_drop_edges_with_a_culled_endpoint() {
    let graph = fixture_graph();
    let point = graph
        .nodes()
        .iter()
        .find(|node| node.name == "Point")
        .expect("Point")
        .clone();
    let (positions, full_module) = build(&graph, SceneLevel::Module, None);
    assert!(full_module.aggregates.is_empty());
    assert_eq!(full_module.edges.len(), 12);
    let (_, full_code) = build(&graph, SceneLevel::Code, None);
    assert!(full_code.aggregates.is_empty());
    assert_eq!(full_code.edges.len(), full_module.edges.len());

    let rect = positions[&point.id];
    let center = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let (_, pruned) = build(
        &graph,
        SceneLevel::Module,
        Some(camera(center.0, center.1, 120.0, 80.0)),
    );
    assert!(pruned.aggregates.is_empty());
    assert!(
        pruned.edges.len() < full_module.edges.len(),
        "viewport culling should drop some wires"
    );
    let included: BTreeSet<&str> = pruned.nodes.iter().map(|node| node.id.as_str()).collect();
    assert!(pruned.edges.iter().all(|edge| {
        included.contains(edge.from.as_str()) && included.contains(edge.to.as_str())
    }));
}

struct OwnedCrate {
    manifest: String,
    package_name: String,
    crate_root: String,
    root: String,
    files: Vec<ParsedFileSource>,
}

fn manifest_package_name(manifest: &str) -> Option<String> {
    let mut section = "";
    for raw in manifest.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = header.trim();
            continue;
        }
        if section != "package" {
            continue;
        }
        if let Some((key, value)) = line.split_once('=')
            && key.trim() == "name"
        {
            let value = value.trim().trim_matches('"');
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }
    None
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// Mirrors the daemon's parse + attach + cross-crate pass on the real repo
/// without depending on the daemon crate.
fn tessera_graph() -> Graph {
    let root = repo_root();
    let mut directories: Vec<PathBuf> = fs::read_dir(root.join("crates"))
        .expect("crates directory")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.join("Cargo.toml").is_file())
        .collect();
    directories.sort();
    let mut adapter = RustAdapter::new().expect("grammar");
    let mut parsed_all = ParsedFile {
        nodes: Vec::new(),
        edges: Vec::new(),
    };
    let mut metas: Vec<OwnedCrate> = Vec::new();
    for directory in directories {
        let name = directory
            .file_name()
            .and_then(|name| name.to_str())
            .expect("crate directory")
            .to_owned();
        let manifest_rel = format!("crates/{name}/Cargo.toml");
        let manifest = fs::read_to_string(root.join(&manifest_rel)).expect("manifest");
        let package_name = manifest_package_name(&manifest).expect("package name");
        let crate_root = rust_crate_name(&manifest, &package_name);
        let package = PackageContext {
            manifest: &manifest_rel,
            name: &package_name,
        };
        let mut source_map: BTreeMap<String, ParsedFileSource> = BTreeMap::new();
        let mut parsed_package = ParsedFile {
            nodes: Vec::new(),
            edges: Vec::new(),
        };
        let mut roots = Vec::new();
        for candidate in ["src/lib.rs", "src/main.rs"] {
            if directory.join(candidate).is_file() {
                roots.push(candidate.to_owned());
            }
        }
        let primary_root = roots.first().cloned().unwrap_or_default();
        for root_rel in &roots {
            let path = format!("crates/{name}/{root_rel}");
            let source = fs::read_to_string(root.join(&path)).expect("crate root");
            let loaded = adapter
                .parse_crate_with_sources(
                    &SourceFile {
                        path: &path,
                        source: &source,
                    },
                    &package,
                    |module| fs::read_to_string(root.join(module)).ok(),
                )
                .expect("crate parses");
            parsed_package.nodes.extend(loaded.parsed.nodes);
            parsed_package.edges.extend(loaded.parsed.edges);
            for source in loaded.sources {
                let key = source.path.clone();
                source_map.entry(key).or_insert(source);
            }
        }
        attach_crate(&mut parsed_package, &package, &format!("crates/{name}"));
        parsed_all.nodes.extend(parsed_package.nodes);
        parsed_all.edges.extend(parsed_package.edges);
        metas.push(OwnedCrate {
            manifest: manifest_rel,
            package_name,
            crate_root,
            root: primary_root,
            files: source_map.into_values().collect(),
        });
    }
    attach_workspace(&mut parsed_all, "tessera");
    let workspace_crates: Vec<WorkspaceCrate<'_>> = metas
        .iter()
        .map(|krate| WorkspaceCrate {
            manifest: &krate.manifest,
            package_name: &krate.package_name,
            crate_root: &krate.crate_root,
            root: &krate.root,
            files: &krate.files,
        })
        .collect();
    let cross = cross_crate_import_edges(&workspace_crates, &parsed_all.nodes, &parsed_all.edges);
    parsed_all.edges.extend(cross);

    let mut seen_nodes = BTreeSet::new();
    let mut nodes: Vec<CodeNode> = parsed_all
        .nodes
        .into_iter()
        .filter(|node| seen_nodes.insert(node.id.as_str().to_owned()))
        .collect();
    nodes.sort_by(|left, right| left.id.as_str().cmp(right.id.as_str()));
    let mut seen_edges = BTreeSet::new();
    let edges: Vec<CodeEdge> = parsed_all
        .edges
        .into_iter()
        .filter(|edge| seen_edges.insert(edge.id.as_str().to_owned()))
        .collect();
    Graph::with_edges(nodes, edges)
}

#[test]
fn the_repository_architecture_has_eleven_import_aggregates_and_package_rolls_up_files() {
    let graph = tessera_graph();
    let crate_id = |name: &str| {
        graph
            .nodes()
            .iter()
            .find(|node| node.kind == NodeKind::Crate && node.name == name)
            .unwrap_or_else(|| panic!("missing crate {name}"))
            .id
            .clone()
    };
    let (_, architecture) = build(&graph, SceneLevel::Architecture, None);
    assert!(architecture.edges.is_empty());
    assert_sorted(&architecture);
    assert_eq!(
        architecture.aggregates.len(),
        11,
        "one imports aggregate per crate pair"
    );
    assert!(
        architecture
            .aggregates
            .iter()
            .all(|item| item.kind == EdgeKind::Imports && item.from != item.to)
    );
    assert_eq!(
        architecture
            .aggregates
            .iter()
            .map(|item| item.count)
            .sum::<u32>(),
        117,
        "true base graph sum of all cross-crate use imports, including test modules"
    );
    let daemon = crate_id("tess-daemon");
    let protocol = crate_id("tess-protocol");
    let edge = aggregate(&architecture, &daemon, &protocol, EdgeKind::Imports)
        .expect("tess-daemon -> tess-protocol imports");
    assert_eq!(edge.count, 26);
    assert_eq!(edge.confidence, Confidence::Resolved);
    let lang_rust = crate_id("tess-lang-rust");
    let core = crate_id("tess-core");
    let lang_edge = aggregate(&architecture, &lang_rust, &core, EdgeKind::Imports)
        .expect("tess-lang-rust -> tess-core imports");
    assert_eq!(
        lang_edge.count, 34,
        "scaffold.rs's #[cfg(test)] module repeats CodeNode/NodeId imports"
    );
    assert_eq!(lang_edge.confidence, Confidence::Resolved);
    let architecture_kinds: BTreeMap<&str, NodeKind> = architecture
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.kind))
        .collect();
    for item in &architecture.aggregates {
        assert_eq!(
            architecture_kinds.get(item.from.as_str()),
            Some(&NodeKind::Crate)
        );
        assert_eq!(
            architecture_kinds.get(item.to.as_str()),
            Some(&NodeKind::Crate)
        );
    }

    let (_, package) = build(&graph, SceneLevel::Package, None);
    let _ = &package;
    assert!(package.edges.is_empty());
    assert!(!package.aggregates.is_empty());
    let package_kinds: BTreeMap<&str, NodeKind> = package
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.kind))
        .collect();
    for item in &package.aggregates {
        assert!(item.from != item.to);
        assert!(matches!(
            package_kinds.get(item.from.as_str()),
            Some(NodeKind::File | NodeKind::Module)
        ));
        assert!(matches!(
            package_kinds.get(item.to.as_str()),
            Some(NodeKind::File | NodeKind::Module)
        ));
    }
    assert_eq!(package.aggregates.len(), 64);
    let package_count: u32 = package.aggregates.iter().map(|item| item.count).sum();
    assert_eq!(
        package_count, 140,
        "Package counts include test-module and intra-crate imports/calls on the true graph"
    );
    let contributing: u32 = graph
        .edges()
        .iter()
        .filter(|edge| {
            matches!(
                edge.kind,
                EdgeKind::Calls | EdgeKind::References | EdgeKind::Imports | EdgeKind::ReExports
            )
        })
        .map(|edge| u32::try_from(edge.count).unwrap_or(u32::MAX))
        .sum();
    assert!(package_count > 0);
    assert!(
        package_count <= contributing,
        "package aggregate counts cannot exceed contributing base edges"
    );

    for level in [SceneLevel::Module, SceneLevel::Code] {
        let (_, scene) = build(&graph, level, None);
        assert!(scene.aggregates.is_empty(), "{level:?} aggregates empty");
        assert!(!scene.edges.is_empty(), "{level:?} keeps base wires");
        let included: BTreeSet<&str> = scene.nodes.iter().map(|node| node.id.as_str()).collect();
        assert!(scene.edges.iter().all(|edge| {
            included.contains(edge.from.as_str()) && included.contains(edge.to.as_str())
        }));
    }
}
