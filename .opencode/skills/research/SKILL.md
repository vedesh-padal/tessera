---
name: Research
description: Investigate a question against primary sources and capture it as a cited markdown note; use when a task needs external API facts, library behaviour, or a risk spike, and the reading can run in the background.
---

# Research

Use when a task needs facts from outside this repository: a VS Code API behaviour, a tree-sitter grammar's node names, a crate's real limits, a risk spike's feasibility.

## Workflow

1. Write the question as one sentence with the decision attached: "can X do Y, because we are about to build Z on it".
2. Run the reading in a background agent with a fresh context, where the harness allows it.
3. Use **primary sources** only:
   - official docs and specifications;
   - the library's source, type definitions, or changelog;
   - the API's own reference pages.
   Issue threads and blog posts corroborate; they are never the sole basis for a claim.
4. Write one file: `docs/notes/research/YYYY-MM-DD-<slug>.md`.

## The note

- **Question** — the decision it unblocks.
- **Answer** — two or three sentences, up front.
- **Evidence** — one bullet per claim, each with a link and the version or commit it applies to.
- **Limits** — what the sources do not settle, and what would.
- **Confidence** — `high` (primary, current version), `medium` (primary but version-ambiguous), `low` (secondary only).

Keep it under 150 lines. A note nobody rereads is a note nobody trusts.

## Rules

- Cite the version. APIs change; a two-year-old answer about a current library is a trap.
- Recommend an approach only if the question asked for one. Evidence first.
- Do not paste large source excerpts. Quote the line that matters and link the rest.
- If `docs/spec/` already answers it, read the spec instead. Research is for what the spec cannot know.
- A research note never changes the spec or the base graph. It informs a decision; the decision goes in an ADR.
