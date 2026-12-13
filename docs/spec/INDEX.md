# Spec index

Generated from the `##` and `###` headings of every document by `scripts/gen-index.mjs`.
Do not edit by hand: run `node scripts/gen-index.mjs` after changing a heading.

Start with [README](README.md) (parity contract, non-negotiable decisions) and [AUDIT](AUDIT.md) (open spec debt).

## 01 — Product and UX specification

| Section | Title |
|---|---|
| §1 | Product definition |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.1 | One sentence |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.2 | The job to be done |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.3 | Design principles |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.4 | Personas |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.5 | Non-goals |
| §2 | The core loop |
| §3 | First run and onboarding |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.1 | Activation surfaces |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.2 | First-run flow |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.3 | Indexing UX |
| §4 | The map canvas |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.1 | Window anatomy |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.2 | Top bar |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.3 | Canvas tabs |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.4 | Blocks |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.5 | Wires |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.6 | Breadcrumb |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.7 | Minimap and zoom HUD |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.8 | Background and motion |
| §5 | Semantic zoom and level of detail |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | Size semantics |
| §6 | Inspection |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.1 | Hover card |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.2 | Selection |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.3 | Focus and dimming |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.4 | Search and command palette |
| §7 | Trace / Interaction view |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.1 | Layout |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.2 | Source pane |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.3 | Dependencies tree |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.4 | Trace behavior on the map |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.5 | Part usage |
| §8 | Canvases, isolation and spatial memory |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.1 | Isolate |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.2 | Spatial memory |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.3 | Filters and layers |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.4 | Layout controls |
| §9 | Diff overlay UX |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.1 | Entry points |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.2 | Diff sidebar |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.3 | Scope detail card |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.4 | Map treatment |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.5 | Before/after code |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.6 | PR flow |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.7 | Agent session diff |
| §10 | AI overlays UX |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.1 | Principles |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.2 | Overlay sidebar |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.3 | Explain overlay |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.4 | Walkthrough overlay |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.5 | Diff narratives |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.6 | Overlay storage |
| §11 | Agent dispatch UX |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.1 | Entry points |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.2 | Dispatch sheet |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.3 | Context pack |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.4 | Live review |
| §12 | Theming and visual design |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.1 | Theme contract |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.2 | Typography |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.3 | Icons |
| §13 | Accessibility |
| §14 | Command, menu and keybinding surface |
| §15 | Settings that shape UX |
| §16 | Empty, loading and error states |
| §17 | UX acceptance tests |

## 02 — System architecture

| Section | Title |
|---|---|
| §1 | Architecture at a glance |
| §2 | Why this split |
| §3 | Component responsibilities |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.1 | Extension host |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.2 | Engine (Rust) |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.3 | Webview |
| §4 | Process and lifetime model |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.1 | Startup |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.2 | Steady state |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.3 | Shutdown and crashes |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.4 | Multiple windows / workspaces |
| §5 | Data flow |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | Indexing |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | A file save |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | Opening a canvas |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.4 | Diff |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.5 | AI overlay |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.6 | Agent dispatch |
| §6 | Technology choices |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.1 | Extension host |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.2 | Engine |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.3 | Webview |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.4 | Language enrichment |
| §7 | Repository layout |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.1 | Protocol codegen |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.2 | Engine binary packaging |
| §8 | Storage layout |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.1 | Schema version and migration |
| §9 | Multi-root, remote and web |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.1 | Multi-root |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.2 | Remote (SSH, WSL, Containers) |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.3 | Web |
| §10 | Decision records and ledger |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.1 | Decisions ledger |
| §11 | Failure modes and degradation |
| §12 | Why the map stays trustworthy |

## 03 — Semantic model and language adapters

| Section | Title |
|---|---|
| §1 | Universal abstraction model |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.1 | The hierarchy |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.2 | Modeling rules |
| §2 | Node vocabulary |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.1 | Kinds |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.2 | Node fields |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.3 | Visibility |
| §3 | Edge vocabulary |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.1 | Kinds |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.2 | Edge fields |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.3 | Precision tiers |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.4 | Unresolved references |
| §4 | Identity and stability |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.1 | Node ID |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.2 | Edge ID |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.3 | Revision |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.4 | Why not content-addressed node IDs? |
| §5 | Language adapters |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | Rust |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | TypeScript and JavaScript |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | Python |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.4 | Java |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.5 | Go |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.6 | Cross-language projects |
| §6 | Indexing pipeline |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.1 | Stages |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.2 | File discovery rules |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.3 | Parsing |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.4 | Qualified names |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.5 | Import resolution |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.6 | Reference and call binding |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.7 | Enrichment |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.8 | Deduplication and aggregation |
| §7 | Incremental updates |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.1 | Change detection |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.2 | Incremental algorithm |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.3 | Deletions and tombstones |
| §8 | Metrics |
| §9 | Schemas |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.1 | Graph snapshot |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.2 | Scene payload |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.3 | Example graph fragment |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.4 | Wire-type index |
| §10 | Model invariants |
| §11 | Testing the model |

