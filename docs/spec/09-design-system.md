# 09 — Design system and visual language

This is the design source of truth for the extension. It defines the *look and feel* the agent must build, so the product does not ship as a generic graph viewer with default VS Code widgets. It is original work: do not copy etchpad's logo, palette, icons, screenshots or copy.

The design system has four layers:

1. **Brand** — name, voice, logo, iconography, personality.
2. **Foundations** — color, type, spacing, radius, elevation, motion.
3. **Canvas visual grammar** — how code becomes blocks and wires at every LOD.
4. **Product components** — top bar, panels, cards, overlays, dialogs, states.

Every token here maps to a CSS custom property and a TypeScript constant so the webview, the extension tree views and exported images stay consistent.

---

## 1. Design intent

### 1.1 The feeling

> A quiet instrument for reading a large codebase.

The map should feel like a **precision tool**, not a dashboard and not a toy. Dense but calm. Everything is legible at rest; color is information, not decoration. Motion explains spatial change, then gets out of the way.

Three adjectives drive every decision:

- **Spatial** — position and containment carry meaning. Zooming is moving through a place, not switching pages.
- **Legible** — a block can be read at a glance: what it is, how big it is, what it touches.
- **Honest** — uncertainty is shown, never hidden. Derived facts and AI opinions look different.

### 1.2 Design principles

1. **The map is a surface, not a slideshow.** No gratuitous animation, no auto-panning, no parallax.
2. **Structure before detail.** At every zoom level, the dominant thing is the shape of the system, not text.
3. **One grammar, six languages.** A Java record and a Go struct read as the same kind of thing. Language identity is a glyph and a tint, not a different layout.
4. **Derived vs inferred is visible.** Derived edges are solid; inferred edges are dashed and desaturated; AI overlays sit above the map in a distinct treatment.
5. **Never color-only.** Every state also has a shape, pattern, icon or label (WCAG + color-vision deficiency).
6. **Quiet chrome, loud content.** The UI frame recedes; the blocks and wires are the subject.
7. **Respect the host.** Use VS Code fonts, theme variables, focus rings, reduced motion and high contrast. The map should feel native to the editor, not pasted into it.
8. **Spatial memory is sacred.** Camera and positions change only when the user asks. No surprise re-layout.

### 1.3 What it must not look like

- Not a node-link graph from a physics demo (random hairball, rainbow edges).
- Not a Trello board of rounded cards with drop shadows.
- Not a terminal-green hacker theme.
- Not a "AI magic" purple-gradient product.
- Not IBM Carbon/Material pasted in. Use VS Code tokens; add only what the canvas needs.

---

## 2. Brand

### 2.1 Name and mark

The product is **Tessera**. A *tessera* is a single tile in a mosaic: each block is one tile, and together they form the map. The name is original and does not use "etchpad", "etch", or their logo. Attribution to etchpad as the conceptual inspiration is handled in `../../CREDITS.md`, not in the product name.

Alternatives considered: Cairn, Holon, Sextant, Cartogram, Armature. They remain unused so the identity can change before launch if needed.

**Logo concept:** a 2×2 grid of rounded tiles with one tile lifted and two orthogonal wires leaving opposite corners — one solid, one dashed. It reads at 16 px, works monochrome, and encodes "real wire + inferred wire" without text. Deliver as SVG with `currentColor`.

**Wordmark:** lowercase `tessera` in the UI font, semibold; the tile mark to the left. Do not set the wordmark in code font.

### 2.2 Iconography

- 16 px grid, 1.5 px stroke, round joins, no fills except status dots.
- Icons are line-based and monochrome; they inherit `--vscode-icon-foreground`.
- Node-kind glyphs (see §5.2) are a separate, slightly heavier set (2 px stroke) because they sit inside blocks.
- Never use emoji in the product UI.

### 2.3 Voice and microcopy

- Terse, concrete, second person. "3 callers" not "There are 3 callers."
- Name the consequence: "Re-index to see new files." Not "Index is stale."
- Uncertainty is explicit: "Best guess" / "Unresolved" / "Not indexed".
- Errors say what still works: "Map unavailable — indexing failed. Your code is unchanged."
- Numbers: `1,204` with thousands separators; durations `< 1 s`, `2.3 s`, `1 m 12 s`; sizes `482 MB`.
- Truncate with an ellipsis and always expose the full value in a tooltip/aria-label.
- Every string is a key in a bundle (`06 §2.10`); the copy above is English, not a second source. Plurals use the bundle's plural form, not `"s"` appended at runtime.

---

## 3. Foundations

### 3.1 Theme strategy

The extension is **theme-native**. It reads VS Code CSS variables and derives a small set of semantic map tokens. It must look correct in:

- Default Dark Modern, Default Light Modern
- High Contrast Dark, High Contrast Light
- Popular community themes (One Dark Pro, Dracula, GitHub Light/Dark, Solarized)
- VS Code's built-in `vscode-high-contrast` forced-colors mode

