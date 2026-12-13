# Tessera — spatial code map for VS Code

**Build specification, v1.0**

Tessera is a clean-room, implementation-ready specification for a VS Code extension that reproduces the observable capabilities of [etchpad](https://www.etchpad.dev/) — a spatial code editor that renders a codebase as a live, procedurally generated wiring diagram and layers AI explanations, walkthroughs and diffs on top of it.

Tessera is not affiliated with etchpad. Do not copy their name, logo, recordings, copy or visual assets. The feature set is described from their public site, `llms.txt`, and product screenshots; the implementation here is independent. See [../../CREDITS.md](../../CREDITS.md) for the attribution policy.

---

## 1. What is being built

A VS Code extension plus a local Rust indexing/layout sidecar plus a webview canvas that together provide:

1. **A deterministic map of the repository.** Every block is a real construct (crate, package, directory, file, module, type, function, field, variant, …). Every wire is a real reference, import, call, implementation or dependency. The map is derived from source, never authored, never hallucinated, never stale.
2. **Semantic zoom from architecture to code.** Four explicit levels — Architecture, Package, Module, Code — with continuous zoom and level-of-detail interpolation between them.
3. **Spatial inspection.** Hover for a signature card, select to light up everything a construct touches, isolate a subtree into its own canvas, and trace callers/callees in a dedicated interaction view.
4. **Diff as an overlay.** Working tree, commit, range or PR diff rendered on the same map, with added/removed/modified nodes and edges, before/after code panes, filters and an optional AI “story” of the change.
5. **AI overlays kept strictly separate from ground truth.** Prose explanations with every claim linked to a real construct; visual walkthroughs that trace real paths; citations validated against the semantic model.
6. **Agent-directed workflows.** Dispatch Claude Code, Codex or any CLI agent from a terminal that has access to the map through a CLI and an MCP server; watch the agent’s edits surface as a live semantic diff.
7. **Local-first, cross-language.** Rust, TypeScript, JavaScript, Python, Java and Go at launch, with one universal visual language and an adapter architecture for more languages.

The core invariant:

> The map is **derived**; the AI is **layered on top**. Derivation is ground truth. Inference is never allowed to write into the map.

---

## 2. Parity contract

“Does exactly everything etchpad does” is interpreted as **functional parity**, not pixel-identical reproduction. VS Code imposes real constraints (no custom window chrome, no replacement of the editor host, webview sandboxing, remote extension hosts). The contract below makes the trade-offs explicit.

| # | Etchpad capability (concept) | Tessera’s implementation | Parity |
|---|---|---|---|
| P1 | Point at a local project and scan it | Open folder/workspace; index sidecar reads the repo on disk | Full |
| P2 | Procedurally remap source into a live diagram | Tree-sitter parse + language-server/SCIP enrichment + deterministic graph | Full |
| P3 | Every block is a construct; every wire is a real reference | Universal node/edge model with evidence ranges and confidence | Full |
| P4 | Map is derived and cannot go stale | File watchers + incremental re-index; graph revision per edit | Full |
| P5 | Zoom out for architecture, in until reading code | Architecture/Package/Module/Code LOD + continuous semantic zoom | Full |
| P6 | Select modules, packages, classes, fields, references, dependencies | Inspector, selection lighting, Trace/Interaction view | Full |
| P7 | Recent changes surface as a semantic diff | Working-tree overlay, commit/range/PR overlays | Full |
| P8 | Diff shows each change where it lives and what it touches | Node/edge diff classification + blast-radius overlay | Full |
| P9 | Dispatch Claude Code/Codex; read result on the map | Terminal profiles + context packs + MCP server + live agent diff | Full |
| P10 | Semantic model from tree-sitter + your language servers | Rust sidecar, tree-sitter, LSP/SCIP provider interface | Full |
| P11 | Deterministic map generated from source | Seeded layout, content-addressed IDs, persisted positions | Full |
| P12 | Universal abstraction across languages | One node/edge vocabulary and one renderer for all adapters | Full |
| P13 | Humanist spatial interface; stable layout; spatial memory | Canvas tabs, persist positions, isolate, minimap, keyboard model | Full |
| P14 | Block hover options; selection lights up everything it touches | Hover card + neighbors/blast radius highlighting | Full |
| P15 | Interaction view: callers and exactly which parts each caller uses | Trace view with caller/callee tree, part usage, cycle controls | Full |
| P16 | `etchpad-explain`: prose claims linked to constructs | Explain overlay, citation validator, Read/Edit/Raw panes | Full |
| P17 | `etchpad-walkthrough`: AI overlays tracing salient paths | Walkthrough schema + player + path overlay | Full |
| P18 | AI overlays work on a diff too | Diff-scoped explain/walkthrough/review contracts | Full |
| P19 | Built-in terminal | VS Code terminal with agent profiles and `TESSERA_*` context | Equivalent |
| P20 | Standalone Rust app performance | Rust sidecar + WebGL webview; budgets in [06-vscode-protocol-nfr.md](06-vscode-protocol-nfr.md) | Equivalent |
| P21 | Native window chrome / native menus | VS Code chrome, activity bar, panels, tabs | Constrained |
| P22 | Replace the editor entirely | Map is a webview editor tab beside normal code editors | Constrained |
| P23 | Desktop-only distribution | VS Code Marketplace + platform-specific VSIX; remote hosts supported | Extended |
| P24 | Paid waitlist product | Not a product requirement; Tessera is MIT-licensed and open source | N/A |

**Parity levels used above**

- **Full** — the user-visible capability exists with equivalent semantics.
- **Equivalent** — achieved through a VS Code-native mechanism (terminal, panel, quick pick) rather than a custom surface.
- **Constrained** — the VS Code host prevents literal parity; the spec defines the closest useful behavior.
- **Extended** — we do something etchpad does not (remote, multi-root, `@tessera` chat, LM tools).

---

## 3. Non-negotiable design decisions

These are settled for v1. Open questions are in [07-roadmap-and-acceptance.md](07-roadmap-and-acceptance.md).

| Area | Decision | Why |
|---|---|---|
| Host | VS Code extension, `extensionKind: ["workspace"]` | Must run beside remote workspaces; UI is webview |
| Heavy lifting | Rust sidecar process, JSON-RPC over stdio | Parsing, resolution, layout and graph queries at scale; crash isolation |
| Parsing | Tree-sitter for the syntactic base graph | Fast, incremental, uniform across languages |
| Precision | LSP/SCIP enrichment as a tier on top of tree-sitter | “Every wire is real” needs semantic references, not regex |
| Layout | Seeded, incremental, constraint-based force layout in Rust | Deterministic output + stable spatial memory |
| Renderer | WebGL2 canvas in a sandboxed webview, not SVG/DOM | 50k+ visible nodes at 60 fps |
| Graph transport | Sidecar holds full graph; webview receives viewport/LOD scenes and deltas | Avoid shipping 500k nodes into a webview |
| Diff | Two graph snapshots matched by stable UID + similarity | Semantic diff, not text diff |
| AI | Provider abstraction: VS Code Language Model API, Anthropic, OpenAI-compatible, Ollama, or none | User choice; optional; local-first |
| AI output | Structured overlay JSON/Markdown with validated node/range citations | No model-authored graph elements |
| Agent access | CLI + MCP server + LM tools | Claude Code/Codex can query ground truth with tool calling |
| Storage | Sidecar-owned `redb` database in workspace storage | No native Node modules; atomic, portable |
| Languages | Rust, TypeScript, JavaScript, Python, Java, Go | Etchpad’s public launch set plus Java and Go, which are required for parity with the target users |

---

## 4. Document map

Read in this order. Each document is self-contained but cross-referenced. Use [INDEX.md](INDEX.md) to jump to a specific topic.

1. **[01-product-and-ux.md](01-product-and-ux.md)** — product definition, principles, personas, every screen and interaction, commands, settings, keybindings, accessibility.
2. **[02-architecture.md](02-architecture.md)** — system diagram, processes, component responsibilities, technology stack, repo layout, lifecycle.
3. **[03-semantic-model.md](03-semantic-model.md)** — universal abstraction model, node/edge vocabulary, identity, per-language adapters, indexing pipeline, precision tiers, schemas.
4. **[04-layout-and-rendering.md](04-layout-and-rendering.md)** — deterministic layout algorithm, stability, LOD, edge routing, WebGL renderer, hit testing, camera, performance.
5. **[05-diff-ai-agents.md](05-diff-ai-agents.md)** — semantic diff, PR overlays, AI explain/walkthrough contracts, citation validation, agent terminal, CLI and MCP server.
6. **[06-vscode-protocol-nfr.md](06-vscode-protocol-nfr.md)** — VS Code contributions, activation, editor sync, Git/GitHub auth, remote/web, JSON-RPC protocol, security, privacy, performance budgets, testing.
7. **[07-roadmap-and-acceptance.md](07-roadmap-and-acceptance.md)** — phases, estimates, staffing, risks, acceptance criteria, open decisions.
8. **[08-appendix.md](08-appendix.md)** — example graph/overlay/walkthrough payloads, full settings and command tables, glossary, references.
9. **[09-design-system.md](09-design-system.md)** — design language, tokens, components, canvas visual grammar, motion, accessibility, design QA.
10. **[10-agent-build-playbook.md](10-agent-build-playbook.md)** — how to lay out the workspace, brief an agent, audit the spec, run implementation loops, and what one day can realistically finish.

The **agent-facing operating files** live in [templates/](templates/): `AGENTS.md`, `STATE.md`, `TASKS.md`, and the spec-audit/implementation/handoff prompts.

---

## 5. Scope of v1

**In scope**

- Single-folder and multi-root workspaces; workspace trust respected.
- Rust, TypeScript, JavaScript, Python, Java (Maven/Gradle) and Go (modules/workspaces); mixed-language repos.
- Local desktop VS Code, Remote SSH, WSL, Dev Containers.
- Windows x64/arm64, macOS x64/arm64, Linux x64/arm64.
- Working-tree, commit, range and GitHub PR diffs.
- AI explanation, walkthrough and diff narrative; agent dispatch; MCP.
- Export of map as PNG/SVG/JSON and overlay as Markdown.

**Out of scope for v1** (architecture must not preclude)

- VS Code for the Web (limited fallback only; see §06).
- JetBrains/Neovim clients.
- Real-time collaboration.
- C#, C++, Kotlin, Haskell, SQL, Swift, Ruby, PHP adapters (adapter interface is specified; Java and Go are in v1).
- Hosted indexing service.
- Automatic code modification by the extension itself (agents edit; we visualize).

---

## 6. Success criteria

A build is accepted when all of the following are true on the reference repos (ripgrep, a mid-size TypeScript monorepo, a Python service, a Java multi-module Maven/Gradle repo, a Go module with interfaces and tests, and a mixed repo):

1. Cold index of 1M LOC completes in under 90 s on an 8-core laptop; warm start under 2 s.
2. The map opens in under 1.5 s after index; pan/zoom holds 60 fps with 50k visible nodes.
3. Every displayed node maps to a real source range; every displayed edge has an evidence range or a documented aggregation.
4. Incremental edit-to-overlay latency is under 250 ms p95.
5. Architecture → Code navigation takes ≤ 2 gestures and never loses selection.
6. A commit diff is readable on the map without opening a text diff; added/removed/modified sets are correct on the fixture corpus.
7. Every AI claim rendered as a citation resolves to an existing node/range; invalid claims are visibly unanchored, never silently attached.
8. An agent can answer “what calls this and what breaks if I change it?” using only the MCP/CLI tools.
9. The extension passes the parity test suite in [07-roadmap-and-acceptance.md](07-roadmap-and-acceptance.md).
10. No source code leaves the machine unless the user explicitly invokes a cloud AI provider.
11. The product passes the design QA in [09-design-system.md](09-design-system.md) §9 in light, dark, high-contrast and a popular community theme, with keyboard and screen-reader parity.

---

## 7. Reference material

- Etchpad product site: <https://www.etchpad.dev/>
- Machine-readable summary: <https://etchpad.dev/llms.txt>, <https://www.etchpad.dev/llms-full.txt>
- Publicly observed screenshots (referenced for parity analysis only; not redistributed): Architecture/Package/Module/Code tabs; directory/file blocks; hover signature card with Explore/Callers/Dependencies; Trace panel with callers and dependency tree; AI overlays Read/Edit/Raw; diff panel with filters and before/after panes; walkthrough groups and step player.
- VS Code APIs used: Webview, WebviewView, Custom Editor, CodeLens, Hover, Terminal shell integration, Git extension API, Authentication (GitHub), Language Model API, LM Tools, Chat participant, FileSystemWatcher, WorkspaceTrust.
