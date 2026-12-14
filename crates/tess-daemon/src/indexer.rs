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
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile};
use tess_layout::{LayoutOptions, Positions};
use tess_protocol::{GraphStats, IndexProgress, IndexStage};
use tess_workspace::WorkspaceFile;

/// One completed in-memory index, ready for `layout/scene`.
pub struct IndexResult {
    pub graph: Graph,
    pub positions: Positions,
    pub stats: GraphStats,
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

    let crates = tess_workspace::crate_roots(&walk);
    let files_by_path: BTreeMap<&str, &WorkspaceFile> = walk
        .files
        .iter()
        .map(|file| (file.path.as_str(), file))
        .collect();
    let mut adapter = RustAdapter::new().map_err(|error| io::Error::other(error.to_string()))?;
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut parse_errors = 0u32;
    let total_crates = crates.len() as u64;

    if crates.is_empty() {
        progress(
            IndexStage::Parse,
            0,
            0,
            Some("no Rust crate roots found".to_owned()),
        )?;
    }

    for (index, krate) in crates.iter().enumerate() {
        let current = index as u64 + 1;
        let Some(file) = files_by_path.get(krate.root.as_str()) else {
            parse_errors += 1;
            progress(
                IndexStage::Parse,
                current,
                total_crates,
                Some(format!("crate root was not discovered: {}", krate.root)),
            )?;
            continue;
        };
        let source = match fs::read_to_string(&file.absolute) {
            Ok(source) => source,
            Err(error) => {
                parse_errors += 1;
                progress(
                    IndexStage::Parse,
                    current,
                    total_crates,
                    Some(format!("cannot read {}: {error}", krate.root)),
                )?;
                continue;
            }
        };
        let package = PackageContext {
            manifest: &krate.manifest,
            name: &krate.name,
        };
        let source_file = SourceFile {
            path: &krate.root,
            source: &source,
        };
        let load = |module: &str| -> Option<String> {
            files_by_path
                .get(module)
                .and_then(|file| fs::read_to_string(&file.absolute).ok())
        };
        match adapter.parse_crate(&source_file, &package, load) {
            Ok(parsed) => {
                nodes.extend(parsed.nodes);
                edges.extend(parsed.edges);
                progress(
                    IndexStage::Parse,
                    current,
                    total_crates,
                    Some(format!("parsed {}", krate.root)),
                )?;
            }
            Err(error) => {
                parse_errors += 1;
                progress(
                    IndexStage::Parse,
                    current,
                    total_crates,
                    Some(format!("parse error in {}: {error}", krate.root)),
                )?;
            }
        }
    }

    // 03 §6.8: one graph per revision, deterministic order, duplicate ids
    // dropped if two crate roots reach the same file.
    let mut seen_nodes = BTreeSet::new();
    nodes.retain(|node| seen_nodes.insert(node.id.as_str().to_owned()));
    let mut seen_edges = BTreeSet::new();
    edges.retain(|edge| seen_edges.insert(edge.id.as_str().to_owned()));
    let graph = Graph::with_edges(nodes, edges);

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
    let positions = tess_layout::layout(&graph, &BTreeMap::new(), &options).positions;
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
        positions,
        stats,
    })
}
