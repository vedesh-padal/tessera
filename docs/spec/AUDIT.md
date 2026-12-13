# Tessera build spec — audit

**Task:** TASK-001 · **Date:** 2026-12-13 · **Reviewer:** lead engineer (agent)
**Scope:** all of `docs/spec/` plus `README.md`, `AGENTS.md`, `STATE.md`, `TASKS.md`.
**Method:** read every document end to end, in order, as a code review. Each claim below was
verified against the file at the cited line; nothing is quoted from memory.
**Mode:** read-only. This file is the only artifact of the task.

---

## Changelog — TASK-002

Every item ends as **applied**, **rejected** (with a reason) or **converted** (to a build task). Statuses are updated in the batch commit that changes them.

| Item | Status | Where | One-line change |
|---|---|---|---|
| C1 | applied | 04 §6.2, 01 §5, 09 §5.3 | 04 §6.2 is the only LOD table (thresholds + anchors 0.12/0.40/1.00/1.60); 01 and 09 keep band names only; Module anchor 0.8 → 1.0 |
| C2 | applied | 05 §6, 06 §11, 08 §D, H.4 | `graph/delta` keeps ID arrays; diff counts renamed `*Count`; `GraphDelta` typed |
| C3 | applied | 03 §3.3, 09 §4.2 | `aggregate` removed from `Confidence` and from the edge-kind table; aggregates are a render layer (`AggregateEdge`) |
| C4 | applied | 05 §7, 01 §9.5, 06 §4.6 | Before/after panes are `tessera-diff:` virtual documents in the built-in diff editor; no webview DOM, no postMessage scroll sync |
| C5 | applied | 01 §4.1, §4.7, 09 §5.9 | Minimap bottom-right, zoom HUD bottom-left; `Fit` in the top bar; both documents agree |
| C6 | applied | 09 §3.5, §6.3, 01 §4.8 | 09 §3.5 is the only motion table; camera 200 ms, hover card 250 ms; 01 references it |
| C7 | applied | 01 §4.1–§4.3, §4.6; 09 §5.9, §6.1 | One 40 px chrome row: tabs left, LOD centre, tools right; breadcrumb is a row under it |
| C8 | applied | 09 §3.2, §3.5, §10, §3 | Tokens renamed `--tessera-*` / `tessera*`; prefix lint rule; `09:3` now names etchpad |
| C9 | applied | 02 §7, 10 §4, TASKS.md | `crates/tess-daemon` (binary `tessera-engine`); `packages/design` replaces `packages/ui` |
| C10 | applied | 02 §6.3, §10, 07 §14 O4, 04 §8.1 | PixiJS major pinned once (v8) in 02 §6.3; ADR-005 and O4 no longer carry a version |
| C11 | applied | 02 §10, §10.1, 07 §14 | Settled rows (O1–O6, O12) are gone from the open list; the ledger records what settled them and where |
| C12 | applied | 03 §3.3, 09 §4.2 | One tier encoding: exact 1.5, resolved 1.0, syntactic dashed 8/3, heuristic dotted 60% |
| C13 | applied | 02 §4.1, 06 §1 | `onStartupFinished` claim deleted; `workspaceContains` is the activation path and the reason is stated |
| C14 | applied | 02 §5.2, 06 §10.1 | `files/changed` takes `FileChange[]`; the data flow calls the same method |
| C15 | applied | 06 §10.1, 02 §5.3, 08 §H.2 | `SceneRequest` defined with `CameraState` (incl. `dpr`); callers and example updated |
| C16 | applied | 05 §12, §12.1, §19, 08 §E | `none` added to the provider union; `custom` removed; no-provider failure row |
| C17 | applied | 04 §4.2, §14.1, 07 §3 S3, §12.2 B4 | Hash is over 1-unit-quantized positions; the hash is exact and the coordinates carry the `|Δ| ≤ 0.5` tolerance |
| C18 | applied | 07 §3 | Phase 0 heading is 4 weeks, so the existing 42-week total is correct without re-basing |
| C19 | applied | 03 §2.1, §3.1, 09 §4.1, §5.2, §10 | `NodeKind`/`EdgeKind` literal unions; design map exhaustive, `field` not `property`, `union`/`macro`/`decorator` added |
| C20 | applied | `docs/spec/INDEX.md`, `scripts/gen-index.mjs`, `.github/workflows/docs.yml` | INDEX.md is generated from headings; CI fails when it is stale |
| G1 | applied | 06 §10.2 (new), 03 §9.4, 02 §3.1/§3.3, 04 §11.3 | `tessera/webview` channel: two versioned unions, one per direction, no source bodies, 16 MB cap |
| G2 | applied | 03 §9.4 (new), 06 §10.1, 08 preface, §H | Every wire type has one definition and a lookup table; 06 and 08 point at it instead of restating |
| G3 | applied | 06 §8.1 (new), §12, 05 §22/§23.1/§24, 08 §F, `docs/adr/0004` | Unix socket / named pipe with a short hashed path, `0600` + token, `-32009`/`-32010` |
| G4 | applied | 02 §8.1 (new), 06 §7.1 | `StoreMeta` with `schemaVersion`; forward-only migrations, quarantine on a newer schema, rebuild is always safe |
| G5 | applied | 02 §4.4 | Coordination file deleted; the second window is read-only and re-indexes in memory |
| G6 | applied | 06 §7.4 (new) | Three persistence owners with `apiVersion` on the two committed files; positions stay in redb |
| G7 | applied | 06 §12.1 (new), 01 §16, 09 §5.10 | One code→copy→action table for every surfaced error; webview and CLI reuse it |
| G8 | applied | 06 §18 (opening), §7.1, §18 table; 02 §3.1; 04 §12.3; 08 §E; 01 §1.3 | Zero telemetry in v1: the setting, the queue row and the counters are gone; local diagnostics only |
| G9 | applied | 06 §2.10 (new), 09 §2.3, 02 §3.1/§7 | English-only UI, all strings externalised from day one; engine emits codes, not prose |
| G10 | applied | 03 §2.1, 01 §4.4, 08 §E, 09 §4.1/§10 | `test` removed from `NodeKind`; it is a flag on a callable, and the design map no longer carries a fake kind |
| R1 | converted | `TASKS.md` TASK-018 | Renderer scale spike (was a risk, not a spec edit) |
| R2 | converted | `TASKS.md` TASK-017, TASK-020 | Precision-at-scale and LSP/SCIP spikes |
| R3 | converted | `TASKS.md` TASK-019 | Cross-OS layout determinism spike |
| R4 | converted | `TASKS.md` TASK-022 | Java/Go without build tools spike |
| R5 | converted | `TASKS.md` TASK-019 | Incremental-layout stability spike |
| I1 | applied | 03 §9.4, 06 §10.1, 08 §H | Type index is the single artifact; `08 §H` marked as fixture-only |
| I2 | applied | 04 §12.1, 07 §12.3, 04 §14.5, 07 §3 S2 | One numeric home per family; the 55 fps outlier is gone, targets point at 06 §15 |
| I3 | applied | 02 §10, §10.1 | Decisions ledger plus a rule that a settled decision cannot reappear as open |
| I4 | applied | `scripts/gen-index.mjs`, `.github/workflows/docs.yml`, INDEX.md | Generator + `--check` in CI; the index cannot go stale silently |
| I5 | applied | 09 §10, `TASKS.md` TASK-023 | Token parity + `nodeKindStyle` exhaustiveness + prefix lint are a task with failing fixtures |
| I6 | applied | 06 §10, 02 §5.2–§5.3 | `namespace/verb` stated once; `engine.filesChanged` / `layout.scene` replaced by the slash names |
| I7 | applied | 06 §11 | `GraphDelta` is typed in the protocol document; `08 §H.4` is only a fixture |
| I8 | applied | 06 §13 | 2,000-change batch cap, sorted, deduped; overflow switches to `index/start` mode `changed` |
| I9 | applied | 02 §6.3, §10, 07 §14, 04 §8.1 | The package + major appear once; every other mention is a reference |
| I10 | applied | 08 §E, 03 §1.2 | `tessera.indexDependencies` deleted; v1 states that dependency internals are never indexed |
| I11 | applied | 10 §10.1 (new), 03 §2.1 | Six-step checklist for adding a kind: model, design, visibility, adapter, fixture, index |
| I12 | applied | 07 §12.1 (new) | Every acceptance group names its test home; anything without one is explicitly manual |
| I13 | applied | 06 §15, 01 §3.3 | One composed first-run budget: 500 ms status, 4 s warm, 95 s cold at 1M LOC |

