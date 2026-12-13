# TASK-006 — loop log

## 2026-12-13 — run 1

### Cycle 1 — run 21
Commits: `da469cf`
Claimed: 11 edges; nothing `exact`; ambiguous names emit no edge; `re_exports` added; macro calls not emitted.
Verified: 24 tests pass, clippy/fmt clean, CI 49134210943 green; golden sorted, 11 edges; edge id matches 03 §4.2; `weaker` returns the stronger tier.
Findings:
- must-fix: `Confidence::weaker` is inverted (`crates/tess-core/src/edge.rs:48`, used at `adapter.rs:666`). Aggregating one `resolved` site with one `syntactic` site yields `resolved`, overstating the wire.
- nit: `fixtures/rust-small/Cargo.lock` is a 3-line artefact of `cargo check`, not part of the fixture contract.
- spec: 03 §3.4 requires unresolved references to be recorded with range, kind and reason. The adapter drops them silently. `TASK-026` added.
- note: my brief said a unique local binding could be `exact`. 03 §3.3 reserves `exact` for LSP/SCIP; the agent was right and the brief was wrong.
Plan delta: TASK-006 `Do` gains `re_exports` and the confidence ceiling; TASK-026 added.
Verdict: one must-fix. Next brief: invert `weaker` with a test, drop the lockfile, flip TASK-006.

### Cycle 2 — run 22
Commits: `021960e`, `070eec8`
Claimed: `weaker` returns the larger variant with a test; lockfile dropped; TASK-006 flipped.
Verified: 25 tests pass; `weaker_keeps_the_lowest_tier` pins Exact/Heuristic and Resolved/Syntactic; CI 49134666927 green; task DONE with the run link; `fixtures/rust-small/Cargo.lock` gone.
Findings: none must-fix. Nit: `fixtures/rust-small/target/` sits on disk from `cargo check`; gitignored, no action.
Plan delta: TASK-025 rescoped to `tess-core` and the golden columns it needs.
Verdict: closed. Next brief: TASK-025.

### Cycle 3 — run 23
Commits: `a4de91d`, `d7b99ed`
Claimed: `Visibility` and `NodeFlags` on `CodeNode`; the remaining declaration rows; `#[path]` via a loader; golden six columns; the fixture itself passes `cargo test`.
Verified: 27 tests pass; golden sorted by qualified name (C locale), 37 nodes; `src/other.rs` loaded and tagged; `#[cfg(test)]` propagates `isTest`; CI 49135428767 green; TASK-025 DONE.
Findings:
- spec deviation (should-fix): `pub(super)` and `pub(in path)` map to `Visibility::Crate` (`adapter.rs:391-392`, `visibility.rs:8`). That overstates reach. 03 §2.3 says map conservatively and use `unknown` when the vocabulary cannot express the truth. Either map to `unknown` with a `shortcut:`, or add a restricted variant by spec change.
- nit: `NodeFlags` carries 14 booleans but only `isTest` is populated; acceptable while nothing reads the rest.
Plan delta: none.
Verdict: closed with one open deviation. Next: decide `unknown` versus a new `Visibility` variant.
