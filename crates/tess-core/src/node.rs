//! A node as the adapters produce it: byte offsets in, no positions yet.

use crate::{NodeFlags, NodeId, NodeKind, Visibility};

/// Half-open byte offsets into the file. The protocol converts them to
/// line/character at the boundary (`03 §2.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: usize,
    pub end: usize,
}

impl ByteRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

/// One declared construct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeNode {
    pub id: NodeId,
    pub kind: NodeKind,
    pub name: String,
    /// `package::module::Type::member`, `::` separated.
    pub qualified_name: String,
    /// Workspace-relative POSIX path.
    pub file: String,
    pub range: ByteRange,
    pub visibility: Visibility,
    pub flags: NodeFlags,
}
