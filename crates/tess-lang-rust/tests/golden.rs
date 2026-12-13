//! The Rust adapter's contract, observed through its public API and a real fixture.

use std::fs;
use std::path::PathBuf;

use tess_core::{CodeNode, NodeKind};
use tess_graph::Graph;
use tess_lang_rust::{PackageContext, ParseError, RustAdapter, SourceFile};

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small")
}

fn parse(source: &str) -> Result<Vec<CodeNode>, ParseError> {
    let mut adapter = RustAdapter::new().expect("the Rust grammar loads");
    let package = PackageContext {
        manifest: "fixtures/rust-small/Cargo.toml",
        name: "rust-small",
    };
    adapter.parse_file(
        &SourceFile {
            path: "src/lib.rs",
            source,
        },
        &package,
    )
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
fn the_fixture_produces_the_golden_node_set() {
    let source = fs::read_to_string(fixture_root().join("src/lib.rs")).expect("fixture source");
    let nodes = parse(&source).expect("the fixture parses");
    let graph = Graph::new(nodes);
    assert!(!graph.is_empty(), "the fixture has declarations");

    let expected =
        fs::read_to_string(fixture_root().join("golden/nodes.tsv")).expect("golden file");
    let actual = render(graph.nodes());

    assert_eq!(
        expected,
        actual,
        "golden drift at {}",
        first_difference(&expected, &actual)
    );
}

#[test]
fn ids_survive_a_reparse() {
    let source = fs::read_to_string(fixture_root().join("src/lib.rs")).expect("fixture source");
    let first = parse(&source).expect("first parse");
    let second = parse(&source).expect("second parse");

    let ids = |nodes: &[CodeNode]| {
        nodes
            .iter()
            .map(|node| (node.kind, node.qualified_name.clone(), node.id.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&first), ids(&second));
}

#[test]
fn ids_survive_a_line_shift_that_preserves_the_constructs() {
    let source = fs::read_to_string(fixture_root().join("src/lib.rs")).expect("fixture source");
    let before = parse(&source).expect("parse before the shift");

    let prefix = "// a new comment line\n";
    let shifted_source = format!("{prefix}{source}");
    let after = parse(&shifted_source).expect("parse after the shift");

    let ids = |nodes: &[CodeNode]| {
        nodes
            .iter()
            .map(|node| (node.kind, node.qualified_name.clone(), node.id.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&before), ids(&after), "identity is not positional");

    for (before_node, after_node) in before.iter().zip(after.iter()) {
        if before_node.kind == NodeKind::File {
            // The file node spans the whole file, so its start stays at byte 0.
            assert_eq!(after_node.range.start, 0);
            assert_eq!(
                after_node.range.end,
                before_node.range.end + prefix.len(),
                "the file grows by the prefix"
            );
            continue;
        }
        assert_eq!(
            after_node.range.start,
            before_node.range.start + prefix.len(),
            "{} should move by the prefix length",
            before_node.qualified_name
        );
        assert_eq!(
            after_node.range.end,
            before_node.range.end + prefix.len(),
            "{} should end by the prefix length",
            before_node.qualified_name
        );
    }
}

#[test]
fn same_name_methods_in_two_impls_get_distinct_ids() {
    let source = r#"
trait A { fn area(&self) -> i32; }
trait B { fn area(&self) -> i32; }
struct S;
impl A for S { fn area(&self) -> i32 { 1 } }
impl B for S { fn area(&self) -> i32 { 2 } }
"#;
    let nodes = parse(source).expect("synthetic source parses");
    let areas: Vec<_> = nodes
        .iter()
        .filter(|node| node.qualified_name == "rust_small::S::area")
        .collect();

    assert_eq!(areas.len(), 2, "both impls contribute a method");
    assert_ne!(areas[0].id, areas[1].id, "the disambiguator separates them");
}

#[test]
fn a_malformed_file_is_an_error_not_a_panic() {
    let error = parse("fn broken( {").expect_err("a syntax error is reported");
    assert!(matches!(error, ParseError::Syntax { .. }), "got {error:?}");
}
