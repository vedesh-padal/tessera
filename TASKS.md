# TASKS

One task per loop. Each task must be verifiable and stay inside its scope. IDs are stable.

Status: `TODO` · `DOING` · `BLOCKED` · `DONE`.

---

## M0 — Specification and structure

### TASK-001 — Spec audit · DONE
- Scope: `docs/spec/AUDIT.md` only
- Spec: all of `docs/spec/`
- Do: load the `spec-audit` skill (or `docs/prompts/audit.md`). Read every spec document in order. Produce a ranked audit: contradictions, gaps, risks, improvements. Cite `file:line`. Propose a default decision for each gap.
- Tests: none (document review).
- Done when: `docs/spec/AUDIT.md` exists, every item is ranked P0/P1/P2, and the human has reviewed it.
- Do not: edit the spec in this task.

### TASK-002 — Apply the audit · DONE
- Scope: `docs/spec/**`, `docs/adr/**`, `docs/notes/**`, `scripts/gen-index.mjs`, `TASKS.md`, `STATE.md`
- Spec: `docs/spec/AUDIT.md`
- Do: load the `spec-change` skill.
  **Step 0 — the decision gate.** Before editing anything, list these eight items with the audit's proposed default and stop for a yes/no. Do not decide them:
  1. `C13` — index on startup? Default: add `onStartupFinished` to the manifest.
  2. `C4` — diff panes? Default: virtual documents in the built-in diff editor; the in-map ghost overlay stays the only webview-side diff surface.
  3. `G5` — second window? Default: delete the coordination file; the second window runs `--read-only` and re-indexes in memory.
  4. `G8` — telemetry? Default: three events (`index`, `render`, `failure`) with a property allowlist and a "show what would be sent" command. Proposed alternative: ship zero telemetry in v1.
  5. `G9` — localization? Default: English-only, but externalize every user-visible string from day one.
  6. `C16` — AI off? Default: add `none` to the provider union; Explain disabled, cached overlays readable.
  7. `C18` — schedule? Default: 3 weeks for Phase 0, 41 weeks total.
  8. `G3` — daemon transport? Default: Unix socket / Windows named pipe at `<workspaceStorage>/tessera/daemon.sock`, mode `0600`, same JSON-RPC framing, per-workspace token.
  **Then apply all 48 items in nine commits, in this order:**
  1. `C1, I2` — one LOD table, one numeric source
  2. `C2, C3, C14, C15, C16, C19` — type shapes, before the index describes them
  3. `G2, I1` — the type index
  4. `G1` — the webview protocol
  5. `C9, C10, I9` — one rename sweep
  6. `C20, I4, C18, I3, C11` — doc hygiene; ledger before deleting decided rows; `scripts/gen-index.mjs` regenerates `INDEX.md`
  7. `C5, C6, C7, C8, I5` — chrome placement, motion, token prefix, token parity test
  8. `C4, C12, C13, C17, G3, G4, G5, G6`
  9. `G7, G8, G9, G10, I6, I7, I8, I10, I11, I12, I13`
  Each commit: `spec: apply audit <ids> (<topic>)`. Add the changelog table at the top of `AUDIT.md` (`Item | Status | Where | One-line change`, with a reason for every non-applied row). Mark `R1–R5` as converted to `TASK-017…022`, not applied.
- Tests: `node scripts/gen-index.mjs` reproduces `INDEX.md` with no diff; internal links resolve; the audit's cross-reference greps find no surviving contradiction.
- Done when: each of the 48 items is applied, or listed as rejected/converted with a reason; the changelog covers all 48; each batch is its own reviewable commit.
- Do not: renumber sections; annotate a contradiction instead of deleting it; decide any Step 0 item yourself; add dependencies.

---

## M1 — Foundation (docs → runnable)

