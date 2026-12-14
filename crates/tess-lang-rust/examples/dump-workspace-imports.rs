//! Prints the golden cross-crate import edges for `fixtures/rust-workspace`:
//!
//! ```bash
//! cargo run -q -p tess-lang-rust --example dump-workspace-imports \
//!   > fixtures/rust-workspace/golden/imports.tsv
//! ```

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use tess_core::{CodeEdge, CodeNode, EdgeKind};
use tess_lang_rust::{
    PackageContext, ParsedFile, RustAdapter, SourceFile, WorkspaceCrate, attach_crate,
    attach_workspace, cross_crate_import_edges, rust_crate_name,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-workspace");
    let specs = [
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
    let mut adapter = RustAdapter::new()?;
    let mut parsed_all = ParsedFile {
        nodes: Vec::new(),
        edges: Vec::new(),
    };
    let mut metas = Vec::new();
    for (manifest, package_name, root_rel, directory) in specs {
        let package = PackageContext {
            manifest,
            name: package_name,
        };
        let source = fs::read_to_string(root.join(root_rel))?;
        let manifest_text = fs::read_to_string(root.join(manifest))?;
        let crate_root = rust_crate_name(&manifest_text, package_name);
        let loaded = adapter.parse_crate_with_sources(
            &SourceFile {
                path: root_rel,
                source: &source,
            },
            &package,
            |module| fs::read_to_string(root.join(module)).ok(),
        )?;
        let mut parsed = loaded.parsed;
        attach_crate(&mut parsed, &package, directory);
        parsed_all.nodes.extend(parsed.nodes);
        parsed_all.edges.extend(parsed.edges);
        metas.push((
            manifest.to_owned(),
            package_name.to_owned(),
            crate_root,
            root_rel.to_owned(),
            loaded.sources,
        ));
    }
    attach_workspace(&mut parsed_all, "rust-workspace");
    let crates: Vec<WorkspaceCrate<'_>> = metas
        .iter()
        .map(
            |(manifest, package_name, crate_root, root_rel, files)| WorkspaceCrate {
                manifest,
                package_name,
                crate_root,
                root: root_rel,
                files,
            },
        )
        .collect();
    let cross = cross_crate_import_edges(&crates, &parsed_all.nodes, &parsed_all.edges);
    let mut edges = parsed_all.edges;
    edges.extend(cross);
    print!("{}", render(&parsed_all.nodes, &edges));
    Ok(())
}

fn render(nodes: &[CodeNode], edges: &[CodeEdge]) -> String {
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
