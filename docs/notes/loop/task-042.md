# TASK-042 — loop log

## 2026-12-14 — run 1

### Pre-fix reproduction

Drove `target/debug/tessera-engine` against this repository root with
`initialize` (workspace folder `file:///.../tessera`), `index/start`, waited for
`index/ready`, then requested `layout/scene` without a camera:

- `stats`: 782 nodes, 1348 edges, 46 `.rs` files, 0 parse errors (multiple crate roots)
- `sceneNodes`: **0**, `sceneEdges`: **0**, extent `0 × 0` (the graph is a forest, so
  `LayoutTree::build` returned `None`)

## Post-fix reproduction

Re-ran the same driver after adding the synthetic workspace root:

- `stats`: 783 nodes, 1349 edges (the extra field comes from the new
  `LayoutTree::synthetic_root` field in the repo source), 46 files
- `sceneNodes`: **754**, `sceneEdges`: **300**, extent `53027.5 × 17438.5`
- `indexMs`: 761 ms (debug build; the forest path skips the exact force pass
  above 64 same-depth nodes, single-root is unchanged)

## Verification

- `cargo test -p tess-layout`: 8 determinism tests + new forest test + 7 scene
  tests (including two-crate multi-root scene, `parentId: null` for both roots,
  synthetic root absent) pass.
- `node scripts/gen-scene-fixture.mjs --check`: fixtures/scene-module.json is
  current (35 nodes, 12 edges), so the single-root scene and hash are unchanged.
- `cargo test --workspace`, clippy, fmt and protocol/scene checks pass.
