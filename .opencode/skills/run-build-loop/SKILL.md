---
name: Run Build Loop
description: Run a builder thread for N cycles without relaying — send one task, wait, verify the commit, review it with a plain-language summary, log it, repeat. Use when asked to run or babysit the build loop on a thread id.
---

# Run the build loop

Use when the human hands you a builder thread id and a cycle count and wants the reviews without relaying each one.

## Inputs

- **Thread id** — ask once if absent.
- **Cycles** — default 3. Stop at N; a further cycle is a new decision.
- **Task source** — `STATE.md` next-three, `TASKS.md`, or the human.

## Before the first send

1. Read the builder thread. Running → stop and say so; never steer a running turn. Asking a question → surface it and stop.
2. Read `STATE.md` and the task. If it is not self-contained (scope, dependencies, or `Done when` unclear), make **one** planner commit batching every task/doc edit for the cycle, before the send.
3. Open `docs/notes/loop/task-<id>.md`.

## The cycle

1. Write one brief: one task, scope, constraints, `Done when`, stop condition.
2. Send `mode: auto`; capture the run id.
3. Wait with `t3_thread_wait` at 45 s; re-wait on timeout. Do not poll.
4. On completion: read the reply, then verify independently — `git log`, `git show --stat`, the task's `Done when` list, tests, CI, task status.
5. Append the review to the log, then start the next cycle.

## Review contract

One block per cycle, in the reply and in the log. **In short** first; it is for a human who will not read the rest.

```
### Cycle <n> — run <id>

**In short**
- <what it set out to do, plain language>
- <what actually happened: fixed, broke, deferred>
- <what is next or blocked>

Commits: <shas>
Claimed: <one line>
Verified: <commands, results, CI run id>
Findings:
- must-fix: <file:line, why>
- nit: <...>
- spec: <...>
Plan delta: <the planner commit this caused, or "nothing">
Verdict: <closed / fix first>. Next: <one sentence>
```

**In short** is 1–3 bullets, no file paths, no spec references. Name the behaviour, not the mechanism.

The rest is evidence. A finding without a command or a `file:line` is an opinion.

## Invariants

- Verify commits, not summaries.
- Posted blocks == completed cycles.
- One task per cycle; a finding becomes the next task only if it is a must-fix.
- Red CI makes the next brief "fix", not "next task".
- Never send into a running turn.
- A dead turn resumes from the last log entry.
- Stop at N.

## Failure handling

- **Pending question** — surface and stop. Never answer for the human.
- **Timeout** — re-wait; report after three consecutive timeouts.
- **Provider failure** — report the run id and stop; no blind retry.
- **Red CI** — the next brief is the failure.

## Output

- `docs/notes/loop/task-<id>.md`, committed at the end.
- N review blocks, in cycle order.
