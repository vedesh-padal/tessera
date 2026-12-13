//! Prints the golden files for the fixture, so a changed fixture is one command:
//!
//! ```bash
//! cargo run -q -p tess-lang-rust --example dump-golden            > fixtures/rust-small/golden/nodes.tsv
//! cargo run -q -p tess-lang-rust --example dump-golden -- edges   > fixtures/rust-small/golden/edges.tsv
//! ```

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use tess_core::{CodeEdge, CodeNode};
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small");
    let source = fs::read_to_string(root.join("src/lib.rs"))?;

    let mut adapter = RustAdapter::new()?;
    let package = PackageContext {
        manifest: "fixtures/rust-small/Cargo.toml",
        name: "rust-small",
    };
    let parsed = adapter.parse_file(
        &SourceFile {
            path: "src/lib.rs",
            source: &source,
        },
        &package,
    )?;

    if std::env::args().nth(1).as_deref() == Some("edges") {
        print!("{}", render_edges(&parsed.nodes, &parsed.edges));
    } else {
        print!("{}", render_nodes(&parsed.nodes));
    }
    Ok(())
}

fn render_nodes(nodes: &[CodeNode]) -> String {
    let mut rows: Vec<(&str, &str, usize, usize)> = nodes
        .iter()
        .map(|node| {
            (
                node.kind.as_str(),
                node.qualified_name.as_str(),
                node.range.start,
                node.range.end,
            )
        })
        .collect();
    rows.sort_by(|left, right| {
        left.1
            .cmp(right.1)
            .then(left.0.cmp(right.0))
            .then(left.2.cmp(&right.2))
    });

    let mut out = String::from("# kind\tqualifiedName\tstartByte\tendByte\n");
    for (kind, qualified_name, start, end) in rows {
        out.push_str(&format!("{kind}\t{qualified_name}\t{start}\t{end}\n"));
    }
    out
}

fn render_edges(nodes: &[CodeNode], edges: &[CodeEdge]) -> String {
    let names: HashMap<_, _> = nodes
        .iter()
        .map(|node| (node.id.clone(), node.qualified_name.as_str()))
        .collect();
    let mut rows: Vec<(&str, &str, &str, &str, usize, usize)> = edges
        .iter()
        .map(|edge| {
            (
                names[&edge.from],
                edge.kind.as_str(),
                names[&edge.to],
                edge.confidence.as_str(),
                edge.evidence.start,
                edge.evidence.end,
            )
        })
        .collect();
    rows.sort_by(|left, right| {
        left.0
            .cmp(right.0)
            .then(left.1.cmp(right.1))
            .then(left.2.cmp(right.2))
    });

    let mut out = String::from("# from\tkind\tto\tconfidence\tevidenceStart\tevidenceEnd\n");
    for (from, kind, to, confidence, start, end) in rows {
        out.push_str(&format!(
            "{from}\t{kind}\t{to}\t{confidence}\t{start}\t{end}\n"
        ));
    }
    out
}
