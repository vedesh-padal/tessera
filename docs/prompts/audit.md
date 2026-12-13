# Spec audit prompt

You are a principal engineer reviewing the Tessera build specification before implementation begins.

## Read

Read every file in `docs/spec/` in order: `README.md`, `INDEX.md`, then `01` through `10`. Do not read the whole codebase; there is no code yet.

## Output

Write `docs/spec/AUDIT.md` with four sections:

### 1. CONTRADICTIONS

Places where two documents or two sections disagree. Quote both with `file:line`. For each, say which one should win and why.

### 2. GAPS

Decisions a competent engineer needs that the spec does not make. Be specific — “what happens when X and Y”, not “more detail needed”. For each:

- the question;
- why it matters (which phase or task blocks);
- a proposed default decision;
- the document/section to edit.

Pay particular attention to:

- the Java/Gradle and Go module/interface adapters;
- the six-language launch scope;
- layout determinism and spatial memory;
- diff matching and PR auth;
- AI citation validation and prompt-injection handling;
- the VS Code webview/remote constraints;
- the design system’s coverage of every component.

### 3. RISKS

The five assumptions most likely to be wrong. For each: the assumption, a cheap test that would falsify it, and the fallback if it fails.

### 4. IMPROVEMENTS

Concrete edits that reduce build risk or ambiguity. Not new features. Each with `file §section` and a one-line change.

## Rules

- Do not rewrite the spec in this pass.
- Cite `file:line` for every point.
- Rank each item **P0** (blocks the build), **P1** (blocks a phase), **P2** (nice to have).
- Do not delete nuance to make an item “resolved”.
- Keep the output under 1,500 lines.
- Stop after writing `AUDIT.md`. Wait for human approval before editing the spec.
