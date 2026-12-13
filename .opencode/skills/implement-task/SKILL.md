---
name: Implement Task
description: Implement exactly one TASK-<id> from TASKS.md inside its scope — the smallest complete change, test-first at an agreed seam, one vertical slice at a time, with verification and a task-named commit.
---

# Implement one task

Use when the human names a `TASK-<id>` or asks for "the next task".

## Read first

`AGENTS.md`, `STATE.md`, the task in `TASKS.md`, and only the spec sections the task names. Inspect the code you are about to change before editing it.

## 1. Restate, and name the seam

Before editing, state in the chat:

- the task in one sentence;
- the files you will touch;
- every other place the change must reach: callers, tests, fixtures, config, exports;
- **the seam under test**: the public boundary where this task's tests live.

A seam is an interface you observe behaviour through without reaching inside. In this repo it is usually one of: a crate's public API, a JSON-RPC method surface, a golden fixture's graph, or a rendered scene.

Take the seam the task's `Tests` line names. If the task is silent and the choice is not obvious, ask one question — no test is written at an unconfirmed seam. You cannot test everything, so the seam decision is where testing effort lands.

Docs-only tasks (`TASK-001`, `TASK-002`) have no seam. Their verification is the reference check the task names.

## 2. The smallest complete change

Before adding code, take the first rung that fully works:

1. **Does it need to exist?** The task's `Done when` is the floor; never skip a required behaviour. Skip the options, flexibility and "for later" that nobody asked for, and name them in one line.
2. **Already here?** A helper, type, fixture or pattern in this repo. Use it the way the surrounding code does.
3. **Standard library or platform feature?** Use it. A VS Code API beats a hand-rolled equivalent; the spec's own table beats a second one.
4. **An installed dependency?** Use it. Never add one for a few lines.
5. **One line a reader understands at a glance?** One line.
6. **Otherwise:** the minimum that works.

Rules:

- No abstraction, wrapper, option or config nobody asked for. Deletion beats addition.
- Keep the structure the repo already has: its layers, names and conventions.
- A one-liner that needs decoding is not short.
- Comment only the *why* the code cannot show, in one line.
- Bug fix: grep every caller of the function before editing; fix the root cause once in the shared code.
- New non-trivial logic — a branch, a loop, a parser, money, security — leaves one small test. Trivial changes need none.
- A deliberate shortcut gets `shortcut: <the limit>, <when to upgrade>`.

**Never cut:** validation at trust boundaries, error handling that prevents data loss, evidence ranges, confidence tiers, security, accessibility, or anything the task asked for.

That guard is Tessera's. "Lazy" may never remove a wire's evidence, promote a heuristic edge to `exact`, or leave a spec requirement unimplemented and unmentioned.

## 3. Loop: one vertical slice at a time

For each slice:

1. **Red** — write one failing test at the agreed seam.
2. **Green** — the smallest change that passes it.
3. Repeat for the next slice.

A slice cuts a narrow but complete path through the layers the task touches. Do not write all tests, then all implementation: bulk tests verify imagined behaviour, go insensitive to real change, and lock in a structure you had not yet understood.

## 4. What a good test is

- **It reads like a specification.** "A method call on a local impl emits a `calls` edge with an exact range" states the capability. That is the test name.
- **It survives a refactor.** It asserts behaviour through the public seam, so the code can change entirely and the test still passes.
- **Its expected value has an independent source:** a worked example, a known-good literal, the spec, a committed fixture. Never recomputed the way the code computes it.

Prefer a golden fixture over a mock: a small repo under `fixtures/` with expected nodes/edges as data.

## 5. Anti-patterns

- **Tautological** — the assertion derives the expected value the same way the code does (`expect(add(a, b)).toBe(a + b)`). It passes by construction and can never disagree with the code.
- **Implementation-coupled** — mocks an internal collaborator, tests a private function, or verifies through a side channel. Tell: it breaks on refactor while behaviour is unchanged.
- **Mock drift** — the mock returns or raises something the real dependency never would, so the test passes against behaviour that does not exist.
- **Horizontal slicing** — all tests first, then all code (§3).
- **Silent skip** — `#[ignore]`, `.skip`, or a disabled lint rule. Not allowed; report it instead.

## 6. Verify

Run the commands in `AGENTS.md`. If an unrelated test fails, stop and report it; do not fix it in this task.

## 7. Update and commit

1. Update `STATE.md`: done, in progress, blocked, next three.
2. Commit as `TASK-<id>: <imperative summary>`, with a body of 2–6 lines: why the change exists, the spec section it implements, and what was deliberately deferred. Do not restate what the diff already shows. One commit, one task.
3. Report: files changed, verification output, what you skipped and why, and what the next task needs.

## Constraints

- Stay inside the task's `Scope`. If you must leave it, stop and explain.
- Do not add dependencies, change architecture, or edit `docs/spec/`.
- Do not reformat unrelated files.
- Do not invent APIs; check the language's real types.
- Never execute repository code during indexing.
- If ambiguous, ask one question instead of guessing.
