# State

> The agent's working memory. Update at the end of every loop. Keep it short.

## Current milestone

**M0 complete — spec audited and applied. M1 (foundation) is unblocked.**

No product code exists yet. The repository is docs-only; the next task creates `crates/` and `packages/`.

## Done

- [x] Product name chosen: **Tessera**.
- [x] Build spec migrated to `docs/spec/` (10 documents + index + templates).
- [x] Java and Go added as first-class v1 adapters.
- [x] Design system added (`docs/spec/09-design-system.md`).
- [x] Agent build playbook added (`docs/spec/10-agent-build-playbook.md`).
- [x] Root operating files: `AGENTS.md`, `STATE.md`, `TASKS.md`.
- [x] Project skills under `.opencode/skills/`.
- [x] Attribution policy in `CREDITS.md`.
- [x] First commit: spec, design system, agent workflow.
- [x] Spec audit (`TASK-001`): 48 items in `docs/spec/AUDIT.md`.
- [x] Audit applied (`TASK-002`): 9 batch commits, 43 applied, 5 risks converted to `TASK-017…022`, 0 rejected.
- [x] `INDEX.md` is generated (`scripts/gen-index.mjs`, `--check` in CI); link check passes.
- [x] ADR-0004 (local socket) and ADR-0005 (webview channel) written.

## In progress

- [ ] Nothing. `TASK-003` is next.

## Blocked

- (none)

## Known issues

- The spec is intentionally more precise than the public etchpad site in places; where behavior is unknown it chooses a defensible default and marks it as a design decision.
- No CI for code yet; `docs.yml` runs the INDEX check and a link check.
- `02 §10` decision IDs were relabelled `D1–D10` during the audit apply (they collided with `docs/adr/NNNN`); the ledger at `02 §10.1` records the mapping. Historical references to "ADR-005" in the audit mean `D5`.

## Decisions

- **Name:** Tessera. Alternatives considered: Cairn, Holon, Sextant, Cartogram, Armature.
- **Scope:** VS Code extension + Rust sidecar + WebGL webview, as specified.
- **Languages v1:** Rust, TypeScript, JavaScript, Python, Java, Go.
- **License:** MIT, copyright © 2026 Vedesh Padal.
- **Attribution:** etchpad is credited as the concept inspiration; no assets or code are copied. See `CREDITS.md`.
- **Step 0 of the audit (all approved):** no `onStartupFinished` (C13); virtual documents in the built-in diff editor (C4); no coordination file, read-only second window (G5); **zero telemetry in v1** (G8); strings externalized from day one (G9); `none` provider added, `custom` removed (C16); Phase 0 is 4 weeks, total stays 42 (C18); local socket with a short hashed path (G3).
- **Docs freshness:** `AGENTS.md` and `STATE.md` every loop; `README.md`/`ROADMAP.md` status at milestone boundaries; the spec only via a spec-change task. See `AGENTS.md` §Docs to keep current.

## Next 3 tasks

- `TASK-003` — Scaffold the monorepo (Rust workspace, pnpm workspace, CI).
- `TASK-004` — Protocol framing + handshake.
- `TASK-005` — Rust fixture + node extraction.

## How to run

Docs only. The two checks that exist:

```bash
node scripts/gen-index.mjs           # regenerate docs/spec/INDEX.md
node scripts/gen-index.mjs --check   # CI mode
```

After scaffolding: `cargo test --workspace`, `pnpm -r build`.

## Notes for the next session

- Read `AGENTS.md` first, then `docs/spec/INDEX.md` (generated — never hand-edit it).
- `docs/spec/AUDIT.md` now opens with the TASK-002 changelog; the findings below it are the historical record, so their line numbers describe the *old* text.
- Unlisted fixes made during the apply, worth knowing: `tess-lang-ts` → `tess-lang-typescript`; the stray `55 fps` acceptance bar deleted in favour of `06 §15`; motion numbers consolidated into `09 §3.5`; error codes `-32009` (auth) and `-32010` (read-only) added.
- `TASK-003` must use `crates/tess-daemon` (binary `tessera-engine`) and `packages/design`.
