//! Cross-crate Rust import resolution against a two-crate workspace fixture
//! (`03 §3.3`, `03 §5.1`, `03 §6.5`, TASK-048).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use tess_core::{CodeEdge, CodeNode, Confidence, EdgeKind, NodeKind};
use tess_lang_rust::{
    PackageContext, ParsedFile, ParsedFileSource, RustAdapter, SourceFile, WorkspaceCrate,
    attach_crate, attach_workspace, cross_crate_import_edges, rust_crate_name,
};

const FIXTURE_CRATES: [(&str, &str, &str, &str); 2] = [
    (
        "crates/app/Cargo.toml",
        "fixture-app",
        "crates/app/src/lib.rs",
        "crates/app",
    ),
    (
        "crates/core/Cargo.toml",
        "fixture-core",
        "crates/core/src/lib.rs",
        "crates/core",
    ),
];

struct OwnedCrate {
    manifest: String,
    package_name: String,
    crate_root: String,
    root: String,
    files: Vec<ParsedFileSource>,
}

struct FixtureGraph {
    nodes: Vec<CodeNode>,
    edges: Vec<CodeEdge>,
    cross: Vec<CodeEdge>,
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-workspace")
}

fn build_fixture(reverse: bool) -> FixtureGraph {
    let root = fixture_root();
    let mut specs = FIXTURE_CRATES;
    if reverse {
        specs.reverse();
    }
    let mut adapter = RustAdapter::new().expect("the Rust grammar loads");
    let mut parsed_all = ParsedFile {
        nodes: Vec::new(),
        edges: Vec::new(),
    };
    let mut metas: Vec<OwnedCrate> = Vec::new();

    for (manifest, package_name, root_rel, directory) in specs {
        let package = PackageContext {
            manifest,
            name: package_name,
        };
        let source = fs::read_to_string(root.join(root_rel)).expect("crate root source");
        let manifest_text = fs::read_to_string(root.join(manifest)).expect("manifest source");
        let crate_root = rust_crate_name(&manifest_text, package_name);
        let loaded = adapter
            .parse_crate_with_sources(
                &SourceFile {
                    path: root_rel,
                    source: &source,
                },
                &package,
                |module| fs::read_to_string(root.join(module)).ok(),
            )
            .expect("the fixture crate parses");
        let mut parsed = loaded.parsed;
        attach_crate(&mut parsed, &package, directory);
        parsed_all.nodes.extend(parsed.nodes);
        parsed_all.edges.extend(parsed.edges);
        let mut files = loaded.sources;
        if reverse {
            files.reverse();
        }
        metas.push(OwnedCrate {
            manifest: manifest.to_owned(),
            package_name: package_name.to_owned(),
            crate_root,
            root: root_rel.to_owned(),
            files,
        });
    }

    attach_workspace(&mut parsed_all, "rust-workspace");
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
    parsed_all.edges.extend(cross.clone());
    FixtureGraph {
        nodes: parsed_all.nodes,
        edges: parsed_all.edges,
        cross,
    }
}

fn render_cross_edges(nodes: &[CodeNode], edges: &[CodeEdge]) -> String {
    let names: HashMap<_, _> = nodes
        .iter()
        .map(|node| (node.id.clone(), node.qualified_name.as_str()))
        .collect();
    let mut rows: Vec<(&str, &str, &str, &str, usize, usize, usize)> = edges
        .iter()
        .filter(|edge| matches!(edge.kind, EdgeKind::Imports | EdgeKind::ReExports))
        .map(|edge| {
            (
                names[&edge.from],
                edge.kind.as_str(),
                names[&edge.to],
                edge.confidence.as_str(),
                edge.evidence.start,
                edge.evidence.end,
                edge.count,
            )
        })
        .collect();
    rows.sort_by(|left, right| {
        left.0
            .cmp(right.0)
            .then(left.1.cmp(right.1))
            .then(left.2.cmp(right.2))
    });
    let mut out = String::from("# from\tkind\tto\tconfidence\tevidenceStart\tevidenceEnd\tcount\n");
    for (from, kind, to, confidence, start, end, count) in rows {
        out.push_str(&format!(
            "{from}\t{kind}\t{to}\t{confidence}\t{start}\t{end}\t{count}\n"
        ));
    }
    out
}

