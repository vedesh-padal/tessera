# State

> The agent's working memory. Update at the end of every loop. Keep it short.

## Current milestone

**M1 — foundation. The engine serves a Module scene; TASK-009 adds interaction.**

The workspace builds; the engine parses the fixture, lays it out and serves a 36-node / 12-wire Module scene over `layout/scene`. No renderer yet.

## Done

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
- [x] `TASK-008` scene payload: `SceneRequest`/`GraphScene` in the generated schema; `tess-layout::build_scene` at Module LOD with viewport culling and Bézier routes; `layout/scene` over stdio with unknown-canvas errors. 36 nodes / 12 edges for the fixture.
- [x] `TASK-007` deterministic layout: containment tree from `contains`, per-kind sizes, 300/120 iterations per level, exact repulsion, edge attraction, gravity, collision and quench, 0.5 snap, 1-unit-quantized hash; pinned previous positions keep ≥95% stable. CI green at `cc7cd88` (run 49141136146).
- [x] `TASK-025` Rust rows: `union`, `type_alias`, `constant`, `static`, `macro`; `Visibility` + `NodeFlags` on `CodeNode`; `#[path]` module parsed from `src/other.rs`; 37-node golden with visibility/isTest columns. CI green at `a4de91d` (run 49135302039).
- [x] `TASK-006` Rust edges: `calls`, `references`, `imports`, `re_exports`, `implements` with evidence ranges and edge IDs per 03 §4.2; 11-row golden plus macro, external-import, ambiguity and no-exact tests. CI green at `021960e` (run 49134523049).
- [x] `TASK-005` Rust nodes: `tess-lang-rust` parses `fixtures/rust-small` into `file`, `module`, `struct`, `trait`, `enum`, `function`, `method`, `field` with byte ranges and IDs from `03 §4.1`; 15-row golden (including enum variants and two `Self`-returning constructors) plus re-parse, line-shift, duplicate-method and malformed-input tests. CI green at `4f6730c` (run 49130155438).
- [x] Rust edition 2024 (ADR-0006): `02 §6.2`, `[workspace.package]`, `resolver = "3"` and `rustfmt.toml` all on 2024; no `cargo fix --edition` changes were needed.
- [x] `TASK-024` codegen: `schemars` behind the `schema` feature emits `packages/protocol/schema.json`; `packages/protocol/tools/render.mjs` renders `src/index.ts`; both committed and checked in CI; the extension imports `@tessera/protocol` and no hand-written handshake type remains. CI green at `8dc1596` (run 49127396418).
- [x] `TASK-004` handshake: `Content-Length` framing + JSON-RPC envelope in `tess-protocol`; dispatcher in `tess-daemon`; `tessera-engine` binary; `EngineClient` + stdio spawn + status bar in `packages/extension`. 12 Rust tests, 5 TS tests. CI green at `7fd857a` (run 49122013238); hardened with a 30 s request timeout, a spawn-error path, a 64 MB reply cap and a 10 s integration deadline.

## In progress

- [ ] `TASK-008` CI green on push (local: 38 Rust tests, clippy, fmt, codegen, tokens and doc checks pass).

## Blocked

- (none)

## Known issues

