# TASKS

One task per loop. Each task must be verifiable and stay inside its scope. IDs are stable.

Status: `TODO` · `DOING` · `BLOCKED` · `DONE`.

---

## M0 — Specification and structure

### TASK-001 — Spec audit · TODO
- Scope: `docs/spec/AUDIT.md` only
- Spec: all of `docs/spec/`
- Do: load the `spec-audit` skill (or `docs/prompts/audit.md`). Read every spec document in order. Produce a ranked audit: contradictions, gaps, risks, improvements. Cite `file:line`. Propose a default decision for each gap.
- Tests: none (document review).
- Done when: `docs/spec/AUDIT.md` exists, every item is ranked P0/P1/P2, and the human has reviewed it.
- Do not: edit the spec in this task.

### TASK-002 — Apply the audit · TODO
- Scope: `docs/spec/**`, `docs/notes/**`, `TASKS.md`, `STATE.md`
- Spec: `docs/spec/AUDIT.md`
- Do: load the `spec-change` skill. Apply **all 48 items** in nine commits, in this order:
  1. `C1, I2` — one LOD table, one numeric source
  2. `C2, C3, C14, C15, C16, C19` — type shapes, before the index describes them
  3. `G2, I1` — the type index
  4. `G1` — the webview protocol
  5. `C9, C10, I9, C19-naming` — one rename sweep
  6. `C20, I4, C18, I3, C11` — doc hygiene; ledger before deleting decided rows
  7. `C5, C6, C7, C8` — chrome placement, motion, token prefix
  8. `C4, C12, C13, C17, G3, G4, G5, G6`
  9. `G7, G10, I6, I7, I8, I10, I11, I12, I13`
  Each commit: `spec: apply audit <ids> (<topic>)`. Add the changelog table at the top of `AUDIT.md` (`Item | Status | Where | One-line change`, with a reason for every non-applied row). Mark `R1–R5` as converted to `TASK-017…021`, not applied.
- Tests: `INDEX.md` regenerated from headings; internal links resolve; the audit's cross-reference greps find no surviving contradiction.
- Done when: every item is applied, rejected-with-reason, or converted; the changelog covers all 48; each batch is a separate reviewable commit.
- Do not: renumber sections; annotate a contradiction instead of deleting it; decide the eight product questions in `AUDIT.md` §"How to apply" without asking.

### TASK-017 — Spike: 50k visible nodes at 60 fps · TODO
- Scope: `fixtures/`, `scripts/bench.ts`, `docs/notes/research/**`
- Spec: 04 §12, 07 §R1
- Do: generate a synthetic 50k-node scene, render it in a webview on integrated graphics, measure frame time. Falsifying test: a frame-time budget that fails.
- Done when: `docs/notes/research/<date>-render-budget.md` states the measured number and the pass/fail against 04 §12.
- Do not: build the real renderer; a throwaway harness is the point.

### TASK-018 — Spike: tree-sitter graph quality · TODO
- Scope: `fixtures/rust-small/**`, `docs/notes/research/**`
- Spec: 03 §5.1, 07 §R2
- Do: parse one small real crate with tree-sitter only, and judge whether the resulting graph is worth looking at. Falsifying test: a fixture where the answer is "no".
- Done when: the note states how many edges resolve without an LSP, and whether that clear the 03 §7 threshold.
- Do not: add heuristic edges to make the graph look better.

### TASK-019 — Spike: cross-OS layout determinism · TODO
- Scope: `crates/tess-layout/**`, `docs/notes/research/**`
- Spec: 04 §4.2, 07 §R3
- Do: run the same fixture on two OSes and compare coordinates under the `|Δ| ≤ 0.5` rule from `C17`.
- Done when: the note reports identical hashes or the exact divergence.
- Do not: loosen the determinism claim to make the test pass.

### TASK-020 — Spike: Java and Go without build tools · TODO
- Scope: `fixtures/java-multimodule/**`, `fixtures/go-service/**`, `docs/notes/research/**`
- Spec: 03 §5.4, §5.5, 07 §R4
- Do: prove that `pom.xml`/`settings.gradle` and `go.mod`/`go.work` can be read statically into the module graph the spec describes.
- Done when: the note lists what is unreachable without invoking Maven, Gradle or `go`.
- Do not: run a build tool.

