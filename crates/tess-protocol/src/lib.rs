//! The engine wire protocol: LSP-style framing around JSON-RPC 2.0, plus the
//! handshake payloads. Codegen into TypeScript is TASK-024; this crate is the
//! Rust source of truth.

pub mod error;
pub mod framing;
pub mod index;
pub mod message;
pub mod scene;
#[cfg(feature = "schema")]
pub mod schema;

pub use error::{RpcError, code};
pub use framing::{FrameError, MAX_FRAME_BYTES, read_frame, write_frame};
pub use index::{
    GraphStats, IndexMode, IndexProgress, IndexReady, IndexStage, IndexStartParams,
    IndexStartResult,
};
pub use message::{
    CacheState, ClientCapabilities, ClientInfo, HealthResult, Id, Incoming, InitializeParams,
    InitializeResult, Limits, Notification, OutgoingNotification, PROTOCOL_VERSION, Request,
    Response, ShutdownResult, WorkspaceFolder, decode,
};
pub use scene::{
    AggregateEdge, BoundaryDirection, BoundaryStub, CameraState, CameraViewport, CanvasFilters,
    ChangeBit, DiffFilter, DiffState, DiffStatus, GraphScene, Heatmap, OverlayAnchorState, Rect,
    SceneEdge, SceneLevel, SceneMetrics, SceneNode, SceneRequest, VisibilityFilter,
};
