# 01 — Product and UX specification

This document defines what the user sees and does. It is written so a designer and an engineer can build the same screens from it without guessing.

---

## 1. Product definition

### 1.1 One sentence

**A VS Code extension that turns a repository into a live wiring diagram of its real constructs and references, so an engineer can understand, navigate, review and direct agents across the whole system without holding it in their head.**

### 1.2 The job to be done

The user is not trying to “browse files faster.” They are trying to answer questions that a file tree and a text diff answer badly:

- What are the actual packages and modules here, and what depends on what?
- Where does this function sit in the system?
- If I change this type/function, what lights up?
- What did the agent just change, and what does that change touch?
- What is the shortest path through this subsystem that explains how it works?
- Which parts of this construct does each caller actually use?

The map externalizes the mental model. It is a thinking surface, not a documentation page.

### 1.3 Design principles

1. **Derived, not authored.** Every block and wire comes from parsed source. There is no “add node” tool. The map cannot contain a construct that does not exist.
2. **Inference is a separate layer.** AI prose, walkthroughs and diff stories are overlays with citations. They never mutate the graph, never invent blocks, and are visually distinguishable.
3. **Spatial memory is a feature.** Positions persist. Re-layout is explicit. Returning to a project feels like returning to a place.
4. **One visual language, many languages.** A Rust trait, a TypeScript interface, a Python protocol, a Java interface and a Go interface should read as the same kind of thing. Language-specific detail lives in the inspector, not in a different visual grammar.
5. **Zoom is semantic, not just scale.** Architecture, Package, Module and Code each reveal different constructs and different edge aggregations. Zooming in is a change of altitude, not a magnifying glass.
6. **The map is secondary to the code.** Double-click opens the real editor at the real range. The map never becomes a second source of truth for editing.
7. **Local-first.** Parsing, layout and storage are local. Network calls happen only for explicit AI or GitHub actions; there is no telemetry.
8. **Calm by default, dense on demand.** At rest the canvas is dark, low-contrast and quiet. Selection, trace and diff modes add color and motion only where they carry meaning.

### 1.4 Personas

| Persona | Need | Primary surfaces |
|---|---|---|
| **Reviewer** directing an agent | See the blast radius of a large diff quickly | Diff overlay, Trace view, before/after panes |
| **Newcomer** to a codebase | Build a mental model without reading every file | Architecture map, walkthroughs, explain overlays |
| **Maintainer** making a change | Know what calls this and what it touches | Hover card, selection lighting, Trace view, CodeLens |
| **Architect** assessing structure | See package/module cycles and coupling | Architecture LOD, filters, dependency edges, metrics |
| **Agent operator** | Give the agent grounded context | Terminal profiles, context packs, MCP tools, live agent diff |

### 1.5 Non-goals

- A full IDE replacement, a text editor, or a place to write code.
- A UML/diagram authoring tool.
- A runtime profiler or debugger.
- A documentation wiki.
- A general graph database UI.

---

## 2. The core loop

The product is organized around one loop, repeated:

```
orient → inspect → decide → dispatch → review → orient
```

| Step | User action | Product response |
|---|---|---|
| **Orient** | Open the map | Index if needed; show Architecture or last canvas; preserve camera |
| **Inspect** | Hover/select a block | Signature card; neighbors light up; inspector and Trace available |
| **Decide** | Isolate a scope, trace callers, open code | Isolated canvas or Trace view; code opens at exact range |
| **Dispatch** | Open agent terminal with selection as context | Prompt template and context pack prepared; agent runs |
| **Review** | Open working-tree or agent-session diff | Semantic diff overlay, changed scopes, before/after |
| **Orient** | Accept, revert or continue | Map updates incrementally; positions stay stable |

The first-run experience must reach the first “aha” (Architecture map of the user’s own repo) in under 90 seconds for a 1M-LOC project, with visible progress and cancel.

---

## 3. First run and onboarding

### 3.1 Activation surfaces

- Activity bar icon: **Tessera** (a small map/wiring glyph). Clicking opens the Tessera container.
- Container views:
  - **Map** (webview view; the primary surface; can be moved to the editor area).
  - **Scopes** (tree of packages/modules/constructs for keyboard users).
  - **Overlays** (list of explain/walkthrough/diff overlays).
  - **Index** (status, languages, errors, re-index).
- Command palette entries and editor context menus exist even before the view is opened.

### 3.2 First-run flow

1. User opens a folder/workspace. If a supported manifest (Cargo.toml, package.json, pyproject.toml, pom.xml, build.gradle, go.mod) is present, the extension activates on folder open and, if no index exists, the status bar shows `Tessera: Indexing…` with a progress percentage. Without a matching manifest, activation is deferred: the same status line appears the first time the user opens the map.
2. A non-blocking notification appears once: “Tessera built a map of this workspace. Open it?” with **Open Map**, **Not now**, **Don’t ask again**.
3. If the workspace is untrusted, the map shows a trust prompt instead of indexing. No source is parsed until trusted.
4. If no supported language is detected, the empty state explains supported languages and how to add an adapter, with a **Rescan** button.
5. On first open, a three-card coach mark sequence (dismissible, never modal):
   - “Hover a block to see its signature. Select it to light up what it touches.”
   - “Architecture → Package → Module → Code. Zoom is semantic.”
   - “Diffs and AI explanations are layers. Toggle them without losing the map.”
6. A **Welcome walkthrough** (`contributes.walkthroughs`) covers: open map, inspect, trace, diff, AI overlay, agent.

### 3.3 Indexing UX

