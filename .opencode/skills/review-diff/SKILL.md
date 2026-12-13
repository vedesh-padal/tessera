---
name: Review Diff
description: Review a commit or branch diff along three independent axes — Spec, Standards, and Safety — and report must-fix items without editing code.
---

# Review a diff

Use after a task commit, in a fresh session or with a different model. Do not edit code in this pass.

Pin the fixed point first: `git show <sha>`, or `git diff --merge-base main` plus `git ls-files --others --exclude-standard`. Confirm the ref resolves and the diff is non-empty before reviewing.

## The three axes

Three independent questions. Run them separately so one axis's findings do not suppress another. Where the harness supports subagents, give Spec and Standards their own fresh context; otherwise run them in this order and write each axis's findings before reading the next.

### Axis 1 — Spec

Does the diff implement what the task asked?

- Is the task's `Done when` satisfied, exactly?
- Is anything in the diff **not** asked for (scope creep)?
- Is anything claimed but not implemented?
- Are the task's `Do not` exclusions respected?

### Axis 2 — Standards

Does the diff follow how this repo writes code?

Sources: `AGENTS.md` hard rules, `CONTRIBUTING.md`, `.editorconfig`, and the conventions of the surrounding files. The repo overrides everything below.

Commit message: the subject names the task; the body says why and what was deferred. A title-only commit that changes behaviour is a nit, not a must-fix.

Baseline smells — judgement calls, never hard violations. Skip anything a linter already enforces.

| Smell | Fix |
|---|---|
| Mysterious name | rename it; if no honest name comes, the design is murky |
| Duplicated code | extract the shared shape |
| Feature envy | move the behaviour onto the data it reaches into |
| Data clumps | bundle the fields that keep travelling together |
| Primitive obsession | give the concept its own small type |
| Repeated switches | one map, or polymorphism |
| Shotgun surgery | gather what changes together |
| Divergent change | split so each module changes for one reason |
| Speculative generality | delete it; inline until a real need shows |
| Message chains | hide the walk behind one method |
| Middle man | call the real target |
| Refused bequest | composition instead of inheritance |

### Axis 3 — Safety and invariant

Tessera's own axis; the first two are generic.

- **Ground truth** — no AI-created node or edge; no heuristic edge marked `exact`; every edge carries evidence or a documented aggregation.
- **Security** — path traversal or symlink escape; shell interpolation instead of argument arrays; unvalidated overlay/MCP input; XSS in a rendered name or comment; secrets in logs.
- **Lifecycle** — a child process, listener, timer or cache with no owner and no bound.
- **Performance** — O(n²) over files or nodes; full re-parse on one edit; per-frame allocation; unbounded cache.
- **Design** (UI only) — hardcoded colours; colour-only state; pointer-only action; missing focus state; motion ignoring reduced-motion; no light/dark/HC screenshot.
- **Contract** — public protocol or types changed without updating `packages/protocol/`.

## Output

Sections in this order:

```
## Spec
## Standards
## Safety
## Verdict
```

Each finding: `file:line`, the rule or smell it breaks, and why. Separate **must-fix** from **nits**.

End with `APPROVE` or a numbered must-fix list. Anything else is a request for a second pass, not an approval.

## Rules

- Do not edit code in this pass.
- Do not approve a diff that spans unrelated areas, or exceeds ~400 lines without a split.
- A skipped or disabled test is must-fix, not a nit.
- A comment that explains away a contradiction is not a fix. The contradiction must be gone.
