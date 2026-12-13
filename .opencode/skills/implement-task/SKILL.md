---
name: Implement Task
description: Implement exactly one TASK-<id> from TASKS.md inside its scope, test-first at an agreed seam, one vertical slice at a time, with verification and a task-named commit.
---

# Implement one task

Use when the human names a `TASK-<id>` or asks for "the next task".

## Read first

`AGENTS.md`, `STATE.md`, the task in `TASKS.md`, and only the spec sections the task names. Inspect the code you are about to change before editing it.

## 1. Restate, and name the seam

Before editing, state in the chat:

- the task in one sentence;
- the files you will touch;
- **the seam under test**: the public boundary where this task's tests live.

A seam is an interface you observe behaviour through without reaching inside. In this repo it is usually one of: a crate's public API, a JSON-RPC method surface, a golden fixture's graph, or a rendered scene.

Take the seam the task's `Tests` line names. If the task is silent and the choice is not obvious, ask one question — no test is written at an unconfirmed seam. You cannot test everything, so the seam decision is where testing effort lands.

Docs-only tasks (`TASK-001`, `TASK-002`) have no seam. Their verification is the reference check the task names.

## 2. Loop: one vertical slice at a time

For each slice:

1. **Red** — write one failing test at the agreed seam.
2. **Green** — the smallest change that passes it.
3. Repeat for the next slice.

A slice cuts a narrow but complete path through the layers the task touches. Do not write all tests, then all implementation: bulk tests verify imagined behaviour, go insensitive to real change, and lock in a structure you had not yet understood.

## 3. What a good test is

- **It reads like a specification.** "A method call on a local impl emits a `calls` edge with an exact range" states the capability. That is the test name.
- **It survives a refactor.** It asserts behaviour through the public seam, so the code can change entirely and the test still passes.
- **Its expected value has an independent source:** a worked example, a known-good literal, the spec, a committed fixture. Never recomputed the way the code computes it.

Prefer a golden fixture over a mock: a small repo under `fixtures/` with expected nodes/edges as data.

## 4. Anti-patterns

- **Tautological** — the assertion derives the expected value the same way the code does (`expect(add(a, b)).toBe(a + b)`). It passes by construction and can never disagree with the code.
- **Implementation-coupled** — mocks an internal collaborator, tests a private function, or verifies through a side channel. Tell: it breaks on refactor while behaviour is unchanged.
- **Mock drift** — the mock returns or raises something the real dependency never would, so the test passes against behaviour that does not exist.
- **Horizontal slicing** — all tests first, then all code (§2).
- **Silent skip** — `#[ignore]`, `.skip`, or a disabled lint rule. Not allowed; report it instead.

## 5. Verify

Run the commands in `AGENTS.md`. If an unrelated test fails, stop and report it; do not fix it in this task.

## 6. Update and commit

1. Update `STATE.md`: done, in progress, blocked, next three.
2. Commit as `TASK-<id>: <summary>`. One commit, one task.
3. Report: files changed, verification output, and what the next task needs.

## Constraints

- Stay inside the task's `Scope`. If you must leave it, stop and explain.
- Do not add dependencies, change architecture, or edit `docs/spec/`.
- Do not reformat unrelated files.
- Do not invent APIs; check the language's real types.
- Never execute repository code during indexing.
- If ambiguous, ask one question instead of guessing.
