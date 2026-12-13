//! Boolean flags on a node (`03 §2.1`). A test is a flag, not a kind.

/// One boolean per property that cuts across kinds. Defaults are "not observed".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct NodeFlags {
    pub is_test: bool,
    pub is_async: bool,
    pub is_static: bool,
    pub is_abstract: bool,
    pub is_generic: bool,
    pub is_external: bool,
    /// Generated code, vendored code, minified output.
    pub is_generated: bool,
    /// `main`, a bin target, a CLI command, a test runner.
    pub is_entrypoint: bool,
    pub is_deprecated: bool,
    pub is_record: bool,
    pub is_sealed: bool,
    pub is_annotation: bool,
    pub is_embedded: bool,
    pub is_component: bool,
    pub is_dataclass: bool,
}
