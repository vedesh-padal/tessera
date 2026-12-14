//! Rust language adapter (`03 §5.1`).

pub mod adapter;
pub mod error;
pub mod imports;
pub mod scaffold;

pub use adapter::{
    PackageContext, ParsedCrate, ParsedFile, ParsedFileSource, RustAdapter, SourceFile,
};
pub use error::ParseError;
pub use imports::{WorkspaceCrate, cross_crate_import_edges, rust_crate_name};
pub use scaffold::{attach_crate, attach_workspace};
