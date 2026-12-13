---
name: Review Diff
description: Review the last commit or branch diff against its task and the Tessera spec; report must-fix items without editing code.
---

# Review a diff

Use after a task commit, in a fresh session or a different model.

## Workflow

1. Read `AGENTS.md`, `STATE.md`, the task, and the spec sections the task names.
2. Inspect the diff (`git show`, `git diff main...`).
3. Check:
   - `Done when` satisfied, scope respected;
   - tests cover happy path + one failure, or a golden/screenshot for UI;
   - no hard-rule violation;
   - public protocol/types updated in `packages/protocol/` if changed;
   - performance traps (O(n²), full re-parse, per-frame allocation, unbounded caches);
   - security (path traversal, shell interpolation, unvalidated overlay/MCP input, XSS);
   - design (hardcoded colors, color-only state, pointer-only action, missing focus, reduced-motion);
   - ground-truth invariant (no AI-created graph elements, no heuristic edge marked `exact`);
   - build/test health.
4. Output `APPROVE` or a numbered list of must-fix items with `file:line`.

## Rules

- Do not edit code in this pass.
- Do not approve a diff that spans unrelated areas or is over ~400 lines without a split.
- Call out skipped/disabled tests as must-fix.
