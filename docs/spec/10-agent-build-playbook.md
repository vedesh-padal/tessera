# 10 — Agent build playbook

This document answers the operational question: *given this spec, how do I set up the workspace and drive an AI agent (Claude Code, Codex, opencode, etc.) to review the spec, improve it, and start building — and what can one day actually produce?*

It is deliberately blunt about what agents are good at and where they fail. Read §2 before you plan your day.

---

## 1. The honest answer up front

- **One day cannot finish this product.** The spec describes ~10 months of work for a small team, or 3–5 months of aggressive AI-assisted work by one experienced developer who reviews everything. It includes a Rust parser/resolver, a deterministic layout engine, a WebGL renderer, semantic diff, an AI overlay system, a CLI and an MCP server.
- **One day *can* produce a real, runnable foundation**:
  - a monorepo with the Rust workspace, TypeScript extension, and webview;
  - the JSON-RPC sidecar handshake;
  - a tree-sitter adapter for one language (Rust or Go is a good first);
  - a graph of real nodes/edges for a small repo;
  - a deterministic layout and a WebGL canvas that renders and pans;
  - a passing test suite and a demo.
- **A focused week** can get to a usable single-language map with hover, selection, and open-source.
- **Multiple weeks** of daily agent loops can reach a credible v0.5. Treat the agent as a fast junior engineer with perfect recall of the spec and no judgment; you are the tech lead.

The rest of this document is how to maximize what the agent does per day and prevent it from producing plausible garbage.

---

## 2. What agents are good and bad at (for this project)

| Good at | Bad at |
|---|---|
| Scaffolding, configs, boilerplate | Deciding architecture trade-offs |
| Implementing a well-specified module | Knowing when the spec is wrong |
| Writing tests from acceptance criteria | Visual/UX judgment |
| Refactoring within a clear interface | Long-horizon consistency across 40 files |
| Reading a spec and following a checklist | Resisting scope drift |
| Debugging with a failing test | Performance tuning under real load |
| Generating fixtures | Understanding a 500k-LOC repo's semantics |

Implications:

- The spec must be **the agent's context**, fed in slices, not dumped all at once.
- Every task must have a **verifiable exit condition** (a test, a measurement, a screenshot).
- The agent must **not** be allowed to “improve” the architecture spontaneously. Changes to decisions go through a spec-change task with your approval.
- You review diffs. Always. An agent that runs 8 hours unsupervised on this project will produce a beautiful mess.

---

## 3. Choose the tool and model

You mentioned opencode Go or Claude Pro. Both work; they differ in ergonomics.

| Option | Strengths | Watch-outs |
|---|---|---|
| **Claude Code (Pro/Max)** | Strong long-context reasoning, good at following `AGENTS.md`/`CLAUDE.md`, terminal-native, subagents, hooks | Usage limits on Pro; long runs hit caps; best with Max |
| **opencode (+ Go/other provider)** | Model-agnostic, cheap with strong open models, good for parallel worktrees | Quality varies by model; you must pick a strong coding model; less hand-holding |
| **Codex (CLI/cloud)** | Good at isolated tasks and PRs, sandboxed | Cloud round-trips; less interactive for tight UI loops |
| **Cursor / Windsurf** | Great editor integration | Less suited to 8-hour autonomous loops |

Recommendation:

- **Planning and spec audit:** the strongest reasoning model you have access to, with the full spec in context (or the audit doc chunks).
- **Implementation loops:** a strong coding model, one task at a time, in a git worktree.
- **Parallel work:** 2–3 worktrees max (e.g., `engine`, `webview`, `extension`) with non-overlapping file ownership. More than that and merge conflicts eat the gains.

Practical limits to expect:

- A Pro plan may give you a few hours of heavy agent use per day, not 24. Plan around **3–4 focused 90-minute loops**, not a continuous 24-hour run.
- Context windows are large but not free; a 40k-word spec plus a growing codebase will exceed comfortable context. Use the file map and per-task briefs (§6) to keep each loop small.
- Agents cannot see the canvas unless you give them screenshots or a headless render harness. Build the screenshot harness early (§9).

---

## 4. Workspace layout

Create a **single git repository** (monorepo) for the product. Keep the spec *inside* it so the agent can read it, but in a folder that is clearly documentation, not code.

