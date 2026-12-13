# 07 — Roadmap, estimates, risks and acceptance criteria

This document turns the specification into a build plan and a testable definition of done.

---

## 1. Delivery strategy

Build the **ground truth first**, then interaction, then diff, then AI, then agents. Every phase ends with a demo on a real repository and a performance measurement. AI is deliberately late: it is a layer, and a layer built before the substrate is a liability.

```
Phase 0  Risk spikes            (4 weeks)
Phase 1  Index + map            (10 weeks)
Phase 2  Inspect + trace        (6 weeks)
Phase 3  Semantic diff          (6 weeks)
Phase 4  AI overlays            (6 weeks)
Phase 5  Agents + CLI + MCP     (4 weeks)
Phase 6  Hardening + release    (6 weeks)
                                 ─────────
                                 42 weeks (~10 months)
```

With a 5–6 person team and aggressive parallelization, 9 months is achievable. With 3 engineers, plan for 14–16 months. The six-language launch set (Rust, TypeScript, JavaScript, Python, Java, Go) is the main reason this is larger than a four-language MVP; Java/Gradle and Go interface modeling are not “add a grammar” work.

---

## 2. Team

| Role | FTE | Focus |
|---|---|---|
| Tech lead / architect | 1.0 | Protocol, engine/extension boundary, reviews, risk spikes |
| Rust engineer — semantics | 1.0 | Adapters, resolution, graph, incremental indexing |
| Rust engineer — JVM/Go semantics | 1.0 | Java/Gradle and Go module/interface adapters, enrichment |
| Rust engineer — layout/diff | 1.0 | Layout, scenes, diff matching, storage, performance |
| Frontend / webview engineer | 1.5–2.0 | Renderer, interaction, panels, accessibility |
| Product designer | 0.5 | Visual language, canvas UX, diff/AI panels, themes |
| QA / release engineer | 0.5–1.0 | Test harness, cross-platform, packaging, benchmarks |
| Writer / DevRel | 0.25 | Docs, onboarding, demo repos |

Minimum viable team: 5 engineers (including one JVM/Go specialist) + 0.5 design + 0.5 QA.

---

## 3. Phase 0 — Risk spikes (4 weeks)

**Goal:** prove the six hardest assumptions before committing to the architecture.

| Spike | Question | Exit criterion |
|---|---|---|
| S1: Parse + graph at scale | Can tree-sitter + resolution build a useful graph for 100k LOC in seconds? | ripgrep + a TS monorepo parsed; defs/refs/imports/calls extracted; index < 10 s per 100k LOC |
| S2: Sidecar + webview | Can a Rust process stream a scene to a webview and render 50k nodes? | 50k nodes / 150k edges at the `06 §15` frame target (16.6 ms p95); < 300 MB GPU |
| S3: Stable layout | Can positions persist and updates stay local? | Edit one function; ≥ 95% nodes keep positions; quantized layout hash deterministic |
| S4: Semantic precision | How much does LSP/SCIP improve edge correctness? | Measured precision/recall on a fixture; decision on provider strategy |
| S5: VS Code constraints | Do webview views/panels, terminal profiles, LM APIs work as assumed? | A throwaway extension opens a map, dispatches a terminal, calls `vscode.lm` |
| S6: JVM + Go semantics | Can we model Maven/Gradle modules, Java overloads/sealed types, Go packages/interfaces/embedding without a build? | A Java multi-module fixture and a Go module fixture produce correct node/edge sets; no build tool required |

**Demo:** a 10k-node map of ripgrep with hover, open-source, and a stable incremental update.

**Kill/pivot criteria:**

- If webview can only do ~10k nodes at 30 fps, move to a native canvas or reduce default scope to packages; do not proceed with 100k claims.
- If LSP batch enrichment is too slow/fragile, ship syntactic precision with explicit badges and make enrichment on-demand only.
- If tree-sitter resolution is too weak for a language, narrow the launch language set rather than fake wires.

---

## 4. Phase 1 — Index and map (10 weeks)

**Deliverables**