Rules:

- Never hardcode a background, text color or border color in product chrome.
- Canvas blocks use a small, theme-derived palette with guaranteed contrast; do not use raw VS Code syntax colors as block fills (they are tuned for text, not large areas).
- Provide a `data-theme="light|dark|hc"` attribute on `<html>` for cases where a CSS variable is unavailable (e.g., WebGL clear color).
- Recompute the WebGL palette on theme change; do not reload the webview.

### 3.2 Core tokens

Tokens are defined once and exported to TS (`tokens.ts`) and CSS (`tokens.css`).

```css
:root {
  /* Surfaces — map to VS Code */
  --tessera-bg:            var(--vscode-editor-background);
  --tessera-bg-elevated:   var(--vscode-sideBar-background);
  --tessera-bg-overlay:    var(--vscode-editorWidget-background);
  --tessera-bg-canvas:     var(--vscode-editor-background);
  --tessera-border:        var(--vscode-panel-border, rgba(128,128,128,.25));
  --tessera-border-strong: var(--vscode-focusBorder);

  /* Text */
  --tessera-fg:            var(--vscode-foreground);
  --tessera-fg-muted:      var(--vscode-descriptionForeground);
  --tessera-fg-disabled:   var(--vscode-disabledForeground);
  --tessera-fg-on-accent:  var(--vscode-button-foreground);

  /* Accent / interaction */
  --tessera-accent:        var(--vscode-focusBorder);
  --tessera-accent-bg:     var(--vscode-button-background);
  --tessera-selection:     var(--vscode-editor-selectionBackground);
  --tessera-hover:         var(--vscode-list-hoverBackground);
  --tessera-active:        var(--vscode-list-activeSelectionBackground);

  /* Status */
  --tessera-ok:            var(--vscode-testing-iconPassed, #3fb950);
  --tessera-warn:          var(--vscode-editorWarning-foreground, #d29922);
  --tessera-error:         var(--vscode-errorForeground, #f85149);
  --tessera-info:          var(--vscode-editorInfo-foreground, #58a6ff);

  /* Geometry */
  --tessera-radius-xs: 3px;
  --tessera-radius-sm: 5px;
  --tessera-radius-md: 8px;
  --tessera-radius-lg: 12px;
  --tessera-radius-pill: 999px;

  --tessera-space-1: 4px;
  --tessera-space-2: 8px;
  --tessera-space-3: 12px;
  --tessera-space-4: 16px;
  --tessera-space-5: 24px;
  --tessera-space-6: 32px;
  --tessera-space-7: 48px;

  /* Type */
  --tessera-font-ui:   var(--vscode-font-family);
  --tessera-font-mono: var(--vscode-editor-font-family);
  --tessera-fs-xs: 10px;
  --tessera-fs-sm: 11px;
  --tessera-fs-md: 12px;
  --tessera-fs-lg: 13px;
  --tessera-fs-xl: 16px;

  /* Motion */
  --tessera-dur-fast: 90ms;
  --tessera-dur-base: 160ms;
  --tessera-dur-slow: 260ms;
  --tessera-ease: cubic-bezier(.2,.7,.2,1);
  --tessera-ease-out: cubic-bezier(.16,1,.3,1);

  /* Elevation (overlays only; the canvas has none) */
  --tessera-shadow-1: 0 1px 2px rgba(0,0,0,.25);
  --tessera-shadow-2: 0 8px 24px rgba(0,0,0,.35);
}
```

Spacing scale is 4-based. Component padding uses `--tessera-space-2/3/4`. Do not invent arbitrary pixel values; if one is truly needed, add a token.

### 3.3 Typography

| Role | Font | Size | Weight | Line height |
|---|---|---|---|---|
| UI default | `--tessera-font-ui` | 12 px | 400 | 1.4 |
| UI label | same | 11 px | 600 | 1.3 |
| UI meta | same | 10 px | 500 | 1.3 |
| Panel title | same | 13 px | 600 | 1.3 |
| Canvas block title | `--tessera-font-mono` | 11–13 px (LOD) | 600 | 1.2 |
| Canvas signature | `--tessera-font-mono` | 10–12 px | 400 | 1.3 |
| Canvas code line | `--tessera-font-mono` | 9–11 px | 400 | 1.35 |
| Code pane | `--tessera-font-mono` | editor setting | 400 | editor setting |

- Use tabular numerals for all counts and metrics (`font-variant-numeric: tabular-nums`).
- Canvas labels are rendered as **MSDF text** (see 04) so they stay crisp under zoom; UI text is DOM.
- Never letter-space code. Only small caps-like UI labels may use `+0.02em`.
- Minimum rendered canvas text is 9 px effective; below that, switch to a mark/glyph (see LOD).

### 3.4 Elevation and borders