```
tessera/                           # the product repo
├── AGENTS.md                     # agent operating rules (short, always read)
├── CLAUDE.md                     # one-line import of AGENTS.md
├── README.md                     # product readme (not the spec)
├── STATE.md                      # current status, decisions, next task
├── TASKS.md                      # backlog with IDs and acceptance criteria
├── CREDITS.md                    # attribution (etchpad is the concept inspiration)
├── .opencode/                    # agent config + project skills
│   ├── opencode.jsonc
│   └── skills/
├── assets/brand/                 # original mark and usage notes
├── docs/
│   ├── spec/                     # the build spec (read-only for code tasks)
│   │   ├── README.md
│   │   ├── 01-product-and-ux.md
│   │   ├── …
│   │   ├── 09-design-system.md
│   │   └── 10-agent-build-playbook.md
│   ├── adr/                      # architecture decision records
│   ├── prompts/                  # reusable task briefs
│   ├── design/                   # tokens, icons, screenshot pointers
│   └── notes/                    # working notes and migration records
├── packages/
│   ├── extension/                # VS Code extension (TypeScript)
│   │   ├── package.json
│   │   ├── src/
│   │   └── test/
│   ├── webview/                  # React + PixiJS canvas
│   │   ├── package.json
│   │   └── src/
│   ├── protocol/                 # generated TS types from Rust
│   └── design/                   # tokens.json → css/ts
├── crates/
│   ├── tess-daemon/              # binary: tessera-engine (JSON-RPC server)
│   ├── tess-workspace/
│   ├── tess-parse/
│   ├── tess-lang-rust/
│   ├── tess-lang-go/
│   ├── tess-lang-java/
│   ├── tess-lang-typescript/
│   ├── tess-lang-python/
│   ├── tess-resolve/
│   ├── tess-graph/
│   ├── tess-layout/
│   ├── tess-diff/
│   ├── tess-store/
│   ├── tess-protocol/
│   ├── tess-cli/
│   └── tess-mcp/
├── fixtures/                     # small repos for tests
├── scripts/                      # dev, screenshot, benchmark
├── Cargo.toml                    # workspace
├── pnpm-workspace.yaml
└── .github/workflows/ci.yml
```

Rules:

- **Spec is read-only for implementation tasks.** Only a dedicated "spec change" task may edit `docs/spec/`, and it must be reviewed.
- **One owner per directory per loop.** The engine agent does not edit `packages/webview`; the webview agent does not edit `crates/`.
- `AGENTS.md` is short (< 200 lines) and points to the spec; do not duplicate the spec in it.
- `STATE.md` is the agent's working memory across sessions.

The spec already lives in `docs/spec/` in this repository. Do not split it into a submodule; the agent needs it in the same checkout. Code directories (`crates/`, `packages/`, `fixtures/`, `scripts/`) are created in milestone M1, not in the docs-only initial commit.

---

## 5. The operating files

Four files make the difference between a productive agent and a confused one. Templates are in [templates/](templates/).

### 5.1 `AGENTS.md` (always loaded)

Contents:

- One-paragraph product summary.
- The ground-truth invariant (derived map, AI layered).
- The repo map (where things live).
- The build/test/lint commands.
- **Hard rules**: no new dependencies without asking; no editing `docs/spec/` unless the task says so; no changing `Cargo.toml` workspace members; no touching files outside your task's `scope`; always run tests; always update `STATE.md`; one task per commit.
- **Definition of done** (link to spec §07.13).
- Where to find the spec sections by topic.

### 5.2 `STATE.md` (the agent's memory)

Keep it current; it is the handoff between sessions and between agents.

```markdown
# State

## Current milestone
M1 — sidecar handshake + Rust graph for fixtures/rust-small

## Done
- [x] Monorepo scaffold, CI, pnpm + cargo workspaces
- [x] JSON-RPC framing + initialize/health
- [x] tree-sitter-rust parses items into nodes

## In progress
- [ ] Edge extraction for calls/references in tess-lang-rust (TASK-014)

## Known issues
- Method calls bind to `calls_dynamic`; see TASK-016.

## Decisions
- Protocol v1 frozen; see docs/adr/0002-protocol.md.
- Layout is not started; renderer uses a grid placeholder.

## Next 3 tasks
- TASK-014, TASK-015, TASK-017

## How to run
- `cargo test -p tess-lang-rust`
- `pnpm -C packages/webview dev`
```

### 5.3 `TASKS.md` (the backlog)

Each task is small enough for one loop (≤ 2 hours of agent work) and has:

```markdown
### TASK-014 — Rust call/reference edges
- Scope: crates/tess-lang-rust/**, crates/tess-graph/src/edge.rs
- Spec: 03 §5.1, 03 §3.3
- Do: emit `calls` and `references` edges with evidence ranges; bind `foo()` to local fns; leave cross-crate as unresolved.
- Tests: fixtures/rust-small golden edges; add 5 cases (method call, assoc fn, macro, use, re-export).
- Done when: `cargo test -p tess-lang-rust` passes; golden diff shows expected edges; STATE.md updated.
- Do not: touch layout, renderer, or protocol.
```

