//! Shared types: node vocabulary, stable ids, byte ranges.

pub mod id;
pub mod kind;
pub mod node;

pub use id::{NodeId, short_hash};
pub use kind::NodeKind;
pub use node::{ByteRange, CodeNode};
