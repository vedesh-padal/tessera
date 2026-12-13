//! Long-lived stdio JSON-RPC server for the Tessera engine.
//!
//! The binary is a thin shell around this library so the dispatcher can be
//! unit-tested without spawning a process (TASK-004).

/// Runs the engine until stdin closes or `shutdown` is received.
///
/// TASK-004 replaces this stub with the JSON-RPC dispatcher.
pub fn run() {}