- Progress is staged: `Discovering files → Parsing → Resolving references → Building map → Laying out → Ready`.
- The end-to-end timing budget is `06 §15`: status visible within 500 ms of opening the map, first interactive scene within 4 s on a warm cache and 95 s cold at 1M LOC.
- The map can open before layout completes at Architecture LOD; remaining levels fill in.
- Large repos show a “map is still settling” shimmer on unplaced regions, never a blocking spinner.
- Errors are summarized: “14 files skipped (parse errors).” Clicking opens the **Index** view with per-file diagnostics.
- **Cancel** is always available; a cancelled index leaves the previous revision usable.
- Re-index commands: **Rebuild Index**, **Re-index Changed Files**, **Clear Cache**.

---

## 4. The map canvas

### 4.1 Window anatomy

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ [activity] │ [main ×] [Extractor ×] [Diff ×]   Architecture Package Module Code  − + ⤢ ? │
│            ├──────────────────────────────────────────────────────────────────┤
│            │ crates/ ▸ core/ ▸ flags/                                         │
│            │ ┌──────────────────────────────────────────────────────────────┐ │
│            │ │                                                              │ │
│            │ │   ┌─ directory ─────────┐   ┌─ file ──────────┐             │ │
│            │ │   │  ┌─ file ───────┐  │   │  ┌─ struct ───┐  │             │ │
│            │ │   │  │  ┌ method ─┐ │  │   │  │  field    │  │             │ │
│            │ │   │  │  └─────────┘ │  │   │  └───────────┘  │             │ │
│            │ │   └────────────────┘   └─────────────────────┘             │ │
│            │ │        ╰──────────────▶  (real reference wire)             │ │
│            │ │                                                              │ │
│            │ │ [zoom HUD]                                      [minimap]   │ │
│            │ └──────────────────────────────────────────────────────────────┘ │
│            │ [Trace panel: source | dependencies]  (dockable, resizable)     │
└──────────────────────────────────────────────────────────────────────────────┘
```

There is one chrome row above the breadcrumb. Canvas tabs sit at the left of the top bar, the LOD control in the centre, and tools at the right (design: `09 §5.9`).

### 4.2 Top bar

Left to right:

| Control | Behavior |
|---|---|
| Canvas tabs | One tab per open canvas, overflow menu past six, close button per tab. |
| Back / Forward | Navigate camera + selection history (not editor history). `Alt+←` / `Alt+→`. |
| Level tabs: **Architecture**, **Package**, **Module**, **Code** | Jump to a semantic altitude. The active tab reflects the current zoom band; clicking animates camera and LOD. `Ctrl+1..4` (`Cmd` on macOS). |
| Search, Layers, Fit, Zoom out / in, Help, More | Fit selection if any, else fit the root canvas; double-click resets to 100%. |

The top bar is webview-rendered, 40 px tall. It must use VS Code theme variables (see §12) and remain usable at 320 px width; below 640 px the minimap hides and the zoom HUD compresses to a single chip (`09 §7`).

### 4.3 Canvas tabs

A **canvas** is a saved view, not a file. Tabs live in the top bar (`§4.2`).

Canvas kinds:

| Kind | Created by | Contents |
|---|---|---|
| **Root** | Opening the map | Whole workspace; one per workspace folder (unified for multi-root). |
| **Isolated** | “Isolate” on a selection | Subgraph rooted at selected node(s), one or two hops out; dependencies outside shown as boundary stubs. |
| **Trace** | “Trace” from a block | Focused construct plus its callers/callees; opens the Trace panel. |
| **Diff** | Opening a commit/PR/working tree diff | Base map plus diff layer; left Diff sidebar. |
| **Overlay** | Opening an explain or walkthrough | Root or isolated map plus AI overlay; left Overlay sidebar. |
| **Agent session** | Dispatching an agent | Snapshot at dispatch time plus live changes since. |

Rules:

- Tabs are independent: camera, filters, selection and overlay state are per canvas.
- `Ctrl/Cmd+W` closes the active canvas tab, not the VS Code window.
- Tabs can be split into two editor groups; state is preserved.
- A canvas can be pinned; pinned canvases survive “Close Others.”
- “Isolate canvas” from a selection creates a new tab named after the selection (`Extractor canvas`).
- “Isolate” never hides the source map permanently; the parent canvas remains one tab away.

### 4.4 Blocks

Every block is a construct. Its visual grammar is stable across languages.

| Construct | Icon shape | Accent | Typical size |
|---|---|---|---|
| Workspace/root | Stack | neutral | container |
| Package / crate | Box | amber/brown | container |
| Directory | Folder | brown | container |
| File | Page | neutral gray | container |
| Module / namespace | Bracket | pink | medium |
| Class | Circle-in-square | teal | medium |
| Struct / record | Hexagon | teal | medium |
| Interface / trait / protocol | Diamond outline | purple | medium |
| Enum | Split square | green | medium |
| Variant / case | Small diamond | green | small |
| Function | `ƒ` | blue | small |
| Method | `ƒ` with dot | blue | small |
| Constructor | `+` | yellow | small |
| Field / property | Hash / dot | orange | small |
| Constant / static | Pin | gray-blue | small |
| Type alias | `=` | teal outline | small |
| Macro / decorator | `!` / `@` | rose | small |
| Test (flag on a callable) | Beaker / check | green outline | small |
| External dependency | Dashed box | red/muted | medium |

Block anatomy:

- Header row: icon, name, optional visibility badge (`PUB`, `PUBLIC`, `CRATE`, `MODULE PUBLIC`, `PRIVATE`), optional status dot.
- Body:
  - At **Architecture/Package**: a loc/coverage sparkline or density strip. Taller files get more rows, but size is capped and normalized (see layout spec).
  - At **Module**: signature line for types/functions; member count; small type chips.
  - At **Code**: 1–12 lines of real, syntax-highlighted source, read-only, with a subtle fade at the bottom.
- Corner affordances on hover: pin, expand, isolate, more (`…`).
- A block is never a button that edits code. Double-click opens the source.
- Blocks are focusable (`Tab`), with an accessible name of `kind name, visibility, file path`.

Visual states:

| State | Treatment |
|---|---|
| Default | 1 px border at 20–30% accent; 6–10% accent fill; name in text color |
| Hover | Border 50%; raised 1 px; signature card after 250 ms |
| Selected | 2 px accent outline + 8% accent glow; connected edges brighten |
| Related | Border 60%; unrelated blocks dim to 35% if “focus mode” |
| Search match | Pulsing halo; first match centered |
| Diff added | Green left bar + green tint; `+` badge |
| Diff removed | Red dashed outline; ghost occupancy retained until diff closes |
| Diff modified | Orange diagonal hatch + orange left bar |
| AI-anchored | Dashed accent ring + numbered pin; never changes base fill |
| Pinned | Small pin glyph in header |

### 4.5 Wires

Wires are directed references. Default rendering is a thin bezier with a small arrowhead at the target and a subtle animated dash only when the user asks (“Animate flow”).

Wire grammar:

| Edge kind | Style |
|---|---|
| Contains/declares | Implicit (containment is spatial nesting; no wire unless “show containment”) |
| Imports/exports | Solid, low opacity |
| References | Solid, medium opacity |
| Calls | Solid, brighter; arrowhead |
| Implements/extends | Dashed, wider |
| Instantiates/constructs | Dotted |
| Reads/writes | Thin, low opacity (off by default at Architecture) |
| Tests | Dotted, green tint |
| Depends on (aggregated) | Bundled ribbon, width ∝ count |
| AI walkthrough path | Accent glow, animated dash, numbered step markers |

At Architecture LOD, individual calls are aggregated into package-to-package ribbons with counts. At Code LOD, individual call sites are shown. Hovering a wire shows `from → to`, kind, count and a “show evidence” action that opens the call-site range.

### 4.6 Breadcrumb

A 28 px row directly under the top bar: `crates / core / flags /`. Clicking a segment focuses that ancestor (camera fit + selection). It updates with selection and camera. It is not a file path picker; it is the spatial containment path. Segments truncate from the middle and each is a button (`09 §6.2`).

### 4.7 Minimap and zoom HUD

- Minimap: bottom-right, 160×110 px, toggleable. Shows the whole canvas at 1:20 with a viewport rectangle; click/drag to pan. Diff and overlay layers render as colour bands.
- Zoom HUD: bottom-left. Current LOD name, zoom percentage and node/edge counts; clicking opens performance stats. `Fit` lives in the top bar (§4.2).
- At zoom < 25%, labels are hidden and blocks become solid chips; at > 160%, code lines become readable.
- Below 640 px width the minimap hides and the HUD compresses to a single chip.
- The HUD never overlaps the VS Code status bar; it sits inside the webview.

### 4.8 Background and motion

- Dark theme: near-black warm gray (`#171614`), 24 px dot grid at 4% opacity.
- Light theme: warm off-white, dot grid at 6%.
- High contrast: no dot grid; 2 px borders; system colors.
- Motion durations and easings are defined once in `09 §3.5`. Ordinary edits never animate layout positions; only “Arrange map” and camera moves animate, and `prefers-reduced-motion` makes camera jumps instant.

