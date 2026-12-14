# TASK-036 — loop log

## 2026-12-14 — run 1

### Cycle 1 — builder's account (run 34)

**In short**
- It was asked to prove the extension actually activates and opens its map in a real VS Code, not just in unit tests.
- It did: VS Code 1.96.0 opens the Rust fixture, finds the command, runs it twice and sees one `Tessera Map` tab.
- The test stops at the extension surface: no webview DOM, no CSP, no screenshot.

Commits: `fc9df51`
Claimed: `@vscode/test-electron` host runner on `fixtures/rust-small`; Mocha suite; command registration + singleton tab assertion; `.vscode-test/` cache; `xvfb-run -a` CI step with an 8-minute timeout; Mocha 11 pinned for the host's Node 20.
Verified: host suite 1 passing locally on `DISPLAY=:0` and in CI under xvfb; 13 extension unit tests; 8 protocol + 5 design + 12 webview tests; 43 Rust tests; clippy/fmt/codegen/scene/doc checks; CI 49312623682 green.
Findings: the agent shell exports `ELECTRON_RUN_AS_NODE=1`, so the launcher clears it before spawning VS Code; without that, VS Code ran as Node and tried to require the workspace. `TabInputWebview.viewType` is `mainThreadWebview-tessera.map`, so the test checks the suffix. Local `xvfb-run` is absent; the same suite ran on the existing display, and CI uses xvfb.
Plan delta: direct devDeps are exactly the four named packages; mocha is 11.7.5 rather than 12 because 12 is ESM-only.
Verdict: done. Next: TASK-031.
