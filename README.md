# Tessera

**A spatial code map for VS Code.**

Tessera turns a repository into a live, deterministic map of its real constructs and references — packages, modules, files, types, functions, fields, and the wires between them — with semantic zoom, diff overlays, AI explanations, and agent access.

> The map is **derived** from source. AI is **layered on top**. Derivation is ground truth; inference never writes into the graph.

**Status: M1 — foundation.** The Cargo workspace (18 crates), the pnpm workspace (5 packages) and CI exist, and the engine completes a JSON-RPC handshake with the extension: `Content-Length` framing, a lifecycle dispatcher, and a typed client with timeouts. There is no graph, layout or renderer yet — `TASK-005` is the first task that produces real nodes.

---

## Why

Large codebases are hard to hold in your head. Text search and file trees show *where* things are, but not *how they connect*. Tessera gives you a map:

- **Architecture → Package → Module → Code.** Four explicit levels with continuous semantic zoom and stable spatial memory.
- **Real wires, not guesses.** Every edge is a call, reference, import, implementation, or dependency with evidence and a confidence tier.
- **Inspect without losing context.** Hover for signatures, select to light up a construct's neighborhood, trace callers and exactly which parts they use.
- **Diffs on the map.** Working tree, commit, range, or PR changes rendered where they live, with before/after panes.
- **AI as an overlay.** Explanations and walkthroughs cite real constructs; invalid citations are visibly unanchored.
- **Agent-ready.** A CLI and an MCP server expose the map as grounded tools for Claude Code, Codex, and other agents.

Tessera is inspired by the concept of [etchpad](https://www.etchpad.dev/) — a spatial code editor that renders a codebase as a wiring diagram. Tessera is an independent, clean-room implementation for VS Code. It is **not affiliated with or endorsed by etchpad**, and it does not use their name, logo, code, copy, screenshots, or visual assets. See [CREDITS.md](CREDITS.md).

---

## Languages (v1)

Rust · TypeScript · JavaScript · Python · Java (Maven/Gradle) · Go (modules/workspaces)

One universal node/edge vocabulary; language-specific detail lives in the inspector, not in a different visual grammar.

---

## Architecture at a glance

```
VS Code extension (TypeScript)
        │  JSON-RPC over stdio
        ▼
Rust sidecar  ── parse (tree-sitter) ── resolve ── graph ── layout ── diff
        │
        ▼
WebGL2 webview (PixiJS)  ── blocks, wires, LOD, diff, overlays
```

- The sidecar owns parsing, resolution, the graph, layout, snapshots, and overlays.
- The extension owns VS Code integration: views, commands, editor sync, Git, auth, terminals, LM tools.
- The webview owns rendering and interaction; it receives viewport/LOD scenes and deltas, never the whole graph.
- AI providers are pluggable (`vscode.lm`, Anthropic, OpenAI-compatible, Ollama, or none).
- Agent access is through a CLI (`tessera`), an MCP server, and VS Code LM tools.

Full detail: [docs/spec/02-architecture.md](docs/spec/02-architecture.md).

---

## Repository layout

```
.
├── README.md                  # this file
├── AGENTS.md                  # canonical agent operating contract
├── CLAUDE.md                  # pointer for Claude Code
├── STATE.md                   # current status and handoff
├── TASKS.md                   # task backlog
├── CREDITS.md                 # attribution and inspiration policy
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── SECURITY.md
├── CHANGELOG.md
├── ROADMAP.md
├── LICENSE
├── .opencode/
│   ├── opencode.jsonc         # project config (instructions, permissions)
│   └── skills/                # reusable agent skills
├── .claude/
│   └── skills -> ../.opencode/skills
├── docs/
│   ├── README.md              # docs index
│   ├── agentic-workflow.md    # task loop, review, kickoff prompt
│   ├── spec/                  # the build specification (read-only for code tasks)
│   ├── adr/                   # architecture decision records
│   ├── prompts/               # audit / implement / review / spec-change briefs
│   ├── design/                # design-system pointers and assets
│   └── notes/                 # working notes, migration records
├── assets/
│   └── brand/                 # original mark and usage notes
└── .github/                   # issue/PR templates, docs CI
```

Code directories (`crates/`, `packages/`, `fixtures/`, `scripts/`) are created in the first implementation milestone, not in the docs-only initial commit.

---

## Start here

1. Read [AGENTS.md](AGENTS.md) if you are an AI agent; read [STATE.md](STATE.md) for the current status.
2. Read [docs/agentic-workflow.md](docs/agentic-workflow.md) for the day-to-day loop and the kickoff prompt.
3. Read [docs/spec/README.md](docs/spec/README.md) for the specification index, or [docs/spec/INDEX.md](docs/spec/INDEX.md) to jump to a topic.
4. Read [docs/spec/07-roadmap-and-acceptance.md](docs/spec/07-roadmap-and-acceptance.md) for the build plan and acceptance tests.
5. Read [docs/spec/09-design-system.md](docs/spec/09-design-system.md) for the visual language.
6. Read [docs/spec/10-agent-build-playbook.md](docs/spec/10-agent-build-playbook.md) for how to drive the build with an agent.

The next task is **TASK-003: monorepo scaffold** in [TASKS.md](TASKS.md). The spec audit (`TASK-001`) and its apply (`TASK-002`) are done — see [docs/spec/AUDIT.md](docs/spec/AUDIT.md) for the 48 items and how each was resolved.

---

## Run it locally

```bash
./scripts/dev.sh
```

Builds the engine, the webview and the extension, then opens VS Code on the Rust fixture. Run **Tessera: Open Map**.

The script needs `code` on `PATH` and a display. `pnpm dev` is the same thing. It runs the host with its own profile under `.vscode-dev/` (gitignored) so the folder opens in a new window rather than being reused by an existing VS Code window.

## Contributing

Tessera is spec-first and task-driven. Read [CONTRIBUTING.md](CONTRIBUTING.md). In short:

- Pick a task from [TASKS.md](TASKS.md) or open a spec-gap issue.
- Keep changes inside the task's scope.
- Add tests or a golden/screenshot for UI work.
- Use `TASK-<id>: <summary>` commit messages.
- Never let AI output create base graph elements.

---

## License

MIT. See [LICENSE](LICENSE). Copyright © 2026 Vedesh Padal.

---

## Credits

Conceptual inspiration: **etchpad** (<https://www.etchpad.dev/>). Tessera is a clean-room implementation and is not affiliated with etchpad. See [CREDITS.md](CREDITS.md) for the full attribution and asset policy.
