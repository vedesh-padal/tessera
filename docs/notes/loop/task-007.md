# TASK-007 — loop log

## 2026-12-13 — run 1

### Cycle 1 — run 25

**In short**
- It was asked to give every box a position that never changes between runs.
- It did: two runs match exactly and a reordered input gives the same picture. But the "edit stability" test renames a box, which replaces it rather than editing it, so it proves less than it claims.
- Next: add a test that actually adds a node and checks the rest stay put.

Commits: `86d4d38`
Claimed: identical hash across runs, order independence, 95.45% stability, half-unit snapping.
Verified: 33 tests; two-run and reversed-order tests pass; the stability test renames `A::f0` to `A::width` (ID changes), 21/22 common nodes unchanged; CI 49140667011 green.
Findings:
- must-fix: the stability test replaces a node rather than editing it. The 21 common nodes are pinned, so "unchanged" is trivial; it does not test 04 §5.2's add/edit case.
- should-fix: quench is three collision passes, not 04 §4.6's six-step pass. Name it with a `shortcut:` or implement it.
- note: 04 §4.2 says 60 quench iterations, §4.6 says one pass plus up to three. The spec disagrees with itself.
Plan delta: none.
Verdict: fix first. Next: add-a-node stability test, name the quench deferral.
