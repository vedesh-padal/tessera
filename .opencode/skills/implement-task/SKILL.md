---
name: Implement Task
description: Implement exactly one task from TASKS.md inside its scope, with tests, verification, and a task-named commit.
---

# Implement one task

Use when the human asks to work on a `TASK-<id>`.

## Read first

`AGENTS.md`, `STATE.md`, the task in `TASKS.md`, and only the spec sections the task names. Inspect the relevant files before editing.

## Process

1. Restate the task in one sentence and list the files you will touch.
2. If the task has a test, write or update the failing test first.
3. Implement the smallest change that passes.
4. Run build, tests, and lint.
5. If an unrelated test fails, stop and report it; do not “fix” it.
6. Update `STATE.md`: done, in progress, issues, next 3 tasks.
7. Commit as `TASK-<id>: <summary>`.

## Constraints

- Stay inside the task's `Scope`. If you must leave it, stop and explain.
- Do not add dependencies, change architecture, or edit `docs/spec/`.
- Do not reformat unrelated files.
- Do not invent APIs.
- Never execute repository code during indexing.
- If ambiguous, ask one question instead of guessing.

## Report

Files changed, verification output, and anything the next task needs.
