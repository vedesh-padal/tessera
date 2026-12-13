---
name: Spec Change
description: Make an intentional, cross-referenced change to the Tessera specification without drifting other documents.
---

# Spec change

Use when the human approves a spec change outside an audit item.

## Workflow

1. State the change in one paragraph and why.
2. Find every affected document/section (search the concept across `docs/spec/`).
3. If it affects architecture, scope, estimates, public contracts or acceptance, add/update an ADR in `docs/adr/`.
4. Apply the smallest edit; keep numbering stable.
5. Update `docs/spec/INDEX.md`, the document map, examples, payloads, settings/commands and acceptance tests.
6. If a technical prefix changed, update all occurrences (`tessera.*`, `.tessera/`, `tess-*`, `@tessera/*`, `TESSERA_*`).
7. Verify internal links and contradictions.
8. Add a `CHANGELOG.md` entry if user-visible.
9. Commit as `spec: <summary>`.

## Rules

- Do not invent new features while clarifying.
- Do not renumber sections unless unavoidable.
- Do not leave one document saying the old thing.
- Spec changes are reviewed like code; attach the rationale.

## Output

The diff, the list of documents touched, and anything deliberately left unchanged.
