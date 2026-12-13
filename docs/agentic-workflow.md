# Agentic workflow

How to drive Tessera's build with an AI agent without letting it drift. This is the practical companion to [spec/10-agent-build-playbook.md](spec/10-agent-build-playbook.md); the spec explains *why*, this page explains *what you type*.

## The model

One task, one session, one commit, one review.

```
        ┌─────────────┐
        │  TASKS.md   │  pick exactly one task
        └──────┬──────┘
               ▼
   ┌───────────────────────┐
   │ implement loop        │  read AGENTS.md + STATE.md + task + spec slice
   │ (agent, one session)  │  test first → smallest change → verify
   └──────────┬────────────┘
              ▼
      update STATE.md, commit TASK-<id>
              ▼
   ┌───────────────────────┐
   │ review (fresh session)│  review-diff skill; no edits
   └──────────┬────────────┘
              ▼
      APPROVE → next task   |   must-fix → new implement session
```

Why fresh sessions: the agent that wrote the code shares its assumptions. A new session (or a different model) reads the diff cold, which is where scope creep and weak tests get caught.

## The files that make it work

| File | Role | Who writes it |
|---|---|---|
| `AGENTS.md` | The contract: rules, repo map, commands, invariant. Always loaded. | Human, rarely |
| `STATE.md` | Working memory between sessions: milestone, done, doing, blocked, next 3. | Agent, every loop |
| `TASKS.md` | The backlog. Each task has scope, spec refs, tests, done-when, exclusions. | Human + agent |
| `docs/spec/` | The contract for behavior. Read-only unless the task says "spec change". | Human-approved only |
| `docs/adr/` | Decisions that are expensive to reverse. | Agent, with approval |
| `.opencode/skills/` | Reusable procedures: audit, spec change, implement, review, design QA, language adapter, research, release. | Human |

`AGENTS.md` is the only file that must be in context every time. Everything else is loaded by need, which is why the spec has an [INDEX](spec/INDEX.md).

## The loop, concretely

1. **Pick** a `TODO` task. Mark it `DOING` in `TASKS.md`.
2. **Brief** the agent with the task id and the spec sections it names. Do not paste the whole spec.
3. **Implement** using the `implement-task` skill. The agent:
   - names the seam under test in one line before writing anything;
   - works one vertical slice at a time — one failing test, then the smallest change;
   - changes only files in `Scope`;
   - runs build + tests + lint;
   - updates `STATE.md`;
   - commits `TASK-<id>: <summary>`.
4. **Review** in a fresh session using `review-diff` (or `docs/prompts/review.md`). Three axes, separately: **Spec** (did it do the task), **Standards** (does it follow the repo), **Safety** (invariant, security, lifecycle, design). It must output `APPROVE` or numbered must-fix items with `file:line`.
5. **Repair** small findings yourself or in a new task-scoped session. Do not let the review turn into an unbounded second implementation.
6. **Merge**, mark the task `DONE`, and pick the next one.

Rules that prevent the usual failures:

- A test that recomputes the expected value the way the code does proves nothing. Expected values come from a fixture, a worked example, or the spec.
- A test at an unconfirmed seam is a test of your own invention. Name the seam first.
- The agent may **not** edit `docs/spec/` to make a task easier. That is a spec-change task, reviewed separately.
- The agent may **not** add dependencies or change architecture without an ADR.
- The agent may **not** "fix" unrelated failing tests. It reports them.
- A skipped test is a failed review, not a nit.
- UI tasks are not done without light/dark/high-contrast screenshots and a keyboard path.

## Session shapes

| Session | Load | Output |
|---|---|---|
| **Audit** (once) | all of `docs/spec/` | `docs/spec/AUDIT.md`, ranked P0/P1/P2 |
| **Apply audit** | approved items only | spec edits + changelog + ADRs |
| **Implement** | `AGENTS.md`, `STATE.md`, one task, named spec sections | one commit, green tests |
| **Review** | the diff, the task, the same spec sections | `APPROVE` or must-fix list, per axis |
| **Research** | one question, primary sources | `docs/notes/research/<date>-<slug>.md` |
| **Design QA** | 09 + the UX section + screenshots | pass/fail with evidence |
| **Release** | 07 §12, 06 §15–§23, 09 §9 | gate report |

## Running the loop unattended

The procedure lives in `.opencode/skills/run-build-loop/SKILL.md`; this section is the why.

Use when asked to run the builder until a task is verified, or for N cycles, without relaying.

**Stop.** `until-done` ends when every line of the task's `Done when` is verified by a command and the review has no must-fix. Nits do not extend it. Also stop on: six cycles, the same must-fix twice, a cycle with no commit, a pending question, a decision only the human can make, or red CI the next brief cannot fix. `cycles: N` stops at N regardless.

**Log.** One file per task: `docs/notes/loop/task-<id>.md`. Append a `## <date> — run <n>` section per loop, and a `### Cycle <n>` block per cycle. The task is the unit of retrieval; the date is metadata, so a rerun appends instead of creating a second file. If the turn dies mid-loop, the log already on disk is the record.

