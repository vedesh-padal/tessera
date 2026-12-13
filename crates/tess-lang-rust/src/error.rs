//! Errors the Rust adapter can report. A malformed file is a value, never a panic.

use std::fmt;

// shortcut: hand-rolled Display/Error instead of thiserror, until a fourth
// dependency is approved; the trait shapes are the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The grammar and the runtime disagreed about the language ABI.
    Language(String),
    /// Tree-sitter produced no tree at all.
    TreeUnavailable,
    /// The file parsed with at least one syntax error.
    Syntax { path: String, byte: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Language(message) => write!(f, "cannot load the Rust grammar: {message}"),
            Self::TreeUnavailable => f.write_str("tree-sitter produced no parse tree"),
            Self::Syntax { path, byte } => {
                write!(f, "{path}: syntax error at byte {byte}")
            }
        }
    }
}

impl std::error::Error for ParseError {}