- Workspace discovery, ignore rules, package detection for Rust/TS/JS/Python/Java/Go.
- Tree-sitter adapters and universal graph; stable IDs; evidence ranges.
- Java adapter: Maven/Gradle modules, packages, records, sealed types, annotations, JPMS, JUnit.
- Go adapter: modules/workspaces, packages, structs/interfaces, embedding, method sets, build tags, tests.
- Import resolution; call/reference binding at `resolved`/`syntactic` precision.
- Incremental indexing pipeline and redb storage.
- Rust sidecar with JSON-RPC; extension activation, engine client, status bar.
- Architecture/Package/Module/Code LOD; deterministic multilevel layout; persisted positions.
- WebGL scene renderer: blocks, wires, labels, containers, minimap.
- Open source on double-click; breadcrumb; zoom/fit; basic selection.
- Index view with progress, errors, skipped files.

**Exit criteria**

- ripgrep, a TS monorepo, a Python service, a multi-module Maven/Gradle repo and a Go module all index cold in budget.
- Every displayed node maps to a source range; every wire has evidence.
- 4 LOD levels render; Architecture → Code preserves selection.
- Edit one file: incremental update < 250 ms; ≥ 95% positions unchanged.
- Quantized layout hash deterministic across two cold runs.
- 50k visible nodes pan/zoom at the target frame time in `06 §15`.
- Golden graph tests pass for all six languages.

**Risks addressed:** parsing, JVM/Go resolution, storage, layout determinism, renderer scale.

---

## 5. Phase 2 — Inspect and trace (6 weeks)

**Deliverables**

- Hover signature card with Explore/Callers/Dependencies/Pin.
- Selection, multi-select, marquee, focus mode, blast radius.
- Inspector panel; Scopes tree; search and quick switcher.
- Trace/Interaction view: source pane, callers/callees tree, part usage, filters, cycle controls, map sync.
- Isolate canvas; multiple canvas tabs; camera/selection history; spatial memory restore.
- Layers/filters popover; edge kind toggles; visibility/language filters.
- CodeLens; editor ↔ map synchronization; commands/menus/keybindings.
- Keyboard navigation and ARIA mirror; theme support.
- Minimap, zoom HUD, performance mode.

**Exit criteria**

- Trace callers count matches `executeReferenceProvider` on a fixture within tolerance (exact where LSP is available).
- “Parts used by each caller” is correct for a 20-case fixture (fields/args).
- Isolate/open/close restores the exact previous camera and selection.
- Keyboard-only journey passes.
- 50k-node scene remains interactive with Trace open.
- High-contrast screenshots pass.

**Demo:** navigate ripgrep from architecture to a function, trace its callers, isolate it, open source, return.

---

## 6. Phase 3 — Semantic diff (6 weeks)

**Deliverables**

- Snapshot builder for arbitrary tree SHAs; virtual FS; no working-tree mutation.
- Node/edge matching, rename/move detection, change classification.
- Git working-tree, commit, range and branch diffs.
- GitHub PR metadata, auth, base/head snapshots, PR canvas.
- Diff sidebar: scope tree, filters, stats, isolation, scope card.
- Map diff treatment: added/removed/modified/moved, edges, ghosts.
- Before/after panes with semantic ranges and hunk highlights.
- Agent session diff (snapshot + live) if Phase 5 is ready; otherwise defer to Phase 5.
- Diff performance and fixtures.

**Exit criteria**

- Diff corpus (add/remove/modify/move/rename/merge/root) passes.
- A 50-file commit is reviewable without a text diff; filters produce correct sets.
- PR flow works against a mocked API and a real public PR in manual testing.
- Diff compute for 1,000 files < 10 s p95.
- No working-tree mutation; no temp files in the repo.
- Removed nodes keep positions; map does not re-layout.

**Demo:** open a real PR, isolate public signature changes, read before/after, see blast radius.

---

## 7. Phase 4 — AI overlays (6 weeks)

**Deliverables**

- Provider abstraction: `vscode.lm`, Anthropic, OpenAI-compatible, Ollama, none.
- Consent UI, token/cost estimate, context-pack preview, redaction.
- Context pack builder with priority truncation.
- Explain overlay: schema, prompt, validation, storage, Read/Edit/Raw, citations, pins.
- Walkthrough overlay: groups/steps, player, path ribbon, isolate, direct step entry.
- Diff narrative: Story traces tab, changed-node citations, risk labels.
- Citation resolver and unanchored-claim UI.
- Overlay list view; staleness/refresh; export; cache.
- AI failure handling and offline behavior.