### TASK-003 — Monorepo scaffold + CI · DONE
- Scope: root configs, `Cargo.toml`, `rust-toolchain.toml`, `pnpm-workspace.yaml`, `package.json`, `.github/workflows/ci.yml`, `.gitkeep` in the empty dirs
- Spec: 02 §7, §7.1; 07 §4
- Do: create the Cargo workspace with the 18 crates in 02 §7 (`tess-core` … `tess-mcp`); every crate is an empty lib except `tess-daemon` and `tess-cli`, which are bins. Create the pnpm workspace with the five packages in 02 §7: `extension`, `webview`, `design`, `protocol`, `test-harness`. Add tracked-empty `grammars/`, `fixtures/`. Pin the toolchain in `rust-toolchain.toml` and set `packageManager` in the root `package.json`. CI runs: `cargo build`, `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, `pnpm -r build`, `node scripts/check-refs.mjs`, `node scripts/gen-index.mjs --check`. Then update the root status docs: `AGENTS.md` §Commands (the real commands, no longer "there is no build yet"), the README status line, and `STATE.md`.
- Tests: the four commands pass locally; the workflow is green on the first push.
- Done when: `cargo test --workspace`, `cargo clippy --workspace -- -D warnings` and `pnpm -r build` all pass, CI is green, and no root doc still describes the repo as pre-code or buildless (`AGENTS.md` §Commands and status line, README status).
- Do not: implement features; add dependencies the scaffold does not need; create a crate or package that 02 §7 does not list.

### TASK-004 — Protocol framing + handshake · DONE
- Scope: `crates/tess-protocol/**`, `crates/tess-daemon/**`, `packages/extension/**`
- Spec: 06 §8, §9, §10; 03 §9.4 (`InitializeParams` / `InitializeResult`)
- Do: LSP-style `Content-Length` framing over stdio; `stderr` carries logs, never protocol data. `initialize` → `initialized` → `health` → `shutdown` → `exit`, with the state machine refusing any request before `initialize`. The extension spawns `target/debug/tessera-engine`, wires stdin/stdout, and shows engine status (status bar item or output channel).
  Toolchain: this task is where `packages/extension` gets one. Add `typescript`, `@types/node`, `@types/vscode` as devDependencies, a `tsconfig.json` emitting to `dist/`, `build` = `tsc`, `test` = `node --test` over the compiled tests. No bundler, no test framework, and never a `vscode` dependency — it is provided at runtime.
  Seams: `tess-protocol`'s public framing API; `tess-daemon`'s dispatcher over a reader/writer pair; `EngineClient` over an injected transport.
- Tests: framing round-trip including a body with `\r\n` and a multi-byte character; unknown method → `-32601`; request before `initialize` → `-32002`; `shutdown` then `exit`; a Rust integration test spawns the binary via `CARGO_BIN_EXE_tessera-engine` and completes the handshake; a TS unit test drives `EngineClient` against a fake duplex, no child process.
- Done when: the integration test initializes, calls `health`, shuts down; the TS client test passes; the extension shows engine status; CI is green.
- Do not: add graph methods; build codegen; hand-write more than the envelope plus the four handshake types on the TS side. `protocolVersion` is the literal `1` on both sides and the engine refuses a mismatch — `TASK-024` replaces the hand-written TS types before `TASK-005`.

### TASK-005 — Rust fixture + node extraction · DONE
- Blocked by: `TASK-024` (generated protocol types before graph methods)
- Scope: `fixtures/rust-small/**`, `crates/tess-lang-rust/**`, `crates/tess-graph/**`, `crates/tess-core/**`
- Spec: 03 §2, §4, §5.1
- Deps: `tree-sitter`, `tree-sitter-rust` (03 §5.1), `blake3` (03 §4.1). Nothing else.
- Do: parse a small Rust crate into `file`, `module`, `struct`, `trait`, `enum`, `function`, `method`, `field` nodes with byte ranges and UIDs per 03 §4.1.
- Tests: golden node set for the fixture.
- Done when: `cargo test -p tess-lang-rust` passes.
- Do not: emit edges or layout.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49130155438>

### TASK-006 — Rust edges · DONE
- Scope: `crates/tess-core/**`, `crates/tess-lang-rust/**`, `crates/tess-graph/**`, `fixtures/rust-small/**`
- Spec: 03 §3.3, §4.2, §5.1
- Do: emit `calls`, `references`, `imports`, `re_exports` and `implements` edges with an evidence range and a confidence tier. Edge ID per 03 §4.2. The adapter's ceiling is `resolved`; `exact` is reserved for LSP/SCIP (03 §3.3). An unresolved or ambiguous target is not emitted.
- Tests: five cases (method call, assoc fn, call inside a macro, `use`, re-export); golden edges TSV sorted by from, kind, to, with confidence and evidence range, no IDs.
- Done when: golden edges pass; no syntactic or heuristic edge is marked `exact`.
- Do not: expand macros, resolve across crates, or touch layout/renderer.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49134523049>

### TASK-007 — Deterministic layout · DONE
- Blocked by: `TASK-027` (the layout tree comes from `contains` edges, 04 §3.1)
- Scope: `crates/tess-layout/**`, `Cargo.toml`
- Spec: 04 §3, §4.2–§4.5, §5
- Deps: `rand_chacha` (ChaCha8) plus the workspace `blake3`. Nothing else.
- Do: multilevel layout from the containment tree; forces per 04 §4.3–§4.5; seed = `blake3(workspaceFingerprint || canvasRootId || layoutVersion)`; fixed iteration counts; iteration in sorted order; `f64` accumulation rounded to 0.5 at the end; positions keyed by `NodeId`; a hash over positions quantized to 1 unit.
- Tests: two runs produce the identical hash; editing one node keeps ≥ 95% of positions; the result does not depend on input order.
- Done when: the hash and stability tests pass, and a repeat run is byte-identical.
- Do not: animation, camera, scene payloads, persistence, or parallelism.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49141136146>

### TASK-008 — Scene payload and `layout/scene` · DONE
- Blocked by: `TASK-007`, `TASK-023`
- Scope: `crates/tess-core/**`, `crates/tess-protocol/**`, `crates/tess-layout/**`, `crates/tess-daemon/**`, `packages/protocol/**`
- Spec: 04 §6, §7; 03 §9.2, §9.4
- Do: add `SceneRequest` and `GraphScene` to the schema and regenerate; build a scene from the graph and the layout at Module LOD (blocks, containers, wires, labels, bounds); expose `layout/scene` in the daemon; return the scene for the fixture.
- Tests: the fixture produces the expected node and edge counts and levels; a viewport request returns only intersecting blocks; an unknown canvas is an error.
- Done when: `layout/scene` returns a valid scene for the fixture and the generated TypeScript compiles.
- Do not: webview, rendering, screenshots, or performance benchmarks.

### TASK-029 — Webview canvas: render, pan/zoom, screenshots · DONE
- Blocked by: `TASK-008`
- Scope: `packages/webview/**`, `packages/design/**`, `crates/tess-layout/**`, `scripts/**`, `package.json`, `pnpm-lock.yaml`, `.github/workflows/ci.yml`, `docs/design/screenshots/**`, `fixtures/scene-module.json`
- Spec: 04 §7, §8; 09 §3, §5, §9
- Deps: `vite`, `react`, `react-dom`, `pixi.js`, `@types/react`, `@types/react-dom` (webview); `playwright` (root, scripts only). Nothing else.
- Do: Vite + React + PixiJS webview with `base: "./"`; consume `GraphScene`; render blocks, containers, wires and labels at Module LOD; pan and zoom; theme tokens with `data-theme` for light, dark and high contrast, and concrete fallbacks for every VS Code variable the webview reads. A committed `fixtures/scene-module.json`, generated from the engine, feeds a standalone harness page. `scripts/screenshot.ts` loads the built harness in Playwright at 1280×800, waits for a readiness signal, and writes `docs/design/screenshots/module-<theme>.png`. `scripts/bench.ts` measures frame time over N frames and prints it.
- Tests: the three screenshots exist and are not a blank canvas; the bench prints a number; the built bundle has no absolute asset paths.
- Done when: `scripts/screenshot.ts` produces the three images and `scripts/bench.ts` prints a number.
- Do not: hover, trace, diff, AI, or a CI gate on frame rate.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49148498642>

### TASK-030 — Embed the map in VS Code · DONE
- Blocked by: `TASK-029`
- Scope: `packages/extension/**`, `packages/webview/**`, `packages/protocol/**`, `media/**`
- Spec: 06 §1, §2, §10.2; 04 §11
- Do: register the `tessera.map` webview view provider and a `Tessera: Open Map` command. The webview runs in two modes: if `acquireVsCodeApi` exists it waits for a `scene` message; otherwise it keeps importing the fixture so screenshots still work. Serve the built Vite bundle with a CSP nonce, `default-src 'none'` and a strict `localResourceRoots` (dev: `../webview/dist`; packaged: `media/webview`, marked `shortcut:`). Wire `ready`, `scene`, `theme/changed` and `camera/changed`. Add `scene()` to `EngineClient` and request `layout/scene`; set `TESSERA_FIXTURE` to the workspace root for now (`shortcut:`). Create `media/tessera.svg` from the brand mark — the manifest already references it.
- Tests: unit-test the HTML/CSP builder and the hosted message handling. The view itself is a manual F5 check; say so instead of pretending it is automated.
- Done when: `Tessera: Open Map` shows the fixture scene inside VS Code and the activity bar icon resolves.
- Do not: indexing, hover, trace, diff, AI.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49302664134>

### TASK-031 — Index a real workspace · DONE
- Blocked by: `TASK-030`, `TASK-041`
- Scope: `crates/tess-workspace/**`, `crates/tess-daemon/**`, `crates/tess-protocol/**`, `crates/tess-layout/**`, `crates/tess-graph/**`, `crates/tess-lang-rust/**`, `packages/protocol/**`, `packages/extension/**`, `Cargo.toml`, `Cargo.lock`
- Spec: 03 §6; 06 §5, §14; 02 §5.1
- Deps: `ignore` (0.4) for .gitignore rules. Nothing else.
- Do: walk one workspace folder with `ignore`, skipping `target/`, hidden files and ignored paths; cap at 5,000 files and 2 MB each; canonicalize the root and refuse any path that escapes it or is a symlink out. Discover each `Cargo.toml` under the root, parse its crate roots (`src/lib.rs`, `src/main.rs`) with the existing adapter, merge into one graph, run layout and build the scene. Add `index/start` (returns `{jobId}`), `index/progress` and `index/ready` notifications, written in order after the reply. `EngineClient` handles notifications; the extension calls `index/start` when the map opens, updates the status bar, and requests the scene on `index/ready`. Remove `TESSERA_FIXTURE` from the daemon and the extension.
- Tests: the fixture workspace indexes to the golden node and edge counts; a second `index/start` is a no-op; progress notifications arrive in order; a symlink pointing outside the root is refused; an oversized file is skipped and reported.
- Done when: opening `fixtures/rust-small` from VS Code shows its map with no `TESSERA_FIXTURE`, and the host smoke test still passes.
- Do not: watchers, incremental re-index, other languages, multi-root.

### TASK-009 — Hover + selection · TODO
- Blocked by: `TASK-030` (test the interaction in the real host, not the harness)
- Scope: `packages/webview/**`
- Spec: 01 §6; 09 §5.6, §6.3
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

### TASK-032 — TypeScript/JavaScript adapter · TODO
- Blocked by: `TASK-031`
- Scope: `fixtures/ts-small/**`, `crates/tess-lang-typescript/**`, `crates/tess-workspace/**`, `crates/tess-daemon/**`
- Spec: 03 §5.2, §6
- Do: generalise discovery so the walker dispatches files by extension and package discovery finds both `Cargo.toml` and `package.json` (workspace globs included). The TS/JS adapter parses packages, files, modules, classes, interfaces, type aliases, functions, methods, properties, enums and JSX components; imports and re-exports; `implements` and `extends`; `isTest` from `*.test.*` and `*.spec.*`.
- Tests: a golden node/edge set for the fixture, one JSX component, one `.d.ts` case; a Nuxt-style TS repo indexes its `.ts`/`.js` files and reports the file cap if exceeded.
- Done when: a TypeScript repo opens with a map, and the Rust fixture golden is unchanged.
- Do not: run `npm install`, `tsc`, or a language server. No `.vue` single-file-component parsing in v1.

### TASK-033 — Python adapter · TODO
- Blocked by: `TASK-031`
- Scope: `fixtures/python-small/**`, `crates/tess-lang-python/**`
- Spec: 03 §5.3
- Do: modules and packages (`__init__.py`), classes, functions, methods, attributes, decorators, `isTest` from `test_*` and pytest markers, imports and relative imports.
- Tests: a golden node/edge set with a package, a decorator, a relative import and a test module.
- Done when: the golden graph passes and relative imports resolve within the fixture.
- Do not: run `pip`, `pytest`, or a language server.

### TASK-034 — LOD switching: Architecture, Package and Module · DONE
- Blocked by: `TASK-043`, `TASK-044`, `TASK-046`
- Scope: `crates/tess-layout/**`, `crates/tess-daemon/**`, `crates/tess-protocol/**`, `packages/extension/**`, `packages/protocol/**`, `packages/webview/**`, `packages/design/**`, `fixtures/scene-module.json`, `scripts/scene-capture.mjs`, `docs/design/**`
- Spec: 04 §3.2, §6.1–§6.2; 09 §5.3–§5.4
- Do: serve all four levels from `layout/scene` (no `UnsupportedLevel` for valid levels): Architecture = workspace, crates and top-level directories with compact architecture cards (header, file-count/density strip, dependency count; no files, types or members); Package = workspace, crates, directories, files and top-level modules (file cards; no types or members); Module = today's full containment view; Code = Module composition for now (`TASK-047` adds source cards). Give each level its own deterministic layout and per-level block sizing (04 §3.2 "clamped per level") sized for its band: the Architecture workspace fits below zoom 0.25 so first open lands in the Architecture band and crate labels are legible at anchor 0.12; Package cards are legible at 0.40; Module stays as after `TASK-044`. Choose the level from zoom with the 0.25 / 0.55 / 1.10 thresholds and 0.02 hysteresis, and from the top-bar control: four tabs, active = displayed level, clicking a tab (or Ctrl/Cmd+1..4) moves the camera to that band's anchor while preserving the viewport centre. First open omits level and camera; the webview fits, picks the band and requests that band's scene (the fixture fits in Module and keeps its default view). Keep the level across viewport scene reloads. The top-bar block/wire count shows whole-scene totals, not the viewport-pruned subset. Labels are visible at every level (container names at fit/anchor; Package file names at ≥11 px effective; Module member labels keep fitting at ≥0.55).
- Tests: `levelForZoom` hysteresis unit tests; scene tests per level (Architecture has no file/type/member nodes; Package has no type/member nodes; Module node set unchanged; Code equals Module); Tessera probe: Architecture scene = 1 workspace + 18 crates + directories and fits below zoom 0.25; no node kind appears in two levels except Module/Code; top-bar tabs switch level and anchor in a browser test; `scene-capture` stills at each anchor; fixture default view unchanged.
- Done when: opening the Tessera repo shows 18 named crate boxes at Architecture with readable labels; zooming or clicking switches to Package (files/modules) and Module (types/members); Code shows the Module composition at the Code anchor; all test classes above pass; no dust cloud or hairball at Architecture.
- Do not: edge aggregation (`TASK-045`), code line cards (`TASK-047`), cross-fade animation, selection, or camera history.

### TASK-044 — Pack containers by size and fit labels · DONE
- Blocked by: `TASK-042`, `TASK-043`
- Scope: `crates/tess-layout/**`, `fixtures/scene-module.json`, `docs/design/screenshots/**`
- Spec: 04 §3.2, §4.1; 09 §5.1, §5.4
- Do: replace the uniform `columns × max_w, rows × max_h` container sizing in `LayoutTree` with shelf packing by each child's actual size plus padding at every level (workspace, crate, directory, file, module); containers shrink-wrap their packed children and the workspace packs the 18 crates tightly by size, not one max-sized cell each. Keep deterministic ordering and the existing pinned/update path. Size leaves from their rendered label so it fits inside the block at the Module band's lower edge (zoom 0.55, 9 px minimum mono with the kind glyph): choose the width formula so `glyph + " " + name` fits inside `w·0.55 − 16` at ≤0.62 em per character for names up to 32 characters, keep the 120×36 minimum, drop the 240 px cap (roughly 11.5 px per name character plus a ~44 px base). Regenerate `fixtures/scene-module.json` and the screenshots.
- Tests: a two-crate graph with one small and one large crate places the small crate within 2×padding of the large one (no max-sized cell); every container's size equals its packed children bounds + padding; a layout test using a conservative mono width (≤0.62 em at 9 px) proves every leaf label in the Tessera repo scene fits without ellipsis at zoom 0.55 and zoom 1; determinism/hash tests updated; fixture scene regenerated and stable; screenshots regenerated.
- Done when: the Tessera workspace extent is shelf-packed with no uniform grid cells (adjacent crates gap ≤ 2×padding); every leaf label of ≤32 characters fits without an ellipsis at zoom ≥0.55 under the conservative metric; `cargo test --workspace`, `gen-scene-fixture --check` and `screenshot.ts` pass.
- Do not: LOD switching, edge aggregation, or renderer label logic.

### TASK-045 — Aggregate and filter edges per level · DONE
- Blocked by: `TASK-034`, `TASK-048`
- Scope: `crates/tess-layout/**`, `crates/tess-protocol/**`, `packages/protocol/**`, `packages/webview/**`, `scripts/scene-capture.mjs`, `docs/design/**`
- Spec: 04 §7.2, §7.4, §6.4; 03 §3.3, §9.4; 09 §5.3, §5.5
- Do: at Architecture and Package roll calls, references, imports and re-exports up to container-to-container aggregates (Architecture: crate↔crate; Package: file/module↔file/module), grouped by `(fromContainer, toContainer, kind)` into the existing `GraphScene.aggregates` field. Roll every base edge's endpoints up to the nearest visible container (including hidden childless files/modules), skipping self-container aggregates; count = sum of contributing `edge.count`; confidence = weakest contributing tier; deterministic order; never persist aggregates as base graph edges. At Architecture/Package `edges` stays empty; Module/Code keep base edges between included nodes with empty aggregates. At Module/Code cull wires with both endpoints offscreen and fade/drop wires whose screen-space span is tiny (04 §6.4). Renderer draws aggregates as ribbons between container boundaries with width `clamp(1 + log2(1 + count) * 1.5, 1, 14)`, opacity `clamp(0.15 + count / 200, 0.15, 0.6)`, arrowheads, parallel offsets for multiple kinds on one pair, and count labels at Architecture. Architecture crate cards show distinct linked crates derived from aggregates (singular/plural correct: `5 deps`, `1 file`; workspace/directory cards do not claim dependency counts). Viewport-pruned scenes include aggregates only when both endpoint containers are in the loaded scene.
- Tests: Tessera Architecture scene has `edges` empty and 11 `imports` aggregates (one per crate pair) whose counts sum to 117 on the true base graph after TASK-047 source additions (e.g. `tess-daemon` → `tess-protocol` 26, `tess-lang-rust` → `tess-core` 34 including two repeated test-module imports); Package has 64 file/module aggregates (sum 140) with no type/member endpoints and counts consistent with base edges; Module/Code have empty aggregates, drop edges whose endpoint is outside the loaded window, and have a culling unit test; synthetic fixture proves count = sum of `edge.count` and weakest confidence; graph golden unchanged; `scene-capture` Architecture/Package frames show ribbons with counts.
- Done when: Architecture of the Tessera repo has one aggregate per crate pair and kind with correct counts instead of member wires and cards show distinct crate dependency counts; Package has file/module-level aggregates; Module keeps only visible-node wires with tiny/offscreen ones culled; tests above pass.
- Do not: base-graph changes, hover expansion, or edge bundling (04 §7.3).

### TASK-046 — Capture the real repo scene in the webview harness · DONE
- Blocked by: `TASK-044`
- Scope: `scripts/**`, `packages/webview/src/main.tsx`, `packages/webview/src/**` (harness-only), `package.json`, `docs/design/**`, `docs/notes/loop/task-046.md`
- Spec: 04 §6.2, §12; 07 §13
- Do: add a local script `scripts/scene-capture.mjs` (wired as `pnpm scene:capture`) that asks the built engine for a folder's full scene (`initialize`, `index/start`, wait for `index/ready`, `layout/scene` without camera, same flow as `gen-scene-fixture.mjs`), feeds that scene to the built standalone webview harness in Playwright Chromium, and records a 1280×800 PNG at the fit view, a close-up PNG at Module zoom on `tess-layout`, and a short zoom/pan video (`docs/design/ui/repo-zoom.webm`, or `.mp4` when ffmpeg exists). Accept `--folder <path>` (default: repo root) and `--zooms a,b,c` (default `fit` plus a Module zoom) with output names keyed by zoom, for `TASK-034` to reuse. The harness may load a scene from a query parameter or route for this, but the no-query load must keep the committed fixture and hosted mode must be untouched. Exit non-zero if indexing yields no nodes, a screenshot is blank, or the video is missing/under 2 s. No new dependencies.
- Tests: on `fixtures/rust-small` it captures the fixture scene (38 visible nodes); on the Tessera repo it captures the 787-node scene and a video; `node scripts/screenshot.ts` and `gen-scene-fixture.mjs --check` are unchanged; default harness load still shows the fixture.
- Done when: `node scripts/scene-capture.mjs` and `node scripts/scene-capture.mjs fixtures/rust-small` each write real-scene stills and a video from the engine, with the fixture/hosted paths untouched.
- Do not: change product webview behaviour, the extension host, or ExTester `ui:capture`; do not add dependencies.

### TASK-047 — Code LOD source cards · DONE
- Blocked by: `TASK-034`
- Scope: `crates/tess-daemon/**`, `crates/tess-core/**`, `crates/tess-protocol/**`, `crates/tess-layout/**`, `packages/protocol/**` (only if needed), `packages/webview/**`, `scripts/scene-capture.mjs`, `docs/design/**`
- Spec: 04 §6.1–§6.3; 09 §5.3 (Code)
- Do: at Code level the engine fills `SceneNode.codeLines` for declaration nodes (function, method, constructor, struct, enum, trait, union, type_alias) with the first ≤6 lines (max 12) of their source from the text already read during indexing (no disk re-read, no build; strip common indentation, stop at the node range end), and an optional `codeStartLine` for absolute 1-based gutter numbers (optional serde field, omitted when absent; regenerate protocol schema/types if added). The Code layout sizes code cards (title + line-number gutter + monospace lines, world-space metrics ≈7 px font so lines are ≈11 px at anchor 1.6 and scale with zoom) with no sibling overlap and deterministic shelf packing; Module/Package/Architecture keep `codeLines: null` and the Module layout stays byte-identical. Renderer draws the code surface at Code level only: title row + gutter numbers + code text (full lines, no ellipsis; hide code lines below 10 px screen line height per 09 §5.3), clips/hides lines cleanly, keeps pan/zoom smooth, and leaves other levels untouched. No selection (`TASK-009`).
- Tests: Code scene of the Tessera repo has non-empty `codeLines` on visible declarations (e.g. a function's first lines match its source) and none on workspace/crate/directory/file/module nodes; Module/Package/Architecture scenes have none; Code layout is deterministic, order-independent and has no sibling overlap (code cards taller than module cards); renderer helper tests for line-height visibility; `scene-capture` frame at zoom 1.6 shows readable code lines and line numbers; `fixtures/scene-module.json` unchanged.
- Done when: the Tessera scene at Code level renders readable source lines at zoom 1.6 with line-number gutters and no card overlap, and no `codeLines` appear at any other level.
- Do not: selection/hover (`TASK-009`), diff bars, AI overlays, or syntax highlighting beyond theme foreground and muted line numbers.

### TASK-048 — Rust cross-crate import edges · DONE
- Blocked by: `TASK-031`
- Scope: `crates/tess-lang-rust/**`, `crates/tess-daemon/**`, `crates/tess-core/**` (only if needed), `fixtures/**`, `docs/notes/loop/task-048.md`
- Spec: 03 §3.3, §5.1–§5.2, §6; 02 §1
- Do: after all workspace crates are parsed, collect each file's `use` statements and resolve those naming a workspace crate (Rust crate root = package name with `-` → `_`, or `[lib] name`) to the target crate's module/declaration nodes: simple paths, aliases (`as`), brace groups, nested groups, `self`, and globs. Emit `imports` edges (and `re_exports` for `pub use`) from the importing file node to the deepest known target node with the `use` statement's evidence range and `resolved` confidence. Paths that do not land on a known workspace node (external crates like `serde`, `blake3`, unknown modules/items) are dropped with no fabricated edge; intra-crate resolution and the `rust-small` golden stay unchanged. Merge the cross-crate edges into the daemon graph so index stats, scenes and Architecture dependency counts include them.
- Tests: a multi-crate fixture (two crates; simple, alias, brace, glob and `pub use` imports; one unresolved external import) golden has the expected cross-crate edges with evidence and confidence; Tessera probe shows real cross-crate `imports` edges (e.g. `tess-layout` → `tess-core`/`tess-graph`/`tess-protocol`, `tess-daemon` → `tess-layout`/`tess-lang-rust`/`tess-workspace`) and none to external crates; `fixtures/rust-small` golden/scene unchanged; Architecture dependency counts in the repo scene are non-zero.
- Done when: indexing the Tessera repo emits cross-crate import edges matching its real workspace dependencies with evidence and `resolved` confidence, external imports produce none, Architecture dependency counts are non-zero, and tests/CI pass.
- Do not: cross-crate type or call inference beyond `use` edges, other languages, unresolved diagnostics (`TASK-026`), or edge aggregation (`TASK-045`).

### TASK-039 — Open the map as an editor tab · DONE
- Blocked by: `TASK-030`
- Scope: `packages/extension/**`, `packages/webview/**`, `scripts/screenshot.ts`, `Cargo.toml`, `Cargo.lock`, `docs/design/screenshots/**`
- Spec: 01 §3.1, §4.1; 09 §5.9, §7
- Do: `Tessera: Open Map` opens a singleton `WebviewPanel` in the active editor column, reusing the same HTML, CSP and hosted channel as the view. Remove `tessera.map` from the sidebar; keep the container with Scopes, Overlays and Index, each behind a minimal tree provider with one "arrives with TASK-0xx" item so no view says "no data provider". Below 700 px the header hides the stats and the hint. Bump the Rust workspace version to 0.1.0 so the status bar matches the extension.
- Tests: the panel and view share one HTML builder (unit-tested); a 480×800 dark screenshot proves the narrow header; the manifest has no view without a provider.
- Done when: `Tessera: Open Map` opens a full-width editor tab with the fixture map, and no Tessera view shows the missing-provider message.
- Do not: indexing, hover, trace, diff, AI.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49309663401>

### TASK-040 — Overlays tree · TODO
- Blocked by: the overlay store (M4)
- Scope: `packages/extension/**`
- Spec: 01 §9; 05 §10
- Do: list local explain and walkthrough overlays in the Overlays tree, with the node or range each anchors to and an open action.
- Tests: a fixture overlay directory lists its files; an invalid overlay is marked.
- Done when: the tree lists real overlays and opens them.
- Do not: generate overlays or call a model.

### TASK-041 — First scene covers the whole map · DONE
- Blocked by: `TASK-039`
- Scope: `crates/tess-protocol/**`, `crates/tess-layout/**`, `crates/tess-daemon/**`, `packages/protocol/**`, `packages/extension/**`, `packages/webview/**`, `docs/notes/spec-debt.md`, `fixtures/scene-module.json`
- Spec: 04 §6.2, §6.4; 03 §9.4
- Do: make `SceneRequest.camera` optional; absent means the whole scene with its extent. The extension sends no camera on first load, the webview fits to the extent and posts its camera, and later camera changes request a filtered scene when the viewport leaves the loaded window, debounced by 150 ms. Record the camera origin convention (centre or top-left) in `docs/notes/spec-debt.md` while touching it.
- Tests: a null-camera request returns all 35 nodes; the first scene has 35 nodes; a pan that leaves the window triggers one re-request per debounce.
- Done when: opening the map shows 35 blocks on the first render, and panning loads nodes outside the initial window.
- Do not: caching, incremental scene patches, or LOD work.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49321918986>

### TASK-042 — Lay out a workspace with several crate roots · DONE
- Blocked by: `TASK-031`
- Scope: `crates/tess-layout/**`, `crates/tess-daemon/**`, `docs/notes/loop/**`
- Spec: 04 §3.1, §4.1, §4.4
- Do: `LayoutTree::build` returns `None` unless there is exactly one containment root, so a Cargo workspace with 20 crate roots yields no positions and an empty scene. Build a synthetic workspace root that contains every root, lay the roots out inside it in a deterministic grid or spiral, and keep the synthetic root out of the scene. Leave the single-root path and its hash unchanged.
- Tests: a two-crate graph positions every node, deterministic and order-independent; a multi-root graph returns a non-empty scene; the single-root fixture still matches its golden scene.
- Done when: opening the tessera repo from VS Code shows its map, not 0 blocks.
- Do not: multi-root workspaces, directory or package nodes, or LOD work.

### TASK-043 — Workspace, crate and directory nodes · DONE
- Blocked by: `TASK-042`
- Scope: `crates/tess-workspace/**`, `crates/tess-lang-rust/**`, `crates/tess-core/**`, `crates/tess-daemon/**`, `fixtures/rust-small/**`, `fixtures/scene-module.json`, `docs/design/screenshots/**`
- Spec: 03 §2.1, §6; 04 §3.1
- Do: emit one `workspace` node for the folder, a `crate` node per Cargo.toml (package name, or the directory for a virtual workspace), `directory` nodes for the paths under it (src, tests), and `contains` edges from crate -> directory -> file so the crate is the real root. The forest layout stays as the fallback for multi-root only.
- Tests: `fixtures/rust-small` gains workspace -> crate -> directory -> file -> module/type; the tessera repo has one workspace root and 18 crates; the golden is updated.
- Done when: the graph has a single workspace root and crates are visible nodes.
- Do not: other languages, multi-root workspaces, or LOD work.

---

## Risk spikes — 07 §3, S1–S6

These retire the audit's risks R1–R5. `.opencode/skills/research/SKILL.md` applies: a falsifying test, a cited note in `docs/notes/research/`, and no redefining the claim after seeing the number.

### TASK-017 — S1: parse and graph at scale · TODO
- Scope: `fixtures/rust-small/**`, `crates/tess-lang-rust/**`, `docs/notes/research/**`
- Blocked by: `TASK-005`
- Spec: 07 §3 S1; 03 §6, §7
- Audit: R2
- Do: parse ripgrep plus one TypeScript monorepo at 100k LOC with tree-sitter and resolution only. Measure index time and how many calls/imports bind.
- Tests: index time per 100k LOC against the S1 exit criterion; a fixture where the graph is too sparse to be useful.
- Done when: the note states the measured time, the resolution rate, and whether the 03 §7 precision threshold is reachable without an LSP.
- Do not: add heuristic edges to make the graph look better.

### TASK-018 — S2: sidecar streams a scene to the webview · TODO
- Scope: `crates/tess-daemon/**`, `packages/webview/**`, `scripts/bench.ts`, `docs/notes/research/**`
- Blocked by: `TASK-004`, `TASK-008`
- Spec: 07 §3 S2; 04 §12
- Audit: R1
- Do: stream a synthetic 50k-node / 150k-edge scene through the real protocol into a webview on integrated graphics. Measure p95 pan/zoom frame rate and GPU memory.
- Tests: the S2 exit criterion (the `06 §15` frame target, < 300 MB) as a failing benchmark first.
- Done when: `docs/notes/research/<date>-render-budget.md` reports the numbers and the pass/fail against 04 §12.
- Do not: lower the budget to pass; the spec's kill/pivot criteria apply instead.

### TASK-019 — S3: stable and reproducible layout · TODO
- Scope: `crates/tess-layout/**`, `docs/notes/research/**`
- Blocked by: `TASK-007`
- Spec: 07 §3 S3; 04 §4.2, §5
- Audit: R3, R5
- Do: edit one function in a mid-size fixture and measure how many positions move; then run the same fixture on a second OS and compare coordinates under the `|Δ| ≤ 0.5` rule from `C17`.
- Tests: ≥ 95% pinned; identical hash across runs.
- Done when: the note reports the pinning rate, the edit shapes tested, and either identical cross-OS hashes or the exact divergence.
- Do not: redefine "stable" after seeing the number, or loosen the determinism claim.

### TASK-020 — S4: semantic precision from LSP/SCIP · TODO
- Scope: `crates/tess-semantic/**`, `fixtures/rust-small/**`, `docs/notes/research/**`
- Blocked by: `TASK-006`
- Spec: 07 §3 S4; 03 §6.4, §7
- Do: measure precision and recall of edges with tree-sitter only, then with LSP enrichment, on one fixture. Decide the provider strategy the spec left open.
- Tests: a hand-labelled edge set as the independent source of truth.
- Done when: the note reports both numbers and the resulting decision, with an ADR if it changes 02 §6.4.
- Do not: pick the friendlier number; label the set before measuring.

### TASK-021 — S5: VS Code constraints · TODO
- Scope: `packages/extension/**`, `docs/notes/research/**`
- Blocked by: `TASK-003`
- Spec: 07 §3 S5; 06 §1–§4
- Do: a throwaway extension that opens a webview view and a panel, dispatches a terminal profile with `TESSERA_*`, calls `vscode.lm`, and reads a Git diff.
- Tests: each assumption passes or fails explicitly.
- Done when: the note lists which assumptions hold, with the VS Code version.
- Do not: build product features; this is a probe.

### TASK-022 — S6: JVM and Go semantics without a build · TODO
- Scope: `fixtures/java-multimodule/**`, `fixtures/go-service/**`, `docs/notes/research/**`
- Blocked by: `TASK-010`, `TASK-012`
- Spec: 07 §3 S6; 03 §5.4, §5.5
- Audit: R4
- Do: prove that `pom.xml`/Gradle settings and `go.mod`/`go.work` can be read statically into the module graph, and that Java records/sealed types and Go embedding/method sets produce the expected node/edge sets.
- Tests: the golden fixtures from TASK-010…013 serve as the independent expected value.
- Done when: the note lists what is unreachable without invoking Maven, Gradle or `go`.
- Do not: run a build tool.

### TASK-023 — Design tokens: parity and completeness test · DONE
- Scope: `crates/tess-core/**`, `crates/tess-protocol/**`, `packages/protocol/**`, `packages/design/**`, `scripts/**`
- Spec: 09 §10, §3.2, §4.1
- Do: add `NodeKind` to the generated schema so the design map is typed from one source; turn the 09 §3.2 table into `tokens.json` and generate `tokens.css` + `tokens.ts`; assert every token pair resolves to the same value in both outputs, that `nodeKindStyle` is exhaustive over `NodeKind`, and that no token uses a prefix other than `--tessera-*`.
- Tests: a fixture token added to one output only fails; a missing `NodeKind` entry fails to compile; a `--ep-` token fails the lint.
- Done when: CI runs the parity test and the prefix grep, and adding a kind without a design row breaks the build.
- Do not: rename tokens by hand; the generator owns both files.

### TASK-024 — Protocol codegen: Rust → TypeScript · DONE
- Blocked by: `TASK-004`
- Scope: `crates/tess-protocol/**`, `packages/protocol/**`, `packages/extension/package.json`, `packages/extension/src/engine/client.ts`, `packages/extension/src/engine/client.test.ts`, `scripts/**`, `.github/workflows/ci.yml`
- Spec: 02 §7.1; 03 §9.4
- Do: derive `schemars` on the `tess-protocol` types; emit the JSON Schema from a named command; generate TypeScript types into `packages/protocol`; commit the generated output; add a `--check` mode that fails CI when it is stale, the same pattern as `gen-index.mjs`. `packages/extension` takes `@tessera/protocol` as a `workspace:*` dependency and imports the generated types instead of its hand-written four.
- Tests: a changed Rust field with unregenerated output fails the check; `pnpm -r build` builds `protocol` before `extension` and the generated types compile.
- Done when: the extension imports generated types, no hand-written duplicate remains, and the stale check runs in CI.
- Do not: hand-edit generated files; introduce a second schema source; switch to `ts-rs` or `typeshare` (that is a spec change). Codegen tooling is the only new dependency surface: propose each package and what it replaces before installing anything.

### TASK-025 — Rust adapter: remaining declaration kinds · DONE
- Blocked by: `TASK-005`
- Scope: `fixtures/rust-small/**`, `crates/tess-lang-rust/**`, `crates/tess-core/**`
- Spec: 03 §2.2, §2.3, §5.1
- Do: the rows TASK-005 did not cover: `union`, `type_alias`, `constant`, `static`, `macro`; `#[path]` module resolution; visibility (`pub`, `pub(crate)`, `pub(super)`, `pub(in path)`) on every declaration; `#[test]` and `#[cfg(test)]` → `flags.isTest`. Add `Visibility` and `NodeFlags` to `CodeNode` per 03 §2.2–§2.3.
- Tests: extend the fixture and the golden with one of each; a `#[path]` module; a `#[test]` function flagged; a private and a `pub(crate)` declaration with distinct visibility. The golden gains `visibility` and `isTest` columns, or the mapping is untested.
- Done when: the golden covers every row of 03 §5.1's declaration table.
- Do not: emit edges; `TASK-006` owns those.
- CI: <https://github.com/vedesh-padal/tessera/actions/runs/49135302039>

### TASK-026 — Unresolved reference diagnostics · TODO
- Blocked by: `TASK-006`
- Scope: `crates/tess-core/**`, `crates/tess-lang-rust/**`, `crates/tess-graph/**`
- Spec: 03 §3.4
- Do: return the references the adapter could not bind, with range, kind and reason (`no-import`, `dynamic`, `macro`, `parse-error`), and keep them on the graph's per-file record. Rendering and the Index view come later.
- Tests: an ambiguous method, an external crate path and a macro-only call each produce one unresolved entry with the right reason.
- Done when: the adapter reports every unbound reference it saw, and no wire is emitted for them.
- Do not: build the Index UI or the "show unresolved" filter.

### TASK-027 — Structural edges: contains and declares · DONE
- Blocked by: `TASK-006`
- Scope: `crates/tess-core/**`, `crates/tess-lang-rust/**`, `fixtures/rust-small/**`
- Spec: 03 §3.1, §2.2; 04 §3.1
- Do: add `Contains` and `Declares` to `EdgeKind`. Emit one `contains` edge per non-root node, parent → child, with the child's declaration range as evidence. Emit `declares` from each file or module to the declarations it directly contains. Both are `resolved`: they come from the adapter's own tree, not from inference.
- Tests: every non-root node has exactly one incoming `contains`; every top-level declaration has a `declares` from its file or module; the golden gains both kinds.
- Done when: the edge golden contains the structural edges and both invariants are asserted.
- Do not: layout, scene, renderer, or containment derived from file paths alone.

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
