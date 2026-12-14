//! Workspace indexing: walk one folder, parse Rust crate roots, merge one
//! graph, lay it out (`03 §6`, `06 §14`).
//!
//! shortcut: only `Cargo.toml` crates with `src/lib.rs`/`src/main.rs` are
//! parsed using the Rust adapter; other manifests and languages arrive with
//! their adapter tasks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;
use std::time::Instant;

use tess_graph::Graph;
use tess_lang_rust::{
    PackageContext, ParsedFile, ParsedFileSource, RustAdapter, SourceFile, WorkspaceCrate,
    attach_crate, attach_workspace, cross_crate_import_edges, rust_crate_name,
};
use tess_layout::{
    CodeMap, LayoutOptions, Positions, extract_code_map, layout_for_level_with_code,
};
use tess_protocol::{GraphStats, IndexProgress, IndexStage, SceneLevel};
use tess_workspace::WorkspaceFile;

/// One completed in-memory index, ready for `layout/scene`.
pub struct IndexResult {
    pub graph: Graph,
    pub layouts: BTreeMap<SceneLevel, Positions>,
    pub code: CodeMap,
    pub stats: GraphStats,
}

struct IndexedCrateSources {
    manifest: String,
    package_name: String,
    crate_root: String,
    root: String,
    files: Vec<ParsedFileSource>,
}