- The canvas is flat. Blocks are surfaces, not floating cards; no drop shadows on nodes.
- Overlays (hover card, popovers, dialogs) use `--tessera-shadow-2` and a 1 px border.
- Panels docked to the canvas use a 1 px `--tessera-border` and no shadow.
- Selection uses a 2 px accent ring plus a subtle glow; focus uses the VS Code focus ring color and a 1 px dashed inner outline.

### 3.5 Motion

| Interaction | Duration | Easing |
|---|---|---|
| Hover/press feedback | 90 ms | `--tessera-ease-out` |
| Popover in/out | 160 ms | `--tessera-ease` |
| Panel slide | 220 ms | `--tessera-ease` |
| Camera pan/zoom | 200 ms | `--tessera-ease-out` |
| LOD cross-fade | 180 ms | linear |
| Walkthrough step | 600–1200 ms camera + 200 ms fade | `--tessera-ease-out` |
| Diff ghost fade-in | 220 ms | `--tessera-ease` |

Rules:

- Respect `prefers-reduced-motion`: camera changes become instant, overlays fade without movement, walkthrough steps jump.
- Never animate layout positions on ordinary edits; only explicit "Arrange map" animates.
- No looping animation except an explicit "animate flow" opt-in on selected edges, and it must be subtle (marching dashes, 1.2 s cycle).
- No flashing above 3 Hz.

---

## 4. Color semantics

Color is assigned by **meaning**, not by language or by index.

### 4.1 Node kinds

Each kind has a **hue family**, a **glyph**, and a **border treatment**. Fill is a low-saturation tint of the hue at 12–18% over the canvas background, so blocks stay calm and text remains readable in both themes.

| Kind group | Kinds | Hue | Glyph | Border |
|---|---|---|---|---|
| Structure | workspace, package, crate, module, file, directory | slate/blue-grey | stack / bracket / folder / doc | 1 px solid, low emphasis |
| Type | class, struct, interface, trait, enum, union, type_alias | indigo | `C S I T E ∪ A` letter mark | 1.5 px solid |
| Callable | function, method, constructor | teal | `ƒ` / `λ` / `◇` | 1.5 px solid |
| Data | field, constant, static, variant | amber | dot / hash / diamond | 1 px solid |
| Meta | macro, decorator | rose | `!` / `@` | 1 px solid |
| External | external_package | grey | arrow-out | 1 px dotted |

Rules:

- Structure nodes use the most neutral tint; callables are the most saturated, because calls are the primary wire.
- A **test is a flag, not a kind** (`03 §2.1`): render it as the callable tint plus a green left edge and a check glyph. Do not give it a separate hue, and do not add a `test` entry to `nodeKindStyle`.
- Deprecated nodes are desaturated by 40% and get a strike-through name.
- Generated nodes get a diagonal hatch overlay at 8% opacity.

### 4.2 Edge kinds

| Edge | Style | Width | Arrow | Notes |
|---|---|---|---|---|
| `calls` | solid | 1.5 px | filled | primary; strongest |
| `references` | solid | 1 px | open | |
| `imports` | solid, low alpha | 1 px | none | bundled at Architecture |
| `implements` | dashed 6/4 | 1.5 px | hollow triangle | |
| `extends` | solid | 1.5 px | hollow triangle | |
| `composes` | solid | 1.5 px | diamond | Go embedding, field composition |
| `depends_on` | dotted | 1 px | none | package/module level |
| `tests` | dashed 2/3 | 1 px | open | test-to-target |
| `annotates` | dotted | 1 px | none | Java annotations, decorators |

- **Aggregates are a render layer, not an edge kind.** Package ribbons and bundled LOD edges are drawn from `AggregateEdge` (03 §9.4) and are never stored as base edges; they are not a `Confidence` tier either.
- **Confidence** modifies the style, not the hue: `exact` solid 1.5 px; `resolved` solid 1.0 px; `syntactic` dashed 8/3; `heuristic` dotted + 60% alpha. Heuristic edges are hidden by default.
- Direction is shown by arrowhead at the target; hover shows a directional chevron at midpoint.
- Edge hue follows the source kind family at 55% saturation; do not use a rainbow per edge kind. Kind is distinguished by dash/width/arrow, which survives color-blindness and high contrast.

### 4.3 Diff semantics

| State | Treatment |
|---|---|
| Added | green fill tint + solid green left bar + `+` badge |
| Removed | ghost: 35% opacity, red dashed outline, `−` badge; stays at last position |
| Modified | amber hatch overlay + amber left bar; split by bit (signature/body/visibility) |
| Moved | blue dashed outline + move arrow badge; position changes only when the user asks |
| Renamed | modified + name shows `old → new` on hover |
| Unchanged | dimmed to 55% in isolate-changes mode |
| Conflict | red/amber stripe pattern + warning icon |