---

## 5. Semantic zoom and level of detail

Zoom is expressed as a continuous scale with four named bands. The tabs are presets, not separate views. A user can zoom continuously and the representation interpolates.

| Band | What is visible | Container treatment | Edge treatment |
|---|---|---|---|
| **Architecture** | Workspace, packages/crates, top-level directories, external deps | Large labeled frames; internal contents as density strips | Aggregated package→package ribbons with counts |
| **Package** | Files, top-level modules, external imports | Directory/file frames; file cards with loc/heat strips | File-level imports + aggregated calls |
| **Module** | Types, traits/interfaces, enums, top-level functions, fields | File frames; member chips inside types | Calls/references between members; containment via nesting |
| **Code** | Individual members with real source lines; variants; fields | File frames; code cards | Individual call sites; evidence affordances |

Band boundaries and anchor scales are defined once in [04-layout-and-rendering.md](04-layout-and-rendering.md) §6.2.

Details:

- The active tab is determined by the band containing the current scale. Clicking a tab animates to the band’s anchor scale while preserving the selected node’s screen position.
- A **detail lock** toggle (“Stay at this level”) prevents accidental LOD changes while panning; zoom still works but clamps the band.
- At every band, selecting a container can “enter” it: camera fits its children and the breadcrumb deepens. `Esc` goes up one container.
- LOD is computed in the sidecar, not by hiding DOM nodes. The webview receives a scene for the current band and camera.
- Transition between bands cross-fades labels and collapses/expands detail; blocks do not teleport. Positions are shared across bands.

### 5.1 Size semantics

Block area is not arbitrary:

- Containers scale with `sqrt(log2(1 + loc))`, clamped to a per-band min/max.
- Leaf blocks scale with member count and signature length, not with body length.
- A file with 10,000 lines is not 100× a 100-line file; it is at most ~3× its area. The goal is legibility, not proportionality.
- Complexity can optionally tint the border (cyclomatic heat), off by default.

---

## 6. Inspection

### 6.1 Hover card

After 250 ms over a block, a floating card appears near the block (flips to stay on-screen):

```
┌──────────────────────────────────────────────┐
│ ƒ  push                               method │
│ pub          flags::help::Help::push          │
│ fn push(&mut self, stdout: Vec<u8>, stderr: Vec<u8>) │
│                                              │
│  Explore   ← Callers   → Dependencies    📌  │
└──────────────────────────────────────────────┘
```