---

## How to read this

| Rank | Meaning |
|---|---|
| **P0** | Blocks the build. Two implementers would produce incompatible code today, or a required contract does not exist. Fix before scaffolding. |
| **P1** | Blocks a phase. It will not stop M1, but it will force rework in the phase that depends on it (layout, diff, AI, release). |
| **P2** | Hygiene. Wrong cross-reference, stale number, wording that invites duplicate implementations. |

Item IDs are stable (`C`ontradiction, `G`ap, `R`isk, `I`mprovement) so TASK-002 can reference them.

### Summary

| Section | P0 | P1 | P2 | Total |
|---|---|---|---|---|
| 1. Contradictions | 1 | 17 | 2 | 20 |
| 2. Gaps | 2 | 4 | 4 | 10 |
| 3. Risks | — | 5 | — | 5 |
| 4. Improvements | — | 5 | 8 | 13 |

The spec is unusually strong on intent, invariants and failure behavior. Its weaknesses are
concentrated in one place: **the contract layer between the three processes** (engine ↔ extension ↔
webview) and in **numeric constants duplicated across documents**. Those are exactly the places
where a doc-only spec rots silently, because nothing compiles.

---

# 1. Contradictions

### C1 — LOD band boundaries and anchor scales disagree in three documents · **P0**

> `docs/spec/01-product-and-ux.md:276-279` — Architecture `0.05–0.25`, Package `0.25–0.55`,
> Module `0.55–1.1`, Code `1.1–3.0`.
> `docs/spec/01-product-and-ux.md:283` — "Clicking a tab animates to the band's anchor scale
> (Architecture 0.12, Package 0.4, Module 0.8, Code 1.6)".
> `docs/spec/04-layout-and-rendering.md:315-320` — `zoom < 0.25`, `0.25 <= zoom < 0.55`,
> `0.55 <= zoom < 1.10`, `zoom >= 1.10`.
> `docs/spec/04-layout-and-rendering.md:43` — "`zoom = 1` is the Module anchor; Architecture anchor
> ≈ 0.12; Package ≈ 0.4; Code ≈ 1.6."
> `docs/spec/09-design-system.md:349,357,365,371` — Architecture "zoom ≈ 0.08–0.35", Package
> "≈ 0.3–0.75", Module "≈ 0.7–1.6", Code "≥ 1.6".

Three problems in one: (a) 01 says the Module anchor is 0.8, 04 says 1.0; (b) 09's band numbers are
different and **overlap** — 0.30–0.35 is simultaneously Architecture and Package, 0.70–0.75 is
Package and Module, 1.6 is Module and Code; (c) 01/04 agree on thresholds but 09 does not.

**Why it blocks:** the band decides what the engine puts in `GraphScene.level`
(`docs/spec/03-semantic-model.md:866`) and what the webview draws. If 09 is implemented literally,
at zoom 0.72 a node would be drawn as both a file chip and a member chip. The tab anchors are also
the animation targets for `Ctrl/Cmd+1..4`, so keyboard navigation lands in different bands depending
on which document was read.

**Resolution:** make `04 §6.2` the only numeric table (0.25 / 0.55 / 1.10, hysteresis 0.02), set the
Module anchor to 1.0 everywhere, and rewrite `09 §5.3` to use band names with no numbers, pointing
at 04. Correct `01:283` (0.8 → 1.0) and mark `01:276-279` as derived from `04 §6.2`.

---

### C2 — `graph/delta` has two incompatible shapes, and one name is used for two types · **P1**

> `docs/spec/06-vscode-protocol-nfr.md:471` — `graph/delta` payload is
> `{baseRevision, revision, nodesAdded, nodesRemoved, nodesChanged, edgesAdded, edgesRemoved, changedFiles}`.
> `docs/spec/08-appendix.md:472-475` — `"nodesAdded": ["n_new_helper"]`, `"edgesAdded": ["e_choose_helper"]`.
> `docs/spec/05-diff-ai-agents.md:168,172` — `nodesAdded: number`, `edgesAdded: number` (inside
> `GraphDiff.stats`).
> `docs/spec/08-appendix.md:198,202` — `"nodesAdded": 2`, `"edgesAdded": 3` (diff stats).
> `docs/spec/06-vscode-protocol-nfr.md:477` — "`graph/delta` carries IDs and summaries only".

The prose resolves the delta shape (IDs), but the identifier `nodesAdded` is a **number** in the
diff payload and an **array** in the delta. In TypeScript codegen these become two exported names
with the same base name in adjacent namespaces; in a hand-written webview they become a silent
`.length` bug (`nodesAdded` used as count on an array is `undefined`).

**Resolution:** keep `graph/delta` as ID arrays and rename the stat fields to `nodesAddedCount` /
`edgesAddedCount` (or nest them under `stats`, as `GraphDiff` already does). Add both shapes to the
type index proposed in G2.

---

### C3 — `aggregate` is both a confidence tier and a boolean flag, and both are "never stored" · **P1**

> `docs/spec/03-semantic-model.md:208` — `aggregate: boolean;` (a field on every `CodeEdge`).
> `docs/spec/03-semantic-model.md:236` — `| aggregate | Derived roll-up of base edges | Layout/LOD | Ribbon with count |` (a value of `confidence`).
> `docs/spec/03-semantic-model.md:44` — "**Aggregates are derived, never stored as facts.**"
> `docs/spec/03-semantic-model.md:970` — "9. Aggregate edges are never persisted as base facts."
> `docs/spec/09-design-system.md:254` — "`aggregate` | bundled ribbon | 2–6 px" (listed as an edge *kind*).

