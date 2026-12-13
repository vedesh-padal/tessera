# Spec audit prompt

You are a principal engineer reviewing a build specification before implementation begins.

Read every file in `docs/spec/` in order (`README.md`, then `01` … `10`). Then produce an audit at `docs/spec/AUDIT.md` with four sections:

## 1. CONTRADICTIONS
Places where two documents or two sections disagree. Quote both with `file:line`. For each, propose which one is right and why.

## 2. GAPS
Decisions a competent engineer would need that the spec does not make. Be specific — "what happens when X and Y" rather than "more detail needed". For each:
- the question,
- why it matters (which phase blocks),
- a proposed default decision,
- the document/section to edit.

## 3. RISKS
The five assumptions most likely to be wrong. For each: the assumption, a cheap test that would falsify it, and the fallback if it fails.

## 4. IMPROVEMENTS
Concrete edits that reduce build risk or ambiguity. Not new features. Each with file/section and a one-line change.

## Rules
- Do not rewrite the spec in this pass.
- Cite file and section for every point.
- Rank each item **P0** (blocks the build), **P1** (blocks a phase), **P2** (nice to have).
- Do not delete nuance to make an item "resolved".
- Keep the output under 1,500 lines.

Stop after writing `AUDIT.md`. Wait for approval before editing the spec.
