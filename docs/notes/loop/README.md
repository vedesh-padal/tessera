# Loop logs

One file per task: `task-<id>.md`. A loop appends a dated section; a rerun appends another rather than creating a second file.

```markdown
# TASK-006 — loop log

## 2026-12-13 — run 1

### Cycle 1 — run 23

**In short**
- It set out to add the first wires between functions.
- One wire kind was missing its evidence range; that is the next fix.
- Nothing is blocked.

Commits: 1a2b3c4
Claimed: edges with evidence ranges.
Verified: `cargo test -p tess-lang-rust` 8 passed; `git show --stat` 6 files; CI run 123 green.
Findings: must-fix — `imports` edges lack an evidence range (03 §3.3). Nit — commit body missing.
Plan delta: none.
Verdict: fix before cycle 2. Next brief: add evidence ranges to import edges.
```

Why task-first rather than date-first: the task is what you look up, and the date is metadata. A date in the filename would create a second file for a rerun of the same task and would encode how much you worked into the tree.

A loop ends when every line of the task's `Done when` is verified and no must-fix remains. Nits do not extend it. Six cycles is the hard cap; hitting it means the task was mis-scoped.

The log is committed once, at the end of the loop.
