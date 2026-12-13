# Architecture decision records

An ADR records a decision that is expensive to reverse: process model, protocol, storage, layout strategy, security boundary, public contracts.

## When to write one

- A task changes architecture, a public protocol/type, storage, or a non-negotiable design decision.
- The spec leaves a genuine choice and the implementation picks one.
- A risk mitigation becomes permanent.

## Format

Copy `template.md` to `NNNN-short-title.md` (four digits, kebab-case). Keep it short:

- **Status:** proposed / accepted / superseded / rejected
- **Context:** the forces at play
- **Decision:** what we will do
- **Consequences:** trade-offs, what becomes harder, what must be tested
- **Links:** spec sections, tasks, PRs

ADRs are append-only. To change a decision, add a new ADR that supersedes the old one; do not rewrite history.

## Index

| ADR | Status | Decision |
|---|---|---|
| [0001](0001-record-architecture-decisions.md) | accepted | Record architecture decisions in ADRs |
| [0002](0002-rust-sidecar-and-webgl-webview.md) | accepted | Rust sidecar + WebGL webview |
| [0003](0003-derived-graph-is-ground-truth.md) | accepted | Derived graph is ground truth; AI is an overlay |
| [0004](0004-local-socket-transport.md) | accepted | Local socket transport for CLI and MCP |
| [0005](0005-webview-channel-protocol.md) | accepted | Webview channel protocol |
| [0006](0006-rust-edition-2024.md) | accepted | Rust edition 2024 |
