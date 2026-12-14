# TASK-030 — loop log

## 2026-12-14 — run 1

### Cycle 1 — builder's account (run 32)

**In short**
- It set out to put the existing canvas inside VS Code instead of only the screenshot harness.
- It did: `tessera.map` starts lazily, asks the engine for `layout/scene`, and the hosted webview waits for that scene behind a nonce-only CSP.
- The hosted path was smoke-tested in Chromium with the exact CSP; the VS Code view itself still needs the manual F5 pass.

Commits: `69d25d5`
Claimed: `tessera.map` provider and `Tessera: Open Map`; hosted/scene handshake (`ready`, `scene`, `theme/changed`, `camera/changed`); `EngineClient.scene()`; `TESSERA_FIXTURE` workspace root; dev/packaged bundle roots; 04 §11.2 CSP and per-load nonce; brand mark at the extension media path; HTML/CSP and channel tests.
Verified: 8 protocol + 11 extension + 5 design + 11 webview tests, 43 Rust tests; clippy; fmt; codegen/tokens/scene/doc checks; hosted Chromium smoke: ready → scene → 35 blocks/12 wires, camera/changed posted, no CSP errors; CI 49302664134 green.
Findings: the nonce-only CSP blocks dynamic chunks, so Vite emits one bundle; Pixi's default eval check rejects the CSP, so `pixi.js/unsafe-eval` installs its no-eval polyfills. The channel unions are hand-written, which is `06 §10.2` debt (row 9). The packaged `media/webview` path is populated by `package:webview`; VSIX wiring is still missing. Manual F5 must open `fixtures/rust-small` as the workspace because `TESSERA_FIXTURE` is the workspace root.
Plan delta: hand-written channel types added under `packages/protocol/src/webview.ts`; spec-debt row 9 records the codegen gap.
Verdict: done, with the manual F5 check still to be run. Next: TASK-031.

### Cycle 1 — review (run 32)

**In short**
- It was asked to put the map inside VS Code, not just in a screenshot harness.
- It did: the extension registers the Map view and an Open Map command, the webview switches to hosted mode, and the CSP matches the spec exactly.
- One thing stays manual: seeing it in VS Code needs an F5 run; the pieces are unit-tested.

Commits: `69d25d5`, `ef6a642`
Verified: provider registered for `tessera.map`; `tessera.openMap` contributed; hosted mode posts `ready` and waits for `scene`; CSP matches 04 §11.2 exactly, including `style-src 'unsafe-inline'`; nonce per load; one Vite bundle so the nonce CSP holds; `media/tessera.svg` resolves; 43 Rust + 35 TS tests; CI 49302664134 green; hosted path smoke-tested in Chromium.
Findings: none must-fix. Nit: channel types are hand-written inside the generated protocol package (spec-debt row 9). `TESSERA_FIXTURE` still points at the workspace root.
Plan delta: none.
Verdict: done. Next: TASK-031.
