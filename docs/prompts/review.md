# Review prompt

Review the last commit (or the diff between `main` and the current branch) against its task and the spec. **Do not edit code in this pass.**

## Check

- Does it satisfy the task's `Done when` exactly?
- Does it stay inside the task's `Scope`?
- Are there tests for the happy path and one failure (or a screenshot/golden for UI)?
- Does it violate any hard rule in `AGENTS.md`?
- Did it change public protocol/types without updating `packages/protocol/`?
- Obvious performance traps: O(n²) over files, full re-parse on edit, per-frame allocation, unbounded caches?
- Security: path traversal, symlink escape, shell interpolation, unvalidated overlay/MCP input, XSS in rendered names/comments?
- Design: hardcoded colors, missing glyph/pattern, pointer-only action, missing focus state, motion ignoring reduced-motion?
- Does it leave the build red, or skip/disable tests?
- Does it accidentally weaken the ground-truth invariant (AI-created nodes/edges, heuristic edges marked `exact`)?

## Output

`APPROVE`, or a numbered list of must-fix items with `file:line` and the reason. List nits separately.

If the diff is over ~400 lines or spans unrelated areas, say so and ask it to be split.
