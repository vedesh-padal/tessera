//! JSON-RPC error codes used by the engine (`06 §12`).

use serde::Serialize;
use serde_json::Value;

/// Protocol error codes. They travel in the `error.code` field of a response.
pub mod code {
    /// Invalid JSON.
    pub const PARSE_ERROR: i32 = -32700;
    /// Not a valid request object.
    pub const INVALID_REQUEST: i32 = -32600;
    /// Unknown method.
    pub const METHOD_NOT_FOUND: i32 = -32601;
    /// Params did not match the method's schema.
    pub const INVALID_PARAMS: i32 = -32602;
    /// A bug in the engine.
    pub const INTERNAL_ERROR: i32 = -32603;
    /// The index is not ready yet (`06 §12`); retry after `index/ready`.
    pub const INDEX_NOT_READY: i32 = -32000;
    /// A request arrived before `initialize`.
    pub const NOT_INITIALIZED: i32 = -32002;
    /// `protocolVersion` is not the one this engine speaks.
    pub const VERSION_MISMATCH: i32 = -32006;
}

/// The `error` member of a JSON-RPC response.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl RpcError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }
}
