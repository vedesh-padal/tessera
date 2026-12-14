# State

> The agent's working memory. Update at the end of every loop. Keep it short.

## Current milestone

**M1 — foundation. `Tessera: Open Map` opens the editor panel; TASK-031 indexes a real workspace.**

The engine indexes the first workspace folder on `index/start` (bounded, contained Rust walk + `Cargo.toml` workspace/crate/directory discovery), emits one workspace root with crate and directory nodes around the Rust adapter output, resolves cross-crate Rust `use` imports/re-exports into the merged graph, shelf-packs every container by actual child size, and serves all four LOD levels (Architecture, Package, Module, Code) from cached per-level layouts after `index/ready`; the webview follows zoom with 0.25/0.55/1.10 thresholds + 0.02 hysteresis and four top-bar tabs with anchors 0.12/0.40/1.00/1.60. A singleton `WebviewPanel` hosts the same Vite/Pixi canvas with the `06 §10.2` message channel and a nonce-only CSP; the sidebar keeps Scopes, Overlays and Index stubs. The standalone harness still loads the fixture for screenshots, and `pnpm scene:capture` loads real engine scenes (including LOD anchors) into the harness for stills/video.

## Done

- [x] `TASK-048` Rust cross-crate import edges: after all workspace crates parse, a tree-sitter workspace pass (`tess-lang-rust::imports`) resolves `use` declarations naming another workspace crate (`[lib] name` or package name with `-` → `_`) for simple paths, aliases, brace/nested groups, `self` and globs, plus target-crate `pub use` re-export aliases, emitting `imports`/`re_exports` from the importing file node to the deepest known declaration/module/file/crate-root node with whole-use-statement evidence and `resolved` confidence. External (`serde`/`std`), unknown and unresolved brace items are dropped; intra-crate resolution and `fixtures/rust-small` golden/scene stay unchanged. Deterministic sorted/aggregated edges (count + weakest confidence, `EdgeId::derive` + snippet hash) are merged before daemon dedupe/layout: Tessera graph gains 109 cross-crate edges across 11 crate pairs (e.g. `tess-daemon -> tess-protocol` 26, `tess-lang-rust -> tess-core` 32, `tess-layout -> tess-protocol` 13), and Architecture fan counts are non-zero (e.g. `tess-daemon` fanOut 42, `tess-core` fanIn 51). New fixture `fixtures/rust-workspace` + golden/unit/daemon tests cover all forms and unresolved/external drops. `shortcut:` glob `pub use m::*` re-exports are not expanded for cross-crate lookup.
- [x] `TASK-034` LOD switching: `layout/scene` serves Architecture (workspace + crates + directories only, 37 blocks for the Tessera repo, fit ~0.113), Package (+ files/modules, 101 blocks, fit ~0.423), Module (833 blocks / 338 wires, fit ~0.112) and Code (same node/edge set as Module, `codeLines: null` shortcut -> TASK-047), with per-level shelf layouts/sizing and workspace-centre alignment. Architecture cards add optional `fileCount`/`density` and cross-boundary fanIn/fanOut; container headers widen to fit at band anchors (fixture unchanged). Webview follows zoom with 0.02 hysteresis, top-bar tabs + Ctrl/Cmd+1..4 set anchors preserving viewport centre, `level/changed` flows through `scene-request`/`MapWebview`, hosted top-bar totals keep the first uncameraed scene. `scene-capture.mjs` now captures repo-architecture/package/module/code stills and `--check-levels` drives the hosted webview with a stubbed API.
- [x] `TASK-046` real-repo harness capture: `node scripts/scene-capture.mjs` (wired as `pnpm scene:capture`) drives the built engine through initialize → initialized → index/start → index/ready → full Module `layout/scene`, serves the built harness bundle + scene over an ephemeral localhost server to Playwright Chromium 1280×800 dark, captures `docs/design/screenshots/repo-fit.png`, `repo-closeup.png` (zoom 0.55 on crate `tess-layout`), `repo-z{0.12,0.40,1.00,1.60}.png`, and records `docs/design/ui/repo-zoom.mp4` (webm fallback without ffmpeg) with real wheel/drag events. Repo scene: 793 visible blocks / 318 wires / 18 crates; fixture: 38/12/1; hosted mode ignores query, no-query harness still imports the fixture. Outputs committed; script is local-only.
- [x] `TASK-044` shelf packing + label fit: `LayoutTree` and fresh layout place every container's children in deterministic shelves by their actual sizes with `PADDING` gaps and shrink-wrap bounds (workspace/crate/directory/file/module); the forest synthetic root shelf-packs real roots too. Leaf width is `max(120, 44 + 11.5 × name_chars)`, height 36, no 240 cap; conservative 0.62 em mono metric at 9 px proves names up to 32 chars fit inside `w·zoom − 16` at zoom 0.55 and 1. Tessera repo extent dropped to 4246×6084 with adjacent crate gap 10 (18 crates); fixture scene regenerated (38/12) and screenshots regenerated; pinned/update path still preserves positions.
- [x] `TASK-043` workspace/crate/directory nodes: one workspace root, 18 named crates from Cargo.toml, a src directory per crate, contains chain. CI green at `65b0203` (run 49359136599).
- [x] `TASK-043` workspace/crate/directory nodes: one `workspace` node per indexed folder (`workspace::<folder>`), one `crate` node per Cargo package (`[package] name`), and workspace-relative `directory` nodes for parsed file paths; only `contains` edges `workspace -> crate -> directory -> file` are added, leaving existing Rust adapter nodes/edges/IDs untouched. A virtual workspace root is the workspace node (not a crate) and its `[workspace] members` scope discovery: the Tessera repo yields 1 workspace, 18 crates, 18 `src` directories; fixture golden gains workspace/crate/src and scene is 38 visible nodes / 12 wires. Tests: fixture golden, repo one-root/18-crate scene, forest fallback unchanged. Fixture scene and screenshots regenerated.
- [x] `TASK-042` forest layout: `LayoutTree::build` accepts multiple containment roots through a synthetic workspace root (deterministic grid for real roots, sized as union+padding, filtered out of positions and scene); real roots keep `parentId: null` / depth 0 in the scene. Opening the tessera repo indexes 783 nodes / 1349 edges and returns 754 scene nodes / 300 wires instead of 0/0. Single-root path/hash unchanged (`fixtures/scene-module.json` byte-identical); forest skips the exact force pass above 64 same-depth nodes. Tests: two-crate positions deterministic/order-independent, multi-root scene non-empty, fixture golden scene unchanged.
- [x] `TASK-031` workspace index: `ignore` 0.4 walk of one canonical workspace folder (hidden, ignored, `target/` and default excludes skipped; 5,000-file and 2 MB caps with diagnostics; symlink/escape refusal); every `Cargo.toml` with `src/lib.rs`/`src/main.rs` parsed by the Rust adapter, one merged graph, deterministic layout, scene. `index/start` replies `{jobId}` then ordered `index/progress`* and `index/ready` (`revision`, `stats`, `cached:false`); second start is a no-op; `layout/scene` before ready is `-32000`; `TESSERA_FIXTURE` removed from daemon and extension. `EngineClient` handles notifications; extension starts indexing on webview `ready`, reports status-bar progress, requests the scene on `index/ready`. Fixture graph is 36 nodes / 69 edges (scene 35/12); host smoke passes.
- [x] `TASK-038` real-window capture: `pnpm ui:capture` launches VS Code via ExTester, asserts 35 blocks / 12 wires inside the webview, and writes `docs/design/ui/{dark,light,hc}.png` plus a 4 s `pan.mp4`. Local-only, not a CI gate.
- [x] `TASK-038` real-window capture: `pnpm ui:capture` runs ExTester on VS Code 1.96.0, opens `fixtures/rust-small`, waits for 35 blocks, selects dark/light/HC through `workbench.colorTheme` + `Developer: Reload Window`, writes `docs/design/ui/{dark,light,hc}.png`, and records a 4s `pan.mp4` from WebDriver frames through ffmpeg. Local only; not in CI.
- [x] `TASK-041` first scene: `SceneRequest.camera` is optional; the extension's first load omits it, the engine returns all 35 nodes plus the full extent, the webview fits and posts its camera, and later pans request a filtered scene only when the viewport leaves the loaded window, debounced 150 ms. CI green at `60e29ee` (run 49321918986).
- [x] `TASK-036` extension host smoke test: real VS Code 1.96.0 on `fixtures/rust-small`; activates the extension, asserts `tessera.openMap`, executes it twice, and finds one `Tessera Map` webview tab. The suite runs under xvfb in CI with an 8-minute timeout; `.vscode-test/` is ignored. CI green at `fc9df51` (run 49312623682).
- [x] `TASK-039` editor tab: `Tessera: Open Map` opens/reveals one `WebviewPanel` in the active column through the shared `MapWebview` session; `tessera.map` leaves the sidebar; Scopes/Overlays/Index have one-item stub providers; the narrow header hides stats/hint below 700 px with a 480×800 dark capture; Rust workspace is 0.1.0. CI green at `df3e48c` (run 49309663401).
- [x] `TASK-030` embed: `tessera.map` view + `Tessera: Open Map`, hosted webview mode, CSP matching 04 §11.2 with a per-load nonce, `EngineClient.scene()`, dev/packaged bundle discovery, activity-bar icon. CI green at `69d25d5` (run 49302664134).
- [x] `TASK-029` canvas: Vite + React + PixiJS webview, Module-LOD scene with content-sized blocks, bottom-up container bounds, four-pass quench with no sibling overlap, pan/zoom, three committed screenshots, a bench and a generated scene fixture. CI green at `2bf6b63` (run 49148498642).
- [x] `TASK-029` webview canvas: Vite + React + PixiJS with `base: "./"`; committed `fixtures/scene-module.json` generated by the engine; Module-LOD blocks, containers, glyphs, screen-space labels, dot grid and confidence-styled wires; pan/zoom with dirty rendering; `data-theme` light/dark/HC with concrete VS Code fallbacks; three 1280×800 screenshots and a frame-time bench. Cycle 2 sizes leaves from content, wraps containers bottom-up and hides the childless `other.rs` card; cycle 3 implements the 04 §4.6 quench and its step-6 repeat. CI green at `2bf6b63` (run 49148498642); cycle 2 at `02a4d8a`.
- [x] `TASK-008` scene payload: `SceneRequest`/`GraphScene` generated, Module-LOD scene with Bézier wires, viewport filtering, `layout/scene` in the daemon, `-32602` for an unknown canvas or level. CI green at `bdd8fe1` (run 49143365337).
- [x] `TASK-023` design tokens: `tokens.json` generates `tokens.css` and `tokens.ts`; `nodeKindStyle` is a `Record<NodeKind, KindStyle>` typed from the generated schema; parity, prefix and compile-failure tests in CI. CI green at `a9704cf` (run 49142672049).
- [x] `TASK-027` structural edges: `contains` (one per non-root node) and `declares` (file/module → declaration), both `resolved`; 36-node / 69-edge golden. CI green at `179c2bf` (run 49139910324).
- [x] Product name chosen: **Tessera**.
- [x] Build spec migrated to `docs/spec/` (10 documents + index + templates).
- [x] Java and Go added as first-class v1 adapters.
- [x] Design system added (`docs/spec/09-design-system.md`).
- [x] Agent build playbook added (`docs/spec/10-agent-build-playbook.md`).
- [x] Root operating files: `AGENTS.md`, `STATE.md`, `TASKS.md`.
- [x] Project skills under `.opencode/skills/`.
- [x] Attribution policy in `CREDITS.md`.
- [x] First commit: spec, design system, agent workflow.
- [x] Spec audit (`TASK-001`): 48 items in `docs/spec/AUDIT.md`.
- [x] Audit applied (`TASK-002`): 9 batch commits, 43 applied, 5 risks converted to `TASK-017…022`, 0 rejected.
- [x] `INDEX.md` is generated (`scripts/gen-index.mjs`); cross-references are checked (`scripts/check-refs.mjs`).
- [x] ADR-0004 (local socket) and ADR-0005 (webview channel) written.
- [x] `TASK-003` scaffold: 18 crates, 5 packages, Cargo + pnpm workspaces, `rust-toolchain.toml`, `.nvmrc`, `pnpm-lock.yaml`, `ci.yml`; `docs.yml` now checks links only. CI green at `99f3c3d` (CI 28 s, Docs 10 s).
- [x] `TASK-007` deterministic layout: containment tree from `contains`, per-kind sizes, 300/120 iterations per level, exact repulsion, edge attraction, gravity, collision and quench, 0.5 snap, 1-unit-quantized hash; pinned previous positions keep ≥95% stable. CI green at `cc7cd88` (run 49141136146).
- [x] `TASK-025` Rust rows: `union`, `type_alias`, `constant`, `static`, `macro`; `Visibility` + `NodeFlags` on `CodeNode`; `#[path]` module parsed from `src/other.rs`; 37-node golden with visibility/isTest columns. CI green at `a4de91d` (run 49135302039).
- [x] `TASK-006` Rust edges: `calls`, `references`, `imports`, `re_exports`, `implements` with evidence ranges and edge IDs per 03 §4.2; 11-row golden plus macro, external-import, ambiguity and no-exact tests. CI green at `021960e` (run 49134523049).
- [x] `TASK-005` Rust nodes: `tess-lang-rust` parses `fixtures/rust-small` into `file`, `module`, `struct`, `trait`, `enum`, `function`, `method`, `field` with byte ranges and IDs from `03 §4.1`; 15-row golden (including enum variants and two `Self`-returning constructors) plus re-parse, line-shift, duplicate-method and malformed-input tests. CI green at `4f6730c` (run 49130155438).
- [x] Rust edition 2024 (ADR-0006): `02 §6.2`, `[workspace.package]`, `resolver = "3"` and `rustfmt.toml` all on 2024; no `cargo fix --edition` changes were needed.
- [x] `TASK-024` codegen: `schemars` behind the `schema` feature emits `packages/protocol/schema.json`; `packages/protocol/tools/render.mjs` renders `src/index.ts`; both committed and checked in CI; the extension imports `@tessera/protocol` and no hand-written handshake type remains. CI green at `8dc1596` (run 49127396418).
- [x] `TASK-004` handshake: `Content-Length` framing + JSON-RPC envelope in `tess-protocol`; dispatcher in `tess-daemon`; `tessera-engine` binary; `EngineClient` + stdio spawn + status bar in `packages/extension`. 12 Rust tests, 5 TS tests. CI green at `7fd857a` (run 49122013238); hardened with a 30 s request timeout, a spawn-error path, a 64 MB reply cap and a 10 s integration deadline.