fn first_difference(expected: &str, actual: &str) -> String {
    for (index, (left, right)) in expected.lines().zip(actual.lines()).enumerate() {
        if left != right {
            return format!("line {}:\n  golden: {left}\n  actual: {right}", index + 1);
        }
    }
    format!(
        "line count differs: golden {} lines, actual {} lines",
        expected.lines().count(),
        actual.lines().count()
    )
}

#[test]
fn the_fixture_produces_the_golden_cross_crate_edge_set() {
    let graph = build_fixture(false);
    let expected = fs::read_to_string(fixture_root().join("golden/imports.tsv"))
        .expect("golden cross-crate imports");
    let actual = render_cross_edges(&graph.nodes, &graph.edges);
    assert_eq!(
        expected,
        actual,
        "cross-crate golden drift at {}",
        first_difference(&expected, &actual)
    );
}

#[test]
fn cross_crate_edges_are_resolved_and_never_target_external_crates() {
    let graph = build_fixture(false);
    assert!(!graph.cross.is_empty(), "the fixture has cross-crate edges");
    let by_id: HashMap<_, _> = graph
        .nodes
        .iter()
        .map(|node| (node.id.clone(), node))
        .collect();
    let app_source =
        fs::read_to_string(fixture_root().join("crates/app/src/lib.rs")).expect("app source");

    for edge in &graph.cross {
        assert!(
            matches!(edge.kind, EdgeKind::Imports | EdgeKind::ReExports),
            "unexpected kind {:?}",
            edge.kind
        );
        assert_eq!(edge.confidence, Confidence::Resolved);
        assert!(edge.count >= 1);
        let from = by_id.get(&edge.from).expect("source node exists");
        assert_eq!(from.kind, NodeKind::File);
        assert_eq!(from.qualified_name, "crates/app/src/lib.rs");
        let to = by_id.get(&edge.to).expect("target node exists");
        assert_ne!(to.kind, NodeKind::ExternalPackage);
        assert!(
            to.file.starts_with("crates/core/"),
            "target {} should live in the workspace crate, not an external crate",
            to.qualified_name
        );
        assert!(!matches!(
            to.name.as_str(),
            "Missing" | "Thing" | "Serialize" | "HashMap"
        ));
        let snippet = &app_source[edge.evidence.start..edge.evidence.end];
        let statement = snippet.trim_start();
        assert!(
            statement.starts_with("use ") || statement.starts_with("pub use "),
            "evidence must be the use statement, got {snippet:?}"
        );
    }
}

#[test]
fn duplicate_imports_aggregate_with_count_and_keep_the_first_evidence() {
    let graph = build_fixture(false);
    let target = graph
        .nodes
        .iter()
        .find(|node| node.qualified_name == "fixture_core::Widget")
        .expect("Widget node");
    let widget: Vec<&CodeEdge> = graph
        .cross
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Imports && edge.to == target.id)
        .collect();
    assert_eq!(widget.len(), 1, "duplicate Widget imports merge");
    assert_eq!(widget[0].count, 2);
    let app_source =
        fs::read_to_string(fixture_root().join("crates/app/src/lib.rs")).expect("app source");
    assert!(
        app_source[widget[0].evidence.start..widget[0].evidence.end]
            .starts_with("use fixture_api::Widget;")
    );
}

#[test]
fn cross_crate_resolution_is_deterministic_and_order_independent() {
    let first = build_fixture(false);
    let again = build_fixture(false);
    let reversed = build_fixture(true);

    let rendered = render_cross_edges(&first.nodes, &first.edges);
    assert_eq!(rendered, render_cross_edges(&again.nodes, &again.edges));
    assert_eq!(
        rendered,
        render_cross_edges(&reversed.nodes, &reversed.edges)
    );
    let ids = |graph: &FixtureGraph| -> Vec<String> {
        graph
            .cross
            .iter()
            .map(|edge| edge.id.as_str().to_owned())
            .collect()
    };
    assert_eq!(ids(&first), ids(&again));
    assert_eq!(ids(&first), ids(&reversed));
}

#[test]
fn rust_crate_name_uses_the_lib_name_from_the_fixture_manifest() {
    let manifest =
        fs::read_to_string(fixture_root().join("crates/core/Cargo.toml")).expect("core manifest");
    assert_eq!(rust_crate_name(&manifest, "fixture-core"), "fixture_api");
}