**Per cycle.**

1. Read the builder's state. If it is asking a question, surface it and stop — never answer for the human.
2. Write one brief: one task, scope, constraints, `Done when`, stop condition.
3. Make at most one planner commit, before the send, batching every task/doc edit for the cycle. Skip it when the task is already self-contained.
4. Send `mode: auto`, capture the run id. Never send into a running turn — `auto` steers one.
5. Wait 45 s at a time; re-wait on timeout. Do not poll status.
6. On completion: read the reply, then verify independently — `git log`, `git show --stat`, the task's `Done when` list, tests, CI, task status.
7. Append the review to the log, then start the next cycle.

**Review contract.** Six fields, 5–10 lines:

| Field | Content |
|---|---|
| Cycle | number and builder run id |
| Commits | what the builder produced |
| Claimed vs verified | commands and results, not "verified" |
| Findings | must-fix, nits, spec deviations, each with evidence |
| Plan delta | the planner commit this caused, or "nothing" |
| Verdict | and the next brief in one sentence |

**Invariants.**

- Verify commits, not summaries.
- The review is a deliverable, not a step: posted blocks must equal completed cycles.
- One task per cycle. A finding does not become the next task unless it is a must-fix.
- Red CI makes the next brief "fix", not "next task".
- Stop on the mode's condition: the task's `Done when` verified with no must-fix, or N cycles; six is the hard cap either way.

## Audit kickoff prompt (M0 — used)

This was the entry point for M0. It produced `docs/spec/AUDIT.md`, which is now applied. Keep it as the template if the spec is ever re-audited; the current next step is `TASK-003`.

```text
You are the lead engineer on Tessera. Work in this repository.

Read AGENTS.md, STATE.md, and TASKS.md first. Then load the spec-audit skill
(.opencode/skills/spec-audit/SKILL.md) and execute TASK-001 exactly as written.

Read every document in docs/spec/ in order (README, INDEX, 01–10). Treat the
spec as a code review, not as inspiration. Produce docs/spec/AUDIT.md with:
1. CONTRADICTIONS — contradictions, both sides quoted with file:line.
2. GAPS — missing decisions, why they block, a proposed default, the section to edit.
3. RISKS — five assumptions, a cheap falsifying test, a fallback.
4. IMPROVEMENTS — concrete edits, not new features.

Rank every item P0/P1/P2. Cite file:line. Do not edit the spec in this pass.
Do not write product code. Stop after AUDIT.md and summarize the top five
P0/P1 items for me.
```

After you approve items:

```text
Apply only the approved items in docs/spec/AUDIT.md. Use the spec-change skill.
Keep section numbering stable. Update INDEX.md, cross-references, and the
acceptance criteria if affected. Add an ADR for any decision that is expensive
to reverse. Add a changelog block at the top of AUDIT.md.
Commit as "spec: apply audit items <ids>". Do not touch code.
```

Then implementation starts with `TASK-003` (scaffold), one task per session.

## When to use a subagent

Three tests, all required: **independent** (no shared state with the current work), **context-heavy** (it would flood the main session), **returns an artifact** (a note, a test, a verdict). Size is not a reason; parallelism alone is not a reason.

| Work | Subagent? |
|---|---|
| Apply a batch of spec edits | **No.** Serial decisions, one vocabulary, one author |
| Review a commit | **Yes.** Spec and Standards in separate contexts, so neither biases the other |
| A risk spike (R1–R5) | **Yes.** Isolated proof with a falsifying test |
| External research | **Yes**, in the background |
| Two language adapters | **Yes**, once the adapter trait is frozen |
| Two halves of one task | **No.** Violates one-task-per-commit |

If a subagent needs today's decisions to start, it needs a pointer, not a fresh context. Write the decision into `STATE.md` first.

## Can an agent run for a day and finish it?

Not the whole product. A realistic, high-quality agent day on a Pro plan is **3–4 focused 90-minute loops**: an audit in the morning, then two or three tasks from M1. That is enough to reach a runnable monorepo, a working sidecar handshake, one language's graph, a deterministic layout, and a first canvas.

Unsupervised 24-hour runs are not reliable for this scope: long sessions lose the task boundary, accumulate unverified changes, and drift from the spec. The loop above is deliberately interruptible — `STATE.md` is the handoff, and every commit is a safe stop.

The honest estimate for the full six-language, diff, AI and agent surface is in [spec/07 §10–§11](spec/07-roadmap-and-acceptance.md): months of focused work, compressed by parallel tasks and strong review discipline.

## Definition of a good session

- Exactly one task moved forward.
- Tests prove it; UI tasks have screenshots.
- The diff is small enough to read.
- `STATE.md` tells the next session what happened.
- Nothing outside the task's scope changed.

If a session cannot meet that, stop it and split the task. That is cheaper than reviewing a sprawling diff.
