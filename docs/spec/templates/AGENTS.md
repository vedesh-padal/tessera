# AGENTS.md

Operating rules for AI agents working in this repository. Read this first, every session. Then read `STATE.md`.

## Product in one paragraph

A VS Code extension plus a local Rust sidecar plus a webview canvas that renders a repository as a live, deterministic map of real code constructs and references, with semantic diff, AI overlays (explain/walkthrough), and agent access via CLI/MCP. **The map is derived from source; AI is layered on top.** Derivation is ground truth; inference never writes into the graph.

## Repo map

| Path | What |
|---|---|
| `docs/spec/` | The build specification. **Read-only unless a task says otherwise.** |
| `docs/spec/INDEX.md` | Topic → document/section lookup |
| `docs/adr/` | Architecture decision records |
| `docs/prompts/` | Reusable task briefs |
| `crates/` | Rust engine: parse, resolve, graph, layout, diff, store, protocol, cli, mcp |
| `packages/extension/` | VS Code extension (TypeScript) |
| `packages/webview/` | Canvas UI (React + PixiJS) |
| `packages/protocol/` | Generated TS types from Rust protocol |
| `packages/design/` | Design tokens, icons |
| `fixtures/` | Small repos used by tests |
| `scripts/` | dev, screenshot, benchmark, golden, e2e |

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
pnpm install
pnpm -r build
pnpm -r test
pnpm -C packages/webview dev        # webview harness
node scripts/golden.ts <fixture>    # dump graph golden
node scripts/bench.ts               # scene/frame timings
```

Replace these with the real commands once scaffolding exists; keep them current.

## Hard rules

1. **One task per commit.** Use `TASK-<id>: <summary>`.
2. **Stay in scope.** Only edit files listed in the task's `Scope`. If you must leave it, stop and explain.
3. **Do not edit `docs/spec/`** unless the task explicitly says “spec change.”
4. **Do not add dependencies** without asking. No new crate, npm package, or binary.
5. **Do not change architecture** (process model, protocol, storage, layout approach) without an ADR and approval.
6. **Do not reformat unrelated files.** Keep diffs reviewable.
7. **Always run tests/lint** before committing. Never commit with failing tests, even unrelated ones — report them instead.
8. **Never execute repository code** during indexing (no build scripts, `cargo run`, `npm install`, `go generate`, `mvn`/`gradle` builds, language-server plugins from repo config).
9. **Never interpolate paths/strings into a shell.** Use argument arrays.
10. **Validate every path** against workspace roots; reject traversal and symlink escapes.
11. **Keep `STATE.md` current** at the end of every loop.
12. **If ambiguous, ask one question** instead of guessing.

## Ground-truth invariant

- Nodes/edges come only from parsers/resolvers (tree-sitter + optional LSP/SCIP).
- Edges carry evidence ranges and a confidence tier.
- AI output is a separate overlay store with validated citations. It cannot create base graph elements.
- If a fact is uncertain, mark it; never fabricate a wire.

## Source of truth

- Node kinds, IDs, adapters: `docs/spec/03-semantic-model.md`
- Layout/scene/renderer: `docs/spec/04-layout-and-rendering.md`
- Diff/AI/CLI/MCP: `docs/spec/05-diff-ai-agents.md`
- VS Code integration/protocol/NFR: `docs/spec/06-vscode-protocol-nfr.md`
- Design language/tokens: `docs/spec/09-design-system.md`
- Acceptance tests: `docs/spec/07-roadmap-and-acceptance.md` §12

## Definition of done

A task is done only when:

1. The task's `Done when` is satisfied.
2. Tests cover the happy path and at least one failure (or a golden/screenshot for UI).
3. `cargo clippy` / `pnpm lint` pass.
4. Public types are updated in `packages/protocol/` if changed.
5. `STATE.md` is updated.
6. The commit message names the task.

## When stuck

- Re-read the task and the named spec sections.
- Reproduce with the smallest fixture.
- If the spec is genuinely ambiguous, write the question in `STATE.md` under “Blocked” and stop. Do not invent a design.
