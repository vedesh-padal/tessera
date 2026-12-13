# Research prompt

Investigate one question against primary sources and write a cited note. This is reading legwork, not implementation.

## Question

State it with the decision attached: “can X do Y, because we are about to build Z on it”.

## Sources

Primary only:

- official docs and specifications;
- the library's source, type definitions, or changelog;
- the API's own reference pages.

Issue threads and blog posts corroborate; they never carry a claim alone.

## Output

One file: `docs/notes/research/YYYY-MM-DD-<slug>.md`, under 150 lines:

- **Question** — the decision it unblocks.
- **Answer** — two or three sentences, up front.
- **Evidence** — one bullet per claim, with a link and the version or commit it applies to.
- **Limits** — what the sources do not settle, and what would.
- **Confidence** — `high` / `medium` / `low`.

## Rules

- Cite the version. An answer from two years ago about a current library is a trap.
- Recommend an approach only if the question asked for one.
- Quote the line that matters; link the rest.
- If `docs/spec/` answers it, read the spec instead.
- A note informs a decision; the decision goes in `docs/adr/`. Never edit the spec from a research session.