- Never rely on red/green alone: every diff state has a badge glyph (`+ − ~ →`).
- Ghost edges: removed edges drawn as 1 px red dotted lines at 30% opacity.
- Before/after panes use `diffEditor` token colors, not custom red/green.

### 4.4 Overlay semantics

- **AI content lives above the map, never inside node fills.** Overlays use a distinct surface (`--tessera-bg-overlay`), an "AI" chip, and a thin accent stripe in `--tessera-info`.
- Citation links use the accent color with a link underline; unanchored claims use a warning icon and italic text.
- Diff narrative uses the diff palette; walkthrough highlights use a temporary accent glow, not a permanent fill.

### 4.5 Contrast targets

- Body text ≥ 4.5:1; large canvas titles ≥ 3:1; graphical objects (wires, glyphs) ≥ 3:1 against the canvas.
- Focus indicators ≥ 3:1 against adjacent colors and at least 2 px thick.
- In high contrast, all wires become 2 px and use the system `CanvasText` color with pattern differentiation.
- Validate every token pair in light, dark and HC with an automated contrast test in CI.

---

## 5. Canvas visual grammar

This is the heart of the design. The canvas is not a generic graph; it is a **nested, labeled diagram** whose geometry encodes containment and whose wires encode references.

### 5.1 The block

A block is a rounded rectangle with:

```
┌──────────────────────────────────────────┐
│ ▸ [glyph] Name                    [badge]│  ← title row (11–13 px mono, 600)
│   signature or qualified name (10 px)    │  ← meta row (optional by LOD)
│   ┌─────────────┐  ┌─────────────┐       │  ← child blocks / chips
│   │ child       │  │ child       │       │
│   └─────────────┘  └─────────────┘       │
└──────────────────────────────────────────┘
```

- Radius: container 8 px, leaf 5 px, chip 3 px.
- Fill: kind tint at 12% over canvas; 1 px border at 22% of the kind hue.
- Title row height 22 px; padding 8 px; gap between children 8 px; container padding 10 px.
- A block's width/height is computed by the layout, not fixed; the design specifies minimums (leaf 120×36, container header 24 px + children bounds + padding).
- Hover: border brightens to 60%, a 1 px accent inner ring appears, cursor is pointer. No scale-up (avoids jitter).
- Selected: 2 px accent ring, 1 px offset, subtle 8% accent glow; label stays.
- Focused (keyboard): 1 px dashed inner ring inside the selection ring.
- Dimmed (focus mode): opacity 0.35, no pointer events unless hovered with Alt.

### 5.2 Node glyphs

A compact, monochrome glyph set rendered inside the title row at 12×12 px (14 px at Code LOD):

| Glyph | Meaning |
|---|---|
| `▣` | workspace |
| `{}` | package / crate / module namespace |
| `▤` | file |
| `▸` | directory |
| `C` | class |
| `S` | struct |
| `I` | interface |
| `T` | trait |
| `E` | enum |
| `∪` | union |
| `A` | type alias / annotation |
| `ƒ` | function |
| `λ` | method |
| `◇` | constructor |
| `•` | field |
| `#` | constant / static |
| `!` | macro |
| `@` | decorator |
| `◆` | variant |
| `✓` | test |
| `⇥` | external package |
| `◎` | entrypoint |

Glyphs are drawn from a single sprite atlas for canvas performance. In DOM panels, use the matching 16 px SVG icons.

### 5.3 LOD bands

The design defines exactly what is visible at each level. Continuous zoom interpolates opacity and size; blocks do not abruptly pop. The band boundaries and anchor scales are defined once in [04-layout-and-rendering.md](04-layout-and-rendering.md) §6.2; the headings below only name the bands.

**Architecture**

- Show: workspace roots, packages/build modules, top-level directories, external package boundaries.
- Hide: files, types, members.
- Block: header + a **density strip** (up to 12 vertical ticks representing files, colored by dominant kind) + dependency count.
- Wires: bundled ribbons between packages, width by edge count; only `imports`/`depends_on`/`calls` aggregates.
- Labels: package name only; counts on hover.

**Package**

- Show: packages/modules, directories, files, external boundaries.
- Block: header + a **file chip grid** (small chips with kind tint) or a density strip when > 24 files.
- Wires: per-file imports/references, lightly bundled.
- Labels: file names at ≥ 11 px effective.

**Module**

- Show: files, top-level types, their members as **chips**, signatures.
- Block: header + member chip rows; a type block expands into members when the camera centers on it.
- Wires: calls/references/implements between types and members; internal file edges are shown.
- Labels: type name + signature; member chips show name and kind glyph.

**Code**

- Show: the selected declaration's **source lines** (configurable 0–12, default 6) rendered as a code surface with syntax coloring derived from the theme, plus member blocks.
- Block: title + code lines; line numbers in the gutter; changed lines get a diff bar.
- Wires: call sites attach to the specific line/range at the block edge; hover a wire to highlight the exact span.
- Labels: full code; no truncation below 9 px (zoom in instead).

