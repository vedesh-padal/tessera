# 0003 — Derived graph is ground truth; AI is an overlay

## Status

Accepted.

## Context

The product’s credibility depends on the map reflecting the real codebase. AI models are useful for explanation and navigation, but they hallucinate, drift with model versions, and can be prompt-injected by repository content. If model output can add nodes or edges, the map becomes untrustworthy.

## Decision

- The **base graph** is produced only by parsers and resolvers: tree-sitter, plus optional LSP/SCIP enrichment.
- Every edge carries evidence ranges and a confidence tier. Heuristic/unresolved edges are hidden by default and labeled when shown.
- **AI output is a separate overlay store** of explain/walkthrough/diff-narrative documents. It may reference existing node/range IDs, but it cannot create them.
- Citations are validated against the graph. Invalid citations are rendered as **unanchored** and never silently snapped to the nearest node.
- The extension never mutates the graph from model output. Writes to overlay files require an explicit user or agent action.

## Consequences

- AI features degrade gracefully: with AI disabled, every non-AI surface is identical.
- The overlay schema needs a validator and a citation resolver.
- Heuristic edges must be honest; we cannot fill gaps with guesses to make the map look complete.
- Agent tools must be read-only by default; overlay writes are opt-in and path-restricted.

## Links

- `docs/spec/03-semantic-model.md` §3, §7, §10
- `docs/spec/05-diff-ai-agents.md` §6–§10
- `docs/spec/09-design-system.md` §4.4, §5.8
