# TASK-043 — loop log

## 2026-12-14 — run 1

### Cycle 1 — builder's account (run 44)

**In short**
- It was asked to give the indexed workspace a real tree: workspace, crate, directory, then the existing Rust nodes.
- It did: one `workspace` node per indexed folder, one `crate` node per `Cargo.toml` with `[package] name`, workspace-relative `directory` nodes for parsed file paths, and only new `contains` edges; the virtual workspace root is the workspace node and its `members` list scopes crates.
- The fixture golden gains `workspace -> crate -> src -> src/lib.rs`; the Tessera repo indexes to 1 workspace, 18 crates, 18 `src` directories with a single scene root; the forest fallback still works without a workspace node.

Claimed: `tess-workspace::scan_workspace` (`[package] name`, `[workspace] members` including `*` segments, virtual-root detection, package roots); `tess_lang_rust::{attach_crate, attach_workspace}` adding only new nodes and `contains` edges; daemon wraps parsed packages with one workspace node; fixture golden + scene + screenshots regenerated.
Verified: `cargo test --workspace` (15 tess-lang-rust golden tests, tess-workspace manifest/members tests, daemon repo test = 1 workspace + 18 crates + single scene root, fixture scene 38 nodes/12 wires, forest tests); `node scripts/gen-scene-fixture.mjs --check`; `node scripts/screenshot.ts` wrote four 1280×800/480×800 images; clippy/fmt/codegen/scene/doc checks.
Findings: a module-body file (`src/other.rs`) already has an incoming `contains` from its module, so only unattached crate-root files get the directory parent to keep the one-parent containment invariant. The Tessera repo's nested `fixtures/rust-small` is excluded by the root virtual workspace's `members`, yielding the expected 18 crates. Adding the workspace root made the repo graph single-root, which re-entered the exact O(n²) force pass (~43 s); the TASK-042 >64-active-node shortcut now applies to every level (small fixture levels unchanged), bringing repo index/layout to ~1.1 s. Out-of-scope but required: `scripts/screenshot.ts` and `packages/webview/test/harness.test.mjs` expected 35 fixture nodes and now expect 38.
Plan delta: layout shortcut broadened to all levels; scene fixture and four standalone screenshots regenerated. No new dependencies.
Verdict: done. Next: TASK-044.

### Cycle 1 — review (run 39)

**In short**
- It was asked to give the workspace, crates and directories real nodes.
- It did: one workspace root named tessera, 18 crates named from Cargo.toml, a src directory per crate; the fixture golden gains the same chain.
- The floating `lib.rs` boxes are now named crates, though the workspace view is still zoomed far out.

Commits: `65b0203`
Verified: 61 Rust tests; golden has workspace/crate/directory rows; Tessera probe: 1 root `workspace tessera`, 18 crates (`tess-lang-typescript`, `tess-mcp`, `tess-cli`, `tess-resolve`, `tess-graph`, `tess-semantic`…), 816 nodes / 1412 edges, scene 787 nodes / 312 wires, extent 22758×18474; CI 49359136599 green.
Findings: none must-fix. Notes: workspace/crate/directory nodes carry range 0..0 (synthesized, not source); the >64-active-node force skip now applies to every level — a deliberate speed trade-off.
Plan delta: none.
Verdict: done. Next: TASK-044.
