//! The node vocabulary (`03 §2.1`). One enum for every adapter and every layer.

/// A construct kind. Tests are flags on a callable, not a kind (`03 §2.1`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum NodeKind {
    Workspace,
    Package,
    Crate,
    Directory,
    File,
    Module,
    Class,
    Struct,
    Interface,
    Trait,
    Enum,
    Union,
    Variant,
    TypeAlias,
    Function,
    Method,
    Constructor,
    Field,
    Constant,
    Static,
    Macro,
    Decorator,
    ExternalPackage,
}

impl NodeKind {
    /// The spelling used in IDs, golden files and the protocol.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Package => "package",
            Self::Crate => "crate",
            Self::Directory => "directory",
            Self::File => "file",
            Self::Module => "module",
            Self::Class => "class",
            Self::Struct => "struct",
            Self::Interface => "interface",
            Self::Trait => "trait",
            Self::Enum => "enum",
            Self::Union => "union",
            Self::Variant => "variant",
            Self::TypeAlias => "type_alias",
            Self::Function => "function",
            Self::Method => "method",
            Self::Constructor => "constructor",
            Self::Field => "field",
            Self::Constant => "constant",
            Self::Static => "static",
            Self::Macro => "macro",
            Self::Decorator => "decorator",
            Self::ExternalPackage => "external_package",
        }
    }
}
