<!-- Keep this short. The diff and the task are the review. -->

## Task

Closes TASK-<!-- id -->

## What changed

<!-- One paragraph. What does the code do now that it didn't before? -->

## Why

<!-- Link the spec section, ADR or issue that justifies this. -->

## Verification

- [ ] Build passes
- [ ] Tests pass (happy path + one failure, or golden/screenshot for UI)
- [ ] Lint/clippy passes
- [ ] `STATE.md` updated

Commands and output:

```
```

## Scope check

- [ ] Stays inside the task's `Scope`
- [ ] No new dependency
- [ ] No architecture change without an ADR
- [ ] No edit to `docs/spec/` (unless this is a spec task)
- [ ] Does not weaken the ground-truth invariant (AI cannot create graph elements; no heuristic edge marked `exact`)

## UI evidence (if applicable)

<!-- Screenshots at 1280×800 and 480×800: light, dark, high contrast. -->
