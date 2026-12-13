# Review prompt

Review the last commit (or `git diff --merge-base main` plus untracked files) against its task and the spec. **Do not edit code in this pass.**

Pin the fixed point first and confirm the ref resolves and the diff is non-empty.

Run three axes separately. If your harness supports subagents, give Spec and Standards their own fresh context; otherwise run them in this order and write each axis before reading the next.

## Axis 1 — Spec

- Does it satisfy the task's `Done when` exactly?
- Is anything here not asked for (scope creep)?
- Is anything claimed but not implemented?
- Are the task's `Do not` exclusions respected?

## Axis 2 — Standards

- `AGENTS.md` hard rules, `CONTRIBUTING.md`, `.editorconfig`, and the conventions of the surrounding code.
- Commit message: subject names the task; body says why and what was deferred. Title-only on a behaviour change is a nit.
- Baseline smells, as judgement calls: mysterious name, duplicated code, feature envy, data clumps, primitive obsession, repeated switches, shotgun surgery, divergent change, speculative generality, message chains, middle man, refused bequest.
- Did it change public protocol/types without updating `packages/protocol/`?

## Axis 3 — Safety and invariant

- Ground truth: no AI-created nodes/edges; no heuristic edge marked `exact`; every edge has evidence or a documented aggregation.
- Security: path traversal, symlink escape, shell interpolation, unvalidated overlay/MCP input, XSS in rendered names/comments, secrets in logs.
- Lifecycle: child process, listener, timer or cache with no owner and no bound.
- Performance: O(n²) over files or nodes, full re-parse on one edit, per-frame allocation, unbounded cache.
- Design (UI only): hardcoded colours, colour-only state, pointer-only action, missing focus, reduced-motion ignored, missing light/dark/HC screenshot.
- Build health: red build, skipped or disabled tests.

## Output

```
## Spec
## Standards
## Safety
## Verdict
```

Each finding: `file:line`, the rule or smell, and why. Separate **must-fix** from **nits**.

End with `APPROVE` or a numbered must-fix list. If the diff is over ~400 lines or spans unrelated areas, say so and ask it to be split.