**Exit criteria**

- 100% of rendered citations resolve on the fixture corpus; injected invalid IDs are rejected.
- Schema validation + one repair pass; no partial overlay on failure.
- Explain overlay of a 200-node scope completes within the model’s budget and reads well (design review).
- Walkthrough of a real flow (e.g., ripgrep’s config path) plays correctly and can be entered at any step.
- AI disabled: every non-AI surface identical.
- Cloud consent enforced; Ollama works offline.
- No source in logs.

**Demo:** generate “How a pattern becomes a list of paths” on ripgrep, click citations, play a walkthrough, review a diff story.

---

## 8. Phase 5 — Agents, CLI and MCP (4 weeks)

**Deliverables**

- `tessera` CLI with index/status/query/node/neighbors/blast-radius/path/diff/context/overlay/export/doctor.
- Daemon socket + short-lived CLI fallback.
- MCP server: tools, resources, prompts; stdio and optional localhost HTTP with token.
- LM tools + `@tessera` chat participant.
- Terminal profiles, `agent-shell` wrapper, dispatch sheet, context packs, prompt insertion.
- Agent session snapshot + live diff + annotations.
- Config installers for Claude Code/Codex; docs.

**Exit criteria**

- An external agent completes a 5-step task using only MCP: find a symbol, list callers, get blast radius, write a walkthrough, validate it.
- CLI and MCP outputs agree for identical queries.
- Write tools are path-restricted; unsafe paths rejected.
- Terminal dispatch never auto-runs unless enabled.
- Live agent diff updates < 500 ms after save.
- Chat participant returns citations that open the map.

**Demo:** dispatch Claude Code/Codex on a selected package, watch the map review its edits, ask it to write a walkthrough.

---

## 9. Phase 6 — Hardening and release (6 weeks)

**Deliverables**

- Performance tuning to budgets; degradation ladder; benchmark CI.
- Accessibility audit and fixes; screen-reader pass; reduced motion.
- Remote SSH/WSL/container testing; multi-root; platform binaries.
- Codesigning/notarization; six platform VSIXs; universal fallback download.
- Marketplace listing, README, screenshots, demo GIF, changelog.
- Onboarding walkthrough; user docs; troubleshooting; doctor.
- Telemetry (opt-in) and privacy policy.
- Security review: CSP, path traversal, prompt injection, supply chain.
- Beta program and feedback triage.

**Exit criteria**

- All release gates in §06 pass.
- No P0/P1 bugs; P2 triaged.
- Install → first map < 3 minutes on a fresh laptop (including index).
- Uninstall leaves no repo changes; cache is removable.
- Crash-free sessions > 99.5% in beta.
- Docs cover every command/setting and the “derived vs AI” model.

---

## 10. Work breakdown and dependencies

```
Phase 0 ─┬─ S1 parse/graph ──────────────┐
         ├─ S2 render ───────────────────┤
         ├─ S3 layout ───────────────────┤
         └─ S4 precision ────────────────┤
                                         ▼
Phase 1 ── discovery ── adapters ── graph ── store ── layout ── renderer ── extension shell
                                         │
Phase 2 ── inspect ── search ── trace ── canvases ── editor sync ── a11y
                                         │
Phase 3 ── snapshots ── matching ── git ── PR ── diff UI ── before/after
                                         │
Phase 4 ── providers ── context ── explain ── walkthrough ── diff story ── validation
                                         │
Phase 5 ── CLI ── MCP ── terminal ── context packs ── live diff ── chat/LM tools
                                         │
Phase 6 ── perf ── a11y ── remote ── packaging ── docs ── security ── beta
```

Critical path: adapters → graph → layout → renderer → diff → AI. Parallel tracks: CLI/MCP can start once the graph queries are stable (late Phase 2); AI provider plumbing can start in Phase 3 with mock context.

---

