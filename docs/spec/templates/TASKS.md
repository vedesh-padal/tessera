# TASKS

One task per loop. Each task must be verifiable and stay inside its scope. IDs are stable.

Status: `TODO` · `DOING` · `BLOCKED` · `DONE`.

---

## Day-1 starter backlog

### TASK-001 — Monorepo scaffold + CI · TODO
- Scope: root configs, `Cargo.toml`, `pnpm-workspace.yaml`, `.github/workflows/ci.yml`
- Spec: 02 §7, 07 §4
- Do: Rust workspace with empty crates; pnpm workspace with `extension`, `webview`, `protocol`, `design`; CI runs build/test/lint on Linux.
- Done when: `cargo test --workspace` and `pnpm -r build` pass locally and in CI.
- Do not: implement features.

### TASK-002 — Protocol framing + handshake · TODO
- Scope: `crates/etch-protocol/**`, `crates/etch-engine/**`, `packages/extension/src/engine/**`
- Spec: 06 §8, §9, §10
- Do: LSP-style `Content-Length` framing; `initialize`, `initialized`, `health`, `shutdown`; extension spawns the binary and shows status.
- Tests: round-trip parse; unknown method → `-32601`; request before init → `-32002`.
- Done when: integration test spawns the engine, initializes, calls `health`, shuts down.
- Do not: add graph methods yet.

### TASK-003 — Spec audit · TODO
- Scope: `docs/spec/AUDIT.md` only
- Spec: all
- Do: run `docs/prompts/audit.md`; produce ranked P0/P1 gaps with defaults.
- Done when: `AUDIT.md` exists and is reviewed by the human.
- Do not: edit the spec in this task.

### TASK-004 — Rust fixture + node extraction · TODO
- Scope: `fixtures/rust-small/**`, `crates/etch-lang-rust/**`, `crates/etch-graph/**`
- Spec: 03 §2, §4, §5.1
- Do: parse a small Rust crate into `file`, `module`, `struct`, `trait`, `enum`, `function`, `method`, `field` nodes with ranges and stable UIDs.
- Tests: golden node set for the fixture.
- Done when: `cargo test -p etch-lang-rust` passes.
- Do not: emit edges or layout.

### TASK-005 — Edges for Rust · TODO
- Scope: `crates/etch-lang-rust/**`, `crates/etch-graph/src/edge.rs`
- Spec: 03 §3.3, §5.1
- Do: emit `calls`, `references`, `imports`, `implements` with evidence ranges; bind local fns/methods; unresolved stays unbound.
- Tests: 5 cases (method call, assoc fn, macro, use, re-export).
- Done when: golden edges pass; no heuristic edge is marked `exact`.
- Do not: touch layout or renderer.

### TASK-006 — Deterministic layout · TODO
- Scope: `crates/etch-layout/**`
- Spec: 04 §3, §4
- Do: multilevel layout from containment; seeded; same input → same hash; persisted positions.
- Tests: two runs produce identical hash; editing one node keeps ≥ 95% positions.
- Done when: hash test and stability test pass.
- Do not: add animation or camera code.

### TASK-007 — Scene payload + webview render · TODO
- Scope: `packages/protocol/**`, `packages/webview/**`
- Spec: 04 §6, §7; 09 §5
- Do: generate `layout/scene`; render blocks, containers, wires, labels at Module LOD; pan/zoom.
- Tests: screenshot at 1280×800 light/dark; 10k-node frame ≥ 30 fps.
- Done when: `scripts/screenshot.ts` produces images and `scripts/bench.ts` reports a number.
- Do not: build hover/trace/diff yet.

### TASK-008 — Hover + selection · TODO
- Scope: `packages/webview/**`
- Spec: 01 §5, 09 §5.6, 09 §6.3
- Do: hover card; selection ring; focus mode; open source on double-click.
- Tests: interaction test + screenshot.
- Done when: keyboard and pointer paths both work; no pointer trap.
- Do not: add AI or diff.

---

## Phase 1 backlog (sketch)

### TASK-020 — Java adapter: Maven/Gradle modules · TODO
- Scope: `crates/etch-lang-java/**`, `fixtures/java-multimodule/**`
- Spec: 03 §5.4
- Do: parse `pom.xml`/Gradle settings; model build modules and Java packages; source roots; module dependency edges.

### TASK-021 — Java declarations · TODO
- Scope: `crates/etch-lang-java/**`
- Spec: 03 §5.4
- Do: classes, records, interfaces, annotations, enums, methods, constructors, fields, overloads, sealed `permits`.

### TASK-022 — Go adapter: modules/packages · TODO
- Scope: `crates/etch-lang-go/**`, `fixtures/go-service/**`
- Spec: 03 §5.5
- Do: `go.mod`/`go.work`; package namespaces; import resolution; `internal/` boundary.

### TASK-023 — Go declarations/interfaces · TODO
- Scope: `crates/etch-lang-go/**`
- Spec: 03 §5.5
- Do: structs, interfaces, methods (value/pointer), embedding `composes`, method-set `implements`, constants, generics, tests.

### TASK-024 — Go/Java golden graphs · TODO
- Scope: `fixtures/java-multimodule/**`, `fixtures/go-service/**`, tests
- Spec: 03 §11
- Do: expected node/edge sets; resolution cases; no false cross-language edges.

---

## Phase 2+ (see spec 07)

- Incremental indexing + watchers
- Trace/Interaction panel
- Isolate + canvas tabs + camera history
- Diff snapshots + matching
- Git/PR diffs
- AI provider abstraction + context packs
- Explain/walkthrough overlays + citation validation
- CLI + MCP + LM tools
- Agent dispatch + live diff
- Accessibility + performance + packaging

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