### 5.4 `docs/prompts/*.md` (reusable briefs)

Keep the long instructions out of chat. The audit, implement and review prompts are given in §7.

---

## 6. Context strategy (the thing that makes or breaks a day)

A 40k-word spec does not fit comfortably alongside a growing codebase. Feed the agent in slices:

1. **Always loaded:** `AGENTS.md`, `STATE.md`, the current task, and the file it touches.
2. **On demand:** the 1–3 spec sections named in the task. The agent should `read` them, not be pasted the whole spec.
3. **Never:** the entire spec plus the entire codebase in one prompt. It will lose the middle.

Make the spec navigable:

- Keep the section numbering stable (it is).
- Add a one-line index at the top of each doc (already present via headings).
- Put a `docs/spec/INDEX.md` that maps topics to files and sections:

```markdown
| Topic | Where |
|---|---|
| Node kinds, IDs | 03 §2, §4 |
| Rust adapter | 03 §5.1 |
| Go adapter | 03 §5.5 |
| Java adapter | 03 §5.4 |
| Layout algorithm | 04 §3 |
| Scene payload | 04 §6 |
| Diff classification | 05 §3 |
| Explain schema | 05 §6 |
| Protocol methods | 06 §10 |
| Design tokens | 09 §3 |
| Acceptance tests | 07 §12 |
```

Per-loop brief template:

```markdown
You are working in /path/to/tessera.
Read: AGENTS.md, STATE.md, TASKS.md (TASK-014), docs/spec/03-semantic-model.md §5.1 and §3.3.
Scope: crates/tess-lang-rust/**, crates/tess-graph/src/edge.rs.
Goal: <one sentence>.
Constraints: <verbatim from task>.
Verify: <commands>.
When done: run tests, update STATE.md, commit with "TASK-014: …".
Do not: <explicit exclusions>.
```

---

## 7. The three prompts that matter

### 7.1 Spec audit prompt (run once, before building)

Goal: have the agent treat the spec as a code review and produce a gap list, *then* apply approved edits.

```markdown
You are a principal engineer reviewing a build specification before implementation.

Read every file in docs/spec/ in order. Then produce an audit with four sections:

1. CONTRADICTIONS — places where two documents disagree (quote both, with file:line).
2. GAPS — decisions a competent engineer would need that the spec does not make
   (be specific: "what happens when X and Y"; not "more detail needed").
3. RISKS — the five assumptions most likely to be wrong, with a cheap test for each.
4. IMPROVEMENTS — concrete changes that reduce build risk or ambiguity.

Rules:
- Do not rewrite the spec yet.
- Cite file and section for every point.
- Rank each item P0 (blocks the build), P1 (blocks a phase), P2 (nice to have).
- For each GAP, propose a default decision and the document/section to edit.

Output a single markdown file at docs/spec/AUDIT.md. Then stop and wait for approval.
```

Then, in a second session:

```markdown
Apply the approved items from docs/spec/AUDIT.md to the spec.
For each item:
- Make the smallest edit that resolves it.
- Update cross-references and the document map if needed.
- If it changes an estimate, update 07 §1 and STATE.md.
- Do not invent new features; resolve ambiguity with a defensible default.
Keep a changelog at the top of AUDIT.md: item → file → one-line change.
Commit as "spec: apply audit items P0/P1".
```

Why this order: an agent allowed to both audit and rewrite in one pass will “fix” things by deleting nuance. Separate diagnosis from treatment.

### 7.2 Implementation loop prompt (run many times)

```markdown
Work on exactly one task: TASK-<id> from TASKS.md.

Read: AGENTS.md, STATE.md, the task, and the spec sections the task names.
Inspect the relevant files before editing.

Process:
1. Restate the task in one sentence and list the files you will touch.
2. Write or update the failing test first when the task has a test.
3. Implement the smallest change that passes.
4. Run: <build>, <test>, <lint>.
5. If a test unrelated to your task fails, stop and report it; do not "fix" it.
6. Update STATE.md (done / in progress / issues / next).
7. Commit: "TASK-<id>: <summary>".

Constraints:
- Stay inside the task's scope. If you must leave it, stop and explain why.
- Do not add dependencies, change architecture, or edit docs/spec/.
- Do not reformat unrelated files.
- If the task is ambiguous, ask one clarifying question instead of guessing.
```