## 11. Risks

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | Webview cannot hit 50k-node 60 fps | Medium | High | Phase 0 spike; WebGL instancing; LOD culling; Canvas2D fallback; scope caps |
| R2 | Semantic precision is too low without duplicating language servers | High | High | Tiered confidence; LSP/SCIP on demand; honest unresolved UI; narrow launch languages |
| R3 | Spawning language servers duplicates memory/CPU | Medium | Medium | Prefer SCIP/on-demand; reuse VS Code providers via commands where possible; strict budgets |
| R4 | Layout instability destroys spatial memory | Medium | High | Pinned positions; local relaxation; deterministic seed; explicit re-layout; tests |
| R5 | Rust binary distribution/AV false positives | Medium | Medium | Signed binaries, platform VSIX, checksums, notarization; fallback download; clear docs |
| R6 | Diff matching false positives (renames) | Medium | Medium | Score thresholds; user-overridable match decisions; fixture corpus; “moved” vs “renamed” labels |
| R7 | AI hallucinated citations | High | High | Closed vocabulary; validation; unanchored claims; never snap to nearest; fuzz tests |
| R8 | Prompt injection from repo content | High | Medium | Treat source as data; no tool execution from model; user-initiated writes; sanitization |
| R9 | GitHub API/rate limits/enterprise variants | Medium | Medium | Cache, ETag, backoff, local-ref fallback, configurable base URL |
| R10 | Remote/web constraints | Medium | Medium | workspace extension, platform binaries, explicit web unsupported |
| R11 | Scope creep (languages, collaboration, hosted) | High | High | v1 language set fixed; adapter interface; defer web/collab |
| R12 | Performance regression over time | Medium | High | Benchmark CI, budgets, perf reviews, degradation ladder |
| R13 | Marketplace review/branding/legal | Low | Medium | Original name/assets; clean-room; license audit; privacy policy |
| R14 | AI cost surprises | Medium | Medium | Token estimates, caps, local models, caching, consent |
| R15 | Data loss/corrupt cache | Low | High | Atomic writes, quarantine/rebuild, previous revision retained |

---

## 12. Acceptance criteria

Each item is a test that must pass before release. IDs map to the parity contract in the README.

### 12.1 Where each item is verified

A criterion without an automated home is **manual** and must be demonstrated at the milestone demo; it is never silently skipped.

| Group | Home | Kind |
|---|---|---|
| A1–A7, A11 | `fixtures/<lang>/**` golden node/edge sets, `scripts/golden.ts` | automated |
| A8–A10, A12 | golden evidence assertions + `packages/webview` e2e | automated |
| B1–B4, B6, B8, B9 | `crates/tess-layout` + `scripts/bench.ts`; `fixtures/` layout hashes | automated |
| B5, B7, B10 | `packages/webview` Playwright specs on the reference laptop | automated (B10 needs the benchmark machine) |
| C1–C10 | `packages/webview` Playwright specs with fixtures | automated |
| D1–D10 | `packages/extension` + `crates/tess-diff` integration tests | automated |
| E1–E10 | schema + citation fuzz tests, mocked providers | automated |
| F1–F8, G1–G10 | integration/e2e where a repo fixture exists | mixed; list the manual ones in the milestone demo notes |

Adding a criterion without a row here is a review finding.

### 12.2 Map and model

- [ ] A1. Open a Rust repo: crates, modules, files, structs, traits, enums, functions, methods, fields and variants appear with correct kinds.
- [ ] A2. Open a TS/JS repo: packages, files, classes, interfaces, types, functions, methods, properties, enums, JSX components appear.
- [ ] A3. Open a Python repo: packages, modules, classes, functions, methods, attributes, decorators, tests appear.
- [ ] A4. Open a multi-module Maven or Gradle repo: build modules, Java packages, files, classes, records, interfaces, annotations, enums, methods, constructors, fields and overloads appear; module-to-module dependencies show as edges.
- [ ] A5. Open a Go module/workspace: modules, packages, structs, interfaces, methods (value and pointer receivers), embedded fields, constants, generics and tests appear; `internal/` boundaries are flagged without hiding nodes.
- [ ] A6. Annotate fixtures: Java sealed types show `permits` edges; Go embedded types show `composes` edges; Go interface satisfaction shows `implements` only when the method set is covered.
- [ ] A7. A mixed repo shows language islands without false cross-language wires.
- [ ] A8. Every rendered node has a source range; clicking it opens the exact file/range.
- [ ] A9. Every rendered edge has evidence; “show evidence” opens the call/reference site.
- [ ] A10. Heuristic/unresolved edges are hidden by default and labeled when shown.
- [ ] A11. External packages appear as boundaries with versions; internals are not indexed.
- [ ] A12. No AI-authored node/edge can appear in the base graph.