So an aggregate edge is simultaneously (a) a `CodeEdge` with `aggregate: true`, (b) a `Confidence`
value, and (c) a member of the rendered edge-kind table — while being forbidden from storage.

**Why it matters:** `Confidence` is used in `SceneEdge.confidence`
(`docs/spec/03-semantic-model.md:896`) and in `ContextEdge`
(`docs/spec/05-diff-ai-agents.md:352`). A union that includes `aggregate` forces every consumer to
handle a tier that cannot carry evidence — which contradicts invariant 3
(`docs/spec/03-semantic-model.md:964`), where the exemption is the *flag*, not the tier.

**Resolution:** remove `aggregate` from `Confidence` (keep four tiers). Keep `aggregate: boolean` on
`CodeEdge`, add `AggregateEdge` as its own type (see G2), and change `09 §4.2` to say the ribbon is
a render layer over aggregates, not an edge kind.

---

### C4 — Before/after panes are specified as virtual documents, webview DOM, and "either" · **P1**

> `docs/spec/05-diff-ai-agents.md:226` — "The before/after panes use `TextDocumentContentProvider`
> with a read-only scheme; no temp files on disk."
> `docs/spec/05-diff-ai-agents.md:227` — "…the panes are webview DOM, not VS Code editors, so they
> can share the map's selection."
> `docs/spec/01-product-and-ux.md:561` — "The diff panes are read-only webviews **or** VS Code
> virtual documents."
> `docs/spec/06-vscode-protocol-nfr.md:289` — "`TextDocumentContentProvider` serves content from the
> engine; documents are read-only."

`TextDocumentContentProvider` produces documents that VS Code opens **in editors**. It cannot serve
webview DOM. Line 226 and line 227 are mutually exclusive in the same bullet list.

**Why it matters:** this decides the scroll-sync mechanism (`postMessage` only works for webviews),
the "Open normal diff" affordance, the accessibility story (editors get the editor's a11y for free;
webview panes need the ARIA work in `01 §13`), and the diff color source (`09:274` says
`diffEditor` tokens, `01:753` says Git decoration colors).

**Resolution:** pick virtual documents in the built-in diff editor for v1 (it reuses VS Code's diff
rendering, a11y and `diffEditor` tokens, and matches `06:289`). Delete the "webview DOM" sentence
and the "or" in `01:561`; keep the in-map ghost overlay as the only webview-side diff surface.

---

### C5 — Minimap and zoom HUD swap corners between 01 and 09 · **P1**

> `docs/spec/01-product-and-ux.md:256-257` — "Bottom-right: zoom percentage, `Fit`, and a minimap
> toggle." … "Minimap (bottom-left) shows the whole canvas at 1:20".
> `docs/spec/09-design-system.md:432-433` — "**Minimap** bottom-right, 160×110 px" … "**Zoom HUD**
> bottom-left".
> `docs/spec/01-product-and-ux.md:132` — the ASCII anatomy also draws `[minimap]` bottom-left and
> `[zoom 100%]` bottom-right.

The two documents are exact mirrors of each other. Both cannot be built.

**Resolution:** adopt 09 (design is the source of truth for chrome placement), fix `01:132,256-257`.
Also decide whether "Fit" lives in the HUD or the top bar — `01:256` puts it in the HUD, `09:457`
puts it in the top bar, and `09:433` omits it from the HUD.

---

### C6 — Hover delay and motion durations disagree · **P1**

> `docs/spec/01-product-and-ux.md:219` — "signature card after 250 ms"; `01:304` — "After 250 ms
> over a block…".
> `docs/spec/09-design-system.md:469` — "appears after 350 ms hover".
> `docs/spec/01-product-and-ux.md:266` — "180–240 ms ease-out for camera, 120 ms for hover".
> `docs/spec/09-design-system.md:199-202` — hover/press 90 ms, camera pan/zoom 260 ms.

The camera value in 09 (260) is outside 01's range (180–240); hover feedback is 120 vs 90; the card
delay is 250 vs 350. The reduced-motion behavior agrees, so this is purely duplicated constants.

**Resolution:** make `09 §3.5` the only numeric motion table and have `01 §4.8` reference it. Pick
hover card 250 ms (it is asserted twice in 01) and camera 200 ms.

---

### C7 — Canvas tabs are inside the top bar in 09 and below it in 01 · **P1**

> `docs/spec/01-product-and-ux.md:153` — "Tabs appear under the top bar."
> `docs/spec/01-product-and-ux.md:140-148` — top bar left→right: Back/Forward, level tabs, zoom,
> fit, sidebar toggle, help.
> `docs/spec/09-design-system.md:452-458` — "Left: canvas tabs … Center: segmented LOD control …
> Right: search, layers, fit, zoom out/in, help, more".

This is not cosmetic: it changes the top bar height budget (`09:454` says 40 px), the number of
horizontal rows the webview must reserve, and where the breadcrumb sits (01 draws it inside the
canvas, 09 puts it under the top bar). 01's own ASCII (`01:116-135`) reserves **two** rows above the
canvas; 09 describes **one**.

**Resolution:** adopt 09's single-row top bar (canvas tabs left, LOD center, tools right). Update
`01 §4.1-§4.3`, and note the 320 px behavior from `09:569` in 01.

---

### C8 — Design tokens carry the inspiration product's prefix, and 09 self-references the wrong brand · **P1**

> `docs/spec/09-design-system.md:106-134` — 62 occurrences of `--ep-bg`, `--ep-fg`, `--ep-accent`,
> `--ep-border`, `--ep-radius-*`, `--ep-ease*`, `--ep-shadow-*`.
> `docs/spec/09-design-system.md:3` — "It is original work: do not copy **tessera's** logo, palette,
> icons, screenshots or copy."
> `CREDITS.md:15-16` — we do not use "etchpad's name, logo, wordmark, icons, or other brand assets"
> or their "visual design".

`--ep-*` reads as the inspiration product's namespace, and line 3 tells the reader not to copy
**our own** logo — both are leftovers from the source document. `09:101` and `09:612-614` then
commit those names to `packages/design/tokens.css`, so the prefix propagates into code and into
exported images.

**Why it matters:** the repo has an explicit clean-room/attribution policy (`CREDITS.md:5`,
`docs/spec/README.md:7`). A token prefix that abbreviates another product is a review finding in any
marketplace/legal pass, and renaming it after code exists touches every CSS file, every WebGL
uniform name and every visual-regression baseline.

**Resolution:** rename to `--tessera-*` (CSS) and `tessera*` (TS) in `09 §3.2/§3.4/§10`, add a lint
rule that rejects any `--ep-` token, and change `09:3` to "do not copy etchpad's logo…".

---

### C9 — Crate and package names disagree across 02, 09, 10 and TASKS · **P1**

