//! Declaration visibility (`03 §2.3`).

/// How far a declaration is visible. Adapters map conservatively.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum Visibility {
    /// Exported (`pub`).
    Public,
    /// Internal to the package (`pub(crate)`, `pub(super)`, `pub(in path)`).
    Crate,
    /// Module-private or file-private; Rust's default.
    Module,
    /// Class or instance private.
    Private,
    /// OO protected.
    Protected,
    /// The adapter could not decide.
    Unknown,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Crate => "crate",
            Self::Module => "module",
            Self::Private => "private",
            Self::Protected => "protected",
            Self::Unknown => "unknown",
        }
    }
}