/// Runs the full workspace index, emitting ordered progress notifications.
///
/// The caller writes the `index/start` reply before invoking this, so every
/// progress notification and `index/ready` follow the reply on the stream.
pub fn index_workspace(
    root: &Path,
    job_id: &str,
    emit: &mut dyn FnMut(IndexProgress) -> io::Result<()>,
) -> io::Result<IndexResult> {
    let started = Instant::now();
    let mut progress =
        |stage: IndexStage, current: u64, total: u64, message: Option<String>| -> io::Result<()> {
            emit(IndexProgress {
                job_id: job_id.to_owned(),
                stage,
                current,
                total,
                message,
            })
        };

    progress(
        IndexStage::Discover,
        0,
        0,
        Some("walking workspace".to_owned()),
    )?;
    let walk = tess_workspace::walk_workspace(root)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let discovered = walk.files.len() as u64;
    for diagnostic in &walk.diagnostics {
        progress(
            IndexStage::Discover,
            0,
            discovered,
            Some(diagnostic.message()),
        )?;
    }
    progress(
        IndexStage::Discover,
        discovered,
        discovered,
        Some(format!("discovered {discovered} files")),
    )?;

    let manifests = tess_workspace::scan_workspace(&walk);
    let crates = manifests.crates;
    let files_by_path: BTreeMap<&str, &WorkspaceFile> = walk
        .files
        .iter()
        .map(|file| (file.path.as_str(), file))
        .collect();
    let mut adapter = RustAdapter::new().map_err(|error| io::Error::other(error.to_string()))?;
    let mut parsed_all = ParsedFile {
        nodes: Vec::new(),
        edges: Vec::new(),
    };
    let mut crate_sources: Vec<IndexedCrateSources> = Vec::new();
    let mut parse_errors = 0u32;
    let total_crates = crates.len() as u64;

    if crates.is_empty() {
        progress(
            IndexStage::Parse,
            0,
            0,
            Some("no Rust crate packages found".to_owned()),
        )?;
    }

    for (index, krate) in crates.iter().enumerate() {
        let current = index as u64 + 1;
        let package = PackageContext {
            manifest: &krate.manifest,
            name: &krate.name,
        };
        let manifest_source = files_by_path
            .get(krate.manifest.as_str())
            .and_then(|file| fs::read_to_string(&file.absolute).ok())
            .unwrap_or_default();
        let crate_root = rust_crate_name(&manifest_source, &krate.name);
        let mut source_map: BTreeMap<String, ParsedFileSource> = BTreeMap::new();
        let mut parsed_package = ParsedFile {
            nodes: Vec::new(),
            edges: Vec::new(),
        };
        let mut errors: Vec<String> = Vec::new();

        for root in &krate.roots {
            let Some(file) = files_by_path.get(root.as_str()) else {
                parse_errors += 1;
                errors.push(format!("crate root was not discovered: {root}"));
                continue;
            };
            let source = match fs::read_to_string(&file.absolute) {
                Ok(source) => source,
                Err(error) => {
                    parse_errors += 1;
                    errors.push(format!("cannot read {root}: {error}"));
                    continue;
                }
            };
            let source_file = SourceFile {
                path: root,
                source: &source,
            };
            let load = |module: &str| -> Option<String> {
                files_by_path
                    .get(module)
                    .and_then(|file| fs::read_to_string(&file.absolute).ok())
            };
            match adapter.parse_crate_with_sources(&source_file, &package, load) {
                Ok(parsed) => {
                    parsed_package.nodes.extend(parsed.parsed.nodes);
                    parsed_package.edges.extend(parsed.parsed.edges);
                    for source in parsed.sources {
                        let path = source.path.clone();
                        source_map.entry(path).or_insert(source);
                    }
                }
                Err(error) => {
                    parse_errors += 1;
                    errors.push(format!("parse error in {root}: {error}"));
                }
            }
        }

        // 03 §2.1 / 04 §3.1: crate and directory nodes wrap the adapter output.
        attach_crate(&mut parsed_package, &package, &krate.directory);
        parsed_all.nodes.extend(parsed_package.nodes);
        parsed_all.edges.extend(parsed_package.edges);
        crate_sources.push(IndexedCrateSources {
            manifest: krate.manifest.clone(),
            package_name: krate.name.clone(),
            crate_root,
            root: krate.roots.first().cloned().unwrap_or_default(),
            files: source_map.into_values().collect(),
        });
        let message = if errors.is_empty() {
            format!("parsed {}", krate.manifest)
        } else {
            format!(
                "{} ({} parse errors: {})",
                krate.manifest,
                errors.len(),
                errors.join("; ")
            )
        };
        progress(IndexStage::Parse, current, total_crates, Some(message))?;
    }

    attach_workspace(&mut parsed_all, &manifests.workspace_name);
    // 03 §5.1 / §6.5: after every crate is parsed, resolve cross-crate `use`
    // statements into the merged graph before layout and scene caches.
    let workspace_crates: Vec<WorkspaceCrate<'_>> = crate_sources
        .iter()
        .map(|krate| WorkspaceCrate {
            manifest: &krate.manifest,
            package_name: &krate.package_name,
            crate_root: &krate.crate_root,
            root: &krate.root,
            files: &krate.files,
        })
        .collect();
    let cross_edges =
        cross_crate_import_edges(&workspace_crates, &parsed_all.nodes, &parsed_all.edges);
    parsed_all.edges.extend(cross_edges);
    let mut nodes = parsed_all.nodes;
    let mut edges = parsed_all.edges;

    // 03 §6.8: one graph per revision, deterministic order, duplicate ids
    // dropped if two crate roots reach the same file.
    let mut seen_nodes = BTreeSet::new();
    nodes.retain(|node| seen_nodes.insert(node.id.as_str().to_owned()));
    let mut seen_edges = BTreeSet::new();
    edges.retain(|edge| seen_edges.insert(edge.id.as_str().to_owned()));
    let graph = Graph::with_edges(nodes, edges);
    let mut sources_by_path: BTreeMap<&str, &str> = BTreeMap::new();
    for krate in &crate_sources {
        for file in &krate.files {
            sources_by_path
                .entry(file.path.as_str())
                .or_insert(file.source.as_str());
        }
    }
    let code = extract_code_map(graph.nodes(), &sources_by_path);

    progress(
        IndexStage::Layout,
        0,
        1,
        Some("laying out graph".to_owned()),
    )?;
    let options = LayoutOptions {
        // shortcut: the walk fingerprint hashes relative paths and sizes, not
        // file contents; upgrade when the incremental cache needs content hashes.
        workspace_fingerprint: walk.fingerprint.clone(),
        canvas_root: None,
        layout_version: 1,
    };
    let module_positions = tess_layout::layout(&graph, &BTreeMap::new(), &options).positions;
    let code_positions =
        layout_for_level_with_code(&graph, &BTreeMap::new(), &options, SceneLevel::Code, &code)
            .positions;
    let mut layouts = BTreeMap::new();
    layouts.insert(SceneLevel::Module, module_positions);
    layouts.insert(SceneLevel::Code, code_positions);
    for level in [SceneLevel::Architecture, SceneLevel::Package] {
        let positions =
            tess_layout::layout_for_level(&graph, &BTreeMap::new(), &options, level).positions;
        layouts.insert(level, positions);
    }
    progress(IndexStage::Layout, 1, 1, Some("layout complete".to_owned()))?;

    let mut by_kind = BTreeMap::new();
    for node in graph.nodes() {
        *by_kind.entry(node.kind.as_str().to_owned()).or_insert(0u32) += 1;
    }
    let files = walk
        .files
        .iter()
        .filter(|file| file.path.ends_with(".rs"))
        .count() as u64;
    let stats = GraphStats {
        files,
        nodes: graph.nodes().len() as u64,
        edges: graph.edges().len() as u64,
        by_kind,
        unresolved: 0,
        parse_errors,
        index_ms: started.elapsed().as_millis() as u64,
    };

    Ok(IndexResult {
        graph,
        layouts,
        code,
        stats,
    })
}
