# 0002 — Rust sidecar and WebGL webview

## Status

Accepted.

## Context

The product must parse and resolve large repositories, build a graph, run a deterministic layout, compute semantic diffs, and render tens of thousands of elements at interactive frame rates — inside VS Code.

Constraints:

- VS Code extensions run in Node; CPU-heavy work in the extension host blocks the UI.
- The webview is sandboxed and cannot open arbitrary ports or spawn processes.
- Native Node modules complicate packaging; a single Rust binary is easier to ship per platform.
- The renderer must survive large scenes and theme changes.

## Decision

- A **Rust sidecar** owns file discovery, parsing, resolution, graph storage, layout, snapshots and diff. It speaks JSON-RPC 2.0 over stdio.
- The **TypeScript extension** owns VS Code integration and supervises the sidecar.
- A **WebGL2 webview** (PixiJS behind a `SceneRenderer` interface) owns rendering and interaction. It receives viewport/LOD scenes and deltas, not the full graph.
- The sidecar is crash-isolated: if it dies, VS Code keeps running and the UI shows a recoverable error.

## Consequences

- Packaging must ship a signed/notarized binary per OS/arch.
- The protocol is a public contract and needs versioning, schemas and tests.
- Two languages and two build systems (Cargo + pnpm) are required.
- The renderer can be swapped behind the interface if PixiJS does not meet the budget.
- Remote SSH/WSL/containers run the extension and sidecar remotely; the webview stays local.

## Links

- `docs/spec/02-architecture.md` §2–§3, §7
- `docs/spec/04-layout-and-rendering.md`
- `docs/spec/06-vscode-protocol-nfr.md` §8–§14
