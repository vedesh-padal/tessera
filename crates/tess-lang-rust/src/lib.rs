//! Rust language adapter (`03 §5.1`).

pub mod adapter;
pub mod error;
pub mod scaffold;

pub use adapter::{PackageContext, ParsedFile, RustAdapter, SourceFile};
pub use error::ParseError;
pub use scaffold::{attach_crate, attach_workspace};
