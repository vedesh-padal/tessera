---
name: Spec Audit
description: Audit the Tessera build spec for contradictions, gaps, risks, and improvements; write docs/spec/AUDIT.md without editing the spec.
---

# Spec audit

Use this before implementation begins, or when the spec has drifted.

## Workflow

1. Read `AGENTS.md` and `STATE.md`.
2. Read `docs/spec/README.md`, `docs/spec/INDEX.md`, then `01` through `10` in order.
3. Write `docs/spec/AUDIT.md` with four sections:
   - **Contradictions** — quote both sides with `file:line`.
   - **Gaps** — the missing decision, why it matters, a proposed default, and the section to edit.
   - **Risks** — five assumptions, a cheap falsifying test, and a fallback.
   - **Improvements** — concrete edits, not new features.
4. Rank every item **P0** (blocks the build), **P1** (blocks a phase), **P2** (nice to have).
5. Stop and wait for human approval.

## Rules

- Do not edit the spec in this pass.
- Cite `file:line` for every point.
- Do not delete nuance to make an item “resolved”.
- Keep the audit under 1,500 lines.

## Output

`docs/spec/AUDIT.md`, plus a one-paragraph summary in the chat with the top five P0/P1 items.