- Header: kind icon, name, kind label; visibility badge.
- Qualified name (monospace, truncates middle).
- Signature up to 4 lines; `…` if longer; click copies.
- Actions:
  - **Explore** — enter/focus this construct (camera fit, selection, breadcrumb).
  - **Callers** — opens Trace view with incoming calls, focus on the call sites.
  - **Dependencies** — opens Trace view with outgoing edges.
  - **Pin** — keeps the card open while the user pans; multiple pins allowed, arranged in a column.
- Hover card never blocks the block’s own hover state; moving onto the card keeps it open.
- `Esc` closes; `Enter` opens source; `Space` selects; `I` isolates.

### 6.2 Selection

- Click selects one node.
- `Shift+Click` adds to selection; `Ctrl/Cmd+Click` toggles.
- Drag on empty canvas is marquee selection; `Alt+Drag` is pan.
- Selecting a container selects its subtree for operations (blast radius, isolate, diff filter), but highlights the container itself.
- The right-side **Inspector** (a VS Code webview view or a panel in the map) shows:
  - Identity: kind, qualified name, language, visibility, file:line, package.
  - Signature/doc comment (rendered, sanitized).
  - Counts: incoming/outgoing by kind, fan-in/out, LOC, complexity.
  - “Used by” and “Uses” lists (top 10, with “show all”).
  - Diff status if a diff is active.
  - Actions: Open Source, Trace, Isolate, Copy Reference, Copy Map Link, Explain, Add to Agent Context.
- Selection is synchronized with the editor: moving the cursor in a supported file selects the containing construct on the map if “Follow editor” is on.

### 6.3 Focus and dimming

- **Focus mode** (default on for selection): selected node + 1-hop neighbors at 100%, 2-hop at 70%, rest at 30%.
- Toggle with `Alt+F`. The mode is per canvas.
- Hover previews focus without changing selection.
- “Blast radius” extends focus to N hops in the incoming direction, with a depth stepper (1–5) and direction toggle (in/out/both).

### 6.4 Search and command palette

- `Ctrl/Cmd+F` opens an in-canvas search: fuzzy symbol search, file path, qualified name; filters by kind, language (Rust/TypeScript/JavaScript/Python/Java/Go), visibility, diff status.
- Results are grouped: Constructs, Files, Packages, Overlays.
- Selecting a result centers and selects it; `Enter` opens source; `Shift+Enter` opens a side peek.
- `Ctrl/Cmd+P` inside the map opens a quick symbol switcher (not VS Code’s file picker), with the same index.
- The map search never replaces VS Code’s global search; a command “Search in Tessera” can pass the current query.

---

## 7. Trace / Interaction view

This is the “read one scope at a time” surface. It answers: who calls this, exactly which parts do they use, and what does this depend on?

### 7.1 Layout

- Opens as a bottom panel docked to the map (default 45% height), resizable, or as a side panel on wide screens.
- Left pane: **source** of the focused construct, read-only, syntax-highlighted, with line numbers.
- Right pane: **dependencies** tree, grouped by direction and kind.
- Header strip (as observed in etchpad):
  - `TRACE` label, back/forward through trace history, `1/1` path counter.
  - `Members: Connected | All`
  - `Order: Access | Source`
  - `Traced: Open | Folded | Connected`
  - `Signatures: Auto | On | Off`
  - Close, expand, dock controls.
- Breadcrumb above the source: `crates / core / flags / doc / help.rs`.
- A green/teal highlight ribbon connects the focused line range to the first dependency row.

### 7.2 Source pane

- Shows the full construct body; fades outside the construct range.
- Selecting a caller in the right tree scrolls the source to the call site and draws a connector from the caller row to the exact expression range.
- Inline annotations (optional): “used by 3 callers”, “returns `Result<…>`”, complexity.
- “Open in editor” button (`go to`) opens the real document at the range.
- Editing is disabled; a click on source opens the editor.

### 7.3 Dependencies tree

Groups, in order:

1. **Callers** (incoming calls), with count badge.
2. **Callees** (outgoing calls).
3. **References** (type/field reads/writes).
4. **Implementations** (trait/interface implementations).
5. **Fields/types used** (the “parts each caller uses” view).
6. **Tests** (if any).
7. **External dependencies** (collapsed by default).

Each row:

```
▸ ƒ choose                         constructor   PUB    +3 −3
   src/literals.rs · 16/26 · used fields: seq1, seq2
```

- Kind icon, name, kind, visibility, diff stat if active.
- Click: focus the row; source pane shows the caller and highlights the exact parts it touches.
- `Explore callers 2/9` cycles through callers, keeping the source pane in sync.
- `1/4` cycle controls appear when a construct has multiple call sites in the same caller.
- Toggle “Show only connected members” hides fields/methods not used by the selected caller.
- “Order: Access” sorts public first; “Source” sorts by file/line.
- “Signatures: Auto” shows signatures when the row is wide enough; On/Off overrides.
- Rows are virtualized; 10k caller lists must scroll smoothly.

### 7.4 Trace behavior on the map

When Trace is open:

- The map dims to the focused subgraph (focus mode + 1 hop).
- Callers are highlighted with incoming arrow paths; callees with outgoing paths.
- Clicking a tree row pulses the corresponding block on the map and pans it into view if off-screen.
- The map and tree share selection; selecting a block updates the tree root.
- `Esc` closes Trace and restores the previous focus.

### 7.5 Part usage

For a call `foo(bar.x, baz)`:

- The caller row expands to show which parameters/fields are actually read, passed, or written.
- In the source pane, the corresponding argument expressions are underlined; hovering shows `bar.x → parameter 1 (config)`.
- For a type used by a caller, show which members the caller touches (fields/methods), so the user can answer “if I remove this field, who breaks?”

