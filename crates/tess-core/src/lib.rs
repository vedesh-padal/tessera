//! Shared types: node vocabulary, stable ids, byte ranges.

pub mod edge;
pub mod id;
pub mod kind;
pub mod node;

pub use edge::{CodeEdge, Confidence, EdgeId, EdgeKind};
pub use id::{NodeId, short_hash, snippet_hash};
pub use kind::NodeKind;
pub use node::{ByteRange, CodeNode};
