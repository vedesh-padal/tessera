//! Rust language adapter (`03 §5.1`).

pub mod adapter;
pub mod error;

pub use adapter::{PackageContext, ParsedFile, RustAdapter, SourceFile};
pub use error::ParseError;