This is the implementation of etchpad’s “see exactly which of its parts each caller uses.”

---

## 8. Canvases, isolation and spatial memory

### 8.1 Isolate

- `I` or the hover card’s isolate action creates a new canvas rooted at the selection.
- Default depth: 1 hop in both directions for leaves; 0 hops (subtree) for containers.
- A small control in the top bar adjusts depth (1–3) and direction (in/out/both).
- Nodes outside the isolate set but directly connected appear as **boundary stubs**: small labeled chips on the canvas edge with a count; clicking expands that direction.
- The original canvas is unchanged. The isolated canvas has its own camera, filters and title.
- “Fold into parent” closes the isolated canvas and selects the root on the parent.

### 8.2 Spatial memory

- Node positions are stored per workspace and per node UID.
- Reopening the workspace restores camera, open canvases, selection and layer state.
- If a node disappears, its position is retained as a tombstone for 30 days so a returning file lands near its old place.
- New nodes are placed near their structural neighbors (see layout spec), not at random.
- **Re-layout** is an explicit command (“Arrange map”), with an undo. Normal indexing never reshuffles the map.
- “Pin position” prevents a node from moving during re-layout.

### 8.3 Filters and layers

A **Layers** popover (left rail) controls:

- Node kinds (checkboxes).
- Edge kinds (checkboxes).
- Visibility (public / package-private / private).
- Language.
- Tests (show/hide).
- External dependencies (show/hide).
- Diff status (all / changed only / added / removed / modified).
- AI overlays (none / explain / walkthrough / both).
- Heatmap (none / complexity / churn / fan-in).
- “Show containment” wires.

Filters are per canvas and persist. A filter that hides the selected node’s kind keeps the selection visible with a “hidden by filter” badge.

### 8.4 Layout controls

- **Arrange map** — global re-layout with animation; undoable.
- **Tidy selection** — local re-layout of the selected subtree.
- **Align / distribute** — for pinned manual layouts (optional v1.1).
- **Reset positions** — deletes stored positions for the canvas; next layout is fresh.
- **Export layout** — writes `.tessera/layout.json`; **Import layout** applies it.

---

## 9. Diff overlay UX

### 9.1 Entry points

- **Source Control** view: “Open in Tessera” on a changed file, or “Review Changes on Map” for the working tree.
- **Command palette**: `Tessera: Diff Working Tree`, `Tessera: Diff Commit…`, `Tessera: Diff Range…`, `Tessera: Diff Pull Request…`.
- **Timeline / Git graph**: context menu on a commit.
- **After an agent run**: automatic “Agent session diff” canvas (opt-in setting).
- **PR link**: paste a GitHub PR URL in the PR picker.

### 9.2 Diff sidebar

```
DIFF
af8c386d5e10eaa4b8cb687c4f5b05893a7ae0ce        ×
Story traces 1          Structure
14 changed scopes · 4 files   🔍 search   — hide whitespace   ✕ Stop isolating
‹ 11/21 ›
Kind: Signatures  Structures  [All]
Access: Public  Package-private  [All]
Collapse: Architecture Package Module [Code]
▾ doc: fix transcription bug in ugrep benchmark command   +70 −69 MODIFIED
  ▾ Cargo.lock                                            +1 −1 MODIFIED
  ▾ README.md                                             +1 −1 MODIFIED
  ▾ crates                                                +1 −8 +42 −16
    ▾ regex
      ▾ src
        ▾ literals.rs
          ƒ Extractor                                      +2 −2 MODIFIED
          {} union                                        +1 MODIFIED
          ƒ TSeq                                          +2 −6 −6 MODIFIED +5
            ƒ choose                                      +8 −3 MODIFIED
            ▾ tests                                       +1 +4 −24 −10 MODIFIED ↓
```

- Header: ref hash/short SHA, close, base selector.
- **Story traces** vs **Structure** tabs: Story traces are AI-authored narratives of the diff; Structure is the file/symbol tree.
- Changed scope count and file count.
- Search filters the tree; “hide whitespace” affects text hunk summaries, not the graph.
- **Isolating** toggle: when on, the map shows only changed scopes plus direct neighbors; “Stop isolating” restores full context.
- Filters: Kind (signatures/structures/all), Access (public/package-private/all), Collapse level.
- Tree rows: kind icon, name, diff stats (`+/-`, modified/added/removed), chevron, “↓” for moved, “M” for modified.
- Selecting a row selects the node on the map, opens the scope detail card, and syncs the code panes.

### 9.3 Scope detail card

Floating over the map when a changed scope is selected:

```
DIFF · SELECTED SCOPE                        ‹ 16/26 › ×
ƒ choose
src/literals.rs
This scope is modified versus the compared ref.
[Exact] [With Context]
```

- Prev/next cycles through changed scopes.
- **Exact** shows only the changed node and its immediate edges.
- **With Context** shows changed nodes + 1 hop.
- A one-line machine-generated summary of the change category (modified signature/body, added, removed, moved) — not AI unless Story traces are on.

### 9.4 Map treatment

- Added nodes: green fill tint, solid outline, `+` badge.
- Removed nodes: red dashed outline, 25% fill, retained in place; their wires are dashed and end at a small tombstone marker.
- Modified nodes: orange diagonal hatch, orange left bar; signature changed vs body changed vs both shown in the card.
- Moved nodes: blue outline with a small displacement arrow from old to new position.
- Edges: added green, removed red dashed, retargeted orange.
- Unchanged nodes dim to 35% when “isolate changes” is on; they remain visible for context.
- The map never re-lays-out because of a diff; positions come from the current canvas. Removed nodes keep their last position.
- A **timeline scrubber** (optional, v1.1) steps through commits in a range and animates the diff.