## In progress

- (none)

## Blocked

- (none)

## Known issues

- Architecture cards now show `fanIn`/`fanOut` edge counts as `X deps` (e.g. `tess-daemon` 42 vs 5 dependent crates); TASK-045 derives distinct dependency crates from aggregates and fixes `1 files` pluralization.
- Cross-crate Rust `use` resolution covers direct paths and target-crate `pub use` re-exports only; glob `pub use m::*` re-exports are not expanded (`shortcut:` in `imports.rs`), no cross-crate type/call inference, unresolved diagnostics (`TASK-026`), or edge aggregation (`TASK-045`) yet. Module/Code scenes hide childless module-file source nodes, so cross-crate wires from non-root module files are not in the Module scene even though graph stats and Architecture fanIn/fanOut include them.
- LOD levels are per-level layouts (no shared positions/cross-fade yet); the webview switches by zoom thresholds 0.25/0.55/1.10 with 0.02 hysteresis and by the top-bar tabs / Ctrl-Cmd+1..4; anchors 0.12/0.40/1.00/1.60. Architecture copy pluralizes `1 files` and shows `0 deps` on workspace/directories (crate cards now show cross-boundary fan counts); capture stills show loaded-subset counts because the standalone harness has no extension totals.
- `scripts/scene-capture.mjs` (local-only, `pnpm scene:capture`) writes fixed `repo-*` files under `docs/design/screenshots` and `docs/design/ui/repo-zoom.{mp4,webm}`; run the default Tessera capture last so the committed stills are the real repo, not `fixtures/rust-small`. The standalone harness also accepts `?scene=<url>&camera=x,y,zoom` for capture; hosted mode ignores it.
- Container header widths now fit their label + count at each band anchor (the four Module overflows at zoom 1 are fixed; fixture layout unchanged). Below an anchor (e.g. Module at 0.55) some long headers may still ellipsize; widen per band edge if needed.
- Fresh `tess-layout` layouts are pure recursive shelf packing (no force/quench) with level-specific metrics/padding/headers/shelf aspects: Architecture (pad 20, header 480, ~0.113 fit), Package (pad 12, header 36, aspect 3.2, ~0.423 fit), Module/Code unchanged (pad 10, header 24, ~0.112 fit). The pinned/update path still runs barycenter, force for levels ≤64 nodes and quench. All four levels are computed at index time and cached in the daemon.
- Architecture scene cards use optional `SceneNode.fileCount` and `density` (`NodeKind[]`, up to 12 dominant-kind ticks) plus `metrics.fanIn`/`fanOut` cross-boundary reference counts; Package/Module/Code omit the fields so the committed Module fixture JSON is byte-identical. Package labels use an 11 px minimum font at the 0.40 anchor.
- LOD edges are base reference edges with both endpoints visible at that level; Architecture/Package currently have no aggregated ribbons, and Code uses Module rendering with `codeLines: null` (TASK-045/TASK-047 deferred). No cross-fade animation, selection, or camera history yet.
- `pnpm scene:capture` is local-only (not in CI); it needs a built engine, built webview, Playwright Chromium, and ffmpeg/ffprobe for the mp4 path. Its output names are fixed `repo-*`, so running it on `fixtures/rust-small` overwrites the committed repo stills/video; run the default repo capture last. The headless WebGL take currently records ~13 s / <1 MB mp4 even though the scripted event sequence is ~3 s.
- Implementation findings that the spec does not record are tracked in `docs/notes/spec-debt.md` and cleared by `TASK-035`; this section holds only operational notes.
- The spec is intentionally more precise than the public etchpad site in places; where behavior is unknown it chooses a defensible default and marks it as a design decision.
- `02 §10` decision IDs are `D1–D10` (they collided with `docs/adr/NNNN`); the ledger at `02 §10.1` records the mapping.
- `tess-mcp` is a library today; the binary that exposes it is `tessera mcp` in `tess-cli` (`02 §7.1`, `05 §23.1`). Nothing links it yet.
- TypeScript is pinned to 5.9.3, not 7.x. Evaluate TS 7 before `TASK-009`, now that `packages/webview` is a second consumer with its own `tsconfig.json`.
- Protocol types are generated: `node scripts/gen-protocol.mjs` writes `packages/protocol/schema.json` and `src/index.ts`, both committed and never hand-edited; CI runs `--check`. `PROTOCOL_VERSION` comes from the schema's `x-protocol-version`, emitted from the Rust constant, so the literal `1` has one source.
- zod validators (02 §7.1) are deferred; the generated header carries the `shortcut:` marker naming the trigger. The renderer handles only the schemars subset it was written for (`shortcut:` in `tools/render.mjs`); switch to `json-schema-to-typescript` when `allOf` or a recursive `$ref` appears (`oneOf`, `const` and `prefixItems` are handled).
- Tests compile into `packages/extension/dist` (`shortcut:` marker in `tsconfig.json`); `.vscodeignore` must exclude them before packaging.
- The daemon indexes the first `initialize.workspaceFolders` URI on `index/start` (canonicalized; at most 5,000 files, 2 MB each) and loads only Rust crate roots under `Cargo.toml` manifests (`shortcut:` in `indexer.rs`). No watchers, incremental re-index, other languages, or multi-root yet (`shortcut:` in `dispatcher.rs`); progress goes to the status bar, not a webview message. Scene metrics are zeros outside Architecture fan counts, and `SceneEdge.points` generates as `number[][]` rather than a tuple.
- `packages/webview` renders all four LOD scenes: Architecture cards (tall header, name/count, file/dependency line, density ticks), Package file/module cards, and Module/Code blocks (Code uses Module drawing). It still uses one `Graphics` per layer and a `Text` per label, not the instanced rounded-rect/SDF/MSDF pipeline of 04 §8.3–§8.4 (`shortcut:` in `renderer.ts`; upgrade at the 50k-node budget, `TASK-018`). Labels are screen-space and ellipsized; there is no collision pass, signatures, code lines, LOD cross-fade, edge aggregation, selection, minimap or ARIA mirror yet.
- Wires come from the scene builder's cubic routes, so they can cross a container; 04 §7.1's container-avoiding detours are not implemented. Confidence controls dash and alpha, but there is no bundling or aggregate ribbon.
- Screenshots and the bench are local-only: CI builds and unit-tests the webview but does not download a browser. `scripts/bench.ts` times the pan + render call because headless Chromium throttles `requestAnimationFrame` to ~12 Hz; it is a smoke number, not a 04 §12 gate.
- The harness defines every `--vscode-*` variable itself; a real webview receives them from VS Code. `scripts/screenshot.ts` fails if one resolves empty.
- The webview channel types are hand-written in `packages/protocol/src/webview.ts`; `06 §10.2` says both unions are generated. Tracked in `docs/notes/spec-debt.md` for `TASK-035`.
- The webview CSP allows only the nonced entry script, so Vite builds one bundle (`codeSplitting: false`) and the webview imports `pixi.js/unsafe-eval`, Pixi's no-eval polyfill. The hosted fixture import is only executed by the standalone harness, but it is inlined into the single bundle.
- Packaged `media/webview` is populated by `pnpm -C packages/extension package:webview`; there is no VSIX packaging step yet. In F5 the extension reads `../webview/dist`. The manifest's `media/tessera.svg` resolves inside `packages/extension`.
- Fixture golden/scene are now 39 graph nodes / 72 edges (38 visible scene nodes / 12 wires) because workspace, crate and `src` directory nodes wrap the adapter graph; `spec-debt` row 4 still tracks module-body file parenting (`src/other.rs` stays under `external`). The engine indexes a virtual workspace root's member crates only (Tessera repo: 18); nested standalone fixtures are not workspace members.
- The manual F5 check opens `fixtures/rust-small` as the workspace; the extension finds `target/debug/tessera-engine` by walking up from that folder and sends the workspace URI in `initialize`, so the engine indexes the real folder. `TESSERA_FIXTURE` is gone.
- `Tessera: Open Map` is a singleton per activation but has no `WebviewPanelSerializer`; closing the tab or reloading the window loses camera/selection. Multi-column/multi-panel behavior is deferred.
- Scopes, Overlays and Index are one-item stubs; indexing progress now shows in the status bar, not the Index view. Overlays points at a forward `TASK-040`, which is not in `TASKS.md` yet; TASK-015 covers Scopes/trace.
- The host smoke test only covers activation, command registration and the `Tessera Map` tab. It deliberately does not read the webview DOM or assert the CSP; those stay unit/harness tests. The panel's rendering is still manual.
- The host test pins VS Code 1.96.0 and downloads ~142 MB into `.vscode-test/` on first run; CI does not cache it yet. Locally it ran on `DISPLAY=:0` because `xvfb-run` is not installed; CI uses `xvfb-run -a`.
- Mocha is pinned to 11.7.5 (CommonJS) because VS Code 1.96's extension host runs Node 20; Mocha 12 is ESM-only.
- `pnpm ui:capture` is local-only and not in CI. It downloads VS Code + ChromeDriver into `test-resources/` (ignored) and writes `docs/design/ui/{dark,light,hc}.png` plus `pan.mp4`.
- The UI capture switches themes through `workbench.colorTheme` in the test instance's user settings followed by `Developer: Reload Window`, not the theme quick pick (the picker reordered its recent items under WebDriver). `hc` uses `Default High Contrast`.
- `pan.mp4` is encoded from WebDriver screenshots (8 fps, 4 s) through ffmpeg because x11grab recorded a black occluded root on the shared display. `@vscode/vsce-sign` is allowed in `pnpm-workspace.yaml` via `allowBuilds` because ExTester depends on `vsce`.
- The first scene is requested without a camera, so it is the whole 35-node scene. Filtered scenes are full replacements, not patches, and the webview keeps its camera via `initialCamera`; there is no caching or LOD work yet.
- Camera `x/y` is treated as the viewport centre everywhere in this path; the centre-vs-top-left ambiguity is spec-debt row 10. `scripts/gen-scene-fixture.mjs` initializes the fixture workspace, calls `index/start`, waits for `index/ready`, then sends an explicit camera; `fixtures/scene-module.json` and `docs/design/screenshots` are regenerated after graph-shape changes (now 38 scene nodes / 12 wires).
- `index/ready` stats use `GraphStats` (`files` counts discovered `.rs` files, `byKind` string keys, `nodes`/`edges` from the merged graph); oversized and refused paths are reported as `index/progress` messages with stage `discover`. A second `index/start` returns the existing job id and emits no notifications.
- Quench conflict: 04 §4.2 says 60 quench iterations, 04 §4.6 says one pass plus up to three. `tess-layout` now runs four area-sorted displacement passes with 0.5 snapping and bottom-up bounds, then a step-6 repeat that spreads or packs a parent whose children still overlap. The optional edge-alignment pass is the only quench step still missing (`shortcut:` in `lib.rs`); tests assert no sibling overlap on the synthetic graph and the fixture. Settle the spec conflict before visual tuning.
- `tess-layout` fresh layouts are deterministic shelf packs (no force simulation) and shrink-wrap every container by child bounds + padding; forests use a synthetic workspace root that shelf-packs real roots and is excluded from positions/scene. The pinned/update path keeps barycenter placement, force (only for levels ≤ 64 active nodes; `shortcut:` in `lib.rs`) and quench; repulsion is still exact O(n²) (Barnes-Hut deferred). Leaf sizes use the conservative 44 + 11.5/char heuristic rather than metrics (`spec-debt` row 5 remains).
- Childless file nodes are hidden in the scene (`shortcut:` in `scene.rs`); `TASK-027` should parent module-body declarations to the file. The layout still allocates a slot for the hidden file, so its container can have a gap.
- `EngineClient` times out a request at 30 s (`06 §8`) and rejects with `-32003` (Cancelled). 06 §8 requires the timeout but names no code; `-32003` is the closest in `06 §12`.
- CI emits a Node 20 deprecation annotation for `actions/checkout@v4`, `actions/setup-node@v4` and `pnpm/action-setup@v4`. Current majors: checkout **v7**, setup-node **v7**, pnpm/action-setup **v6**. Bump as its own chore **after `TASK-029`** — one action at a time, verified by CI, because inputs can change between majors.

