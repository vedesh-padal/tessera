# Apply spec audit prompt

Apply the **approved** items from `docs/spec/AUDIT.md` to the specification.

For each approved item:

1. Make the smallest edit that resolves it.
2. Update cross-references, `docs/spec/INDEX.md`, and the document map in `docs/spec/README.md` if a section moved.
3. If it changes scope, estimates, staffing or acceptance criteria, update `docs/spec/07-roadmap-and-acceptance.md`.
4. If it records a decision, add an ADR in `docs/adr/` and link it.
5. Add a changelog entry at the top of `AUDIT.md`: `item → file §section → one-line change`.

## Rules

- Resolve ambiguity with a defensible default; do not invent new features.
- Keep the existing structure and numbering; append rather than renumber.
- Do not contradict another document — search for the concept and update all occurrences.
- Do not touch code.
- Commit as `spec: apply audit items <ids>`.

At the end, list any item you could not apply and why.
