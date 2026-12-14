//! Daemon graph/scene wiring for cross-crate Rust imports (`TASK-048`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use tess_daemon::indexer::{IndexResult, index_workspace};
use tess_layout::build_scene;
use tess_protocol::{
    CanvasFilters, DiffFilter, Heatmap, SceneLevel, SceneRequest, VisibilityFilter,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/rust-workspace")
        .canonicalize()
        .expect("workspace fixture root")
}

fn index(root: &Path) -> IndexResult {
    index_workspace(root, "test", &mut |_| Ok(())).expect("workspace index completes")
}

fn crate_owners(result: &IndexResult) -> BTreeMap<String, String> {
    let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for edge in result
        .graph
        .edges()
        .iter()
        .filter(|edge| edge.kind.as_str() == "contains")
    {
        children
            .entry(edge.from.as_str().to_owned())
            .or_default()
            .push(edge.to.as_str().to_owned());
    }
    let mut out = BTreeMap::new();
    for node in result
        .graph
        .nodes()
        .iter()
        .filter(|node| node.kind.as_str() == "crate")
    {
        let mut stack = vec![node.id.as_str().to_owned()];
        while let Some(current) = stack.pop() {
            if !out.contains_key(&current) {
                out.insert(current.clone(), node.name.clone());
            }
            if let Some(kids) = children.get(&current) {
                stack.extend(kids.iter().cloned());
            }
        }
    }
    out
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

fn scene(result: &IndexResult, level: SceneLevel) -> tess_protocol::GraphScene {
    let positions = result.layouts.get(&level).expect("level layout is cached");
    build_scene(
        &result.graph,
        positions,
        1,
        "canvas_root",
        &scene_request(level),
    )
    .expect("scene builds")
}

type PairCounts = BTreeMap<(String, String), usize>;
type CrossEdgeRow = (String, String, String, String, usize, usize);

fn cross_summary(
    result: &IndexResult,
    owners: &BTreeMap<String, String>,
) -> (PairCounts, Vec<CrossEdgeRow>) {
    let by_id: BTreeMap<&str, _> = result
        .graph
        .nodes()
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let mut pairs: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut edges = Vec::new();
    for edge in result
        .graph
        .edges()
        .iter()
        .filter(|edge| matches!(edge.kind.as_str(), "imports" | "re_exports"))
    {
        let from_id = edge.from.as_str();
        let to_id = edge.to.as_str();
        by_id.get(from_id).expect("source node exists");
        let to = by_id.get(to_id).expect("target node exists");
        assert_ne!(
            to.kind.as_str(),
            "external_package",
            "an import edge targets an external crate: {}",
            to.qualified_name
        );
        let from_owner = owners.get(from_id).expect("source belongs to a crate");
        let to_owner = owners.get(to_id).expect("target belongs to a crate");
        if from_owner == to_owner {
            continue;
        }
        *pairs
            .entry((from_owner.clone(), to_owner.clone()))
            .or_insert(0) += 1;
        edges.push((
            edge.id.as_str().to_owned(),
            edge.kind.as_str().to_owned(),
            from_id.to_owned(),
            to_id.to_owned(),
            edge.evidence.start,
            edge.evidence.end,
        ));
    }
    edges.sort();
    (pairs, edges)
}

#[test]
fn the_repository_graph_has_real_cross_crate_imports_and_no_external_targets() {
    let root = repo_root();
    let result = index(&root);
    let owner_map = crate_owners(&result);
    let (pairs, edges) = cross_summary(&result, &owner_map);
    assert!(
        edges.len() >= 50,
        "expected real cross-crate edges, got {}",
        edges.len()
    );
    for expected in [
        ("tess-layout", "tess-core"),
        ("tess-layout", "tess-graph"),
        ("tess-layout", "tess-protocol"),
        ("tess-daemon", "tess-layout"),
        ("tess-daemon", "tess-lang-rust"),
        ("tess-daemon", "tess-workspace"),
        ("tess-daemon", "tess-protocol"),
        ("tess-daemon", "tess-graph"),
        ("tess-lang-rust", "tess-core"),
        ("tess-protocol", "tess-core"),
        ("tess-graph", "tess-core"),
    ] {
        assert!(
            pairs
                .get(&(expected.0.to_owned(), expected.1.to_owned()))
                .copied()
                .unwrap_or(0)
                > 0,
            "missing cross-crate imports {} -> {}; pairs: {pairs:?}",
            expected.0,
            expected.1
        );
    }

    let by_id: BTreeMap<&str, _> = result
        .graph
        .nodes()
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    for edge in result.graph.edges().iter().filter(|edge| {
        matches!(edge.kind.as_str(), "imports" | "re_exports")
            && owner_map
                .get(edge.from.as_str())
                .zip(owner_map.get(edge.to.as_str()))
                .is_some_and(|(from, to)| from != to)
    }) {
        assert_eq!(edge.confidence.as_str(), "resolved");
        let from = by_id[edge.from.as_str()];
        let source = fs::read_to_string(root.join(&from.file)).expect("source file readable");
        let snippet = &source[edge.evidence.start..edge.evidence.end];
        let statement = snippet.trim_start();
        assert!(
            statement.starts_with("use ") || statement.starts_with("pub use "),
            "evidence must be the use statement, got {snippet:?}"
        );
    }

    // Deterministic cross-crate edge set across identical indexes.
    let again = index(&root);
    let again_owners = crate_owners(&again);
    let (_, again_edges) = cross_summary(&again, &again_owners);
    assert_eq!(edges, again_edges);

    let architecture = scene(&result, SceneLevel::Architecture);
    assert!(
        architecture
            .nodes
            .iter()
            .all(|node| node.kind.as_str() != "external_package"),
        "architecture scene leaked an external package"
    );
    let architecture_crate = |name: &str| {
        architecture
            .nodes
            .iter()
            .find(|node| node.kind.as_str() == "crate" && node.name == name)
            .unwrap_or_else(|| panic!("missing crate {name}"))
    };
    assert!(architecture_crate("tess-layout").metrics.fan_out > 0);
    assert!(architecture_crate("tess-daemon").metrics.fan_out > 0);
    assert!(architecture_crate("tess-core").metrics.fan_in > 0);
    assert!(architecture_crate("tess-protocol").metrics.fan_in > 0);

    let module = scene(&result, SceneLevel::Module);
    let scene_cross = module
        .edges
        .iter()
        .filter(|edge| matches!(edge.kind.as_str(), "imports" | "re_exports"))
        .filter(|edge| {
            owner_map
                .get(&edge.from)
                .zip(owner_map.get(&edge.to))
                .is_some_and(|(from, to)| from != to)
        })
        .count();
    assert!(
        scene_cross > 0,
        "the Module scene should include visible cross-crate import edges"
    );
}

#[test]
fn the_multi_crate_fixture_merges_cross_crate_edges_and_architecture_counts() {
    let root = fixture_root();
    let result = index(&root);
    assert_eq!(result.stats.parse_errors, 0);
    assert_eq!(result.stats.edges, result.graph.edges().len() as u64);
    let owner_map = crate_owners(&result);
    let (pairs, edges) = cross_summary(&result, &owner_map);
    assert_eq!(edges.len(), 9, "fixture has nine unique cross-crate edges");
    assert_eq!(
        pairs,
        BTreeMap::from([(("fixture-app".to_owned(), "fixture-core".to_owned()), 9)])
    );
    let node_ids: BTreeSet<&str> = result
        .graph
        .nodes()
        .iter()
        .map(|node| node.id.as_str())
        .collect();

    let architecture = scene(&result, SceneLevel::Architecture);
    let crate_node = |name: &str| {
        architecture
            .nodes
            .iter()
            .find(|node| node.kind.as_str() == "crate" && node.name == name)
            .unwrap_or_else(|| panic!("missing crate {name}"))
    };
    assert_eq!(crate_node("fixture-app").metrics.fan_out, 9);
    assert_eq!(crate_node("fixture-app").metrics.fan_in, 0);
    assert_eq!(crate_node("fixture-core").metrics.fan_in, 9);
    assert_eq!(crate_node("fixture-core").metrics.fan_out, 0);
    assert!(architecture.edges.is_empty());

    let module = scene(&result, SceneLevel::Module);
    for node in &module.nodes {
        assert!(node_ids.contains(node.id.as_str()));
    }
    let module_imports = module
        .edges
        .iter()
        .filter(|edge| matches!(edge.kind.as_str(), "imports" | "re_exports"))
        .count();
    assert_eq!(module_imports, 9);
}
