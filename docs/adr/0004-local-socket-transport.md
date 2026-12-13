# 0004 — Local socket transport for CLI and MCP

## Status

Accepted. Applies to the audit item G3 (TASK-002).

## Context

The engine is a child process of the extension and speaks JSON-RPC over stdio. The CLI and the MCP server also need to query a *running* engine, or every `tessera neighbors` invocation would start a second engine, re-open `index.redb`, and risk two writers.

The spec previously said "connect to the daemon socket" without defining the endpoint, permissions, framing, authentication, lifetime or the Windows story. It also said "stdio only; no TCP listener", which read as a prohibition.

Constraints:

- The endpoint must be per user and per workspace; another local user must not be able to read the graph.
- The engine must never write to the network.
- The CLI must keep working when no engine is running.
- macOS limits `sun_path` to 104 bytes; a path under `workspaceStorage` overflows it.

## Decision

- The long-lived engine listens on a Unix domain socket (Linux, macOS) or a named pipe (Windows).
- Path: `$XDG_RUNTIME_DIR/tessera/<12-hex>.sock` on Linux, `$TMPDIR/tessera/<12-hex>.sock` on macOS, `\\.\pipe\tessera-<12-hex>` on Windows. `<12-hex>` is the workspace-path hash.
- Directory `0700`, socket `0600`. Unix only; Windows relies on the per-user pipe namespace.
- Framing, method names and error codes are identical to stdio.
- A 32-byte token in a `0600` sidecar is required as `auth` on `initialize`; failure is `-32009`.
- `--read-only` engines reject write methods with `-32010`.
- No TCP listener. `tessera serve` (HTTP/WebSocket) remains a separate, explicit opt-in for integration, not the extension link.
- If the endpoint is absent, the CLI starts a short-lived engine from cache. It never spawns a daemon implicitly.

## Consequences

- The CLI and MCP server are fast when the map is open and correct when it is not.
- One more local attack surface: a same-user process that can read the token can query the graph. It is bounded by `0600` and by the fact that the same user can already read the workspace.
- Socket cleanup becomes a real requirement: stale endpoints must be detected by a failed connect, and the next engine start overwrites them.
- Windows needs a separate code path (`interprocess`-style named pipes) even though the framing is shared.

## Links

- `06 §8.1`, `05 §22`, `05 §23.1`, `05 §24`
- `03 §9.4` (`InitializeParams.auth`)
- Audit item G3