### 12.3 Zoom, layout and spatial memory

- [ ] B1. Architecture/Package/Module/Code tabs switch LOD and preserve selection.
- [ ] B2. Continuous zoom interpolates between bands without flicker.
- [ ] B3. Containers visibly contain children; breadcrumb matches containment.
- [ ] B4. Cold layout is deterministic: same quantized hash, and cross-OS coordinates within `|Δ| ≤ 0.5` (`04 §14.1`).
- [ ] B5. Editing one function keeps ≥ 95% of positions exactly.
- [ ] B6. New files appear near neighbors, not at random.
- [ ] B7. Reopen workspace restores camera, canvases, filters, selection.
- [ ] B8. Branch switch keeps unchanged nodes in place.
- [ ] B9. Arrange map is undoable and animated (or instant with reduced motion).
- [ ] B10. 50k visible nodes pan/zoom at the target frame time in `06 §15` on the reference laptop.

### 12.4 Inspection and trace

- [ ] C1. Hover card shows name, kind, visibility, qualified name, signature; actions work.
- [ ] C2. Selecting a node lights up incident edges and dims unrelated nodes in focus mode.
- [ ] C3. Blast radius depth 1–5 matches the incoming closure.
- [ ] C4. Trace shows callers, callees, references, implementations, fields/types used, tests.
- [ ] C5. Each caller shows exactly which fields/arguments it uses.
- [ ] C6. Cycle controls step through multiple callers/call sites.
- [ ] C7. Order/filter/signature toggles behave as specified.
- [ ] C8. Trace selection syncs with the map and source pane.
- [ ] C9. Isolate creates a new canvas with boundary stubs; parent canvas unchanged.
- [ ] C10. Search finds symbols/files/packages with filters; `Enter` opens source.

### 12.5 Diff

- [ ] D1. Working-tree diff shows added/removed/modified/moved nodes and edges.
- [ ] D2. Commit and range diffs work; root commit handled.
- [ ] D3. Rename detection is correct on the fixture corpus; false positives are manually overridable.
- [ ] D4. Diff sidebar counts, filters (kind/access/collapse), search and isolation are correct.
- [ ] D5. Before/after panes show the semantic range with inline changes; “open full file” works.
- [ ] D6. PR diff resolves base/head, authenticates, uses merge-base, and opens without mutating the working tree.
- [ ] D7. Removed nodes remain as ghosts at their positions.
- [ ] D8. “With context” and “Exact” produce the specified scopes.
- [ ] D9. Diff compute < 10 s p95 for 1,000 files.
- [ ] D10. Agent session diff updates live and matches a cold diff.

### 12.6 AI overlays

- [ ] E1. Explain overlay renders sections and claims with working citations.
- [ ] E2. Every invalid citation is marked unanchored; no silent snapping.
- [ ] E3. Walkthrough plays, pauses, steps, isolates, and can be entered at any step.
- [ ] E4. Diff narrative groups by intent and cites changed nodes/hunks.
- [ ] E5. Read/Edit/Raw views work; edits are validated before saving.
- [ ] E6. Overlays store under `.tessera/` with model/revision metadata; staleness is shown.
- [ ] E7. AI disabled: all non-AI tests pass unchanged.
- [ ] E8. Consent is required for cloud; Ollama works offline.
- [ ] E9. Context pack truncation never exceeds the budget and follows priority.
- [ ] E10. No source or secrets in logs or the diagnostics bundle.

### 12.7 Agents, CLI and MCP

- [ ] F1. `tessera neighbors`/`blast-radius`/`query` match map data.
- [ ] F2. MCP tools/resources/prompts work with Claude Code and Codex.
- [ ] F3. Write tools are restricted to `.tessera/overlays`; traversal rejected.
- [ ] F4. Terminal dispatch opens with context and does not auto-run by default.
- [ ] F5. An agent can write a valid walkthrough using MCP tools alone.
- [ ] F6. Live agent diff appears within 500 ms of a save.
- [ ] F7. `@tessera` chat returns citations that open the map.
- [ ] F8. HTTP MCP requires a token and rejects non-local origins.

