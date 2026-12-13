# 0001 — Record architecture decisions

## Status

Accepted.

## Context

Tessera spans a VS Code extension, a Rust sidecar, a WebGL webview, a semantic graph, a layout engine, semantic diff, AI overlays, a CLI and an MCP server. Many decisions are expensive to reverse and easy to forget. The spec records the intended design, but implementation will still force choices the spec does not settle.

## Decision

Record architecture decisions in `docs/adr/` using the template. An ADR is required when a change affects:

- the process model or protocol;
- storage or public data formats;
- the layout/renderer approach;
- the ground-truth invariant or AI boundary;
- security boundaries;
- a v1 public contract.

ADRs are append-only. Supersede, do not rewrite.

## Consequences

- Reviewers can see why a decision was made, not just what changed.
- Agents must add an ADR for architecture changes instead of silently choosing.
- Small implementation details do not need an ADR.

## Links

- `docs/adr/template.md`
- `docs/spec/02-architecture.md`
