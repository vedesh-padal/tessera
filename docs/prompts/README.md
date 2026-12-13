# Prompts

Reusable briefs for the Tessera build. The skills in `.opencode/skills/` wrap these; use the prompt directly if your agent does not support skills.

| Prompt | When |
|---|---|
| [audit.md](audit.md) | Before writing code. Produce `docs/spec/AUDIT.md` with contradictions, gaps, risks, improvements. |
| [apply-audit.md](apply-audit.md) | After the human approves audit items. Apply only approved edits. |
| [spec-change.md](spec-change.md) | For any other intentional change to `docs/spec/`. Keeps cross-references honest. |
| [implement.md](implement.md) | One task from `TASKS.md`, inside its scope, test-first, with a commit. |
| [review.md](review.md) | After a commit, in a fresh session. Three axes: Spec, Standards, Safety. Do not edit. |
| [research.md](research.md) | External facts or a risk spike, against primary sources, as a cited note. |

Rules for every prompt:

- Read `AGENTS.md` and `STATE.md` first.
- Load only the spec sections named by the task.
- Do not edit `docs/spec/` unless the prompt is an audit/spec-change prompt.
- Keep the build green.
- Update `STATE.md`.
