//! Prints the golden file for the fixture, so a changed fixture is a one-command
//! regeneration:
//!
//! ```bash
//! cargo run -q -p tess-lang-rust --example dump-golden > fixtures/rust-small/golden/nodes.tsv
//! ```

use std::fs;
use std::path::PathBuf;

use tess_core::CodeNode;
use tess_lang_rust::{PackageContext, RustAdapter, SourceFile};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small");
    let source = fs::read_to_string(root.join("src/lib.rs"))?;

    let mut adapter = RustAdapter::new()?;
    let package = PackageContext {
        manifest: "fixtures/rust-small/Cargo.toml",
        name: "rust-small",
    };
    let nodes = adapter.parse_file(
        &SourceFile {
            path: "src/lib.rs",
            source: &source,
        },
        &package,
    )?;

    print!("{}", render(&nodes));
    Ok(())
}

fn render(nodes: &[CodeNode]) -> String {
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
