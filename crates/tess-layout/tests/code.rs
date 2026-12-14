//! Code LOD source extraction, card sizing and scene behavior (`09 §5.3`, TASK-047).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use tess_core::{ByteRange, CodeNode, EdgeKind, NodeFlags, NodeId, NodeKind, Visibility};
use tess_graph::Graph;
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile, attach_crate, attach_workspace};
use tess_layout::{
    LayoutOptions, MAX_CODE_LINES, build_scene, build_scene_with_code, code_for_node,
    extract_code_map, has_code_kind, layout, layout_for_level, layout_for_level_with_code,
};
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

fn request(level: SceneLevel) -> SceneRequest {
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

fn node(kind: NodeKind, start: usize, end: usize) -> CodeNode {
    CodeNode {
        id: NodeId::derive("rust", "pkg::Cargo.toml", "pkg::item", kind, ""),
        kind,
        name: "item".to_owned(),
        qualified_name: "pkg::item".to_owned(),
        file: "src/lib.rs".to_owned(),
        range: ByteRange::new(start, end),
        visibility: Visibility::Public,
        flags: NodeFlags::default(),
    }
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small")
}

fn fixture_graph(reverse: bool) -> (Graph, BTreeMap<String, String>) {
    let root = fixture_root();
    let source = fs::read_to_string(root.join("src/lib.rs")).expect("fixture source");
    let mut adapter = RustAdapter::new().expect("grammar");
    let package = PackageContext {
        manifest: "fixtures/rust-small/Cargo.toml",
        name: "rust-small",
    };
    let loaded = adapter
        .parse_crate_with_sources(
            &SourceFile {
                path: "src/lib.rs",
                source: &source,
            },
            &package,
            |module| fs::read_to_string(root.join(module)).ok(),
        )
        .expect("fixture parses");
    let mut sources = BTreeMap::new();
    for file in loaded.sources {
        sources.insert(file.path, file.source);
    }
    let mut parsed = loaded.parsed;
    attach_crate(&mut parsed, &package, "");
    attach_workspace(&mut parsed, "rust-small");
    let mut nodes = parsed.nodes;
    let mut edges = parsed.edges;
    if reverse {
        nodes.reverse();
        edges.reverse();
    }
    (Graph::with_edges(nodes, edges), sources)
}

fn code_map(graph: &Graph, sources: &BTreeMap<String, String>) -> tess_layout::CodeMap {
    let borrowed: BTreeMap<&str, &str> = sources
        .iter()
        .map(|(path, source)| (path.as_str(), source.as_str()))
        .collect();
    extract_code_map(graph.nodes(), &borrowed)
}

#[test]
fn code_extraction_dedents_first_six_lines_and_tracks_absolute_start_line() {
    let source = "// α heading\nimpl Demo {\n    pub fn sample() -> &'static str {\n        let α = \"héllo\";\n        let β = 2;\n\n        α.to_string()\n    }\n}\n";
    let start = source.find("    pub fn sample").expect("function start");
    let end = source.find("\n}\n").expect("function end");
    let snippet = code_for_node(&node(NodeKind::Method, start, end), source)
        .expect("function has a code surface");
    assert_eq!(snippet.start_line, 3);
    assert_eq!(
        snippet.lines,
        vec![
            "pub fn sample() -> &'static str {".to_owned(),
            "    let α = \"héllo\";".to_owned(),
            "    let β = 2;".to_owned(),
            String::new(),
            "    α.to_string()".to_owned(),
            "}".to_owned(),
        ]
    );
    assert!(snippet.lines.len() <= MAX_CODE_LINES);
    assert!(
        !snippet.lines.iter().any(|line| line.contains("impl Demo")),
        "only the node range is read"
    );
}

#[test]
fn code_extraction_caps_lines_keeps_blank_interior_and_rejects_bad_ranges() {
    let source = "fn long() {\n    let a = 1;\n\n    let b = 2;\n    let c = 3;\n    let d = 4;\n    let e = 5;\n    let f = 6;\n}\n";
    let start = source.find("fn long").unwrap();
    let end = source.find("\n}\n").unwrap() + 2;
    let snippet = code_for_node(&node(NodeKind::Function, start, end), source).unwrap();
    assert_eq!(snippet.lines.len(), 6);
    assert_eq!(snippet.lines[0], "fn long() {");
    assert_eq!(snippet.lines[1], "    let a = 1;");
    assert_eq!(snippet.lines[2], "");
    assert_eq!(snippet.lines[5], "    let d = 4;");
    assert!(!snippet.lines.iter().any(|line| line.contains("let e")));

    // A range ending mid-line stops at range end.
    let partial_end = start + "fn long() {\n    let a = 1;".len();
    let partial = code_for_node(&node(NodeKind::Function, start, partial_end), source).unwrap();
    assert_eq!(partial.lines, vec!["fn long() {", "    let a = 1;"]);

    // Multibyte character boundaries and out-of-bounds ranges are rejected.
    let multibyte = "pub fn x() {\n    let α = 1;\n}\n";
    let start = multibyte.find("pub fn").unwrap();
    let alpha_byte = multibyte.find('α').unwrap();
    assert!(
        code_for_node(&node(NodeKind::Function, start, alpha_byte + 1), multibyte).is_none(),
        "a mid-UTF-8 range must not panic or slice"
    );
    assert!(
        code_for_node(
            &node(NodeKind::Function, start, multibyte.len() + 10),
            multibyte
        )
        .is_none()
    );
}

#[test]
fn only_declaration_kinds_carry_code() {
    let source = "pub struct S;\n";
    for kind in [
        NodeKind::Function,
        NodeKind::Method,
        NodeKind::Constructor,
        NodeKind::Struct,
        NodeKind::Enum,
        NodeKind::Trait,
        NodeKind::Union,
        NodeKind::TypeAlias,
    ] {
        assert!(has_code_kind(kind), "{kind:?} should carry code");
        assert!(code_for_node(&node(kind, 0, source.len()), source).is_some());
    }
    for kind in [
        NodeKind::Workspace,
        NodeKind::Package,
        NodeKind::Crate,
        NodeKind::Directory,
        NodeKind::ExternalPackage,
        NodeKind::File,
        NodeKind::Module,
        NodeKind::Field,
        NodeKind::Variant,
        NodeKind::Constant,
        NodeKind::Static,
        NodeKind::Macro,
    ] {
        assert!(!has_code_kind(kind), "{kind:?} must stay null");
        assert!(code_for_node(&node(kind, 0, source.len()), source).is_none());
    }
}

#[test]
fn fixture_code_cards_are_sized_deterministically_without_overlap() {
    let (graph, sources) = fixture_graph(false);
    let code = code_map(&graph, &sources);
    let module_positions = layout(&graph, &BTreeMap::new(), &options()).positions;
    let code_layout = layout_for_level_with_code(
        &graph,
        &BTreeMap::new(),
        &options(),
        SceneLevel::Code,
        &code,
    );
    let code_positions = &code_layout.positions;

    let (reversed_graph, reversed_sources) = fixture_graph(true);
    let reversed_code = code_map(&reversed_graph, &reversed_sources);
    let reversed = layout_for_level_with_code(
        &reversed_graph,
        &BTreeMap::new(),
        &options(),
        SceneLevel::Code,
        &reversed_code,
    );
    assert_eq!(code_layout.hash, reversed.hash);
    assert_eq!(code_layout.positions, reversed.positions);
    assert_eq!(
        layout_for_level(&graph, &BTreeMap::new(), &options(), SceneLevel::Code).hash,
        layout(&graph, &BTreeMap::new(), &options()).hash,
        "legacy Code layout (no snippets) still matches Module"
    );

    let node_by_qname = |name: &str| {
        graph
            .nodes()
            .iter()
            .find(|node| node.qualified_name == name)
            .unwrap_or_else(|| panic!("missing {name}"))
    };
    let distance = node_by_qname("rust_small::distance");
    let point = node_by_qname("rust_small::Point");
    let field = node_by_qname("rust_small::Point::x");
    assert!(code_positions[&distance.id].h > module_positions[&distance.id].h);
    assert!(code_positions[&distance.id].w > module_positions[&distance.id].w);
    assert!(code_positions[&point.id].h > module_positions[&point.id].h);
    assert_eq!(
        code_positions[&field.id].h, module_positions[&field.id].h,
        "non-code leaves keep Module height"
    );
    assert_eq!(
        code_positions[&field.id].w, module_positions[&field.id].w,
        "non-code leaves keep Module width"
    );

    let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for edge in graph.edges() {
        if edge.kind == EdgeKind::Contains {
            children
                .entry(edge.from.clone())
                .or_default()
                .push(edge.to.clone());
        }
    }
    let overlaps = |left: tess_layout::Rect, right: tess_layout::Rect| {
        let (lx, ly) = (left.x + left.w / 2.0, left.y + left.h / 2.0);
        let (rx, ry) = (right.x + right.w / 2.0, right.y + right.h / 2.0);
        ((left.w + right.w) / 2.0 - (lx - rx).abs() > 0.5)
            && ((left.h + right.h) / 2.0 - (ly - ry).abs() > 0.5)
    };
    for kids in children.values() {
        for i in 0..kids.len() {
            for j in (i + 1)..kids.len() {
                let left = code_positions[&kids[i]];
                let right = code_positions[&kids[j]];
                assert!(
                    !overlaps(left, right),
                    "code cards {:?} and {:?} overlap: {left:?} vs {right:?}",
                    kids[i],
                    kids[j]
                );
            }
        }
    }
}

#[test]
fn fixture_scenes_fill_code_only_at_the_code_level() {
    let (graph, sources) = fixture_graph(false);
    let code = code_map(&graph, &sources);
    let module_positions = layout(&graph, &BTreeMap::new(), &options()).positions;
    let code_positions = layout_for_level_with_code(
        &graph,
        &BTreeMap::new(),
        &options(),
        SceneLevel::Code,
        &code,
    )
    .positions;

    let module_scene = build_scene(
        &graph,
        &module_positions,
        1,
        "canvas_root",
        &request(SceneLevel::Module),
    )
    .unwrap();
    let code_scene = build_scene_with_code(
        &graph,
        &code_positions,
        1,
        "canvas_root",
        &request(SceneLevel::Code),
        &code,
    )
    .unwrap();
    assert!(code_scene.aggregates.is_empty());
    assert_eq!(
        code_scene
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        module_scene
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        code_scene
            .edges
            .iter()
            .map(|edge| edge.id.as_str())
            .collect::<Vec<_>>(),
        module_scene
            .edges
            .iter()
            .map(|edge| edge.id.as_str())
            .collect::<Vec<_>>()
    );
    assert!(
        module_scene
            .nodes
            .iter()
            .all(|node| node.code_lines.is_none())
    );

    let source = fs::read_to_string(fixture_root().join("src/lib.rs")).expect("fixture source");
    let distance_line = source[..source.find("pub fn distance").unwrap()]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1;
    let mut code_nodes = 0usize;
    for node in &code_scene.nodes {
        let carries_code = matches!(
            node.kind,
            NodeKind::Function
                | NodeKind::Method
                | NodeKind::Constructor
                | NodeKind::Struct
                | NodeKind::Enum
                | NodeKind::Trait
                | NodeKind::Union
                | NodeKind::TypeAlias
        );
        if carries_code {
            let graph_node = graph
                .nodes()
                .iter()
                .find(|candidate| candidate.id.as_str() == node.id)
                .unwrap();
            let lines = node
                .code_lines
                .as_ref()
                .unwrap_or_else(|| panic!("{} should have code lines", node.qualified_name));
            assert!(!lines.is_empty() && lines.len() <= MAX_CODE_LINES);
            let node_source = &sources[&graph_node.file];
            assert_eq!(
                node.code_start_line,
                Some(
                    node_source[..graph_node.range.start]
                        .bytes()
                        .filter(|byte| *byte == b'\n')
                        .count() as u32
                        + 1
                )
            );
            code_nodes += 1;
        } else {
            assert!(
                node.code_lines.is_none() && node.code_start_line.is_none(),
                "{} ({:?}) must not carry code",
                node.qualified_name,
                node.kind
            );
        }
        if node.qualified_name == "rust_small::distance" {
            assert_eq!(node.code_start_line, Some(distance_line as u32));
            let lines = node.code_lines.as_ref().unwrap();
            assert_eq!(lines[0], "pub fn distance(a: &Point, b: &Point) -> i32 {");
            assert!(lines.iter().any(|line| line.contains("(a.x - b.x)")));
        }
    }
    assert!(code_nodes > 0, "the fixture has code-bearing declarations");

    for level in [
        SceneLevel::Module,
        SceneLevel::Package,
        SceneLevel::Architecture,
    ] {
        let positions = layout_for_level(&graph, &BTreeMap::new(), &options(), level).positions;
        let scene =
            build_scene_with_code(&graph, &positions, 1, "canvas_root", &request(level), &code)
                .unwrap();
        assert!(
            scene
                .nodes
                .iter()
                .all(|node| node.code_lines.is_none() && node.code_start_line.is_none()),
            "{level:?} must not carry code lines"
        );
    }
}
