# TASK-046 — loop log

## 2026-12-15 — run 1

### Cycle 1 — builder's account (run 46)

**In short**
- It was asked to capture the real indexed repo scene in the built standalone harness so design/tasks can inspect the real map, not just the fixture.
- It did: `scripts/scene-capture.mjs` drives the engine JSON-RPC flow (initialize with folder, initialized, index/start, wait index/ready, camera-less Module layout/scene), serves built dist + scene over ephemeral localhost, and Playwright Chromium 1280×800 dark captures fit/closeup/anchor stills and a real wheel/drag zoom video.
- The harness accepts harness-only `?scene=<url>` and `?camera=x,y,zoom` after the hosted branch; no-query still imports fixtures/scene-module.json and hosted mode ignores the query. Added `pnpm scene:capture`.

Verification: repo run printed 822 graph nodes / 1427 edges (18 crates, 1 workspace) and 793 visible blocks / 318 wires / 18 visible crates, focus crate `tess-layout` at (2296.8, 2459.0); wrote repo-fit.png, repo-closeup.png (zoom 0.55), repo-z0.12/0.40/1.00/1.60.png and repo-zoom.mp4 (13.44 s, 1280×800, ~738 KB) with all six stills non-blank. Fixture run (`node scripts/scene-capture.mjs fixtures/rust-small`) printed 39 graph nodes / 72 edges and 38 visible blocks / 12 wires, one crate, focus fallback workspace `rust-small`; exit 0 with non-blank stills and 11.04 s mp4. Re-ran default repo capture last so committed repo-* artifacts are the Tessera scene. Also ran `node scripts/screenshot.ts`, `node scripts/gen-scene-fixture.mjs --check`, `pnpm test`, `cargo test --workspace`; hosted-mode check with `acquireVsCodeApi` and a scene query stayed at "Waiting for the scene…" without loading the query.

Findings: output names are fixed `repo-*`, so the fixture verification overwrites repo artifacts and default repo run must be last. Headless recording of the ~3 s scripted sequence produced a ~13 s video (25 fps, <1 MB) due to slow software WebGL/Playwright capture; duration is still ≥2 s and film shows fit → crate zoom/drag → zoom back. The harness camera query is standalone-only; product renderer/extension/ui:capture untouched. `pnpm scene:capture` is local-only, not in CI.
Verdict: done. Next: TASK-034.