## Decisions

- **Name:** Tessera. Alternatives considered: Cairn, Holon, Sextant, Cartogram, Armature.
- **Scope:** VS Code extension + Rust sidecar + WebGL webview, as specified.
- **Languages v1:** Rust, TypeScript, JavaScript, Python, Java, Go.
- **License:** MIT, copyright © 2026 Vedesh Padal.
- **Attribution:** etchpad is credited as the concept inspiration; no assets or code are copied. See `CREDITS.md`.
- **Step 0 of the audit (all approved):** no `onStartupFinished` (C13); virtual documents in the built-in diff editor (C4); no coordination file, read-only second window (G5); **zero telemetry in v1** (G8); strings externalized from day one (G9); `none` provider added, `custom` removed (C16); Phase 0 is 4 weeks, total stays 42 (C18); local socket with a short hashed path (G3).
- **Docs freshness:** `AGENTS.md` and `STATE.md` every loop; `README.md`/`ROADMAP.md` status at milestone boundaries; the spec only via a spec-change task. See `AGENTS.md` §Docs to keep current.
- **Scaffold shape:** `tess-daemon` is lib + bin (`tessera-engine`) so the dispatcher is unit-testable; `tess-cli` is bin-only (`tessera`). Node 26, pnpm 12.29.0, Rust 1.100.1.
- **Webview stack:** Vite + React 19 + PixiJS 8, `base: "./"` so one bundle serves both `file://` and a webview URI. The canvas is imperative Pixi; React owns only the shell. Screenshots and the bench are local-only scripts, not CI gates.
- **Strict webview CSP:** the 04 §11.2 nonce policy. Vite emits one bundle because dynamic script chunks have no nonce; Pixi's `pixi.js/unsafe-eval` entry installs no-eval polyfills, so the CSP needs no `'unsafe-eval'`.
- **Lazy engine:** activation registers the panel command and the three stub views only; the engine starts when `Tessera: Open Map` opens the panel, not on `workspaceContains`.
- **Map surface:** `Tessera: Open Map` owns one editor-tab `WebviewPanel`; the sidebar keeps the Tessera container with Scopes, Overlays and Index stubs instead of a map view.
- **Host smoke test:** real VS Code 1.96.0 on `fixtures/rust-small`, command + singleton tab only; no webview DOM and no CSP assertion. Mocha 11 CJS is pinned for the host's Node 20.
- **First scene:** `layout/scene` without a camera means the whole scene. The webview fits the returned extent, then its camera is the loaded-window baseline; filtered requests fire only when the new world window leaves that baseline, debounced 150 ms.
- **UI capture:** local-only ExTester script; themes by user-setting + reload, video by WebDriver frames + ffmpeg. It is deliberately not a CI gate until stable.
- **Workspace index:** one canonical root from the first `initialize` workspace folder; `ignore` walk with default excludes and caps, `Cargo.toml` discovery, Rust adapter crate parsing, one merged graph/layout, `index/start` → reply → progress* → ready; scene gated on `-32000` before ready.
- **Forest layout:** a synthetic workspace root contains all real roots, shelf-packs them deterministically, and is never a scene node.
- **Shelf packing:** fresh layouts shelf-pack every container by actual child sizes and shrink-wrap bounds; Module leaf widths are `max(120, 44 + 11.5 × chars)` (height 36, no cap), Architecture/Package use level-specific card metrics, and container widths include a header-label+count floor at each band anchor.
- **Cross-crate imports:** resolved after all crates parse by `tess-lang-rust::imports` from `parse_crate_with_sources` (file source + adapter module scope); target crate roots use `[lib] name` or hyphen-normalized package name, direct node lookup prefers declaration > module > file > crate root, and `pub use` re-export aliases are followed inside the target crate. Only `imports`/`re_exports` edges from importing file nodes with whole-statement evidence are emitted; external/unknown/intra-crate paths drop, IDs/aggregation follow existing sorted BTreeMap defaults, and the daemon merges edges before dedupe/layout/scenes.
- **LOD switching:** scenes are filtered by visible kind (Architecture: workspace/package/crate/directory/external; Package: + file/module; Module: all; Code: Module set) with base edges only between visible endpoints and `aggregates` empty until TASK-045. Level follows zoom via `levelForZoom` hysteresis; tabs/Ctrl+1..4 move to anchors 0.12/0.40/1.00/1.60 preserving viewport centre; `level/changed` requests the new level immediately; hosted totals stay from the first uncameraed scene.
- **Scene capture:** standalone harness accepts `?scene=<url>` (and harness-only `?camera=x,y,zoom`) after the hosted branch; `scripts/scene-capture.mjs` serves dist + scene over localhost, captures stills and records a real mouse wheel/drag video.
- **Workspace scaffold:** one workspace node (`workspace::<folder>`), one crate node per `[package] name` crate, workspace-relative directory nodes for parsed file paths; root virtual workspaces use `[workspace] members` instead of a crate node, and only new nodes/contains edges are added to the Rust adapter output.
- **Rust edition 2024** (ADR-0006): resolver 3, `unsafe_op_in_unsafe_fn` warn-by-default (moot under `unsafe_code = "forbid"`), `gen` reserved, RPIT captures all in-scope lifetimes. Reversing it is a new ADR.

