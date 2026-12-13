# TASK-029 — loop log

## 2026-12-13 — run 1

### Cycle 1 — builder's account (run 29)

**In short**
- It set out to put the Module-LOD scene on a canvas, with pan, zoom and theme captures.
- It did: the webview draws the fixture's 36 blocks and 12 wires, and the three screenshots are committed.
- One CI run caught that the fixture depended on the checkout path; the seed now uses a relative path and CI is green.

Commits: `3e06363`, `d8d224d`
Claimed: Vite + React + PixiJS with `base: "./"`; engine-generated `fixtures/scene-module.json`; containers, blocks, glyphs, screen-space labels, dot grid, confidence-styled Bézier wires and arrowheads; pan/zoom with dirty rendering; light/dark/HC `data-theme` with concrete VS Code fallbacks; `scripts/screenshot.ts` (1280×800, non-blank checks) and `scripts/bench.ts`.
Verified: 38 Rust + 6 extension + 5 design + 7 webview tests; `pnpm test`; clippy; fmt; protocol/tokens/scene/doc checks; three screenshots (278–300 sampled colors, 43% covered); bench 0.20 ms median / 0.90 ms p95 over 120 frames; CI 49146177807 green.
Findings: the daemon mixes `TESSERA_FIXTURE` into the layout seed, so the generator now spawns it from the repo root with a relative path; the first CI run (`3e06363`) failed the new fixture check before that fix. Nit: the bench times the pan + render call because headless Chromium throttles `requestAnimationFrame` to ~12 Hz.
Plan delta: screenshots and bench stay local-only; CI checks the fixture, builds the package and runs the unit tests.
Verdict: done. Next: TASK-009.

### Cycle 1 — review (run 29)

**In short**
- The canvas exists and all three themes work, but the map is unreadable at a glance: the outer container is three to four times larger than its contents, so everything is shrunk into a corner and labels collapse to "manhat…".
- The structure is right; the sizing is not.

Commits: `3e06363`, `d8d224d`
Verified: three 1280×800 PNGs with distinct hashes; every `--vscode-*` variable defined per theme; non-blank pixel probe; 38 Rust + 18 TS tests; CI 49146369822 green; bench 0.20 ms median / 0.90 ms p95 (the render call, not the compositor).
Findings:
- must-fix: block and container sizes are fixed per kind, not computed from content. 09 §5.1 says the layout computes them, minimum leaf 120×36. The root is ~1000×620 while its children occupy ~450×250, so the camera fits empty space and every label ellipsizes.
- must-fix: 04 §4.6 step 5, recompute container bounds, is the deferred half of the quench shortcut; without it containers never shrink.
- nit: `other.rs` renders as an empty card (the TASK-027 modelling note). Hide childless file nodes in the scene, with a shortcut.
- nit: `packages/webview/src/.gitkeep` remains.
Plan delta: TASK-029 scope gains `crates/tess-layout`; the quench shortcut narrows to "bounds pass only".
Verdict: fix first.

## 2026-12-14 — run 2

### Cycle 2 — builder's account (run 30)

**In short**
- It was asked to make the canvas readable: size leaves from their labels, wrap containers after the quench, and hide the empty `other.rs` card.
- It did: the fixture is now 35 visible blocks in a 927×620 root, labels fit at the fitted camera, and the childless file is gone.
- Dense containers still overlap (notably `Point` and `Mode`); the quench displacement and step-6 enlargement remain the next layout fix.

Commits: `02a4d8a`
Claimed: font-free leaf widths (7 px/char, 120–240) and 36 px heights; bottom-up container bounds (children bbox + 10 padding + 24 header, min 120×36); `PADDING` 10; childless file hidden in the scene with the TASK-027 shortcut; regenerated fixture and screenshots; add-node test pins leaves while containers wrap.
Verified: 41 Rust + 6 extension + 5 design + 7 webview tests; clippy; fmt; protocol/tokens/scene/doc checks; fixture 35 nodes / 12 edges; screenshots 393–437 colors, 60–61% covered; bench 0.10 ms median / 0.40 ms p95 over 120 frames; CI 49147540925 green.
Findings: the add-node stability test now distinguishes leaves from containers because container bounds legitimately move; the rename test grows to 21 leaves so one replacement stays above 95%. `external` keeps a gap for the hidden `other.rs` because layout still allocates its slot. Quench overlaps are recorded in STATE and the `shortcut:` comment.
Plan delta: TASK-029 scope already included `crates/tess-layout`; no new dependencies.
Verdict: done. Next: TASK-009.

### Cycle 2 — review (run 30)

**In short**
- The map now fills the canvas and the labels fit; the sizing fix worked.
- But boxes still sit on top of each other — Point's methods, Mode's chips, and the tests container over private_helper.
- Next: finish the quench so overlaps are resolved, not just bounded.

Commits: `02a4d8a`, `2899788`
Verified: 41 tests; extent 927.5×620, down from 2158×1478; three 1280×800 PNGs regenerated with distinct hashes; labels fit; childless files hidden; CI 49147540925 green.
Findings:
- must-fix: siblings still overlap. `Point`'s `new`/`manhattan`/`area` collide, `Mode`'s `Safe`/`Fast` collide, and the `tests` container covers `private_helper`. 04 §4.6's displacement and step-6 enlargement are still missing, and container bounds are computed after collisions without re-resolving.
Plan delta: none.
Verdict: fix first.

### Cycle 3 — builder's account (run 31)

**In short**
- It was asked to finish the quench instead of deferring the overlaps.
- It did: Point, Mode and the tests/private_helper pair are now separated; both the synthetic graph and the fixture have no sibling overlaps.
- The map is wider and more open, but every label is readable and no block covers another.

Commits: `2bf6b63`
Claimed: 04 §4.6 quench with four area-sorted displacement passes, 0.5 snapping and bottom-up bounds; step-6 spread and deterministic grid-pack fallback; no-overlap tests on the synthetic graph and the fixture; fixture and screenshots regenerated.
Verified: 43 Rust + 6 extension + 5 design + 7 webview tests; clippy; fmt; protocol/tokens/scene/doc checks; fixture 35 nodes / 12 edges; screenshots 373–409 colors, 55% covered; bench 0.10 ms median / 0.30 ms p95 over 120 frames; CI 49148498642 green.
Findings: the displacement pass alone oscillated between two obstacles, so the step-6 repeat spreads children and a two-round grid pack is the deterministic last resort. The add-node test still passes because pinned leaves are never moved. The only quench step still missing is the optional edge alignment.
Plan delta: none; no new dependencies.
Verdict: done. Next: TASK-009.

### Cycle 3 — review (run 31)

**In short**
- It was asked to remove the overlapping boxes.
- It did: the quench now resolves overlaps in four fixed passes, and a test proves no sibling overlaps.
- The map is readable; the remaining gaps are wire routing around containers and the 60-vs-4 quench conflict, both recorded.

Commits: `2bf6b63`, `7bf208f`
Verified: 43 tests; no-overlap assertions on the synthetic graph and the fixture; extent 1263.5×820.5; three screenshots regenerated; bench 0.10 ms median / 0.40 ms p95; CI 49148498642 green.
Findings: none must-fix. Nit: wires cross containers; 04 §7.1's corner detour is deferred. Nit: the 60-iteration vs four-pass quench conflict stays in STATE.
Plan delta: none.
Verdict: done. Next: TASK-009.