Transitions:

- Interpolate block size and opacity over one band width (e.g., 0.3 → 0.35).
- Labels cross-fade: out at 9 px, in at 10 px.
- Child chips fade in as the parent grows; never reflow text mid-transition.

### 5.4 Containment and nesting

- Containment is shown by **spatial nesting**, not by arrows. A file sits inside its directory; a method sits inside its type.
- Parent border is 1 px at 22% hue; the header is a 22 px band. Children are inset by 10 px.
- When a parent is collapsed, it shows a child-count badge and a mini density strip; when expanded, children animate into place (only on explicit expand, not on zoom).
- Cross-container edges route around the outside of containers and enter through the nearest edge; they never cut through an unrelated block.
- A "containment trail" (breadcrumb) is always visible and mirrors the nesting.

### 5.5 Wires

- Orthogonal routing with 8 px rounded corners; no diagonal spaghetti except short 45° stubs at ports.
- Ports: the side of the block nearest the target, offset to avoid overlap; multiple edges fan out with 6 px spacing.
- Bundles: at Architecture, edges between the same two packages merge into a ribbon; hovering expands the bundle into its members in a temporary fan.
- Self-edges (recursion) loop out and back on the same side with a 12 px radius.
- Bidirectional pairs offset by 4 px and get arrows on both ends.
- Crossing minimization: minimize crossings during routing; when unavoidable, a 2 px bridge gap marks the crossing.
- Edge labels appear only on hover or when selected, except aggregate counts at Architecture.

### 5.6 Selection and focus

- Selecting a node:
  - incident edges animate to 100% and others dim to 20%;
  - the node gets the selection ring;
  - a one-hop halo (a soft 8 px glow) marks direct neighbors;
  - the inspector opens (if not already).
- Focus mode (`Alt+F`): everything not in the selected node's 1-hop subgraph dims to 35%; edge labels for the subgraph appear.
- Hover preview: a temporary 1-hop highlight at 60% intensity, reverted on leave. Hover never changes selection.
- Multi-select: each selected node gets a ring; the union subgraph is highlighted; the inspector shows an aggregate summary.

### 5.7 Diff on the map

- Isolate-changes mode: unchanged nodes dim to 55%, changed nodes keep full color; ghosts for removed nodes at last position with 35% opacity.
- A **change ribbon** at the top of the canvas shows counts: `+2 added · −1 removed · ~9 modified · →0 moved`.
- Modified nodes show a hatch and a bit badge on hover (`sig`, `body`, `vis`).
- Selecting a changed node opens the before/after panes and highlights the exact hunks.
- Blast-radius overlay: a dashed halo ring at depth N around the selected change, with a legend; depth is adjustable 1–5.

### 5.8 AI overlays on the canvas

- Explain: cited nodes get a small `✦` pin in the corner; hovering shows the claim. The overlay panel lists claims; clicking a claim focuses the node(s).
- Walkthrough: a **path ribbon** connects the step's anchors in order, with numbered step badges; the current step glows, future steps are 40% opacity.
- Diff story: changed nodes cited by the narrative get a numbered badge matching the story list.
- AI overlays never recolor base nodes or add wires to the base graph. The ribbon/pins are a separate render layer above edges.

### 5.9 Chrome on the canvas

- **Top bar** (inside the webview): canvas tabs on the left, LOD tabs (Architecture/Package/Module/Code) center, zoom controls + fit + help on the right. Height 40 px. Uses `--tessera-bg-elevated` with a 1 px bottom border.
- **Breadcrumb** under the top bar: `workspace / package / module / file / type`; truncates from the middle; each segment is a button.
- **Minimap** bottom-right, 160×110 px, toggleable; shows the viewport rectangle and diff hotspots.
- **Zoom HUD** bottom-left: current LOD name, zoom %, node/edge counts; click to open performance stats.
- **Legend** collapsible bottom-left above the HUD: edge kinds and diff states as small samples, not color swatches alone.
- **Left rail** (optional, activity-bar-like inside the map): search, trace, layers, overlays. 36 px wide, icon buttons with tooltips.

### 5.10 Empty, loading and error states on the canvas

- **Empty workspace**: centered illustration of an empty block; "No supported files found"; supported languages listed; "Rescan" and "Open settings" buttons.
- **Indexing**: a skeleton map of shimmering placeholder blocks (respect reduced motion → static skeleton), a progress bar with stage name, and a "Continue in background" action.
- **Index error**: a calm error card with the failing stage, a "Retry", "Show logs", and "Copy diagnostics" action; the rest of VS Code keeps working.
- **No selection**: the inspector shows a short "Select a block to inspect it" with three example shortcuts.
- **AI unavailable**: the Explain button is disabled with a tooltip explaining why and a "Configure model" link; the map is unaffected.
- Error card copy and its single primary action come from the table in `06 §12.1`; this section only decides placement and tone.
- **Offline + cloud model**: a banner explains that the chosen model needs network, with "Use local model" if Ollama is configured.

