# AGENTS.md

Operating contract for AI agents working in the Tessera repository. Read this first, every session. Then read `STATE.md`.

## Product in one paragraph

Tessera is a VS Code extension plus a local Rust sidecar plus a WebGL webview that renders a repository as a live, deterministic map of real code constructs and references, with semantic zoom, semantic diff, AI overlays (explain/walkthrough), and agent access via CLI/MCP. **The map is derived from source; AI is layered on top.** Derivation is ground truth; inference never writes into the graph.

Current status: **M1 — foundation.** The workspace builds: 18 crates, 5 packages, CI, and the stdio handshake (framing, dispatcher, `EngineClient`). There is no graph, layout or renderer yet; `TASK-005` is the first task that produces nodes.

## Repo map

| Path | What |
|---|---|
| `docs/spec/` | The build specification. **Read-only unless a task explicitly says “spec change.”** Use `INDEX.md` to load slices; `09` is the design system, `10` is the agent playbook. |
| `docs/agentic-workflow.md` | The loop in one page: task → implement → review |
| `docs/adr/` | Architecture decision records |
| `docs/prompts/` | Reusable task briefs, for harnesses without skills |
| `docs/design/` | Design pointers and assets |
| `docs/notes/` | Working notes; `research/` holds cited research notes |
| `assets/brand/` | Original Tessera mark and usage notes |
| `.opencode/skills/` | Project skills (OpenCode/T3 Code discovers these) |
| `TASKS.md` | Backlog with acceptance criteria |
| `STATE.md` | Current status and handoff |
| `CREDITS.md` | Attribution policy (etchpad is the concept inspiration) |

Future code paths (created in milestone M1): `crates/`, `packages/`, `fixtures/`, `scripts/`.

## Commands

The workspace builds. These are the commands CI runs, in order:

```bash
pnpm install --frozen-lockfile
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
pnpm -r --if-present build
./scripts/dev.sh              # build + launch the Extension Development Host
node scripts/check-refs.mjs
node scripts/gen-index.mjs --check
```

Toolchain: Node 26 (`.nvmrc`, root `engines.node`), pnpm 12.29.0 (root `packageManager`), Rust 1.100.1 (`rust-toolchain.toml`). `pnpm -r --if-present build` is quiet until a package defines a real `build`.

## Hard rules

1. **One task per commit.** Subject `TASK-<id>: <imperative summary>`, then a body: 2–6 lines saying why the change exists, which spec section it implements, and what was deliberately deferred. A title-only commit that changes behaviour is a review finding.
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
13. **Mark a deliberate shortcut** with `shortcut: <the limit>, <when to upgrade>`. It is collected before release, not forgotten.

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
| Rust conventions (errors, modules, dependencies) | `docs/rust-conventions.md` |

Use `docs/spec/INDEX.md` to load only the sections a task needs.

## Workflow

Read `AGENTS.md`, `STATE.md`, and the task. Then load the skill for the work:

| Work | Skill |
|---|---|
| Spec audit (`TASK-001`) | `spec-audit` |
| Apply an audit, or change the spec | `spec-change` |
| Implement a task | `implement-task` |
| Review a commit | `review-diff` |
| Any UI change | `design-qa` |
| A language adapter | `language-adapter` |
| External facts or a risk spike | `research` |
| Run the builder for N cycles | `run-build-loop` |
| Before a milestone tag | `release-check` |

`docs/prompts/` holds the same briefs in plain markdown for harnesses without skills. `docs/agentic-workflow.md` explains the loop in one page.

## Definition of done

A task is done only when:

1. The task's `Done when` is satisfied.
2. Tests read like a specification, sit at an agreed seam, and cover the happy path plus at least one failure — or a golden fixture, or a screenshot for UI. No tautological test, no skipped test.
3. `cargo clippy` / `pnpm lint` pass.
4. Public types are updated in `packages/protocol/` if changed.
5. `STATE.md` is updated.
6. The commit message names the task.

## Docs to keep current

| Class | Files | When |
|---|---|---|
| Always loaded | `AGENTS.md`, `STATE.md` | Every loop. A wrong line here misleads the next session before it reads anything else. |
| Status | `README.md` status line, `ROADMAP.md` near-term | Milestone boundaries only. |
| Spec | `docs/spec/` | Only through a spec-change task. |
| Record | `CHANGELOG.md`, `docs/adr/`, `docs/spec/AUDIT.md` | When behaviour or a decision changes. |

A doc that claims a capability the code no longer has is a bug report against the agent, not a stale README.

## When stuck

- Re-read the task and the named spec sections.
- Reproduce with the smallest fixture.
- If the spec is genuinely ambiguous, write the question in `STATE.md` under “Blocked” and stop. Do not invent a design.
