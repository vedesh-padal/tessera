# TASK-041 — loop log

## 2026-12-14 — run 1

### Cycle 1 — builder's account (run 35)

**In short**
- It was asked to stop inventing a viewport for the first scene.
- It did: a camera-less `layout/scene` now returns all 35 nodes and the full extent; the webview fits once, then its camera drives debounced filtered requests.
- The camera origin is now recorded as spec debt rather than silently guessed.

Commits: `60e29ee`
Claimed: optional `SceneRequest.camera`; whole-scene request/response; first load omits the camera; webview fits the extent and preserves the camera on filtered scenes; loaded-window containment + 150 ms debounce; spec-debt row 10.
Verified: 6 layout scene tests including the null camera; daemon no-camera 35-node scene; 18 extension tests including the burst/cancel debounce; 13 webview tests including `cameraFromState`; host smoke test; 43 Rust tests; clippy/fmt/codegen/scene/doc checks; CI 49321918986 green.
Findings: the first fit camera is the baseline, not the whole extent, so a later pan can trigger a filtered request even though the first scene already covered everything. The fixture generator still sends an explicit camera, so the committed fixture is byte-identical; the daemon test covers the no-camera path.
Plan delta: none; no new dependencies.
Verdict: done. Next: TASK-031.