### 9.5 Before/after code

- Double-clicking a changed node (or `Enter`) opens a split diff in the editor area:
  - Left: `BEFORE <ref>`; right: `AFTER` (or working tree).
  - Inline change highlighting matching the semantic node range, not only line diff.
  - Scroll sync; “Open full file” and “Open normal diff” actions.
- The diff panes are read-only `tessera-diff:` virtual documents opened in VS Code's built-in diff editor; editing goes through the normal editor. The in-map ghost overlay is the only diff surface drawn by the webview.
- For a PR, the after side is the PR head; the before side is the merge base.

### 9.6 PR flow

1. User runs **Diff Pull Request…** and pastes `https://github.com/owner/repo/pull/123` or picks from the current repo.
2. Extension authenticates with GitHub (VS Code auth provider, `repo` scope) only if needed.
3. It fetches PR metadata (base SHA, head SHA, files) via the GitHub API.
4. It fetches the two commits into the local repo (`git fetch` of base/head, no working-tree mutation) and indexes them into temporary graph snapshots.
5. It opens a Diff canvas with the PR title as the tab name and a PR badge.
6. Review comments can be listed in the sidebar; clicking one selects the commented node/range.
7. “Open on GitHub” hands off to the browser.

### 9.7 Agent session diff

- Starting an agent from the map records a snapshot (graph revision + git HEAD).
- As the agent edits files, the watcher re-indexes and computes a live diff against the snapshot.
- The map shows a **live** badge; changes pulse once when they appear.
- The sidebar groups changes by “since dispatch”; a session timeline lists edit batches.
- “Accept session” clears the snapshot (changes remain in the working tree); “Revert session” is a normal git operation offered as a command, never automatic.
- If the agent touches an unexpected area, the blast-radius overlay highlights it.

---

## 10. AI overlays UX

### 10.1 Principles

- AI output is a **document** (Markdown/JSON) plus an **overlay layer** of anchors.
- The base map never changes appearance because of AI. Overlays use dashed rings, pins, halos and path ribbons.
- Every claim that is rendered as a link must resolve. Broken links are shown as plain text with a warning, not silently attached to the nearest node.
- AI overlays are optional; the product is fully usable with AI disabled.

### 10.2 Overlay sidebar

```
AI OVERLAYS
‹  Read   Edit   Raw
[ 2/39 ]  How a Record Reaches a Logger        ⤢ Isolate canvas  ×
SECTION  Call Site Macros                       ‹ 2/39 ›
The level macros expand in the caller’s crate. Each rewrites the call into
a level check and a single call into the private API, so nothing else runs
when the record is filtered out.

▾ CALL SITE MACROS
  The level macros …
  src/macros.rs                                  +1
▾ PRIVATE API BRIDGE
  Hidden entry point every expansion lands in …
  src/__private_api.rs::log
  src/__private_api.rs::log_impl
▾ RECORD CONSTRUCTION
  …
```

- **Read** renders the Markdown with clickable construct links.
- **Edit** opens the Markdown source in a textarea or the real editor (`.tessera/docs/...md`).
- **Raw** shows the overlay JSON (anchors, camera, groups) with validation status.
- Header: previous/next overlay, title, step counter, isolate, close.
- Steps/groups match the walkthrough JSON; the map highlights the current group.
- Clicking a link pans/zooms to the construct and selects it; the code pane/editor opens on demand (setting: “Open code on citation click”).
- A “pin” action keeps a callout on the map at the anchored node.

### 10.3 Explain overlay

- Generated for a scope (selection, package, file, diff, or whole repo).
- Structure: title, summary, sections, claims, each with `anchorIds` or `ranges`.
- Rendered as a readable document, not a chat transcript.
- Citations are inline links in prose; hovering shows the construct signature; clicking pans.
- The map shows numbered pins for sections; selecting a section dims non-anchored nodes.
- “Regenerate”, “Edit”, “Export Markdown”, “Copy citations”.

### 10.4 Walkthrough overlay

- A sequence of steps grouped into sections.
- Player in the sidebar: previous/next/play/pause, progress, speed (0.5×/1×/2×), loop.
- Each step:
  - Narration text.
  - Highlight set (node IDs, edge IDs).
  - Camera target (fit nodes, center, zoom).
  - Optional “isolate” flag.
- The map draws a glowing path ribbon through the highlighted constructs; step markers are numbered.
- “Follow” mode keeps the camera on the current step; “Free” lets the user pan without losing the step.
- At the end, a summary card with links to each section.
- The overlay is stored as JSON plus Markdown under `.tessera/overlays/walkthroughs/`.

### 10.5 Diff narratives

- **Story traces** tab in the Diff sidebar: an AI-authored, citation-bearing narrative of the change, grouped by intent (not by file).
- Each claim links to a changed node/range and optionally a before/after hunk.
- “Structure” remains the deterministic tree; switching tabs never loses selection.
- A diff narrative can be generated for a commit, range, PR or agent session.
- If citations fail validation, the claim is marked “unanchored” and excluded from the map’s path overlay.

### 10.6 Overlay storage

```
.tessera/
  config.toml                 # optional, committed
  docs/
    explain/
      how-a-pattern-becomes-a-list-of-paths.md
    diff/
      af8c386-story.md
  overlays/
    explain/<slug>.json
    walkthroughs/<slug>.json
    diff/<sha>.json
  layout.json                 # optional, user-shared layout
  .gitignore                  # ignores cache/, not docs/overlays by default
```

- Markdown frontmatter records: title, scope anchor IDs, model/provider, generated-at, base revision, overlay schema version.
- JSON records anchors and camera keyframes; it is the machine-readable source of truth for the player.
- Users choose whether `.tessera/docs` and `.tessera/overlays` are committed. The extension never commits automatically.
- Overlays are invalidated when their base revision is far behind; the UI shows “generated against <rev>; 42 nodes changed since” with a **Refresh** action.

