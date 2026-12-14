//! Long-lived stdio JSON-RPC server for the Tessera engine.
//!
//! The binary is a thin shell around this library so the dispatcher can be
//! unit-tested without spawning a process.

pub mod dispatcher;
pub mod indexer;

pub use dispatcher::serve;

/// Runs the engine on stdio until `exit`, EOF, or a framing error.
pub fn run() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    serve(stdin.lock(), stdout.lock())
}
