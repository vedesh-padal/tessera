# Roadmap

The detailed plan, estimates, risks and acceptance criteria live in [docs/spec/07-roadmap-and-acceptance.md](docs/spec/07-roadmap-and-acceptance.md).

## Milestones

| Milestone | Outcome |
|---|---|
| **M0 — Specification** | Spec, design system, agent workflow, backlog. No code. |
| **M1 — Foundation** | Monorepo, sidecar handshake, one-language graph, deterministic layout, first canvas. |
| **M2 — Languages and inspection** | Six adapters, hover, selection, Trace, isolate, camera history. |
| **M3 — Diff** | Working-tree/commit/range/PR diff, before/after, ghosts, filters. |
| **M4 — AI overlays** | Explain, walkthrough, diff narrative, citation validation, provider abstraction. |
| **M5 — Agents** | CLI, MCP, LM tools, `@tessera` chat, terminal dispatch, live agent diff. |
| **M6 — Release** | Performance, accessibility, remote, packaging, docs, security review, beta. |

## Near-term

1. ~~Run the spec audit and apply it~~ — done; see [docs/spec/AUDIT.md](docs/spec/AUDIT.md).
2. Scaffold the monorepo (`TASK-003`).
3. Prove the sidecar handshake (`TASK-004`).
4. Parse one language into real nodes and edges (`TASK-005`, `TASK-006`).
5. Render a deterministic first canvas (`TASK-007`, `TASK-008`).

## Non-goals for v1

- VS Code for the Web (architect for WASM, ship later).
- JetBrains/Neovim clients.
- Real-time collaboration.
- Hosted indexing.
- C#, C++, Kotlin, Swift, Ruby, PHP adapters.

See [docs/spec/07-roadmap-and-acceptance.md](docs/spec/07-roadmap-and-acceptance.md) §15 for post-v1.