---

## 11. Agent dispatch UX

### 11.1 Entry points

- **Command**: `Tessera: Dispatch Agent…` (with selection context).
- **Hover card / Inspector**: “Send to Agent”.
- **Diff sidebar**: “Review with Agent”.
- **Terminal profile**: open an Tessera Agent terminal directly.

### 11.2 Dispatch sheet

A quick pick / multi-step input:

1. **Agent**: Claude Code, Codex, Custom command (configured), or “Copy prompt”.
2. **Task**: Explain selection, Review diff, Implement change, Write walkthrough, Custom.
3. **Context**: selection only, selection + 1 hop, current canvas, diff + callers, whole package.
4. **Model/permissions**: inherited from the agent CLI; the extension does not proxy credentials.
5. **Open in**: terminal panel (default) or external terminal.

On confirm:

- A terminal opens with `TESSERA_WORKSPACE`, `TESSERA_SOCKET`, `TESSERA_CANVAS_ID`, `TESSERA_SELECTION`, and `PATH` including the bundled `tessera` CLI.
- A prompt is written to a temp file and inserted into the terminal input buffer (not executed until the user presses Enter, unless “auto-run” is explicitly enabled).
- The prompt tells the agent to use `tessera` CLI/MCP tools for ground truth and to write overlay files for explanations.
- A new **Agent session** canvas is created in “snapshot” mode.

### 11.3 Context pack

The pack is a JSON/Markdown bundle containing:

- Selection node IDs, kinds, signatures, file ranges.
- 1–N hop neighbors with edge kinds.
- Source excerpts (configurable lines; default 40 per node, max 40k tokens).
- Current diff (if any) with changed nodes and hunks.
- Canvas filters and camera (so the agent understands what the user is looking at).
- Repository conventions discovered from `AGENTS.md`, `CLAUDE.md`, `.cursor/rules`, `README` (optional, opt-in).
- A “do not invent node IDs” instruction and the CLI/MCP usage examples.

The pack is available via `tessera context --canvas <id> --selection <ids>` and as an MCP resource. It is never sent anywhere by the extension; the agent decides.

### 11.4 Live review

- File saves trigger incremental indexing.
- The Agent session canvas shows a live diff against the dispatch snapshot.
- The sidebar lists “changes since dispatch”, grouped by file and construct.
- Clicking a changed node opens before/after; “Open full diff” hands off to VS Code’s diff.
- The user can annotate a change (“keep”, “revert”, “ask agent”) — annotations are stored locally and can be included in the next prompt.
- The extension never auto-commits, auto-stages or auto-reverts.

---

## 12. Theming and visual design

This section is a summary. [09-design-system.md](09-design-system.md) is the source of truth for design tokens, canvas visual grammar, component specs, motion and design QA.

### 12.1 Theme contract

The webview must work in Dark, Light, High Contrast Dark and High Contrast Light. It consumes VS Code CSS variables:

```
--vscode-editor-background
--vscode-editor-foreground
--vscode-panel-border
--vscode-focusBorder
--vscode-descriptionForeground
--vscode-textLink-foreground
--vscode-charts-blue/green/orange/red/purple/yellow
--vscode-gitDecoration-addedResourceForeground
--vscode-gitDecoration-modifiedResourceForeground
--vscode-gitDecoration-deletedResourceForeground
```

- Accent hues for construct kinds come from the semantic palette in [09-design-system.md](09-design-system.md) §4, which is derived from theme chart colors where possible and falls back to a bundled palette.
- Diff colors use Git decoration colors where available.
- AI overlays use the info accent plus a dashed/pinned treatment defined in 09, so they never read as diff colors.
- Contrast: text ≥ 4.5:1; borders ≥ 3:1; selected outline ≥ 3:1 against both fill and background.
- No pure black or pure white backgrounds in the map; the canvas uses a slightly lifted surface.

### 12.2 Typography

- UI: VS Code UI font (`--vscode-font-family`), 12–13 px.
- Code/signatures: VS Code editor font (`--vscode-editor-font-family`), 11–12 px.
- Block names: medium weight; qualified names: regular, dim.
- Labels truncate with a middle ellipsis on qualified names and an end ellipsis on names.

### 12.3 Icons

- Use codicons where a VS Code equivalent exists; custom SVG glyphs for construct kinds (16×16, 1.5 px stroke, currentColor).
- Icons are shape-coded, not color-only; each kind has a distinct silhouette for color-blind users.

---

## 13. Accessibility

- Full keyboard model:
  - `Tab`/`Shift+Tab` cycles blocks in spatial order (top-left to bottom-right, container-aware).
  - Arrow keys move to the nearest neighbor in that direction.
  - `Enter` opens source; `Space` selects; `I` isolates; `Alt+F` focus; `Esc` up/close.
  - `Ctrl/Cmd+K` opens a command menu for the focused block.
- Screen reader:
  - The webview exposes an ARIA tree/grid mirror of the visible graph (`role="tree"`), with node names, kinds, and edge summaries.
  - Selection changes announce “Selected function push, 4 callers, 2 dependencies.”
  - Diff mode announces added/removed/modified counts.
- Reduced motion: no animated camera, no pulsing, no dash animation.
- High contrast: thicker borders, no hatch patterns (use badges and icons instead), focus ring always visible.
- Zoom: the map supports 50–300% UI scaling independent of canvas zoom; the top bar wraps at narrow widths.
- No information is conveyed by color alone: every diff/AI state has an icon or pattern.
- The Trace panel and Diff sidebar are real focusable DOM, not canvas-drawn, so they work with screen readers.