### 12.8 Platform and quality

- [ ] G1. Works on Windows/macOS/Linux, x64/arm64.
- [ ] G2. Remote SSH/WSL/container works with the remote engine.
- [ ] G3. Multi-root works.
- [ ] G4. Untrusted workspace does not parse.
- [ ] G5. Engine crash recovers without losing the UI.
- [ ] G6. Keyboard-only journey passes.
- [ ] G7. Screen reader mirror exposes visible map state.
- [ ] G8. Dark/light/high-contrast pass visual regression.
- [ ] G9. Cold index 1M LOC < 90 s p95.
- [ ] G10. Install-to-first-map < 3 minutes on a fresh laptop.

---

## 13. Definition of done for a feature

A feature ships only when:

1. The spec section is implemented and linked in the PR.
2. Unit + integration tests cover the happy path and at least one failure.
3. Performance is measured against its budget.
4. Keyboard and screen-reader behavior is verified.
5. Dark/light/high-contrast screenshots exist.
6. Error states are designed (empty, loading, failure, offline).
7. Telemetry (if any) is opt-in and documented.
8. User docs and a changelog entry exist.
9. No P0/P1 bug; no new security finding.
10. A demo on a real repo is recorded or linked.

---

## 14. Open decisions

These need an owner and a date before the phase that depends on them. Decisions already settled are not listed here; they are recorded in the ledger at `02 §10.1`.

| # | Decision | Options | Recommendation | Needed by |
|---|---|---|---|---|
| O7 | Web support | None vs WASM fallback | None in v1, architect for WASM | Phase 6 |
| O8 | Pricing/licensing | Open source vs commercial | License is MIT; a paid tier is a product decision, not build-blocking | Launch |
| O9 | Branding | Original name/visual identity | Must be original; legal review | Phase 6 |
| O10 | Next languages beyond v1 | C#, C++, Kotlin, Swift, Ruby, PHP | C# then Kotlin (demand + SCIP support) | Post-v1 |
| O11 | Agent integration | CLI-only vs provider SDKs | CLI/MCP first; SDKs optional | Phase 5 |

---

## 15. Post-v1 roadmap (not commitments)

- **v1.1:** Saved canvases; manual layout tools; timeline scrubber; diff comments; “follow agent” camera; C# adapter; architecture rules (“no cycles,” “no cross-package imports”).
- **v1.2:** WebAssembly engine for `vscode.dev`; hosted SCIP ingestion; cross-language FFI edges; plugin API for custom adapters.
- **v1.3:** Team-shared overlays and canvases; PR review comments from the map; CI integration (`tessera diff --fail-on` rules); architecture rules (“no cycles,” “no cross-package imports”).
- **v2:** Runtime traces overlaid on the map; database schema visualization; deployment topology; collaborative cursors.

---

## 16. What “exactly everything etchpad does” means in practice

Etchpad is a standalone spatial ADE. This spec reproduces its user-visible capabilities inside VS Code, with three honest constraints:

1. **The host is VS Code.** We cannot replace its chrome or make the map the only editor. We open it as a webview view/panel beside real editors, which is arguably better for the “map is secondary to code” principle.
2. **The map is a projection.** Etchpad’s Rust app can own its render loop and window. We own a webview and must respect its sandbox, CSP, memory and frame budgets. The LOD/scene architecture is designed around that.
3. **AI is optional and provider-neutral.** Etchpad dispatches Claude Code/Codex from a built-in terminal. We do the same through VS Code terminals, plus `vscode.lm`, plus MCP, so the workflow survives whichever agent the user prefers.

Everything else — derived graph, real wires, semantic zoom, stable spatial memory, inspection, trace, isolate, diff overlays, explain, walkthrough, agent dispatch, multi-language — is in scope and specified above.

If the goal is a **feature-for-feature clone for learning or internal use**, this spec is sufficient to build it. If the goal is a **commercial product**, add legal review for branding/patents, a privacy policy, a support model, and a pricing decision; those are outside the engineering spec.
