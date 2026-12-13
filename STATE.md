# State

> The agent's working memory. Update at the end of every loop. Keep it short.

## Current milestone

**M0 — spec audit complete; ready to apply it.**

No product code exists yet. The repository is docs-only.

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
- [x] Spec audit (`TASK-001`): 48 items in `docs/spec/AUDIT.md` — 3 P0, 26 P1, 19 P2.
- [x] Skills upgraded: `implement-task` (test-first slices), `review-diff` (three axes), `research` (new).

## In progress

- [ ] Apply the audit (`TASK-002`), in batches, all 48 items.

## Blocked

- (none)

## Known issues

- The spec is intentionally more precise than the public etchpad site in places; where behavior is unknown it chooses a defensible default and marks it as a design decision.
- No CI for code yet; only a docs link check.

## Decisions

- **Name:** Tessera. Alternatives considered: Cairn, Holon, Sextant, Cartogram, Armature.
- **Scope:** VS Code extension + Rust sidecar + WebGL webview, as specified.
- **Languages v1:** Rust, TypeScript, JavaScript, Python, Java, Go.
- **License:** MIT, copyright © 2026 Vedesh Padal.
- **Initial commit:** docs/structure only. Code scaffolding is a separate milestone.
- **Attribution:** etchpad is credited as the concept inspiration; no assets or code are copied. See `CREDITS.md`.
- **Audit scope:** apply all 48 items, not a priority subset. P2s are spec-text edits now and migrations later.
- **Subagents:** only for independent work that returns an artifact — review axes, risk spikes, research. Never for the audit apply.

## Next 3 tasks

- `TASK-002` — Apply the audit. Answer the eight Step 0 decisions first, then batch 0 (contracts), one commit per batch.
- `TASK-017…022` — The six Phase 0 spikes (`07 §3` S1–S6), each blocked by the task that creates what it measures. These retire audit risks R1–R5.
- `TASK-003` — Scaffold the monorepo (Rust workspace, pnpm workspace, CI).

## How to run

There is no build yet.

```bash
git status
find docs -maxdepth 2 -type f | sort
```

After scaffolding:

```bash
cargo test --workspace
pnpm -r build
```

## Notes for the next session

- Read `AGENTS.md` first.
- The spec is the contract; do not edit `docs/spec/` without a spec-change task.
- Start with the audit; do not write code before the audit is reviewed.