---

## 6. Product components

All components are React + CSS modules (or vanilla CSS with tokens) inside the webview, except the tree views which are native VS Code `TreeDataProvider`s styled by the host.

### 6.1 Top bar

- 40 px tall, sticky.
- Left: canvas tabs (max 6 visible, overflow menu), each with a close button; active tab has an accent underline.
- Center: segmented LOD control with four segments; the active segment is filled; a thin continuous-zoom indicator sits beneath.
- Right: search, layers, fit, zoom out/in, help, more (⋯).
- Keyboard: `Ctrl/Cmd+1..4` switches LOD; `Ctrl/Cmd+W` closes the active canvas with confirmation if pinned.

### 6.2 Breadcrumb

- 28 px tall, mono 11 px, `/` separators.
- Each segment truncates with an ellipsis; the last segment is bold.
- Clicking a segment focuses that container; `Alt+↑` goes up one level.
- A small "copy path" action appears on hover.

### 6.3 Hover card

- Max width 360 px; appears after 250 ms hover, offset 12 px from the cursor; flips to stay in viewport.
- Contents:
  - title row: glyph, name, kind label, visibility pill, language tag;
  - qualified name in mono, truncated with tooltip;
  - signature (mono, wraps to 3 lines max, "more" expands);
  - metrics row: `2 callers · 5 refs · 3 deps · 42 LOC`;
  - actions: **Explore**, **Callers**, **Dependencies**, **Pin**, **Open source**.
- Actions are real buttons, keyboard reachable when the card is pinned; the card becomes interactive only after it is pinned (avoids hover traps).
- Never blocks the pointer over the node; moving away dismisses unless pinned.

### 6.4 Inspector panel

- Docked right, 360 px default, resizable 280–560 px.
- Sections: Identity, Signature, Metrics, Relationships (callers/callees/implements/tests), Source preview, Overlays.
- Relationship rows are clickable and focus the map; counts are tabular.
- A "Pin" toggle keeps the inspector on the selected node while the camera moves.
- Empty state as in §5.10.

### 6.5 Trace / Interaction panel

- Docked right or bottom; designed as a two-column interaction view:
  - left: the selected construct's source preview with the relevant ranges highlighted;
  - right: a tree of callers/callees/references/implementations/tests, grouped by kind.
- Toolbar: Members, Order (call order / name / file), Traced (all / public / changed), Signatures toggles; a filter field.
- Caller rows show **part usage**: which fields/arguments each caller reads or passes, as chips.
- Cycle controls: `‹ 2 / 9 ›` to step through multiple call sites of the same caller; "go to" opens the exact range.
- Selecting a row highlights the corresponding block and wire on the map, without moving the camera unless "follow" is on.
- The panel has a compact mode for narrow widths (tree only, source opens on demand).

### 6.6 Diff panel

- Docked left (or right, user preference), 300–420 px.
- Header: base/head labels, a swap button, "Stop isolating", and a diff stats summary.
- Tabs: **Story traces** (AI narrative, if present) and **Structure** (semantic tree).
- Filters: Kind (multi-select), Access (public/protected/package/private), Collapse (none/depth 1/depth 2), plus a text filter.
- Changed-scope tree: directories → files → constructs, each with `+n −m ~k` counts and a status glyph.
- Selecting a scope isolates it on the map and opens the scope card.
- Scope card: name, kind, Exact / With context toggle, counts, "Open full file", "Explain", "Add to walkthrough".
- Before/after panes open beside the map; they use the editor diff colors and show semantic ranges, not just text hunks.

### 6.7 Overlay panel (AI)

- Docked right, 380 px, or full-height beside the map.
- Header: overlay title, model chip, generated-at, base revision, staleness badge, refresh action.
- Tabs: **Read**, **Edit**, **Raw**.
  - Read: rendered Markdown with inline citation chips; each chip focuses the map.
  - Edit: a plain textarea/Monaco-lite editor with validation on save; errors are listed inline.
  - Raw: the JSON payload with a copy button.
- Footer: "N claims · M citations · 0 unanchored"; unanchored claims listed with a warning.
- A "Regenerate" action is explicit and shows a token/cost estimate.
- The panel never auto-scrolls the map unless the user clicks a citation.

### 6.8 Walkthrough player

- A bottom sheet, 96–140 px tall, spanning the canvas.
- Contents: group title, step `3 / 12`, narration (2–3 lines), prev/next, play/pause, speed (0.5×/1×/2×), isolate toggle, "Open source".
- A horizontal path ribbon shows steps as dots; current dot is filled; clicking a dot jumps to that step.
- Group boundaries are labeled; groups collapse in the list view.
- When playing, the camera animates between steps; any manual pan pauses playback.
- Reduced motion: steps advance without camera animation.

