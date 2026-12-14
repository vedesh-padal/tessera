# TASK-044 — loop log

## 2026-12-15 — run 1

### Cycle 1 — builder's account (run 45)

**In short**
- It was asked to replace uniform max-child grid sizing with deterministic shelf packing and size leaves for the conservative 9 px label metric.
- It did: `LayoutTree` and fresh layout share `shelf_pack`; every container shelf-packs its children by actual sizes with `PADDING` gaps and shrink-wraps; leaf width is `max(120, 44 + 11.5 × chars)` with height 36 and no upper cap; the synthetic forest root shelf-packs real roots too.
- It kept the pinned/update path (barycenter + force/quench for previous positions) and the >64 active-node force shortcut. The Tessera repo layout now fits 4246×6084 with 18 crates and adjacent gap 10 (was ~21912×18459); every crate has a neighbor within 2×PADDING.

Tests: `crates/tess-layout/tests/shelf.rs` (tiny vs large crate adjacency, packed bounds+padding for every container, forest shelf adjacency, conservative label fit for every leaf length 1..=32 at zoom 0.55 and 1, fixture leaf labels); `determinism.rs` leaf-width expectation updated (no 240 cap); all workspace tests, pnpm tests, clippy, fmt, protocol/token/scene/doc checks, host smoke test pass. `fixtures/scene-module.json` regenerated with `node scripts/gen-scene-fixture.mjs` (38 nodes / 12 wires); all four `docs/design/screenshots` regenerated with `node scripts/screenshot.ts`.

Findings: fresh shelf layouts need no force/quench movement (gaps of 10 > collision padding 8), so the previous exact O(n²) force path stays only on the pinned update path. The conservative metric treats the glyph as one symbol; actual renderer label logic was left untouched as required. Spec-debt row 5 remains for TASK-035.
Verdict: done. Next: TASK-046.
