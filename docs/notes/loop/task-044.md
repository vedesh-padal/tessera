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

### Cycle 1 — review (run 40)

**In short**
- It was asked to stop spreading crates in uniform max-sized cells and to size blocks so names fit.
- It did: containers now shelf-pack children tightly by size, and leaf widths fit a 32-character name at 9 px down to zoom 0.55; the Tessera workspace shrank from ~22.7k×18.5k to 4.2k×6.1k with every crate within 10 px of a neighbour.
- Nit to carry forward: some long container headers still ellipsize at low zoom; per-level layout should fit headers at each band anchor.

Commits: `89f98d0`
Verified: 66 Rust tests + pnpm tests; `node scripts/gen-scene-fixture.mjs --check` (38 nodes, 12 wires); `node scripts/screenshot.ts` passes and the four screenshots are regenerated; engine probe on Tessera: 822 nodes / 1427 edges, scene 793 nodes / 318 wires, extent 4246×6084, fit zoom 0.12 at 1160×740 (0.13 at 1280×800), 18 crates with all nearest-neighbour gaps 10.0; conservative 0.62 em label check on 721 scene leaves has 0 failures at zoom 0.55. CI 49372665974, Docs 49372666020 green.
Findings: no must-fix. Nit — 4 of 149 container headers overflow the conservative 10 px header at zoom 1 (`OutgoingNotification`, `ClientCapabilities`, `BoundaryDirection`, `tess-lang-typescript`) and 50 of 149 at zoom 0.55; TASK-034 should widen containers to fit header labels + count at each band anchor. Nit — fresh layout is now pure recursive shelf packing and no longer runs force/quench; the pinned/update path keeps them (deterministic, accepted). STATE.md's In progress/next-3 were stale; corrected in this close.
Plan delta: none.
Verdict: done. Next: TASK-046.
