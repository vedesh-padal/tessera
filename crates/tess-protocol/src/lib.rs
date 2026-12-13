//! The engine wire protocol: LSP-style framing around JSON-RPC 2.0, plus the
//! handshake payloads. Codegen into TypeScript is TASK-024; this crate is the
//! Rust source of truth.

pub mod error;
pub mod framing;
pub mod message;
#[cfg(feature = "schema")]
pub mod schema;

pub use error::{code, RpcError};
pub use framing::{read_frame, write_frame, FrameError, MAX_FRAME_BYTES};
pub use message::{
    decode, CacheState, ClientCapabilities, ClientInfo, HealthResult, Id, Incoming,
    InitializeParams, InitializeResult, Limits, Notification, Request, Response, ShutdownResult,
    WorkspaceFolder, PROTOCOL_VERSION,
};