## 04 — Layout, rendering and interaction

| Section | Title |
|---|---|
| §1 | Requirements |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.1 | Layout |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.2 | Rendering |
| §2 | Coordinate system and units |
| §3 | Containment hierarchy |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.1 | Tree construction |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.2 | Node size |
| §4 | Layout algorithm |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.1 | Overview |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.2 | Determinism |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.3 | Forces |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.4 | Coarsening |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.5 | Initial placement |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.6 | Quench pass |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.7 | Pseudocode |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.8 | Complexity and budgets |
| §5 | Stability strategy |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | The rule |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | Incremental placement |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | Tombstones |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.4 | Explicit re-layout |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.5 | Branch switches |
| §6 | Level-of-detail model |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.1 | Bands and scene composition |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.2 | Thresholds and anchors |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.3 | Interpolation |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.4 | Culling |
| §7 | Edge routing |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.1 | Base routing |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.2 | Aggregated edges |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.3 | Bundling |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.4 | Edge emphasis |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.5 | Labels |
| §8 | Renderer |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.1 | Stack |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.2 | Layers (draw order) |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.3 | Batching |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.4 | Text rendering |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.5 | Culling and LOD |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.6 | Frame loop |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.7 | HiDPI and resizing |
| §9 | Hit testing and interaction |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.1 | Hit testing |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.2 | Camera |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.3 | Selection model |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.4 | Hover and tooltip |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.5 | Keyboard navigation |
| &nbsp;&nbsp;&nbsp;&nbsp;§9.6 | Direct manipulation |
| §10 | Overlays and layers |
| §11 | Webview lifecycle and security |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.1 | Panels |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.2 | Content Security Policy |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.3 | Message bridge |
| &nbsp;&nbsp;&nbsp;&nbsp;§11.4 | Theme and accessibility sync |
| §12 | Performance budgets and instrumentation |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.1 | Budgets |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.2 | Degradation ladder |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.3 | Instrumentation |
| §13 | Export |
| §14 | Layout/render acceptance tests |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.1 | Cross-platform determinism |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.2 | Incremental stability |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.3 | New-file placement |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.4 | Branch switches |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.5 | Frame budget at 50k nodes |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.6 | Text legibility |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.7 | Theme screenshots |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.8 | Input never blocks on layout |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.9 | ARIA mirror parity |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.10 | Export fidelity |

## 05 — Semantic diff, AI overlays, agents, CLI and MCP

| Section | Title |
|---|---|
| §1 | Why a semantic diff |
| §2 | Diff sources |
| §3 | Git access |
| §4 | Snapshot lifecycle |
| §5 | Matching algorithm |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | Node matching |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | Change classification |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | Edge matching |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.4 | Hunk mapping |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.5 | Moved nodes |
| §6 | Diff payload |
| §7 | Diff UI data flow |
| §8 | PR flow |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.1 | Resolution |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.2 | API usage |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.3 | Review comments on the map |
| §9 | Agent session diff |
| §10 | Diff correctness tests |
| §11 | Principles |
| §12 | Provider abstraction |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.1 | Providers |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.2 | Consent |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.3 | Context pack |
| §13 | Explain contract |
| &nbsp;&nbsp;&nbsp;&nbsp;§13.1 | Output schema |
| &nbsp;&nbsp;&nbsp;&nbsp;§13.2 | Rendered document |
| &nbsp;&nbsp;&nbsp;&nbsp;§13.3 | Example output |
| §14 | Walkthrough contract |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.1 | Output schema |
| &nbsp;&nbsp;&nbsp;&nbsp;§14.2 | Player behavior |
| §15 | Diff narrative contract |
| §16 | Citation validation |
| §17 | Overlay storage and versioning |
| §18 | Prompt templates |
| §19 | AI privacy, cost and failure |
| §20 | AI tests |
| §21 | Terminal integration |
| &nbsp;&nbsp;&nbsp;&nbsp;§21.1 | Profiles |
| &nbsp;&nbsp;&nbsp;&nbsp;§21.2 | Dispatch |
| &nbsp;&nbsp;&nbsp;&nbsp;§21.3 | Context pack in the terminal |
| &nbsp;&nbsp;&nbsp;&nbsp;§21.4 | Live review |
| §22 | CLI specification |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.1 | Global behavior |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.2 | Commands |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.3 | Examples |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.4 | Agent shell wrapper |
| §23 | MCP server |
| &nbsp;&nbsp;&nbsp;&nbsp;§23.1 | Transport and lifecycle |
| &nbsp;&nbsp;&nbsp;&nbsp;§23.2 | Tools |
| &nbsp;&nbsp;&nbsp;&nbsp;§23.3 | Resources |
| &nbsp;&nbsp;&nbsp;&nbsp;§23.4 | Prompts |
| &nbsp;&nbsp;&nbsp;&nbsp;§23.5 | Client configuration |
| &nbsp;&nbsp;&nbsp;&nbsp;§23.6 | LM tools for Copilot |
| §24 | Agent security model |
| §25 | Agent and CLI acceptance tests |