> `docs/spec/02-architecture.md:123` — `| tess-daemon | Long-lived stdio server used by the extension |`
> `docs/spec/02-architecture.md:382` — `│   ├── tess-daemon/`.
> `docs/spec/10-agent-build-playbook.md:110` — `│   ├── tess-engine/              # binary: JSON-RPC server`.
> `TASKS.md:40` — `Scope: crates/tess-protocol/**, crates/tess-engine/**`.
> `docs/spec/02-architecture.md:390` — `│   ├── ui/                      # shared components, tokens`.
> `docs/spec/09-design-system.md:612-614` — `packages/design/tokens.json|css|ts`.
> `docs/spec/10-agent-build-playbook.md:385` — `packages/webview/**`, `packages/design/**`.
> `TASKS.md:34` — "create the pnpm workspace with … `packages/design`".

Two names for the engine crate, two names for the token package. TASK-003 is the very next task and
its scope text already uses the names that `02 §7` does not.

**Resolution:** fix `02 §7` to `crates/tess-daemon` (crate) producing a `tessera-engine` binary, and
`packages/design` (replacing `ui`). Then TASK-003 can scaffold without interpretation.

---

### C10 — PixiJS major version is v8 in the stack table and v1 in the ADR · **P1**

> `docs/spec/02-architecture.md:333` — "WebGL2 via PixiJS **v8**".
> `docs/spec/02-architecture.md:487` — `ADR-005 | … | Accepted (PixiJS **v1**)`.
> `docs/spec/07-roadmap-and-acceptance.md:399` — `O4 | Renderer | … | PixiJS **v1**, interface allows swap`.
> `docs/spec/README.md:80` — "WebGL2 canvas in a sandboxed webview" (no version).

`v1` and `v8` are different APIs (v8 is the WebGPU-capable rewrite). One of them will be installed.

**Resolution:** pin the major in `02 §6.3` **and** the ADR, and delete the version from O4 (see C11).
Recommend whichever major `02:333` names (v8), so the ADR stops contradicting the stack table.

---

### C11 — "Open decisions" are already decided, and the ADR table says so · **P1**

> `docs/spec/07-roadmap-and-acceptance.md:396-401` — O1 layout, O2 precision, O3 distribution,
> O4 renderer, O5 overlay storage, O6 AI default are all listed as open with a recommendation.
> `docs/spec/02-architecture.md:487` — ADR-005 renderer **Accepted**.
> `docs/spec/02-architecture.md:315` — storage chosen: `redb`.
> `docs/spec/06-vscode-protocol-nfr.md:358` — overlays live in workspace `.tessera/`.
> `docs/spec/01-product-and-ux.md:844` — `tessera.ai.provider` default `"vscode-lm"`.
> `docs/spec/02-architecture.md:150-152` — distribution: bundled → configured → downloaded.
> `docs/spec/02-architecture.md:175` — multi-window behavior fully specified, while `07:407` lists
> it as O12 open.

Seven of twelve "open decisions" are already settled elsewhere, one of them by an **accepted ADR**.
An implementer reading only 07 would "decide" again, possibly differently.

**Resolution:** delete decided rows from `07 §14` and replace them with links to the ADR/section that
settled them ("O1 — decided: 04 §4, ADR-006"). Keep only genuinely open items (O7–O11, O13+).

---

### C12 — Wire style for confidence tiers disagrees · **P1**

> `docs/spec/03-semantic-model.md:232-235` — `exact` → "Solid wire; no badge"; `resolved` → "Solid
> wire; no badge"; `syntactic` → "Solid wire; 'syntactic' badge".
> `docs/spec/09-design-system.md:254-256` — "`syntactic` dashed 8/3; `heuristic` dotted + 60% alpha";
> "`resolved` solid slightly thinner".

If 03 is implemented, a syntactic edge looks identical to an exact one (badge only on hover);
if 09 is implemented, syntactic edges are visibly dashed. This changes the product's central promise
("every wire is real") — an exact-looking wire that is only syntactic is a trust bug.

**Resolution:** adopt 09's tier encoding (exact solid 1.5, resolved solid 1.0, syntactic dashed 8/3,
heuristic dotted) and update the UI column in `03 §3.3` to point at `09 §4.2`.

---

### C13 — Auto-index requires an activation event the manifest does not declare · **P1**

> `docs/spec/02-architecture.md:146` — "activates … on `onStartupFinished` if `indexOnOpen` and a
> supported language is present."
> `docs/spec/06-vscode-protocol-nfr.md:26-38` — `activationEvents` lists `onView:*`,
> `onCommand:*` and `workspaceContains:*`; **no** `onStartupFinished`.
> `docs/spec/01-product-and-ux.md:829` — `tessera.indexOnOpen` defaults to `true`.