### 6.9 Dialogs and sheets

- Use a single modal pattern: 480 px wide (or 90% on narrow), title, body, footer with a primary and secondary action.
- Destructive actions (delete overlay, clear cache) require confirmation and name the object.
- Model picker is a searchable list with provider, model, context size and a local/cloud badge.
- Dispatch sheet: task description, scope summary, agent profile, context pack size, "Insert prompt" vs "Run" (Run disabled unless `autoRunPrompt`).
- Never stack more than one modal; use a sheet for secondary flows.

### 6.10 Toasts and status

- Toasts appear bottom-right, max 3, auto-dismiss 6 s, pause on hover.
- Types: info, success, warning, error; each has an icon and a text action.
- Long operations use the status bar item (`Tessera: indexing 42%`) and the Index view, not toasts.
- The status bar item is a single, stable element; clicking opens the Index view or the map.

### 6.11 Tree views (native)

- Map, Scopes, Overlays, Index.
- Use `ThemeIcon` IDs mapped to the glyph set; descriptions show counts.
- Scopes mirrors the canvas hierarchy and supports keyboard navigation; selecting a scope focuses the map.
- Index shows stage, counts, skipped files (with reasons), unresolved references (grouped by cause), and actions.
- Empty/error states use `TreeItem` messages with command links.

### 6.12 Command palette and quick pick

- All commands are prefixed "Tessera:".
- Quick pick for symbols/files/packages uses a two-line item: name + qualified path; a kind icon on the left.
- Recent selections appear first; `Ctrl/Cmd+Enter` opens to the side.
- Fuzzy matching is diacritic-insensitive and ranks exact > prefix > substring.

---

## 7. Layout and responsive behavior

- The map is the primary region; panels dock left/right and can be collapsed to a 40 px rail.
- Minimum usable canvas width: 480 px. Below that, panels become overlay sheets.
- Panel widths are persisted per canvas; reset via "Reset layout".
- The canvas uses the full available height minus top bar (40 px) and breadcrumb (28 px).
- On narrow widths (< 720 px), the top bar collapses LOD tabs into a dropdown and hides counts.
- The minimap hides below 640 px width; the zoom HUD compresses to a single chip.
- No horizontal scrolling of the page; only the canvas pans.
- Safe areas: 16 px padding around floating controls; 8 px gap between stacked controls.

---

## 8. Accessibility design

Design decisions that make accessibility possible; implementation requirements are in [06-vscode-protocol-nfr.md](06-vscode-protocol-nfr.md).

- **ARIA mirror**: a visually hidden (but screen-reader visible) tree mirrors the visible map: same nodes, containment, selection, diff state, and overlay pins. It updates on viewport changes with `aria-live="polite"` for selection and diff counts.
- **Keyboard model**: arrow-key spatial navigation, `Tab` cycles blocks in reading order (top-left to bottom-right, parents before children), `Enter` opens, `Esc` goes up. Every pointer action has a keyboard equivalent.
- **Focus visibility**: 2 px focus ring in `--vscode-focusBorder`, plus a 1 px inner dashed line for high contrast.
- **Reduced motion**: instant camera, no walkthrough animation, no shimmer.
- **Color independence**: nodes have glyphs; diff has badges; edges have dash patterns; legends pair swatches with labels and icons.
- **Text scaling**: UI supports 200% zoom without clipping; canvas text scales with the camera and has a minimum rendered size per LOD.
- **Screen reader announcements**: "Selected `parse_args`, 2 callers, 5 references." "Diff loaded: 2 added, 1 removed, 9 modified." "Explanation ready, 7 citations."
- **Targets**: minimum 24×24 px for pointer targets, 32×32 for primary toolbar buttons.
- **No timing traps**: toasts pause on hover/focus; no auto-dismissing dialogs; walkthrough is user-paced.

---

## 9. Design QA

A feature is design-complete only when:

1. It renders in Dark Modern, Light Modern, High Contrast Dark and one popular community theme.
2. Screenshots exist at 1280×800 and 480×800 (narrow) for each state: default, hover, selected, loading, empty, error, diff, AI overlay.
3. Contrast checks pass for text and graphical objects.
4. Keyboard-only capture shows the focus ring in every interactive element.
5. Reduced-motion capture shows no camera animation.
6. The ARIA mirror exposes the same state as the visible surface.
7. No hardcoded colors outside `tokens.css`; a lint rule enforces it.
8. Text truncation never hides the only copy of an identifier; tooltips/aria-labels carry the full value.
9. Icons are from the product set; no emoji or mismatched stroke weights.
10. Motion uses the durations/easings in §3.5; a review flags any new curve.

---

## 10. Design tokens as code

Ship tokens in three forms, generated from one source:

- `packages/design/tokens.json` — the source of truth (name, value, type, description).
- `packages/design/tokens.css` — CSS custom properties for the webview.
- `packages/design/tokens.ts` — typed constants for canvas/WebGL and tests.

