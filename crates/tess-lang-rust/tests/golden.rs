//! The Rust adapter's contract, observed through its public API and a real fixture.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use tess_core::{CodeEdge, CodeNode, Confidence, EdgeKind, NodeKind, Visibility};
use tess_graph::Graph;
use tess_lang_rust::{
    PackageContext, ParseError, ParsedFile, RustAdapter, SourceFile, attach_crate, attach_workspace,
};

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small")
}

fn parse(source: &str) -> Result<ParsedFile, ParseError> {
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

fn render_nodes(nodes: &[CodeNode]) -> String {
    let mut rows: Vec<(&str, &str, &str, bool, usize, usize)> = nodes
        .iter()
        .map(|node| {
            (
                node.kind.as_str(),
                node.qualified_name.as_str(),
                node.visibility.as_str(),
                node.flags.is_test,
                node.range.start,
                node.range.end,
            )
        })
        .collect();
    rows.sort_by(|left, right| {
        left.1
            .cmp(right.1)
            .then(left.0.cmp(right.0))
            .then(left.4.cmp(&right.4))
    });

    let mut out = String::from("# kind\tqualifiedName\tvisibility\tisTest\tstartByte\tendByte\n");
    for (kind, qualified_name, visibility, is_test, start, end) in rows {
        out.push_str(&format!(
            "{kind}\t{qualified_name}\t{visibility}\t{is_test}\t{start}\t{end}\n"
        ));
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

fn parse_fixture() -> ParsedFile {
    let root = fixture_root();
    let source = fs::read_to_string(root.join("src/lib.rs")).expect("fixture source");
    let mut adapter = RustAdapter::new().expect("the Rust grammar loads");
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
            |path| fs::read_to_string(root.join(path)).ok(),
        )
        .expect("the fixture parses");
    attach_crate(&mut parsed, &package, "");
    attach_workspace(&mut parsed, "rust-small");
    parsed
}

#[test]
fn the_fixture_produces_the_golden_node_set() {
    let parsed = parse_fixture();
    let graph = Graph::with_edges(parsed.nodes, parsed.edges);
    assert!(!graph.is_empty(), "the fixture has declarations");

    let expected =
        fs::read_to_string(fixture_root().join("golden/nodes.tsv")).expect("golden nodes");
    let actual = render_nodes(graph.nodes());

    assert_eq!(
        expected,
        actual,
        "node golden drift at {}",
        first_difference(&expected, &actual)
    );
}

#[test]
fn the_fixture_produces_the_golden_edge_set() {
    let parsed = parse_fixture();

    let expected =
        fs::read_to_string(fixture_root().join("golden/edges.tsv")).expect("golden edges");
    let actual = render_edges(&parsed.nodes, &parsed.edges);

    assert_eq!(
        expected,
        actual,
        "edge golden drift at {}",
        first_difference(&expected, &actual)
    );
}

#[test]
fn no_edge_is_exact_without_a_language_server() {
    let parsed = parse_fixture();
    assert!(!parsed.edges.is_empty(), "the fixture has edges");
    for edge in &parsed.edges {
        assert_ne!(
            edge.confidence,
            Confidence::Exact,
            "{} -> {} must not be exact",
            edge.kind.as_str(),
            edge.to.as_str()
        );
    }
}

#[test]
fn ids_survive_a_reparse() {
    let source = fs::read_to_string(fixture_root().join("src/lib.rs")).expect("fixture source");
    let first = parse(&source).expect("first parse");
    let second = parse(&source).expect("second parse");

    let ids = |parsed: &ParsedFile| {
        parsed
            .nodes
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

    let ids = |parsed: &ParsedFile| {
        parsed
            .nodes
            .iter()
            .map(|node| (node.kind, node.qualified_name.clone(), node.id.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&before), ids(&after), "identity is not positional");

    for (before_node, after_node) in before.nodes.iter().zip(after.nodes.iter()) {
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
    let parsed = parse(source).expect("synthetic source parses");
    let areas: Vec<_> = parsed
        .nodes
        .iter()
        .filter(|node| node.qualified_name == "rust_small::S::area")
        .collect();

    assert_eq!(areas.len(), 2, "both impls contribute a method");
    assert_ne!(areas[0].id, areas[1].id, "the disambiguator separates them");
}

#[test]
fn a_call_inside_a_macro_is_not_parsed_and_never_exact() {
    let source = r#"
fn only_in_a_macro() {
    debug_assert!(target() > 0);
}

fn target() -> i32 { 1 }
"#;
    let parsed = parse(source).expect("synthetic source parses");
    let calls: Vec<_> = parsed
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Calls)
        .collect();

    assert!(
        calls.is_empty(),
        "macro arguments are a token tree; got {calls:?}"
    );
}

#[test]
fn an_external_use_produces_no_edge() {
    let source = "use serde::Serialize;\nfn f() {}\n";
    let parsed = parse(source).expect("synthetic source parses");
    assert!(
        parsed
            .edges
            .iter()
            .all(|edge| edge.kind != EdgeKind::Imports),
        "there is no external_package node yet, so no import edge"
    );
}

#[test]
fn an_ambiguous_method_name_produces_no_edge() {
    let source = r#"
trait A { fn area(&self) -> i32; }
trait B { fn area(&self) -> i32; }
struct S;
impl A for S { fn area(&self) -> i32 { 1 } }
impl B for S { fn area(&self) -> i32 { 2 } }
fn caller(s: &S) -> i32 { s.area() }
"#;
    let parsed = parse(source).expect("synthetic source parses");
    let caller = parsed
        .nodes
        .iter()
        .find(|node| node.name == "caller")
        .expect("caller node");
    let calls: Vec<_> = parsed
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.from == caller.id)
        .collect();

    assert!(
        calls.is_empty(),
        "two local candidates is not a wire; got {calls:?}"
    );
}

#[test]
fn a_malformed_file_is_an_error_not_a_panic() {
    let error = parse("fn broken( {").expect_err("a syntax error is reported");
    assert!(matches!(error, ParseError::Syntax { .. }), "got {error:?}");
}

#[test]
fn visibility_and_test_flags_follow_the_declarations() {
    let parsed = parse_fixture();
    let by_name = |name: &str| {
        parsed
            .nodes
            .iter()
            .find(|node| node.name == name)
            .unwrap_or_else(|| panic!("missing node {name}"))
    };

    assert_eq!(by_name("crate_only").visibility, Visibility::Crate);
    assert_eq!(by_name("private_helper").visibility, Visibility::Module);
    assert_eq!(by_name("parent_only").visibility, Visibility::Crate);
    assert_eq!(by_name("inner_only").visibility, Visibility::Crate);
    assert_eq!(by_name("Point").visibility, Visibility::Public);

    assert!(by_name("doubles_a_number").flags.is_test);
    assert!(
        by_name("tests").flags.is_test,
        "#[cfg(test)] marks the module"
    );
    assert!(by_name("doubles_again").flags.is_test, "and its children");
    assert!(!by_name("distance").flags.is_test);
}

#[test]
fn a_path_module_is_resolved_to_a_second_file() {
    let parsed = parse_fixture();
    let handle = parsed
        .nodes
        .iter()
        .find(|node| node.qualified_name == "rust_small::external::Handle")
        .expect("the #[path] module is parsed");

    assert_eq!(handle.file, "src/other.rs");
    assert_eq!(handle.visibility, Visibility::Public);
}

#[test]
fn every_non_root_node_has_exactly_one_incoming_contains() {
    let parsed = parse_fixture();
    let root = parsed
        .nodes
        .iter()
        .find(|node| node.kind == NodeKind::Workspace)
        .expect("the workspace root");
    assert_eq!(root.name, "rust-small");
    assert_eq!(root.qualified_name, "workspace::rust-small");

    for node in &parsed.nodes {
        let incoming = parsed
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Contains && edge.to == node.id)
            .count();
        if node.id == root.id {
            assert_eq!(incoming, 0, "the workspace root has no parent");
        } else {
            assert_eq!(
                incoming, 1,
                "{} must have exactly one parent",
                node.qualified_name
            );
        }
    }
}

#[test]
fn the_fixture_gains_workspace_crate_directory_and_file_containment() {
    let parsed = parse_fixture();
    let by_kind = |kind: NodeKind| {
        parsed
            .nodes
            .iter()
            .find(|node| node.kind == kind)
            .unwrap_or_else(|| panic!("missing {kind:?} node"))
    };
    let workspace = by_kind(NodeKind::Workspace);
    let crate_node = by_kind(NodeKind::Crate);
    let directory = by_kind(NodeKind::Directory);
    let file = parsed
        .nodes
        .iter()
        .find(|node| node.kind == NodeKind::File && node.qualified_name == "src/lib.rs")
        .expect("crate root file");

    assert_eq!(workspace.name, "rust-small");
    assert_eq!(crate_node.name, "rust-small");
    assert_eq!(directory.name, "src");
    assert_eq!(directory.qualified_name, "src");

    let has_contains = |from: &tess_core::NodeId, to: &tess_core::NodeId| {
        parsed
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Contains && &edge.from == from && &edge.to == to)
    };
    assert!(has_contains(&workspace.id, &crate_node.id));
    assert!(has_contains(&crate_node.id, &directory.id));
    assert!(has_contains(&directory.id, &file.id));
    assert!(
        parsed
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Contains)
            .count()
            >= 4
    );
}