### 7.3 Review prompt (run after each loop or in a fresh worktree)

```markdown
Review the last commit against the task and the spec.

Check:
- Does it implement the task's "Done when" exactly?
- Are there tests for the happy path and one failure?
- Does it violate any hard rule in AGENTS.md?
- Does it change public protocol/types without updating packages/protocol?
- Any obvious performance trap (O(n^2) over files, full re-parse on edit)?
- Any path traversal, shell interpolation, or unvalidated input?

Output: APPROVE, or a numbered list of must-fix items with file:line.
Do not edit code in this pass.
```

---

## 8. A realistic one-day plan (solo, one agent)

Assume 6–8 productive hours, one strong model, and that you already have the spec. Each block is a loop with a checkpoint.

| Time | Block | Output | Gate |
|---|---|---|---|
| 0:00–0:45 | Repo + spec intake | `git init`, monorepo scaffold, spec copied to `docs/spec/`, `AGENTS.md`, `STATE.md`, `TASKS.md` | `cargo test` and `pnpm build` run on empty scaffolds |
| 0:45–1:45 | Spec audit | `AUDIT.md` with P0/P1 gaps and defaults | You read it, approve 5–10 items |
| 1:45–2:15 | Apply audit | Spec edits + changelog | Cross-references resolve |
| 2:15–3:30 | Spike 1: sidecar | Rust binary + JSON-RPC `initialize`/`health`; extension spawns it; status bar shows ready | Round-trip test in CI |
| 3:30–4:45 | Spike 2: parse | tree-sitter-rust adapter emits nodes for `fixtures/rust-small`; golden test | Node count/kind test passes |
| 4:45–6:00 | Spike 3: edges + layout | calls/references edges; deterministic grid/force layout; positions stable across two runs | Layout hash test |
| 6:00–7:00 | Spike 4: render | Webview renders blocks + wires from a scene payload; pan/zoom; hover card | Screenshot at 10k nodes, ≥ 30 fps |
| 7:00–7:45 | Polish + demo | README, `STATE.md`, demo script, screen recording | You can run it from a clean clone |
| 7:45–8:00 | Handoff | Next-day task list with estimates | `TASKS.md` prioritized |

What you will **not** have after one day: multi-language, semantic diff, AI, MCP, CLI, themes/a11y polish, packaging. That is expected. Do not let the agent claim otherwise.

A more realistic outcome for a first day with a mid-tier model: blocks 1–3 done well, spike 4 partial, and a clear path. That is still a good day.

---

## 9. Verification harness (build this first)

Agents cannot judge a UI from code. Give them eyes:

- **`scripts/screenshot.ts`** — launches the webview bundle in a headless browser with a fixture scene, captures light/dark/HC at 1280×800 and 480×800.
- **`scripts/bench.ts`** — generates a synthetic scene (10k/50k/100k nodes), measures frame time and scene build.
- **`scripts/golden.ts`** — dumps the graph for a fixture to sorted JSON for diffing.
- **`scripts/e2e.ts`** — runs the extension host against a temp workspace (`@vscode/test-cli`).
- **`cargo bench`** for layout and graph queries.

Put the commands in `AGENTS.md`. A task that changes rendering must attach a screenshot; a task that changes layout must attach a hash and a timing.

---

## 10. Parallel agents and worktrees

If you have the budget, run 2–3 agents in separate worktrees with **disjoint ownership**:

| Track | Owns | Depends on |
|---|---|---|
| Engine | `crates/**` | — |
| Webview | `packages/webview/**`, `packages/design/**` | protocol types |
| Extension | `packages/extension/**` | protocol types |

Rules:

- Freeze `tess-protocol` early; both sides code against it. Changes go through one owner.
- Integrate daily: merge `main` into each worktree, run the full CI.
- Do not let two agents edit the same crate or the same React component.
- Use a shared `STATE.md` only on `main`; each worktree has its own `STATE.<track>.md` to avoid merge noise.
- One agent should not review its own work; use a fresh session or a second model.

If you are solo with one subscription, skip parallelism. Context switching costs more than it saves.

### 10.1 Adding a node or edge kind

A new kind is never a one-line change. Do all six, in one commit, or the map and the model disagree:

1. **Model** — add the row to `03 §2.1` (or `§3.1`) and to the `NodeKind` / `EdgeKind` literal union in the same section.
2. **Design** — add the hue, glyph, border and default visibility to `09 §4.1` and the `nodeKindStyle` map in `09 §10`.
3. **Default visibility** — say whether the edge is on by default at each LOD (`03 §3.1`, the rendered-kinds list).
4. **Adapter** — emit it from at least one language adapter, with a range and evidence.
5. **Golden fixture** — add the smallest repo that produces it and update the expected node/edge set.
6. **Index** — run `node scripts/gen-index.mjs` if a heading changed; a stale `INDEX.md` fails CI.

A kind with no adapter is dead vocabulary; a kind with no design row is a compile error; a kind with no fixture is untested.

---

## 11. Guardrails and failure modes

| Failure | Symptom | Fix |
|---|---|---|
| Spec drift | Agent “simplifies” a decision it finds hard | Hard rule: spec edits only via audit task; review diffs |
| Hallucinated APIs | Code calls a VS Code/Rust API that does not exist | Type-check + tests in CI; pin versions; “verify against docs” rule |
| Big-bang commit | One commit touches 40 files | One task per commit; reject diffs over ~400 lines without a plan |
| Test theater | Tests assert nothing or mock the thing under test | Review tests; require one real failure case; golden fixtures |
| Performance cliff | O(n²) over all files on each save | Bench gate per phase; profile before merging layout/index code |
| Silent scope creep | Adds a language or feature not in the task | Task scope + “do not” list; weekly scope review |
| Lost state | Next session starts from scratch | `STATE.md` updated every loop; read it first |
| Broken main | Agent commits red tests | CI required; never commit with failing unrelated tests |
| UI slop | Default widgets, rainbow edges | Design system + screenshot review against 09 |
| Unsafe code | Shell interpolation, path traversal | Security checklist in review prompt; tests for traversal |

Stop conditions for a loop: tests fail for reasons outside the task; the agent wants to change architecture; the diff exceeds the scope; you cannot explain the change. Stop, reset to last green commit, and re-brief.

---

## 12. What “done” looks like at each horizon

| Horizon | Realistic deliverable |
|---|---|
| 1 day | Runnable monorepo, sidecar handshake, one-language graph, deterministic layout, first canvas |
| 3 days | Hover, selection, open-source, breadcrumb, LOD switch, 2 languages, 10k-node scene at 60 fps |
| 1 week | All six adapters at syntactic precision, incremental index, Trace panel, diff for working tree |
| 2–3 weeks | Commit/PR diff, AI explain with citations, overlay storage, CLI, basic MCP |
| 4–6 weeks | Walkthrough, diff narrative, agent dispatch, accessibility, packaging, performance to budget |
| 2–4 months | Hardened v1 on real repos, all acceptance tests, docs, marketplace release |

These assume a strong model, daily review, and no major rework. Add 50–100% for a first-time Rust/graphics build.

---

## 13. Copy-paste kickoff sequence

```bash
# 1. Enter the repo (already initialized, spec in place)
cd tessera

# 2. Scaffold code workspaces (not created in the docs-only initial commit)
cargo new --bin crates/tess-daemon
cargo new --lib crates/tess-graph
pnpm init
# … add packages/extension, packages/webview, etc.

# 3. Operating files already exist at the root
#    AGENTS.md, STATE.md, TASKS.md, docs/prompts/
#    Templates remain in docs/spec/templates/ for reference.

# 4. First code commit
git add -A && git commit -m "chore: scaffold code workspaces"

# 5. Start the agent
claude   # or: opencode
# paste docs/prompts/audit.md
```

Then work §8's blocks. After the audit is approved, apply it, then run implementation loops one task at a time.

---

## 14. Rules of thumb

- **The spec is the contract; the task is the unit of work.** If it is not in a task, it is not being built.
- **One loop, one verifiable outcome.** If you cannot name the test or screenshot that proves it, the task is too vague.
- **Review every diff.** Speed comes from small, correct steps, not from trust.
- **Keep the build green.** A red main from an agent costs more than the task saved.
- **Measure early.** The renderer and layout are the two places where “it works on 500 nodes” hides a 50× problem.
- **Design is not optional.** The difference between a demo and a product is the design system in 09, applied consistently.
- **You are the tech lead.** The agent writes code; you own decisions, quality and scope.

---

## 15. If you only do five things today

1. `git init`, copy the spec to `docs/spec/`, add `AGENTS.md`/`STATE.md`/`TASKS.md`.
2. Run the audit prompt; approve only P0/P1 items; apply them.
3. Build the sidecar handshake and prove it with a test.
4. Parse one language into nodes and edges for a small fixture.
5. Render those nodes and wires in a webview, take a screenshot, measure frame time.

That is a real foundation. Everything else is iteration.