## 06 — VS Code integration, protocol and non-functional requirements

| Section | Title |
|---|---|
| §1 | Extension manifest |
| §2 | Contributions |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.1 | Views |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.2 | Commands |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.3 | Menus |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.4 | Keybindings |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.5 | Configuration |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.6 | Terminal profiles |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.7 | Walkthroughs |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.8 | Chat participant and LM tools |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.9 | Custom editors |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.10 | Localization |
| §3 | Activation and lifecycle |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.1 | Activation sequence |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.2 | Deactivation |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.3 | Workspace trust |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.4 | Multi-root changes |
| §4 | Editor synchronization |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.1 | Editor → map |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.2 | Map → editor |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.3 | CodeLens |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.4 | Hover |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.5 | File decorations |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.6 | Virtual documents |
| §5 | Git and GitHub |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | Git |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | GitHub auth |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | PR without a local clone |
| §6 | Multi-root, remote and web |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.1 | Multi-root |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.2 | Remote |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.3 | Web |
| §7 | Storage, state and logging |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.1 | Storage |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.2 | State to restore |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.3 | Logging |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.4 | Persistence formats |
| §8 | Transport |
| &nbsp;&nbsp;&nbsp;&nbsp;§8.1 | Local socket transport |
| §9 | Lifecycle |
| §10 | Methods |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.1 | Request types used above |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.2 | Webview channel |
| §11 | Notifications |
| §12 | Errors |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.1 | User-facing copy |
| §13 | Cancellation, backpressure and pagination |
| §14 | Protocol security |
| §15 | Performance |
| §16 | Reliability |
| §17 | Security threat model |
| §18 | Privacy and data flows |
| §19 | Accessibility |
| §20 | Compatibility |
| §21 | Observability |
| §22 | Testing strategy |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.1 | Unit |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.2 | Golden |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.3 | Integration |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.4 | Performance |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.5 | Security |
| &nbsp;&nbsp;&nbsp;&nbsp;§22.6 | Release gates |
| §23 | Packaging and release |
| §24 | Integration acceptance tests |

## 07 — Roadmap, estimates, risks and acceptance criteria

| Section | Title |
|---|---|
| §1 | Delivery strategy |
| §2 | Team |
| §3 | Phase 0 — Risk spikes (4 weeks) |
| §4 | Phase 1 — Index and map (10 weeks) |
| §5 | Phase 2 — Inspect and trace (6 weeks) |
| §6 | Phase 3 — Semantic diff (6 weeks) |
| §7 | Phase 4 — AI overlays (6 weeks) |
| §8 | Phase 5 — Agents, CLI and MCP (4 weeks) |
| §9 | Phase 6 — Hardening and release (6 weeks) |
| §10 | Work breakdown and dependencies |
| §11 | Risks |
| §12 | Acceptance criteria |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.1 | Where each item is verified |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.2 | Map and model |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.3 | Zoom, layout and spatial memory |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.4 | Inspection and trace |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.5 | Diff |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.6 | AI overlays |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.7 | Agents, CLI and MCP |
| &nbsp;&nbsp;&nbsp;&nbsp;§12.8 | Platform and quality |
| §13 | Definition of done for a feature |
| §14 | Open decisions |
| §15 | Post-v1 roadmap (not commitments) |
| §16 | What “exactly everything etchpad does” means in practice |

## 08 — Appendix

