# Implementation loop prompt

Work on exactly one task: `TASK-<id>` from `TASKS.md`.

## Read first

`AGENTS.md`, `STATE.md`, the task, and only the spec sections the task names. Inspect the code you are about to change.

## Process

1. **Restate and name the seam.** State the task in one sentence, the files you will touch, and the public boundary where the tests live. Take the seam from the task's `Tests` line; if it is silent and the choice is not obvious, ask one question.
2. **Loop, one vertical slice at a time.** Write one failing test, then the smallest change that passes it. Repeat. Do not write all tests, then all code.
3. **Good tests.** They read like a specification, assert behaviour through the public seam, and take expected values from a fixture, a worked example or the spec — never recomputed the way the code computes them.
4. **Verify.** Run build, tests, lint (commands in `AGENTS.md`). If an unrelated test fails, stop and report it; do not “fix” it.
5. **Update `STATE.md`**: done / in progress / blocked / next 3.
6. **Commit** as `TASK-<id>: <imperative summary>`, with a 2–6 line body: why, the spec section, and what was deferred.

## Constraints

- Stay inside the task's `Scope`. If you must leave it, stop and explain why.
- Do not add dependencies, change architecture, or edit `docs/spec/`.
- Do not reformat unrelated files.
- Do not invent APIs; check the language's real types.
- Never execute repository code during indexing.
- No skipped tests, no disabled lint rules.
- If ambiguous, ask one clarifying question instead of guessing.

## Report

End with:

- what changed (files);
- the seam you tested and the verification output;
- anything the next task needs to know.