### TASK-021 — Spike: incremental layout stability · TODO
- Scope: `crates/tess-layout/**`, `docs/notes/research/**`
- Spec: 04 §4.3, 07 §R5
- Do: measure how many positions move after a realistic edit in a mid-size fixture. Falsifying test: pinning rate below the 95% claim.
- Done when: the note reports the measured rate and the edit shapes tested.
- Do not: redefine "stable" after seeing the number.

---

## M1 — Foundation (docs → runnable)

### TASK-003 — Monorepo scaffold + CI · TODO
- Scope: root configs, `Cargo.toml`, `pnpm-workspace.yaml`, `.github/workflows/ci.yml`
- Spec: 02 §7, 07 §4
- Do: create the Rust workspace with the crates in 02 §3.2; create the pnpm workspace with `packages/extension`, `packages/webview`, `packages/protocol`, `packages/design`; add CI for build/test/lint on Linux.
- Tests: `cargo test --workspace`, `pnpm -r build`.
- Done when: both commands pass locally and in CI on an empty scaffold.
- Do not: implement features.

### TASK-004 — Protocol framing + handshake · TODO
- Scope: `crates/tess-protocol/**`, `crates/tess-engine/**`, `packages/extension/src/engine/**`
- Spec: 06 §8, §9, §10
- Do: LSP-style `Content-Length` framing; `initialize`, `initialized`, `health`, `shutdown`; extension spawns the engine and shows status.
- Tests: round-trip parse; unknown method → `-32601`; request before init → `-32002`; integration test spawns the engine.
- Done when: the integration test initializes, calls `health`, and shuts down cleanly.
- Do not: add graph methods yet.

### TASK-005 — Rust fixture + node extraction · TODO
- Scope: `fixtures/rust-small/**`, `crates/tess-lang-rust/**`, `crates/tess-graph/**`
- Spec: 03 §2, §4, §5.1
- Do: parse a small Rust crate into `file`, `module`, `struct`, `trait`, `enum`, `function`, `method`, `field` nodes with ranges and stable UIDs.
- Tests: golden node set for the fixture.
- Done when: `cargo test -p tess-lang-rust` passes.
- Do not: emit edges or layout.

### TASK-006 — Rust edges · TODO
- Scope: `crates/tess-lang-rust/**`, `crates/tess-graph/src/edge.rs`
- Spec: 03 §3.3, §5.1
- Do: emit `calls`, `references`, `imports`, `implements` with evidence ranges; bind local fns/methods; unresolved stays unbound.
- Tests: five cases (method call, assoc fn, macro, use, re-export).
- Done when: golden edges pass; no heuristic edge is marked `exact`.
- Do not: touch layout or renderer.

### TASK-007 — Deterministic layout · TODO
- Scope: `crates/tess-layout/**`
- Spec: 04 §3, §4
- Do: multilevel layout from containment; seeded; same input → same hash; persisted positions.
- Tests: two runs produce identical hash; editing one node keeps ≥ 95% positions.
- Done when: hash and stability tests pass.
- Do not: add animation or camera code.

### TASK-008 — Scene payload + webview render · TODO
- Scope: `packages/protocol/**`, `packages/webview/**`, `packages/design/**`
- Spec: 04 §6, §7; 09 §3, §5
- Do: generate `layout/scene`; render blocks, containers, wires, labels at Module LOD; pan/zoom; theme tokens.
- Tests: screenshots at 1280×800 light/dark/HC; 10k-node frame ≥ 30 fps.
- Done when: `scripts/screenshot.ts` produces images and `scripts/bench.ts` reports a number.
- Do not: build hover/trace/diff yet.

### TASK-009 — Hover + selection · TODO
- Scope: `packages/webview/**`
- Spec: 01 §5; 09 §5.6, §6.3
- Do: hover card; selection ring; focus mode; open source on double-click; keyboard equivalents.
- Tests: interaction test + screenshot.
- Done when: pointer and keyboard paths both work; no pointer trap.
- Do not: add AI or diff.