With this manifest, a trusted workspace with a `Cargo.toml` and no map view open will never activate,
so it will never auto-index — the exact opposite of the promised first-run behavior ("index while you
read the code").

**Resolution:** add `"onStartupFinished"` to `06 §1`, or delete the `onStartupFinished` claim from
`02 §4.1` and redefine `indexOnOpen` as "index when the map is first shown". The former matches the
UX intent in `01 §3.3`.

---

### C14 — `files/changed` params are `FileChange[]` in the protocol and `{paths, contentHashes}` in the data flow · **P1**

> `docs/spec/06-vscode-protocol-nfr.md:436` — `| files/changed | {changes: FileChange[]} | …`.
> `docs/spec/02-architecture.md:220` — `→ engine.filesChanged({paths, contentHashes})`.
> `docs/spec/02-architecture.md:218-222` — the save flow never mentions a change kind (rename/delete).

`FileChange` is itself undefined (see G2), and the two call shapes carry different information:
the data flow has content hashes but no change kind; the protocol has a list of typed changes but the
data flow's hash-based invalidation is not represented.

**Resolution:** define `FileChange = {path, kind: "created"|"changed"|"deleted"|"renamed", oldPath?, contentHash?}`
in the type index, and make `02 §5.2` call `files/changed` with that array.

---

### C15 — `layout/scene` request has two shapes, and neither matches `CameraState` · **P1**

> `docs/spec/02-architecture.md:238` — `→ engine.layout.scene({canvasId, viewport, zoom, filters})`.
> `docs/spec/08-appendix.md:440-448` — `{canvasId, level, camera, filters, margin}`.
> `docs/spec/04-layout-and-rendering.md:33-39` — `CameraState { x, y, zoom, viewport{width,height}, dpr }`.
> `docs/spec/03-semantic-model.md:867` — `GraphScene.camera: CameraState`.

The appendix camera object omits `dpr` (required by `CameraState`), and 02 sends `viewport`+`zoom`
without `x`/`y`, which cannot locate a viewport. The method is also written `layout.scene` in 02 and
`layout/scene` in 06 — see I6.

**Resolution:** define `SceneRequest {canvasId, level?, camera: CameraState, filters, margin?}` once,
use it in 02, 06 and 08, and include `dpr` in the H.2 example.

---

### C16 — `tessera.ai.provider` accepts `none`, the provider union does not · **P2**

> `docs/spec/08-appendix.md:306` — "`vscode-lm`/`anthropic`/`openai`/`ollama`/**`none`**".
> `docs/spec/05-diff-ai-agents.md:294` — `id: "vscode-lm" | "anthropic" | "openai" | "ollama" | "custom";`.
> `docs/spec/01-product-and-ux.md:844` — default `"vscode-lm"`.

`none` and `custom` are both outside the settings enum, in opposite directions. What does `none` do
to the Explain button, cached overlays and the `ai.consent` setting?

**Resolution:** add `none` to the provider union with defined behavior (buttons disabled, cached
overlays readable — mirroring `09:443` "AI unavailable"), and either add `custom` to the settings
enum or remove it from the union.

---

### C17 — The cross-platform layout acceptance test is self-contradictory · **P1**

> `docs/spec/04-layout-and-rendering.md:663` — "Same repo + settings → **identical layout hash** on
> Linux, macOS, Windows (within 0.5-unit tolerance…)".
> `docs/spec/04-layout-and-rendering.md:130` — "A layout hash is stored with the revision; CI asserts
> it matches the golden fixture."
> `docs/spec/07-roadmap-and-acceptance.md:52` — "layout hash deterministic".

A hash is exact by definition; "within 0.5 units" is a distance, not a hash comparison. As written,
the test has no pass condition: two hashes either match or they do not.

**Resolution:** split it into two assertions: (a) per-coordinate `|Δ| ≤ 0.5` across OSes, and
(b) the hash is computed over positions quantized to 1 unit, so "identical hash" is meaningful.
State that the hash is a **quantized** hash in `04 §4.2` and `07 §12.3`.

---

### C18 — Phase 0 is 4 weeks in the estimate table and 3 weeks in its own section · **P2**

> `docs/spec/07-roadmap-and-acceptance.md:12` — "Phase 0  Risk spikes            (4 weeks)".
> `docs/spec/07-roadmap-and-acceptance.md:44` — "## 3. Phase 0 — Risk spikes (3 weeks)".
> `docs/spec/07-roadmap-and-acceptance.md:20` — total "42 weeks".

The phase durations in the table sum to 42; with Phase 0 at 3 the sum is 41. So either the total or
one of the two Phase 0 numbers is wrong.

**Resolution:** 3 weeks (six spikes with hard exit criteria is already tight) and total 41 weeks;
adjust `07:20` and any downstream "≈10 months" prose.

---

### C19 — `NodeKind` / `EdgeKind` exist only as prose tables, and the design map is not exhaustive · **P1**

> `docs/spec/03-semantic-model.md:111` — `kind: NodeKind;` (no definition of `NodeKind` anywhere).
> `docs/spec/03-semantic-model.md:201` — `kind: EdgeKind;` (same).
> `docs/spec/09-design-system.md:617` — `export const nodeKindStyle: Record<NodeKind, KindStyle> = {`
> with 9 keys and `// …`.
> `docs/spec/09-design-system.md:230` — the kind table lists **`property`**, which is not a node kind
> (`docs/spec/03-semantic-model.md:73` calls it `field`), and omits `union`, `macro`, `decorator`.

A `Record<NodeKind, KindStyle>` must be exhaustive or it will not compile; as written it is a
compile error with a TODO. The kind table also assigns colors to a non-existent kind while leaving
three real kinds colorless, so "every kind has a hue, glyph and border" has no definition for them.

**Resolution:** add the two literal unions to `03 §2.1` and `03 §3.1` (24 node kinds, 22 edge kinds), make
`09 §4.1` a projection of the model table (`field` not `property`, add `union`/`macro`/`decorator`),
and change the sample to `Partial<Record<…>>` or complete it.

---

### C20 — `INDEX.md` misdirects for 03, 04, 05, 07 and misses 01 §15 · **P1**

Verified against the real headings in each document:

| INDEX row | Says | Actual |
|---|---|---|
| `docs/spec/INDEX.md:19` | "Theming, accessibility, commands, settings — 01 §12–§14" | settings are `01 §15` |
| `docs/spec/INDEX.md:62` | "Scene payload — 04 §6" | scene payload is `03 §9.2`; `04 §6` is LOD |
| `docs/spec/INDEX.md:58-61` | "Layout requirements — 04 §2", then §3/§4/§5 | requirements are `04 §1`; layout is `04 §4`, stability `04 §5`, LOD `04 §6` — three consecutive rows off by one, the first off in the other direction |
| `docs/spec/INDEX.md:66` | "Camera — 04 §10" | `04 §10` is overlays; **camera has no section in 04** (it is `04 §2` + `01 §4.2`), and `04 §10` overlays has no row at all |
| `docs/spec/INDEX.md:76-88` | matching §3, payload §4, UI §5, provider §6, explain §7, walkthrough §8, narrative §9, citation §10, prompts §11, CLI §12, MCP §13, terminal §14, security §15 | off by **+2** to **+9** across the whole table: matching is `05 §5`, payload `05 §6`, UI `05 §7`, provider `05 §12`, explain `05 §13`, walkthrough `05 §14`, narrative `05 §15`, citation `05 §16`, storage `05 §17`, terminal `05 §21`, CLI `05 §22`, MCP `05 §23`, security `05 §24` |
| `docs/spec/INDEX.md:48-50` | "Precision tiers — 03 §7", "Incremental — 03 §8", "Metrics — 03 §9" | precision `03 §3.3` + enrichment `03 §6.7`, incremental `03 §7`, metrics `03 §8`, schemas `03 §9` |
| `docs/spec/INDEX.md:115` | "Phases and estimates — 07 §1–§9" | §1–§9 are phases; work breakdown is §10, and §16 is not listed |

`AGENTS.md` tells every agent to "use `INDEX.md` to load only the sections a task needs". Following
that instruction for layout or diff work loads the wrong sections, and for the scene payload loads a
section that does not exist. This is the highest-leverage document defect in the repo because it
scales with every future session.

**Resolution:** regenerate the table from `^## ` headings (a deterministic script, see I4), and add a
CI check that every `§` reference resolves. Do not hand-maintain it.

---

# 2. Gaps

### G1 — The webview ↔ extension protocol does not exist · **P0**

**Missing decision:** the third message channel. `02` says the webview "receives scenes/deltas over
`postMessage` and sends intents back" (`02-architecture.md:56`) and that `packages/protocol` is a
"typed postMessage client generated from the same schema" (`02-architecture.md:138`), but no document
lists a single webview message, its params, its result, or its error model. `06 §10-§11` covers only
engine ↔ extension.

**Why it blocks:** `packages/webview` and `packages/extension` cannot be built in parallel without
inventing the same channel twice. It is also the security boundary between trusted extension state
and sandboxed untrusted renderer (`02:56`, `04 §11`), so "we'll just postMessage JSON" is a design
decision, not an implementation detail.

**Proposed default:** a `tessera/webview` namespace with the same JSON-RPC-shaped envelope and
codegen as the engine link, carrying: `ready`, `scene`, `scene/patch`, `diff/state`, `overlay/pin`,
`theme/changed`, `index/progress` (extension→webview) and `camera/changed`, `select`, `intent/open`,
`scene/request`, `overlay/request`, `search` (webview→extension). Version it with
`webviewProtocolVersion` in the initial HTML.

**Edit:** new `06 §10.1`, plus a type block in `03 §9.4` (G2), plus a one-line reference in `02 §3.3`
and `04 §11`.

---

### G2 — Roughly two dozen protocol types are named but never defined · **P0**

**Missing decision:** the schema itself. `06 §10` names `InitializeParams`, `InitializeResult`,
`IndexStatus`, `GraphSnapshotPage`, `Page`, `NeighborResult`, `SearchResult`, `BlastResult`,
`SceneRequest`, `CanvasSummary`, `DiffRequest`, `ResolvedAnchor`, `ValidationResult`,
`OverlaySummary`, `FileChange` and `GraphDiffSummary`; `03 §9.2` adds `DiffState`,
`OverlayAnchorState`, `AggregateEdge`, `BoundaryStub`; `05 §6` adds `ChangeBit`, `ChangeKind`,
`ChangedScope`, `FileHunkSummary`; `05 §12.3` adds `ContextNode`, `ContextEdge` and `ContextSource`
(only the last is defined, and only by comment); `05 §23.2` returns `NodeSummary`, `NodeDetail`,
`CanvasContext`. None of the rest has an `interface` anywhere in `docs/spec/` except by inline
comment. `NodeKind`/`EdgeKind` are prose tables only (C19).

Some fields survive only in an example payload (`08 §H.1` is the only place `InitializeParams`
fields appear), which means the example is load-bearing and unvalidated.

**Why it blocks:** `tess-store` and `packages/protocol` are supposed to generate TS from Rust serde
(`02:403`). Codegen cannot start from a table of names. It also blocks the contract tests promised
in `06 §22` and every MCP tool whose output type is one of the missing names
(`05:825-837` returns `NodeSummary`, `NodeDetail`, `GraphDiffSummary`, `CanvasContext` — all missing).

**Proposed default:** a single "Type index" appendix in `03 §9.4` that lists every wire type with one
canonical definition and a one-line note on where it is used; Rust structs are the source, TS is
generated. Move `08 §H.1/H.2` examples under that section as non-normative fixtures.

**Edit:** `03 §9.4` (new), replace named references in `06 §10`, `05 §6`, `05 §16`, `05 §23.2` with
links.

---

### G3 — The daemon socket that CLI and MCP use is undefined · **P1**

**Missing decision:** how an external process talks to a running engine. `05:756` says commands
"connect to the daemon socket"; `05:817` says MCP uses it; `05:701` exports `TESSERA_SOCKET` to the
terminal. `06 §14` says "stdio only; no TCP listener for the extension-engine link" and never
mentions a socket. There is no path, permissions model, framing, auth, lifetime or Windows named-pipe
story.

**Why it blocks:** Phase 5 cannot start, and the security model in `05 §24` cannot be reviewed
without knowing the local attack surface.

**Proposed default:** a Unix domain socket (named pipe on Windows) at
`<workspaceStorage>/tessera/daemon.sock`, mode `0600`, owned by the extension's user, speaking the
same JSON-RPC + Content-Length framing as stdio, with a per-workspace random token written to a
`0600` sidecar file and required on the first frame. No TCP. If the socket is absent, the CLI starts
a short-lived engine (already specified at `05:756`).

**Edit:** new `06 §8.1` ("Local socket transport"), a line in `05 §22` pointing at it, and
`05 §24` threats for a same-user process connecting.

---

### G4 — No storage schema version or migration policy · **P1**

**Missing decision:** `02 §8` describes `redb` tables and `index.redb`, and `tess-store` is
"schema/migrations" (`02:119`), but nothing defines a schema version, forward/backward compatibility,
or what happens when a newer extension meets an older cache (or the reverse).

**Why it blocks:** any schema change after M1 either corrupts caches or forces a full reindex for
every user. The spec already promises atomic writes and quarantine (`02:505`) but not versioning.

**Proposed default:** a `meta` table with `schemaVersion: u32` and `engineVersion`; on open, if
`schemaVersion < current`, run ordered migrations; if `>` current, quarantine and rebuild with a
`log` warning; a `tessera doctor` line reporting the version. Bump policy: additive = minor, any
reinterpretation = major (rebuild allowed).

**Edit:** `02 §8` (new sub-section) and `06 §7.1` storage table.

---

### G5 — The "local coordination file" between two windows has no format · **P1**

**Missing decision:** `02:175` invents a "small local coordination file" so a read-only second engine
can ask the first to re-index. Nothing defines its path, format, locking, or cleanup, and the same
paragraph already offers "or simply re-indexes on save without persisting positions".

**Why it blocks:** it is a second writer into engine storage with none of the atomicity rules in
`02 §4.3`, and it is the only piece of the multi-window story (O12) that is not an ADR-level decision.

**Proposed default:** delete the coordination file. Second window runs `--read-only`, serves the
persisted graph and positions, and re-indexes in memory on save without persisting. This is the
second half of the same sentence and requires no new mechanism.

**Edit:** `02 §4.4`, and resolve O12 by pointing at it.

---

### G6 — Canvas and session persistence formats are unspecified · **P1**

**Missing decision:** `06 §7.1` stores "UI session (canvases, camera, filters)" in
`workspaceState` + `session.json`; `06:183-184` contributes custom editors for
`.tessera/canvas.json` and `.tessera/layout.json`; `02:438` sketches a `.tessera/` tree. No schema,
version field, or ownership rule (extension vs engine) is given for any of them.

**Why it blocks:** the webview must serialize camera/selection on hide
(`04:575`, `retainContextWhenHidden: false`), the engine owns positions (`02:161`), and the custom
editor must read a committed layout. Three writers, no contract.

**Proposed default:** `session.json` is extension-owned and unversioned (state loses gracefully);
`.tessera/canvas.json` and `.tessera/layout.json` are versioned (`apiVersion: 1`), engine-validated,
and written only through `canvas/save` / `layout/positions`. Positions stay in redb; the committed
layout file is an export, not a second source of truth.

**Edit:** new `06 §7.2` ("Persistence formats") with three small schemas.

---

### G7 — Error codes have no user-facing copy, and the webview has no error model · **P2**

**Missing decision:** `06 §12` defines JSON-RPC codes (`-32002`…`-32007`); `09:439-444` defines three
error *states*. Nothing maps a code to the copy the user sees, and the webview channel (G1) has no
error envelope at all.

**Why it blocks:** `01 §16` promises errors "say what still works". That copy has to live somewhere
deterministic, or each surface invents it.

**Proposed default:** a code→`{title, body, action}` table in `06 §12.1`, reused by the webview error
envelope; every error names one recovery action and what remains usable.

**Edit:** `06 §12.1` (new), referenced from `01 §16` and `09 §5.10`.

---

### G8 — Telemetry events are "opt-in" but undefined · **P2**

**Missing decision:** `02:104`, `06 §18` and `08:319` agree telemetry is off by default and never
contains code, and `06:628` lists counters ("index duration by stage, node/edge counts, cache hit
rate…"). There is no event schema, no property list, no retention, and no way to review what is sent.

**Why it blocks:** it does not block the build, but it blocks the privacy statement and the
marketplace review, and it invites ad-hoc counters that violate `02:104`.

**Proposed default:** three events (`index`, `render`, `failure`) with a frozen property allowlist,
a "show what would be sent" command, and a 30-day retention note.

**Edit:** `06 §18` opening (the policy lives with the data-flow table, not in its own section).

---

### G9 — No localization or string-externalization policy · **P2**

**Missing decision:** `06 §2` contributes commands/titles/views; `09 §2.3` writes microcopy rules;
`02:153` passes `locale` in `initialize`. Nothing says whether strings live in
`package.nls.json`/`l10n/` or are inline, and the webview has no equivalent mechanism.

**Why it blocks:** retrofitting `l10n` after the UI is built is a mechanical but large diff, and
number/date formatting already differs between `09:2.3` and the engine's locale.

**Proposed default:** v1 ships English-only but externalizes all user-visible strings from day one
(`l10n/` for the extension, a single `strings.ts` for the webview); no string concatenation for
sentences.

**Edit:** `06 §2` (one row) and `09 §2.3`.

---

### G10 — A test is modeled three ways · **P2**

**Missing decision:** `03:78` makes `test` a **kind** ("also a `function` with `is_test`"),
`03:85` makes `isTest` a **flag**, and `01:200` makes Test a block **kind** with its own icon.
`09:237` then says a test "is a function tint plus a green left edge … do not give it a separate
hue", contradicting the green Test row in `09:231`.

**Why it blocks:** filters (`01:8.3` "Tests (show/hide)"), `tessera.map.showTests` (`08:292`) and
`tests` edges (`03:183`) all need one answer for "is this node a test".

**Proposed default:** tests are `function`/`method` with `flags.isTest = true`; the `test` kind is
removed from `03 §2.1` and from `09 §4.1` (render it as the callable tint + green left edge + ✓).
Filters and edges key off the flag.

**Edit:** `03 §2.1`, `01 §4.4`, `09 §4.1`.

---

# 3. Risks

Five assumptions the plan depends on. Each has a cheap test that can fail fast and a fallback that
does not require re-architecting.

### R1 — 50k visible nodes at 60 fps in a webview on integrated graphics · **P1**

**Assumption:** WebGL2 + instancing in a Chromium webview holds `04:621`'s 16.6 ms frame at 50k
nodes / 150k edges (`04:20`, `07:51`).
**Cheap falsifying test:** a Phase-0 spike that renders 50k synthetic quads + 150k lines with MSDF
labels and measures p95 frame time for 10 s of pan/zoom on a 2020 iGPU laptop. No graph, no layout —
just the renderer. A day of work.
**Fallback:** the degradation ladder already exists (`04:633-639`); the *architectural* fallback is
"package-level default scope + 50k on-demand cap" (`04:637`), which preserves the product thesis
(the map is still real) while dropping the 100k claim. `07:61` already authorizes this pivot.

### R2 — Tree-sitter + name resolution alone produces a graph worth looking at · **P1**

**Assumption:** the syntactic tier is useful without LSP for all six languages (`03 §3.3`,
`07:397`), since enrichment is on-demand and budgeted (`03:742`).
**Cheap falsifying test:** index ripgrep and a TS monorepo, sample 200 `calls`/`references` edges by
hand, compute precision. Repeat for Python and Go. Threshold: if syntactic precision < ~85% on
calls, the default view is misleading.
**Fallback:** keep the tier but change the *default rendering*: show only `exact`/`resolved` at
Architecture and require an explicit "include syntactic" toggle; promote LSP-first for the two
languages where precision fails. This is a UI/default change, not a model change.

### R3 — The layout hash is reproducible across OSes · **P1**

**Assumption:** `f64` accumulation, fixed iteration counts and sorted iteration (`04:121-130`)
produce the same hash on Linux/macOS/Windows, despite different libm and FMA behavior.
**Cheap falsifying test:** run the same fixture layout on all three OSes in CI and diff positions.
This is one workflow file and one fixture, and it can run before any UI exists.
**Fallback:** quantize positions to 1 unit before hashing and assert per-coordinate `|Δ| ≤ 0.5`
(C17). If even that fails, make the golden hash per-platform and keep the *stability* test (95% of
nodes keep positions, `07:52`) as the real contract — determinism across machines is a nice property,
not a product promise.

### R4 — Java and Go semantics are reachable without invoking build tools · **P1**

**Assumption:** parsing `pom.xml`/`build.gradle`/`go.mod`/`go.work` and source is enough for modules,
overloads, sealed types, interface satisfaction and embedding (`03 §5.4-§5.5`, `07:S6`), given
`AGENTS.md` rule 8 forbids executing repo code.
**Cheap falsifying test:** build two fixtures — a 3-module Maven repo with a parent POM and property
interpolation, and a Go workspace with `go.work`, `replace`, build tags and an interface satisfied by
an embedded type — and assert the expected node/edge set. No toolchain execution.
**Fallback:** downgrade build-influenced edges to `syntactic`/unresolved with a diagnostic, and
support an explicit "I have run the build" import of a SCIP index. Never guess a dependency.

### R5 — Incremental layout keeps ≥95% of nodes pinned under real editing · **P1**

**Assumption:** local relaxation in dirty clusters (`04 §5.2`) preserves spatial memory during
normal work, so the map does not drift.
**Cheap falsifying test:** replay 100 consecutive commits of ripgrep through the engine and measure
the fraction of unchanged nodes whose position moved > 1 unit per revision. This can run headless
before the renderer exists.
**Fallback:** shrink the dirty-cluster radius, pin transitively (freeze any node whose neighbors are
unchanged), and, if still failing, make "Arrange map" the only global mover and accept a slightly
worse packing. Stability is the product; optimal packing is not.

---

# 4. Improvements

Concrete edits, no new features. Ordered by leverage.

### I1 — Make the type layer the first implementation artifact · **P1**
Add `03 §9.4` "Type index" (G2) and generate it from the Rust structs. Every document that names a
wire type links to it. Delete prose field lists that duplicate it (`08 §H.1` becomes a fixture).
*Edit:* `03 §9.4` (new), `06 §10`, `05 §6/§16/§23`, `08 §H`.

### I2 — One numeric source per constant family · **P1**
LOD thresholds, anchors, motion durations, hover delay, perf budgets and memory caps are each stated
in 2–3 places. Keep one normative table per family and replace the others with a link.
*Edit:* `01 §5` → `04 §6.2`; `01 §4.8/§6.1` → `09 §3.5`; `07 §12` → `04 §14` and `06 §15`.

### I3 — Add a "decisions ledger" · **P1**
One table (02 §10 already is one) of every settled decision with its ADR and the section that
implements it. `07 §14` keeps only genuinely open items (C11). Add a rule: a decision that appears
in an ADR cannot appear as open in 07.
*Edit:* `02 §10`, `07 §14`.

### I4 — Regenerate `INDEX.md` mechanically · **P1**
A `scripts/check-docs.ts` that parses `^##`/`^###` headings and (a) rewrites the topic table,
(b) asserts every `§` reference in `docs/` resolves. Run it in the docs CI that `STATE.md` promises
("only a docs link check").
*Edit:* `docs/spec/INDEX.md`, `scripts/`, `.github/workflows/`.

### I5 — Add a design-token parity test · **P1**
`09:630` promises "a test asserts they match for every kind" for CSS vs TS tokens, and `09:601`
promises a lint rule against hardcoded colors. Make both explicit tasks in `TASKS.md` with the
`nodeKindStyle` completeness check from C19.
*Edit:* `TASKS.md` (M1), `09 §10`.

### I6 — Normalize protocol method names · **P2**
`02` writes `filesChanged(...)` and `layout.scene(...)`; `06` writes `files/changed` and
`layout/scene`. Add a one-line convention to `06 §10` ("methods are `namespace/verb`, slash-separated,
lower camel after the slash") and fix `02 §5`.
*Edit:* `06 §10`, `02 §5.2-§5.3`.

### I7 — State the `graph/delta` schema in 06, not only in an appendix · **P2**
`06:471` gives a field list with no types; the only typed example is `08 §H.4`. Move the typed shape
into `06 §11` and leave H.4 as a fixture (C2).
*Edit:* `06 §11`.

### I8 — Add a cap and a truncation rule to `files/changed` · **P2**
`06:506` rejects >10k paths, but the batch size, ordering and dedup rule are unstated. Add
"≤ 2,000 changes per batch, sorted by path, deduped; larger batches switch to `index/start`
mode `changed`".
*Edit:* `06 §13`.

### I9 — Pin the renderer version once · **P2**
Remove `v8`/`v1` from prose and put the exact package + major in `02 §6.3`; ADR-005 references it
(C10).
*Edit:* `02 §6.3`, `02 §10`.

### I10 — Define what `tessera.indexDependencies` does, or drop it · **P2**
`08:281` describes it as "(not v1)" while shipping it as a v1 setting with a default. Either delete
the row or state "accepted but ignored in v1; reserved".
*Edit:* `08 §E`.

### I11 — Make "add a kind" a two-file change, enforced · **P2**
Add a checklist to `10` (and a note in `03 §2.1`/`03 §3.1`): a new node/edge kind requires a model
row, a design row (hue/glyph/border/default visibility), a golden fixture update, and an INDEX
regeneration. This is the rule that prevents C19 from recurring.
*Edit:* `10 §4` (workspace layout table), `03 §2.1`.

### I12 — Give every acceptance test a home · **P2**
`07 §12` lists 70 checklist items with no script, fixture or owner. Add one column: the test path
(`fixtures/…`, `scripts/…`, a Playwright spec). Items with no path are explicitly "manual".
*Edit:* `07 §12`.

### I13 — Document the first-run timing budget end to end · **P2**
`06:213` gives activation <100 ms, `04:619` gives scene build <250 ms, `04:251-252` gives first-scene
budgets for large repos, but nothing composes them into "time from opening a folder to a usable
map". Add one end-to-end budget (with the skeleton shown on immediate open, `06:214`, and engine
start after 500 ms idle, `06:198`) so the first run has a number to test.
*Edit:* `06 §15` or `01 §3.3`.

---

# Appendix A — Checked and found consistent

Recorded so a future audit does not re-derive it. Each was cross-read, not sampled.

- **Ground-truth invariant** holds across `docs/spec/README.md §3`, `03 §10`, `03:44` and
  `05 §11`: parsers/resolvers own nodes and edges; AI output lives only in the overlay store and
  "never mutates the graph"; `03:970` and `07:A12` agree.
- **Identity rules** (`03 §4`) are consistent with diff matching (`05 §5`): IDs exclude line/file/body;
  renames are handled by similarity, not ID churn.
- **Precision tiers** agree between `03 §3.3`, `03 §7` and `07:R2` (the *style* mapping does not — C12).
- **Trust model** is consistent: `06:23-24` (manifest) ↔ `06:65` ↔ `06 §3.3` ↔ `01:94` ↔ `02:147`;
  `tessera.allowUntrustedIndexing` is deliberately absent (`06:229`, `08 §E`).
- **Process model** (engine / extension / webview, stdio JSON-RPC, one engine per window) is
  consistent across `02 §1-§4`, `06 §8-§9` and `10 §4`.
- **Determinism ingredients** (`04 §4.2`: Seeded ChaCha8, fixed iterations, sorted maps, f64 + 0.5-unit
  rounding) match the claims in `04:130` and `07:B4`; only the cross-platform test is malformed (C17).
- **Security rules** in `AGENTS.md` hard rules 8–10 are mirrored in `02 §3.1`, `06 §14` and `05 §24`
  (no repo code execution, `execFile` argument arrays, canonicalized roots).
- **Renderer/webview security** is consistent: `04 §11` (CSP nonce, `localResourceRoots`,
  `retainContextWhenHidden: false`) ↔ `02:56` ↔ `04:587-595`.
- **Storage location** is consistent: `06 §7.1` (`storageUri`, `workspaceState`, `secrets`) ↔
  `02 §8` (`index.redb`, `.tessera/`) ↔ `02:422-424`.
- **Six-language launch set** is consistent: `07:23`, `docs/spec/README.md` parity table, `01:830`
  (`tessera.languages` default), `03 §5.1-§5.5`.
- **MCP surface** (`05 §23`) agrees with the settings in `08 §E` (`mcp.enabled`, `mcp.allowWrite`,
  `mcp.port`) and with `docs/spec/README.md P19` (terminal profiles).

# Appendix B — How to apply this

For TASK-002, a suggested order that keeps the diff reviewable:

1. **P0 first, in one pass:** C1 + I2 (one LOD table), G2 + I1 (type index), G1 (webview protocol).
   These three are the contracts; everything else is cheaper after them.
2. **Then the naming batch:** C9, C10, I9, C19 (one rename sweep, one commit).
3. **Then the doc-hygiene batch:** C20 + I4 (regenerate INDEX), C18, C11 + I3 (decisions ledger).
4. **Then the design batch:** C5, C6, C7, C8 (chrome placement, motion, token prefix) with
   light/dark/HC screenshots per `design-qa`.
5. **Then the contract-shape fixes:** C2, C3, C4, C12, C13, C14, C15, C16, C17 + G3–G6.
6. **Then P2 polish:** G7–G10, I6–I13.

Add the audit changelog at the top of this file as TASK-002 requires ("applied / rejected / deferred"
per item ID), and do not mark an item resolved unless the contradictory sentence is gone — not merely
annotated.
