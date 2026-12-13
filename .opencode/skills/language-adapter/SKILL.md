---
name: Language Adapter
description: Add or extend a Tessera language adapter using the universal model, evidence ranges, precision tiers, and golden fixtures.
---

# Language adapter

Use for Rust, TypeScript/JavaScript, Python, Java or Go adapter work.

## Read

- `docs/spec/03-semantic-model.md` §2 (vocabulary), §4 (IDs), §5 (adapter interface and the language section), §6 (indexing), §7 (precision), §11 (tests).
- The language’s build/manifest rules in §5.1–§5.5.
- `docs/spec/02-architecture.md` §6.4 for the preferred enrichment provider.
- `docs/spec/06-vscode-protocol-nfr.md` §17 for the “never execute repo code” rule.

## Workflow

1. Add or extend a fixture under `fixtures/` (small, focused, committed).
2. Implement discovery and manifest parsing without running a build tool.
3. Parse declarations into nodes with ranges and stable UIDs.
4. Emit edges with evidence ranges and a confidence tier.
5. Resolve imports and calls; leave unresolved symbols unbound, not guessed.
6. Add a golden graph test (sorted, ID-independent by qualified name + kind + target).
7. Add language-specific cases (records/sealed/annotations, embedding/method sets, etc.).
8. Update the language’s section in 03 if behavior is newly specified.

## Rules

- Never mark a heuristic edge `exact`.
- Never invent Lombok/generated members; generated files on disk may be indexed.
- Never run `cargo build`, `mvn`, `gradle`, `go build`, `go generate`, `go test`, or `npm install`.
- Cross-language edges only when there is a real discoverable bridge.
- Keep one universal grammar; language detail belongs in the inspector.

## Done when

The golden graph passes, the fixture is documented, and the adapter’s precision is reported honestly.
