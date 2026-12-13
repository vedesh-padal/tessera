# Spec index

Topic → document and section. Use this to load only what a task needs.

## Product and UX

| Topic | Where |
|---|---|
| Product definition, principles, personas | 01 §1–§2 |
| First-run and onboarding | 01 §3 |
| Canvas anatomy, LOD bands | 01 §4–§5 |
| Hover, selection, focus mode | 01 §5 |
| Trace / Interaction view | 01 §6 |
| Canvases, isolate, camera history | 01 §7 |
| Diff UX | 01 §8 |
| AI overlay UX | 01 §9 |
| Walkthrough player | 01 §10 |
| Agent dispatch | 01 §11 |
| Theming, accessibility, commands, settings | 01 §12–§14 |

## Architecture and engine

| Topic | Where |
|---|---|
| System diagram, process model | 02 §2 |
| Extension / engine / webview responsibilities | 02 §3 |
| Data flows | 02 §4 |
| Tech stack | 02 §5 |
| Repo layout | 02 §7 |
| Storage | 02 §8 |
| Multi-root, remote, web | 02 §9 |
| ADRs, failure modes | 02 §10–§11 |

## Semantic model

| Topic | Where |
|---|---|
| Node/edge vocabulary | 03 §2–§3 |
| Identity and stable IDs | 03 §4 |
| Language adapter interface | 03 §5 |
| Rust adapter | 03 §5.1 |
| TypeScript/JavaScript adapter | 03 §5.2 |
| Python adapter | 03 §5.3 |
| **Java adapter** | 03 §5.4 |
| **Go adapter** | 03 §5.5 |
| Cross-language rules | 03 §5.6 |
| Indexing pipeline | 03 §6 |
| Precision tiers and enrichment | 03 §7 |
| Incremental updates | 03 §8 |
| Metrics | 03 §9 |
| Schemas and invariants | 03 §10 |
| Model tests | 03 §11 |

## Layout and rendering

| Topic | Where |
|---|---|
| Layout requirements | 04 §2 |
| Deterministic multilevel layout | 04 §3 |
| Stability / spatial memory | 04 §4 |
| LOD | 04 §5 |
| Scene payload | 04 §6 |
| Edge routing and bundling | 04 §7 |
| WebGL renderer | 04 §8 |
| Hit testing | 04 §9 |
| Camera | 04 §10 |
| Webview security | 04 §11 |
| Performance budgets | 04 §12 |
| Export | 04 §13 |

## Diff, AI, agents

| Topic | Where |
|---|---|
| Diff sources | 05 §2 |
| Node matching and classification | 05 §3 |
| Diff payloads | 05 §4 |
| Diff UI data flow | 05 §5 |
| AI provider abstraction | 05 §6 |
| Explain overlay contract | 05 §7 |
| Walkthrough contract | 05 §8 |
| Diff narrative | 05 §9 |
| Citation validation | 05 §10 |
| Prompts and storage | 05 §11 |
| CLI | 05 §12 |
| MCP server | 05 §13 |
| Terminal / agent workflow | 05 §14 |
| Agent security | 05 §15 |

## VS Code integration, protocol, NFR

| Topic | Where |
|---|---|
| Extension manifest | 06 §1 |
| Views, commands, menus, keybindings, settings, terminal, walkthroughs, chat | 06 §2 |
| Activation and lifecycle | 06 §3 |
| Editor synchronization, CodeLens, hover, virtual docs | 06 §4 |
| Git and GitHub | 06 §5 |
| Multi-root, remote, web | 06 §6 |
| Storage, state, logging | 06 §7 |
| Protocol transport and lifecycle | 06 §8–§9 |
| Protocol methods and notifications | 06 §10–§11 |
| Errors, cancellation, pagination | 06 §12–§13 |
| Protocol security | 06 §14 |
| Performance | 06 §15 |
| Reliability, security, privacy, accessibility | 06 §16–§19 |
| Compatibility, observability | 06 §20–§21 |
| Testing and release | 06 §22–§23 |
| Integration acceptance | 06 §24 |

## Roadmap and acceptance

| Topic | Where |
|---|---|
| Phases and estimates | 07 §1–§9 |
| Work breakdown | 07 §10 |
| Risks | 07 §11 |
| Acceptance criteria (A–G) | 07 §12 |
| Definition of done | 07 §13 |
| Open decisions | 07 §14 |
| Post-v1 | 07 §15 |

## Design

| Topic | Where |
|---|---|
| Design intent and principles | 09 §1 |
| Brand and voice | 09 §2 |
| Tokens, type, motion | 09 §3 |
| Color semantics (kinds, edges, diff, AI) | 09 §4 |
| Canvas visual grammar and LOD | 09 §5 |
| Components | 09 §6 |
| Layout and responsive | 09 §7 |
| Accessibility design | 09 §8 |
| Design QA | 09 §9 |
| Tokens as code | 09 §10 |

## Agent operations

| Topic | Where |
|---|---|
| What a day can do | 10 §1–§2 |
| Tool/model choice | 10 §3 |
| Workspace layout | 10 §4 |
| Operating files | 10 §5 |
| Context strategy | 10 §6 |
| Audit/implement/review prompts | 10 §7 |
| One-day plan | 10 §8 |
| Verification harness | 10 §9 |
| Parallel worktrees | 10 §10 |
| Guardrails | 10 §11 |
| Done at each horizon | 10 §12 |
| Kickoff sequence | 10 §13 |

## Templates

| File | Use |
|---|---|
| [templates/AGENTS.md](templates/AGENTS.md) | Always-loaded agent rules |
| [templates/STATE.md](templates/STATE.md) | Session memory / handoff |
| [templates/TASKS.md](templates/TASKS.md) | Task backlog with acceptance |
| [templates/prompts/audit.md](templates/prompts/audit.md) | Spec audit |
| [templates/prompts/apply-audit.md](templates/prompts/apply-audit.md) | Apply approved edits |
| [templates/prompts/implement.md](templates/prompts/implement.md) | One-task implementation loop |
| [templates/prompts/review.md](templates/prompts/review.md) | Diff review |