```ts
export const nodeKindStyle: Record<NodeKind, KindStyle> = {
  // Structure
  workspace:        { glyph: "▣", hue: "slate", border: 1.0, tint: 0.10 },
  package:          { glyph: "{}", hue: "slate", border: 1.0, tint: 0.10 },
  crate:            { glyph: "{}", hue: "slate", border: 1.0, tint: 0.10 },
  module:           { glyph: "{}", hue: "slate", border: 1.0, tint: 0.10 },
  file:             { glyph: "▤", hue: "slate", border: 1.0, tint: 0.10 },
  directory:        { glyph: "▸", hue: "slate", border: 1.0, tint: 0.10 },
  // Type
  class:            { glyph: "C", hue: "indigo", border: 1.5, tint: 0.16 },
  struct:           { glyph: "S", hue: "indigo", border: 1.5, tint: 0.16 },
  interface:        { glyph: "I", hue: "indigo", border: 1.5, tint: 0.16 },
  trait:            { glyph: "T", hue: "indigo", border: 1.5, tint: 0.16 },
  enum:             { glyph: "E", hue: "indigo", border: 1.5, tint: 0.16 },
  union:            { glyph: "∪", hue: "indigo", border: 1.5, tint: 0.16 },
  type_alias:       { glyph: "A", hue: "indigo", border: 1.5, tint: 0.16 },
  // Callable
  function:         { glyph: "ƒ", hue: "teal", border: 1.5, tint: 0.18 },
  method:           { glyph: "λ", hue: "teal", border: 1.5, tint: 0.18 },
  constructor:      { glyph: "◇", hue: "teal", border: 1.5, tint: 0.18 },
  // Data
  field:            { glyph: "•", hue: "amber", border: 1.0, tint: 0.14 },
  constant:         { glyph: "#", hue: "amber", border: 1.0, tint: 0.14 },
  static:           { glyph: "#", hue: "amber", border: 1.0, tint: 0.14 },
  variant:          { glyph: "◆", hue: "amber", border: 1.0, tint: 0.14 },
  // Meta
  macro:            { glyph: "!", hue: "rose", border: 1.0, tint: 0.14 },
  decorator:        { glyph: "@", hue: "rose", border: 1.0, tint: 0.14 },
  // Boundary
  external_package: { glyph: "⇥", hue: "grey", border: 1.0, tint: 0.08 },
};
```

This map must be exhaustive over `NodeKind` (`03 §2.1`); the compiler enforces it, and a test asserts every key resolves to a token pair. Adding a `NodeKind` without a `nodeKindStyle` entry is a compile error.

- The WebGL renderer consumes the same tokens as uniform colors; the DOM consumes CSS variables. A test asserts they match for every kind, and that `nodeKindStyle` is exhaustive over `NodeKind` (`03 §2.1`).
- Token names are `--tessera-*` in CSS and `tessera*` in TypeScript. A lint rule rejects any other product prefix; CI greps for a stray `--ep-` or `--vs-` token.
- Theme change emits a single `theme/changed` event; the canvas re-uploads its palette texture and redraws once.

---

## 11. Figma / source-of-truth files

If a designer is involved, the deliverable is:

- `design/figma.md` — links and page structure: Foundations, Components, Canvas LODs, Diff, AI, States, Motion.
- `design/exports/` — SVG icons, logos, empty-state illustrations.
- `design/screens/` — reference screenshots per state and theme (these are design references, not shipped assets).
- `design/tokens.json` — exported tokens, checked into the repo and diffed in CI.

The agent must not invent visual assets from screenshots of another product. Illustrations are original, simple line art using the token palette.

---

## 12. Component inventory (build order)

Build in this order so each step is demoable:

1. Tokens + theme bridge + icon sprite.
2. Canvas shell: top bar, breadcrumb, zoom HUD, minimap.
3. Block renderer for a single LOD with labels.
4. Hover card + selection + focus mode.
5. Inspector + Trace panel.
6. Canvas tabs + isolate + camera history.
7. Diff panel + diff map treatment + before/after.
8. Overlay panel (Read/Edit/Raw) + citations.
9. Walkthrough player.
10. Dialogs, toasts, empty/loading/error states.
11. ARIA mirror + keyboard model + reduced motion.
12. Design QA pass and token lint.

---

## 13. Anti-patterns (reject in review)

- Rainbow edges, or color assigned by node index.
- Drop shadows on canvas blocks.
- Animated layout on every file save.
- Auto-zoom or auto-pan that fights the user.
- Hover cards that trap the pointer.
- AI text rendered inside the map without a distinct overlay treatment.
- Icons that mix stroke weights or use emoji.
- Hardcoded hex colors in components.
- Diff shown only as color.
- A spinner with no stage text for a long index.
- Full-screen modals for routine actions.
- Copying another product's screenshots, copy or visual identity.
