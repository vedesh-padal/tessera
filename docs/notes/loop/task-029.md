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
