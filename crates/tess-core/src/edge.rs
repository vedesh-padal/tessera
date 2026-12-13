//! Edges: kinds, confidence tiers and content-addressed ids (`03 §3`, `§4.2`).

use crate::{ByteRange, NodeId, id::encode_base32};

/// The edge kinds this build emits. The full vocabulary is larger (`03 §3.1`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum EdgeKind {
    Contains,
    Declares,
    Calls,
    References,
    Imports,
    ReExports,
    Implements,
}

impl EdgeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Declares => "declares",
            Self::Calls => "calls",
            Self::References => "references",
            Self::Imports => "imports",
            Self::ReExports => "re_exports",
            Self::Implements => "implements",
        }
    }
}

/// `exact` is reserved for LSP/SCIP (`03 §3.3`, invariant 5); the syntactic
/// adapter never reaches above `resolved`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum Confidence {
    Exact,
    Resolved,
    Syntactic,
    Heuristic,
}

impl Confidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Resolved => "resolved",
            Self::Syntactic => "syntactic",
            Self::Heuristic => "heuristic",
        }
    }

    /// The weaker of two tiers; used when one edge aggregates several sites.
    /// The enum is ordered strongest first, so the weaker tier is the larger.
    pub fn weaker(self, other: Self) -> Self {
        if self >= other { self } else { other }
    }
}

/// A stable edge id, rendered as `e_` + Crockford base32 (`03 §4.2`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EdgeId(String);

impl EdgeId {
    /// `blake3(fromId || toId || kind || firstEvidenceSnippetHash)[0..12]`.
    pub fn derive(from: &NodeId, to: &NodeId, kind: EdgeKind, snippet_hash: &str) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(from.as_str().as_bytes());
        hasher.update(to.as_str().as_bytes());
        hasher.update(kind.as_str().as_bytes());
        hasher.update(snippet_hash.as_bytes());

        let digest = hasher.finalize();
        Self(format!("e_{}", encode_base32(&digest.as_bytes()[..12])))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One rendered edge. Several occurrences of the same `(from, to, kind)` are
/// aggregated: `count` records them and `evidence` is the first site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeEdge {
    pub id: EdgeId,
    pub kind: EdgeKind,
    pub from: NodeId,
    pub to: NodeId,
    pub confidence: Confidence,
    pub evidence: ByteRange,
    pub count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weaker_keeps_the_lowest_tier() {
        assert_eq!(
            Confidence::Exact.weaker(Confidence::Heuristic),
            Confidence::Heuristic
        );
        assert_eq!(
            Confidence::Resolved.weaker(Confidence::Syntactic),
            Confidence::Syntactic
        );
        assert_eq!(
            Confidence::Syntactic.weaker(Confidence::Syntactic),
            Confidence::Syntactic
        );
    }
}
