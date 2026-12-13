# Contributing to Tessera

Tessera is spec-first and task-driven. The spec is the contract; the task is the unit of work.

## Before you start

1. Read [README.md](README.md), [AGENTS.md](AGENTS.md) and [STATE.md](STATE.md).
2. Read [docs/spec/README.md](docs/spec/README.md) (or [docs/spec/INDEX.md](docs/spec/INDEX.md)).
3. Pick a task from [TASKS.md](TASKS.md), or open a **spec gap** issue if the task you want does not exist.
4. For anything architectural, read [docs/adr/](docs/adr/) and add an ADR if you are changing a decision.

## Workflow

- **One task per pull request.** Keep diffs small and reviewable.
- **Stay in scope.** If a task needs to leave its `Scope`, update the task first.
- **Test it.** Every code change needs a happy path and at least one failure case. UI changes need a screenshot in light/dark/high-contrast.
- **Do not edit `docs/spec/`** unless the task is a spec audit/change. Spec edits are reviewed like code and need cross-reference updates.
- **Commit as `TASK-<id>: <summary>`.**
- **Keep the build green.** Do not merge with failing tests, skipped tests, or disabled lint rules without a written reason.
- **Update `STATE.md`** with what changed and what is next.

## Ground rules

- The map is derived from source. AI output is an overlay and cannot create base graph nodes or edges.
- Every edge has evidence and a confidence tier; do not mark guesses as `exact`.
- Never execute repository code during indexing (build scripts, `cargo run`, `npm install`, `go generate`, `mvn`, `gradle`).
- Never interpolate paths into a shell; use argument arrays.
- Validate paths against workspace roots; reject traversal and symlink escapes.
- Respect workspace trust.
- Do not add a dependency, change architecture, or alter a public protocol without discussion.

## Agent-assisted contributions

Agents are welcome, but the human is responsible for the diff.

- Use `AGENTS.md` and the skills in `.opencode/skills/`.
- Run the audit before the first code milestone.
- Use a fresh session or a different model for review.
- Attach verification (tests, screenshots, benchmarks) to the PR.
- Do not let an agent “fix” unrelated tests or rewrite the spec to make a task easier.

## Commit messages

```
TASK-014: bind Rust method calls to local impls

- add receiver type inference for `self`/`Self`
- emit `calls` edges with evidence ranges
- golden test for 5 call shapes
```

Spec-only changes use `spec: <summary>`. Chores use `chore: <summary>`.

## License

By contributing, you agree that your contribution is licensed under the project’s MIT license. See [LICENSE](LICENSE).

## Code of conduct

See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
