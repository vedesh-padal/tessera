//! Indexing request/result and notification payloads (`06 §9`, `§11`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// `index/start` mode. Watchers and incremental re-index are deferred, so
/// `auto` and `full` both start the one full workspace index.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum IndexMode {
    #[default]
    Auto,
    Full,
    Changed,
}

/// `index/start` params (`06 §10`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct IndexStartParams {
    pub mode: IndexMode,
}

/// `index/start` result: the async job id, returned before notifications.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct IndexStartResult {
    pub job_id: String,
}

/// Stage names shared by `index/progress` and `IndexStatus` (`03 §9.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum IndexStage {
    Discover,
    Parse,
    Resolve,
    Enrich,
    Layout,
    Persist,
}

impl IndexStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discover => "discover",
            Self::Parse => "parse",
            Self::Resolve => "resolve",
            Self::Enrich => "enrich",
            Self::Layout => "layout",
            Self::Persist => "persist",
        }
    }
}

/// `index/progress` notification params (`06 §11`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct IndexProgress {
    pub job_id: String,
    pub stage: IndexStage,
    pub current: u64,
    pub total: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Graph counts reported in `index/ready` (`03 §9.1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct GraphStats {
    pub files: u64,
    pub nodes: u64,
    pub edges: u64,
    pub by_kind: BTreeMap<String, u32>,
    pub unresolved: u64,
    pub parse_errors: u32,
    pub index_ms: u64,
}

/// `index/ready` notification params: the index and scene are usable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct IndexReady {
    pub revision: u64,
    pub stats: GraphStats,
    pub cached: bool,
}
