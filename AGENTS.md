# AGENTS.md

Operating contract for AI agents working in the Tessera repository. Read this first, every session. Then read `STATE.md`.

## Product in one paragraph

Tessera is a VS Code extension plus a local Rust sidecar plus a WebGL webview that renders a repository as a live, deterministic map of real code constructs and references, with semantic zoom, semantic diff, AI overlays (explain/walkthrough), and agent access via CLI/MCP. **The map is derived from source; AI is layered on top.** Derivation is ground truth; inference never writes into the graph.

Current status: **specification (pre-code)**. The repo contains the spec, design system, agent operating files, and backlog. Do not assume `crates/` or `packages/` exist yet.

## Repo map

| Path | What |
|---|---|
| `docs/spec/` | The build specification. **Read-only unless a task explicitly says “spec change.”** |
| `docs/spec/INDEX.md` | Topic → document/section lookup |
| `docs/spec/09-design-system.md` | Design language, tokens, canvas grammar, components, QA |
| `docs/spec/10-agent-build-playbook.md` | How to run the build with an agent |
| `docs/adr/` | Architecture decision records |
| `docs/prompts/` | Reusable task briefs (audit, implement, review, spec change) |
| `docs/design/` | Design pointers and assets |
| `docs/notes/` | Working notes and migration records |
| `assets/brand/` | Original Tessera mark and usage notes |
| `.opencode/skills/` | Project skills (OpenCode/T3 Code discovers these) |
| `TASKS.md` | Backlog with acceptance criteria |
| `STATE.md` | Current status and handoff |
| `CREDITS.md` | Attribution policy (etchpad is the concept inspiration) |

Future code paths (created in milestone M1): `crates/`, `packages/`, `fixtures/`, `scripts/`.

## Commands

There is no build yet. Once scaffolding exists, keep this section current. Expected commands:

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
pnpm install
pnpm -r build
pnpm -r test
pnpm -C packages/webview dev
node scripts/golden.ts <fixture>
node scripts/bench.ts
```

## Hard rules

1. **One task per commit.** Use `TASK-<id>: <summary>`.
2. **Stay in scope.** Only edit files listed in the task's `Scope`. If you must leave it, stop and explain.
3. **Do not edit `docs/spec/`** unless the task explicitly says “spec change.”
4. **Do not add dependencies** without asking. No new crate, npm package, or binary.
5. **Do not change architecture** (process model, protocol, storage, layout approach) without an ADR and approval.
6. **Do not reformat unrelated files.** Keep diffs reviewable.
7. **Always run tests/lint** before committing. Never commit with failing tests, even unrelated ones — report them instead.
8. **Never execute repository code** during indexing: no build scripts, `cargo run`, `npm install`, `go generate`, `mvn`/`gradle` builds, or language-server plugins loaded from repo config.
9. **Never interpolate paths or strings into a shell.** Use argument arrays (`execFile`, `Command::new`).
10. **Validate every path** against workspace roots; reject traversal and symlink escapes.
11. **Keep `STATE.md` current** at the end of every loop.
12. **If ambiguous, ask one question** instead of guessing.

## Ground-truth invariant

- Nodes/edges come only from parsers/resolvers (tree-sitter + optional LSP/SCIP).
- Edges carry evidence ranges and a confidence tier (`exact`, `resolved`, `syntactic`, `heuristic`).
- AI output is a separate overlay store with validated citations. It cannot create base graph elements.
- If a fact is uncertain, mark it; never fabricate a wire.

## Source of truth

| Topic | Where |
|---|---|
| Product/UX, screens, commands, settings | `docs/spec/01-product-and-ux.md` |
| Architecture, processes, repo layout, storage | `docs/spec/02-architecture.md` |
| Node/edge model, IDs, adapters (incl. Java/Go) | `docs/spec/03-semantic-model.md` |
| Layout, LOD, renderer, performance | `docs/spec/04-layout-and-rendering.md` |
| Diff, AI overlays, CLI, MCP | `docs/spec/05-diff-ai-agents.md` |
| VS Code integration, protocol, NFR | `docs/spec/06-vscode-protocol-nfr.md` |
| Roadmap, risks, acceptance tests | `docs/spec/07-roadmap-and-acceptance.md` |
| Payloads, settings, commands, glossary | `docs/spec/08-appendix.md` |
| Design language and QA | `docs/spec/09-design-system.md` |
| Agent workflow | `docs/spec/10-agent-build-playbook.md` |

Use `docs/spec/INDEX.md` to load only the sections a task needs.

## Workflow

Start with [docs/agentic-workflow.md](docs/agentic-workflow.md) for the one-page loop.

1. Read `AGENTS.md`, `STATE.md`, and the task.
2. If the task is `TASK-001` (spec audit), load the `spec-audit` skill.
3. For implementation, load the `implement-task` skill.
4. After a commit, run a fresh-session review with the `review-diff` skill (or `docs/prompts/review.md`).
5. For UI work, run the `design-qa` skill and attach light/dark/HC screenshots.
6. For language work, load `language-adapter`.
7. Before a milestone, load `release-check`.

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