## Next 3 tasks

- `TASK-045` — Aggregate and filter edges per level.
- `TASK-047` — Code LOD source cards.
- `TASK-035` — Spec reconciliation (10 ledger rows).

## How to run

```bash
pnpm install --frozen-lockfile
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all -- --check
node scripts/gen-protocol.mjs --check
node scripts/gen-tokens.mjs --check
node scripts/gen-scene-fixture.mjs --check
pnpm test
node scripts/check-refs.mjs
node scripts/gen-index.mjs --check
pnpm -C packages/extension test:host   # CI wraps this in xvfb-run -a
./scripts/dev.sh
```

Local visuals (not CI): `node scripts/screenshot.ts`, `node scripts/bench.ts 120`.

## Notes for the next session

- Read `AGENTS.md` first, then `docs/spec/INDEX.md` (generated — never hand-edit it).
- `TASK-009` adds hover and selection on top of `packages/webview/src/renderer.ts`; keep `mountCanvas(host, scene)` as the seam and preserve the `__TESSERA_READY__` / `__TESSERA_STATS__` / `__TESSERA_PAN_STEP__` harness signals that `scripts/screenshot.ts` and `scripts/bench.ts` wait on.
- Regenerate the committed scene with `cargo build -p tess-daemon && node scripts/gen-scene-fixture.mjs`; CI runs `--check`. Do not hand-edit `fixtures/scene-module.json`.
- `scripts/screenshot.ts` needs a local Playwright Chromium (`pnpm exec playwright install chromium`) and a built webview (`pnpm -C packages/webview build`); it is deliberately not a CI step.
- `packages/webview` is ESM (`"type": "module"`); `pnpm test` builds every package before running tests because the webview test reads `dist/index.html`.
- Manual F5: `cargo build --workspace`, `pnpm -C packages/webview build`, open `fixtures/rust-small` as the workspace, then launch the extension host. `Tessera: Open Map` opens/reveals the editor panel and starts the engine lazily. There is no automated VS Code view test.
- The narrow capture is `docs/design/screenshots/module-dark-narrow.png` (480×800); `scripts/screenshot.ts` asserts stats/hint are `display: none` before writing it.
- The extension and the Rust workspace are both 0.1.0, so the status bar's engine version matches `package.json`.
- Hosted mode is selected by `acquireVsCodeApi`; it posts `ready`, waits for `scene`, applies `theme/changed`, and posts `camera/changed`. The fixture is imported only by the standalone branch in `main.tsx`.
- Package the bundle with `pnpm -C packages/extension package:webview` before a VSIX; development reads `../webview/dist`.
- Host test: `pnpm -C packages/extension test:host` (CI: `timeout 8m xvfb-run -a ...`). It downloads VS Code 1.96.0 to `.vscode-test/`, opens `fixtures/rust-small`, runs Mocha from `dist/host-test/suite`, and exits when the suite finishes. `run.ts` clears `ELECTRON_RUN_AS_NODE` so agent shells do not launch VS Code as Node.
- `dist/host-test` is deliberately `.spec.js`, so `node --test dist` does not try to run the Mocha suite.
- `SceneRequest.camera` is optional. `scene-request.ts` owns the no-camera first request, the 200-unit world window, containment and the 150 ms debouncer; its unit tests cover the burst and cancel paths.
- On a filtered scene, `HostedApp` passes the latest camera to `App`/`mountCanvas` as `initialCamera`; the renderer uses `cameraFromState` instead of refitting, so the camera does not jump.
- `pnpm ui:capture` builds the workspace, runs `scripts/ui-capture.mjs`, and writes `docs/design/ui/{dark,light,hc}.png` and `pan.mp4`; the three images are 1280×800 and the video is 4 s. It needs a display and `ffmpeg`/`ffprobe`; `test-resources/` holds ExTester's downloads and ignores all of it.
