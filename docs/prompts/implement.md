# Implementation loop prompt

Work on exactly one task: `TASK-<id>` from `TASKS.md`.

## Read first

`AGENTS.md`, `STATE.md`, the task, and only the spec sections the task names. Inspect the relevant files before editing.

## Process

1. Restate the task in one sentence and list the files you will touch.
2. If the task has a test, write or update the failing test first.
3. Implement the smallest change that passes.
4. Run: build, tests, lint (commands in `AGENTS.md`).
5. If an unrelated test fails, stop and report it; do not “fix” it.
6. Update `STATE.md` (done / in progress / issues / next 3).
7. Commit as `TASK-<id>: <summary>`.

## Constraints

- Stay inside the task's `Scope`. If you must leave it, stop and explain why.
- Do not add dependencies, change architecture, or edit `docs/spec/`.
- Do not reformat unrelated files.
- Do not invent APIs; verify against the language's real types/docs.
- If ambiguous, ask one clarifying question instead of guessing.
- Never execute repository code during indexing.

## Report

End with:

- what changed (files);
- verification output (tests/screenshot/metric);
- anything the next task needs to know.