#[test]
fn files_and_modules_declare_their_direct_declarations() {
    let parsed = parse_fixture();
    let by_id = |id: &tess_core::NodeId| {
        parsed
            .nodes
            .iter()
            .find(|node| &node.id == id)
            .expect("edge endpoints exist")
    };

    for edge in parsed
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Declares)
    {
        let parent = by_id(&edge.from);
        let child = by_id(&edge.to);
        assert!(
            matches!(parent.kind, NodeKind::File | NodeKind::Module),
            "declares comes from a file or module, not {:?}",
            parent.kind
        );
        assert_ne!(child.kind, NodeKind::File, "a file is not a declaration");
        assert_eq!(edge.confidence, Confidence::Resolved);
        assert_eq!(edge.evidence, child.range, "evidence is the child's range");
    }

    for edge in parsed
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Contains)
    {
        let parent = by_id(&edge.from);
        let child = by_id(&edge.to);
        if matches!(parent.kind, NodeKind::File | NodeKind::Module) && child.kind != NodeKind::File
        {
            assert!(
                parsed.edges.iter().any(|candidate| {
                    candidate.kind == EdgeKind::Declares
                        && candidate.from == edge.from
                        && candidate.to == edge.to
                }),
                "{} must be declared by its {}",
                child.qualified_name,
                parent.qualified_name
            );
        }
    }
}