---

## M2 — Languages and inspection

### TASK-010 — Java adapter: Maven/Gradle modules · TODO
- Scope: `crates/tess-lang-java/**`, `fixtures/java-multimodule/**`
- Spec: 03 §5.4
- Do: parse `pom.xml`/Gradle settings; model build modules and Java packages; source roots; module dependency edges.
- Tests: golden package/module graph.
- Done when: the fixture produces the expected modules and dependencies without running a build.
- Do not: execute Maven/Gradle or invent generated members.

### TASK-011 — Java declarations · TODO
- Scope: `crates/tess-lang-java/**`
- Spec: 03 §5.4
- Do: classes, records, interfaces, annotations, enums, methods, constructors, fields, overloads, sealed `permits`.
- Tests: golden node/edge sets for records, sealed types, overloads, annotations.
- Done when: the Java golden graph passes.
- Do not: add Kotlin/Scala.

### TASK-012 — Go adapter: modules/packages · TODO
- Scope: `crates/tess-lang-go/**`, `fixtures/go-service/**`
- Spec: 03 §5.5
- Do: `go.mod`/`go.work`; package namespaces; import resolution; `internal/` boundary; vendor boundary.
- Tests: golden package/import graph.
- Done when: the fixture resolves local packages and flags `internal/` correctly.
- Do not: run `go mod download`, `go build`, `go generate`, or `go test`.

### TASK-013 — Go declarations/interfaces · TODO
- Scope: `crates/tess-lang-go/**`
- Spec: 03 §5.5
- Do: structs, interfaces, methods (value/pointer), embedding `composes`, method-set `implements`, constants, generics, tests.
- Tests: golden node/edge sets for embedding, method sets, pointer/value receivers, build tags.
- Done when: the Go golden graph passes.
- Do not: fabricate interface implementations that are not covered by the method set.

### TASK-014 — Cross-language fixture · TODO
- Scope: `fixtures/mixed/**`, `fixtures/jvm-go-mixed/**`
- Spec: 03 §5.6, 03 §11
- Do: a mixed Rust/TS/Python/Java/Go fixture with language islands, generated protobuf, and an HTTP boundary. Assert no false cross-language wires.
- Tests: golden graph with islands and boundaries.
- Done when: the fixture passes and the map shows islands, not guessed calls.
- Do not: add FFI heuristics in v1.

### TASK-015 — Trace / Interaction panel · TODO
- Scope: `packages/webview/**`, `packages/extension/**`
- Spec: 01 §7; 09 §6.5
- Do: callers/callees/references/implementations/tests; part usage; cycle controls; filters; map sync.
- Tests: fixture with 20 caller cases; counts match engine queries.
- Done when: a caller shows exactly which fields/arguments it uses.
- Do not: add diff or AI.

### TASK-016 — Isolate + canvas tabs + camera history · TODO
- Scope: `packages/webview/**`, `packages/extension/**`, `crates/tess-layout/**`
- Spec: 01 §8; 04 §10
- Do: isolate selection into a new canvas with boundary stubs; multiple tabs; back/forward camera + selection history; restore on reopen.
- Tests: isolate/open/close restores exact camera and selection.
- Done when: the state-restore test passes.
- Do not: change the base layout on isolate.

---

## M3+ — Diff, AI, agents, hardening

See `docs/spec/07-roadmap-and-acceptance.md` §5–§9. Tasks will be added after the initial milestones land:

- Incremental indexing + watchers.
- Working-tree/commit/range diff.
- PR diff + GitHub auth.
- Diff sidebar, before/after panes, ghosts.
- AI provider abstraction + context packs.
- Explain overlay + citation validation.
- Walkthrough player.
- Diff narrative.
- CLI + MCP + LM tools + `@tessera` chat.
- Agent dispatch + live diff.
- Accessibility, performance, packaging, release gates.

---

## Task template

```markdown
### TASK-XXX — <title> · TODO
- Scope: <paths>
- Spec: <doc §section>
- Do: <one paragraph, concrete>
- Tests: <what proves it>
- Done when: <command/screenshot/metric>
- Do not: <explicit exclusions>
```
