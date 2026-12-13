//! The engine wire protocol: LSP-style framing around JSON-RPC 2.0, plus the
//! handshake payloads. Codegen into TypeScript is TASK-024; this crate is the
//! Rust source of truth.

pub mod error;
pub mod framing;
pub mod message;
#[cfg(feature = "schema")]
pub mod schema;

pub use error::{RpcError, code};
pub use framing::{FrameError, MAX_FRAME_BYTES, read_frame, write_frame};
pub use message::{
    CacheState, ClientCapabilities, ClientInfo, HealthResult, Id, Incoming, InitializeParams,
    InitializeResult, Limits, Notification, PROTOCOL_VERSION, Request, Response, ShutdownResult,
    WorkspaceFolder, decode,
};