---

## 14. Command, menu and keybinding surface

Full tables are in [08-appendix.md](08-appendix.md). The essential commands:

| Command | Default key | Where |
|---|---|---|
| `tessera.openMap` | `Ctrl/Cmd+Shift+M` | Command palette, editor title |
| `tessera.focusSelection` | `Ctrl/Cmd+Shift+.` | Editor context menu, map |
| `tessera.traceSelection` | `Ctrl/Cmd+Shift+T` | Editor context, hover card |
| `tessera.isolateSelection` | `I` (map) | Map |
| `tessera.showBlastRadius` | `Ctrl/Cmd+Shift+B` | Editor context |
| `tessera.diffWorkingTree` | — | SCM title |
| `tessera.diffCommit` | — | Git graph context |
| `tessera.diffPullRequest` | — | Command palette |
| `tessera.explainSelection` | — | Editor context, map |
| `tessera.walkthroughSelection` | — | Map |
| `tessera.dispatchAgent` | — | Map, editor context |
| `tessera.reindex` | — | Command palette |
| `tessera.exportMap` | — | Map |

Menus:

- **Explorer context**: “Show in Tessera”, “Trace”, “Explain”.
- **Editor context**: “Show in Tessera”, “Trace Callers”, “Blast Radius”, “Explain This”.
- **Editor title**: map icon when a supported file is active.
- **SCM title**: “Review Changes on Map”.
- **Git commit context**: “Open Commit on Map”.
- **View title**: refresh, filters, layers, more.

---

## 15. Settings that shape UX

Defaults chosen for calm first-run. Full reference in [08-appendix.md](08-appendix.md).

| Setting | Default | Effect |
|---|---|---|
| `tessera.enabled` | `true` | Master switch |
| `tessera.indexOnOpen` | `true` | Auto-index trusted workspaces |
| `tessera.languages` | `["rust","typescript","javascript","python","java","go"]` | Enabled adapters |
| `tessera.java.sourceRoots` | `[]` | Extra Java source roots (beyond Maven/Gradle) |
| `tessera.java.indexGenerated` | `true` | Index generated sources that exist on disk |
| `tessera.go.indexVendor` | `false` | Index `vendor/` internals instead of treating as boundary |
| `tessera.go.useGoList` | `false` | Offline `go list` refinement (never downloads) |
| `tessera.exclude` | `[]` | Extra globs excluded from indexing |
| `tessera.map.defaultLevel` | `"architecture"` | First canvas level |
| `tessera.map.followEditor` | `true` | Editor cursor selects map node |
| `tessera.map.focusMode` | `true` | Dim unrelated nodes on selection |
| `tessera.map.showExternalDependencies` | `true` | External package blocks |
| `tessera.map.animateFlow` | `false` | Animated wire dashes |
| `tessera.map.codeLines` | `6` | Lines shown at Code LOD |
| `tessera.diff.isolateChanges` | `true` | Diff mode isolates changes |
| `tessera.diff.openCodeOnSelect` | `false` | Auto-open before/after |
| `tessera.ai.provider` | `"vscode-lm"` | AI backend |
| `tessera.ai.model` | `""` | Model id; empty = picker |
| `tessera.ai.consent` | `"ask"` | `ask`/`always`/`never` for cloud calls |
| `tessera.ai.openCodeOnCitation` | `true` | Citation click opens editor |
| `tessera.agent.default` | `"claude-code"` | Terminal profile |
| `tessera.agent.autoRunPrompt` | `false` | Insert vs execute prompt |
| `tessera.mcp.enabled` | `true` | Expose MCP server |

---

## 16. Empty, loading and error states

| State | UI |
|---|---|
| No workspace | “Open a folder to build a map.” Button: Open Folder |
| Untrusted workspace | Trust prompt; explanation that source is parsed locally |
| Unsupported languages only | List of supported languages; “Request an adapter” link |
| Indexing | Staged progress in status bar + faint canvas skeleton |
| Partial index | Map renders known nodes; “still settling” shimmer; banner with skipped files |
| Sidecar crashed | Banner: “Map engine stopped. Restart?” with logs link; map remains interactive on last snapshot |
| Layout failed | Blocks shown in a deterministic grid fallback; “Report layout issue” |
| AI unavailable | Explain/walkthrough actions disabled with tooltip; map fully usable |
| AI call failed | Inline error in overlay pane; retry; no partial claims anchored |
| Diff base missing | Prompt to fetch/commit; explain that the ref is not local |
| PR auth denied | Fallback to local commit diff if available; link to auth |
| Overlay stale | “Generated against an older revision” banner with changed-node count |

Every row's copy, action and "what still works" text comes from the error-copy table in `06 §12.1` (engine and webview) or from `09 §5.10` (canvas states). A new failure state adds a row there, not a string in a component.

---

## 17. UX acceptance tests

1. A new user can open a repo, reach Architecture, hover a block, select it, and open the source without reading documentation.
2. Switching Architecture → Code preserves the selected node’s screen position; no disorientation.
3. Isolating a function and closing the canvas returns to the exact previous camera and selection.
4. Reopening the workspace after a code change keeps unchanged nodes in place; new nodes appear near neighbors.
5. A diff of a 50-file commit can be filtered to public signatures and reviewed without opening a text diff.
6. Clicking any citation in an AI overlay pans to the cited construct; a deliberately broken citation is visibly flagged.
7. A walkthrough’s step 7 can be entered directly from the group list; the player and map stay in sync.
8. Keyboard-only: open map, search a symbol, select, trace callers, open source, go back — all without a mouse.
9. High-contrast mode: diff states remain distinguishable without color.
10. With AI disabled, every non-AI surface behaves identically.
