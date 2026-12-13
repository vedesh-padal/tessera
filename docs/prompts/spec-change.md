# Spec change prompt

Use this when a change to `docs/spec/` is intentional and not part of an already-approved audit item.

## Before editing

1. State the change in one paragraph: what decision or clarification changes, and why.
2. Name every document/section affected. Search for the concept across `docs/spec/` — specs drift when only one file is edited.
3. If the change affects architecture, estimates, scope, acceptance criteria or a public contract, add an ADR in `docs/adr/` first.
4. If the change is large, split it into reviewable commits.

## Edit

- Make the smallest change that resolves the issue.
- Keep section numbering stable; append rather than renumber.
- Update `docs/spec/INDEX.md` and any table of contents.
- Update examples, payloads, settings/commands, and acceptance tests that reference the old behavior.
- If you change a technical prefix (`tessera.*`, `.tessera/`, `tess-*`), update all occurrences.
- Do not introduce a new feature just because it is adjacent.

## Verify

- Internal links resolve.
- No document contradicts the new behavior.
- Acceptance criteria in `07` still cover the change.
- `CHANGELOG.md` has an entry if the change is user-visible.

## Commit

`spec: <summary>` — list the documents touched in the body.

At the end, report what changed and what you deliberately did not change.
