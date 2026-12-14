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

### Cycle 1 — review (run 41)

**In short**
- It was asked for a way to see the real indexed repo in the browser harness, with video and still frames.
- It did: one script starts the engine, hands the real scene to the harness, and writes fit/close-up/anchor stills plus a 13 s zoom video; the default fixture and hosted paths are untouched.
- The real close-up confirms the packing fix: `tess-layout` is a tight, readable crate at 0.55×, though its wires and a couple of long headers still need the next tasks.

Commits: `c787044`
Verified: 6 stills 1280×800 (`repo-fit`, `repo-closeup`, `repo-z0.12/0.40/1.00/1.60`), `repo-zoom.mp4` 13.44 s (~738 KB, ffprobe); script source has no hardcoded scene counts; default capture rerun last for the Tessera scene (793 blocks / 318 wires / 18 crates); CI 49375029143 and Docs 49375029103 green. Viewed `repo-fit.png` and `repo-closeup.png`: close-up shows real crate/directory/file/module nesting with `tess-layout` names legible at 0.55; fit view shows one workspace with shelf-packed crates and no labels yet (Module LOD at 0.12×).
Findings: no must-fix. Nit — fixed `repo-*` names mean a fixture run overwrites the repo stills until the default run is repeated (documented in the script/log). Nit — `repo-closeup.png` still truncates the `tess-lang-typescript` crate header and shows dense cross-crate wires; header fit is folded into TASK-034, wires into TASK-045.
Plan delta: TASK-034 scope widened to `packages/extension/**` (the webview channel and scene request live there); channel `isScene` currently only accepts `level === "module"`.
Verdict: done. Next: TASK-034.