- The spec is intentionally more precise than the public etchpad site in places; where behavior is unknown it chooses a defensible default and marks it as a design decision.
- `02 §10` decision IDs are `D1–D10` (they collided with `docs/adr/NNNN`); the ledger at `02 §10.1` records the mapping.
- `tess-mcp` is a library today; the binary that exposes it is `tessera mcp` in `tess-cli` (`02 §7.1`, `05 §23.1`). Nothing links it yet.
- TypeScript is pinned to 5.9.3, not 7.x. Evaluate TS 7 before `TASK-008`, when `packages/webview` gives a second consumer to test the compiler change against.
- Protocol types are generated: `node scripts/gen-protocol.mjs` writes `packages/protocol/schema.json` and `src/index.ts`, both committed and never hand-edited; CI runs `--check`. `PROTOCOL_VERSION` comes from the schema's `x-protocol-version`, emitted from the Rust constant, so the literal `1` has one source.
- zod validators (02 §7.1) are deferred; the generated header carries the `shortcut:` marker naming the trigger. The renderer handles only the schemars subset it was written for (`shortcut:` in `tools/render.mjs`); switch to `json-schema-to-typescript` when `allOf` or a recursive `$ref` appears (`oneOf`, `const` and `prefixItems` are handled).
- Tests compile into `packages/extension/dist` (`shortcut:` marker in `tsconfig.json`); `.vscodeignore` must exclude them before packaging.
- The daemon loads the fixture through `TESSERA_FIXTURE` (`shortcut:` in `dispatcher.rs`); a real `index/start` replaces it. Only Module LOD is served, scene metrics are zeros, and `SceneEdge.points` generates as `number[][]` rather than a tuple.
- Quench conflict: 04 §4.2 says 60 quench iterations, 04 §4.6 says one pass plus up to three. `tess-layout` runs three collision-only passes (`shortcut:` in `lib.rs`); settle the spec before visual tuning.
- `tess-layout` is deterministic but not fast: repulsion is exact O(n²) (Barnes-Hut deferred), there is no persistence, sizes come from a per-kind table rather than metrics, and incremental relaxation is simplified to pinned previous positions plus a barycenter for new nodes.
- `EngineClient` times out a request at 30 s (`06 §8`) and rejects with `-32003` (Cancelled). 06 §8 requires the timeout but names no code; `-32003` is the closest in `06 §12`.
- CI emits a Node 20 deprecation annotation for `actions/checkout@v4`, `actions/setup-node@v4` and `pnpm/action-setup@v4`. Current majors: checkout **v7**, setup-node **v7**, pnpm/action-setup **v6**. Bump as its own chore **after `TASK-024`** — one action at a time, verified by CI, because inputs can change between majors.

## Decisions

- **Name:** Tessera. Alternatives considered: Cairn, Holon, Sextant, Cartogram, Armature.
- **Scope:** VS Code extension + Rust sidecar + WebGL webview, as specified.
- **Languages v1:** Rust, TypeScript, JavaScript, Python, Java, Go.
- **License:** MIT, copyright © 2026 Vedesh Padal.
- **Attribution:** etchpad is credited as the concept inspiration; no assets or code are copied. See `CREDITS.md`.
- **Step 0 of the audit (all approved):** no `onStartupFinished` (C13); virtual documents in the built-in diff editor (C4); no coordination file, read-only second window (G5); **zero telemetry in v1** (G8); strings externalized from day one (G9); `none` provider added, `custom` removed (C16); Phase 0 is 4 weeks, total stays 42 (C18); local socket with a short hashed path (G3).
- **Docs freshness:** `AGENTS.md` and `STATE.md` every loop; `README.md`/`ROADMAP.md` status at milestone boundaries; the spec only via a spec-change task. See `AGENTS.md` §Docs to keep current.
- **Scaffold shape:** `tess-daemon` is lib + bin (`tessera-engine`) so the dispatcher is unit-testable; `tess-cli` is bin-only (`tessera`). Node 26, pnpm 12.29.0, Rust 1.100.1.
- **Rust edition 2024** (ADR-0006): resolver 3, `unsafe_op_in_unsafe_fn` warn-by-default (moot under `unsafe_code = "forbid"`), `gen` reserved, RPIT captures all in-scope lifetimes. Reversing it is a new ADR.

## Next 3 tasks

- `TASK-008` — Scene payload + webview render.
- `TASK-009` — Hover + selection.
- `TASK-010` — Java adapter: Maven/Gradle modules.

## How to run

```bash
pnpm install --frozen-lockfile
cargo build --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
pnpm -r --if-present build
node scripts/check-refs.mjs
node scripts/gen-index.mjs --check
```

## Notes for the next session

- Read `AGENTS.md` first, then `docs/spec/INDEX.md` (generated — never hand-edit it).
- `TASK-004` owns the first real code: framing + `initialize` / `initialized` / `health` / `shutdown` in `crates/tess-protocol`, `crates/tess-daemon`, `packages/extension/src/engine`.
- `tess-daemon`'s `run()` is a stub; the unit tests for the dispatcher go against the library, the integration test spawns `tessera-engine`.
- Do not add a package `build` script until there is something to build; `--if-present` is deliberate.