| Section | Title |
|---|---|
| §A | Example scene payload |
| §B | Example explain overlay (Markdown + frontmatter) |
| §C | Example walkthrough overlay |
| §D | Example diff payload (abridged) |
| §E | Settings reference |
| §F | Command reference |
| §G | Map keybindings |
| §H | Protocol examples |
| &nbsp;&nbsp;&nbsp;&nbsp;§H.1 | Initialize |
| &nbsp;&nbsp;&nbsp;&nbsp;§H.2 | Scene request |
| &nbsp;&nbsp;&nbsp;&nbsp;§H.3 | Progress notification |
| &nbsp;&nbsp;&nbsp;&nbsp;§H.4 | Delta notification |
| &nbsp;&nbsp;&nbsp;&nbsp;§H.5 | Error |
| §I | Glossary |
| §J | Source notes and observed UI details |
| §K | Dependency and license checklist |
| §L | Reference fixtures for development |
| §M | Naming and file conventions |

## 09 — Design system and visual language

| Section | Title |
|---|---|
| §1 | Design intent |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.1 | The feeling |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.2 | Design principles |
| &nbsp;&nbsp;&nbsp;&nbsp;§1.3 | What it must not look like |
| §2 | Brand |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.1 | Name and mark |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.2 | Iconography |
| &nbsp;&nbsp;&nbsp;&nbsp;§2.3 | Voice and microcopy |
| §3 | Foundations |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.1 | Theme strategy |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.2 | Core tokens |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.3 | Typography |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.4 | Elevation and borders |
| &nbsp;&nbsp;&nbsp;&nbsp;§3.5 | Motion |
| §4 | Color semantics |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.1 | Node kinds |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.2 | Edge kinds |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.3 | Diff semantics |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.4 | Overlay semantics |
| &nbsp;&nbsp;&nbsp;&nbsp;§4.5 | Contrast targets |
| §5 | Canvas visual grammar |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | The block |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | Node glyphs |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | LOD bands |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.4 | Containment and nesting |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.5 | Wires |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.6 | Selection and focus |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.7 | Diff on the map |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.8 | AI overlays on the canvas |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.9 | Chrome on the canvas |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.10 | Empty, loading and error states on the canvas |
| §6 | Product components |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.1 | Top bar |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.2 | Breadcrumb |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.3 | Hover card |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.4 | Inspector panel |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.5 | Trace / Interaction panel |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.6 | Diff panel |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.7 | Overlay panel (AI) |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.8 | Walkthrough player |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.9 | Dialogs and sheets |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.10 | Toasts and status |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.11 | Tree views (native) |
| &nbsp;&nbsp;&nbsp;&nbsp;§6.12 | Command palette and quick pick |
| §7 | Layout and responsive behavior |
| §8 | Accessibility design |
| §9 | Design QA |
| §10 | Design tokens as code |
| §11 | Figma / source-of-truth files |
| §12 | Component inventory (build order) |
| §13 | Anti-patterns (reject in review) |

## 10 — Agent build playbook

| Section | Title |
|---|---|
| §1 | The honest answer up front |
| §2 | What agents are good and bad at (for this project) |
| §3 | Choose the tool and model |
| §4 | Workspace layout |
| §5 | The operating files |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.1 | `AGENTS.md` (always loaded) |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.2 | `STATE.md` (the agent's memory) |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.3 | `TASKS.md` (the backlog) |
| &nbsp;&nbsp;&nbsp;&nbsp;§5.4 | `docs/prompts/*.md` (reusable briefs) |
| §6 | Context strategy (the thing that makes or breaks a day) |
| §7 | The three prompts that matter |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.1 | Spec audit prompt (run once, before building) |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.2 | Implementation loop prompt (run many times) |
| &nbsp;&nbsp;&nbsp;&nbsp;§7.3 | Review prompt (run after each loop or in a fresh worktree) |
| §8 | A realistic one-day plan (solo, one agent) |
| §9 | Verification harness (build this first) |
| §10 | Parallel agents and worktrees |
| &nbsp;&nbsp;&nbsp;&nbsp;§10.1 | Adding a node or edge kind |
| §11 | Guardrails and failure modes |
| §12 | What “done” looks like at each horizon |
| §13 | Copy-paste kickoff sequence |
| §14 | Rules of thumb |
| §15 | If you only do five things today |

## Other files

| File | What |
|---|---|
| [README](README.md) | Parity contract and non-negotiable decisions |
| [AUDIT](AUDIT.md) | Audit findings and the TASK-002 changelog |
| `templates/` | Operating-file templates copied into new repositories |
