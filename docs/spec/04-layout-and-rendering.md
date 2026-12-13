# 04 — Layout, rendering and interaction

This document specifies how the semantic graph becomes a stable spatial map and how that map is drawn and manipulated at 60 fps. It is the most performance-sensitive part of the product.

---

## 1. Requirements

### 1.1 Layout

1. **Deterministic.** The same workspace + same graph + same settings produces the same positions, bit-for-bit, on every machine and every run.
2. **Stable.** An edit must not reshuffle the map. Unchanged nodes keep their positions; new nodes appear near structural neighbors.
3. **Readable.** Containers visibly contain their children; packages cluster; wires do not cross labels; whitespace is meaningful.
4. **Semantic.** Architecture/Package/Module/Code are different compositions, not four zoom levels of the same drawing.
5. **Fast.** Initial layout of 100k nodes completes in a few seconds on 8 cores; incremental layout is under 100 ms p95.
6. **Recoverable.** A failed layout falls back to a deterministic hierarchy/grid and never blocks the map.

### 1.2 Rendering

1. 60 fps pan/zoom at 50k visible nodes and 150k visible edges on integrated graphics.
2. Idle CPU near zero; no continuous animation loop when nothing changes.
3. Crisp text at 100–300% zoom and on HiDPI displays.
4. Theme-correct in dark, light and high contrast.
5. No layout thrash: the renderer never mutates graph data; it draws a scene.

---

## 2. Coordinate system and units

- World coordinates are abstract layout units (1 unit ≈ 1 CSS pixel at 100% zoom).
- The camera maps world → screen:

```ts
interface CameraState {
  x: number;        // world coordinate at viewport center
  y: number;
  zoom: number;     // 0.05 .. 3.0
  viewport: { width: number; height: number };
  dpr: number;
}
```

- Band boundaries and anchor scales are defined once in §6.2; no other document repeats them.
- Positions and sizes are stored at 1/2-unit precision to keep exports stable and reduce cache size.
- All hit testing and routing uses world coordinates; only the final transform is GPU-side.

---

## 3. Containment hierarchy

### 3.1 Tree construction

The layout tree is derived from `contains` edges, not file paths alone:

```
workspace
├── package/crate A
│   ├── directory src
│   │   ├── file lib.rs
│   │   │   ├── module foo
│   │   │   │   ├── struct Foo
│   │   │   │   │   ├── field x
│   │   │   │   │   └── method bar
│   │   │   │   └── function baz
│   │   │   └── ...
│   └── directory tests
└── package B
```

- Directories are inserted from file paths when the adapter does not declare a module.
- Files with no declared symbols are still nodes (opaque file cards).
- Empty directories are pruned.
- External packages are children of the workspace or the depending package, depending on the canvas mode; they never contain indexed children.

### 3.2 Node size

Size is computed bottom-up and clamped per level. The goal is visual legibility, not proportional area.

```
leafArea(kind, loc, memberCount, signatureLen):
  base = perKindBase[kind]                  # e.g., function 120x44, struct 160x64
  area = base.area * sqrt(log2(1 + loc))    # sublinear
  area = clamp(area, perKindMin, perKindMax)
  width = clamp(sqrt(area * aspect[kind]), minW, maxW)
  height = clamp(area / width, minH, maxH)
```

Container size:

```
childBBox = union of laid-out children + padding
header = 28 (architecture/package), 24 (module/code)
container = max(childBBox + 2*padding, minContainer)
```

Rules:

- Container padding: 20 units at Architecture/Package, 14 at Module/Code.
- Container header is always visible, even when children are clipped.
- A container never grows beyond 8× the median sibling area without being split visually (e.g., a huge generated file gets a “large” badge and a capped card).
- Text truncation is computed from the final width; it never affects layout.

---

## 4. Layout algorithm

### 4.1 Overview

A **multilevel, seeded, constraint-based force layout**:

1. Build the layout tree for the canvas (root, isolated set, or trace set).
2. Coarsen to package/cluster level.
3. Run a deterministic force simulation at the coarsest level.
4. Refine level by level, using the coarser positions as initial placement.
5. Apply containment constraints and collision resolution.
6. Run a short quench pass to remove overlaps and align edges.
7. Persist positions.

This produces organic, readable clusters without the instability of running a force simulation on 100k leaves from scratch.

### 4.2 Determinism

- A fixed-seed PRNG (`ChaCha8`) seeded from `blake3(workspaceFingerprint || canvasRootId || layoutVersion)`.
- Iteration count is fixed, not time-based (e.g., 300 coarse, 120 per refine level, 60 quench).
- All iteration over maps/sets is sorted by stable ID.
- Floating-point math uses `f64` for position accumulation and rounds to 0.5 units at the end.
- No randomness after the initial jitter; no wall-clock or thread scheduling affects results.
- Parallel force computation uses deterministic reductions (fixed chunk order, pairwise sums).

A layout hash is stored with the revision; CI asserts it matches the golden fixture. The hash is computed over positions **quantized to 1 unit**, so it is stable across platforms where `f64` rounding differs by a fraction of a unit. Cross-platform equality is asserted two ways: the quantized hash must match exactly, and every coordinate must agree within `|Δ| ≤ 0.5` (`§14.1`).

### 4.3 Forces

At a given level, each active node (cluster or leaf) has a rectangle. Forces are applied to centers, then rectangles are resolved.

**Repulsion** (Barnes-Hut approximation, θ = 0.9):

```
F_rep = k_rep * (area_i + area_j) / distance^2
```

Capped to avoid explosions. Only pairs within a cutoff (e.g., 4× max dimension) are considered at fine levels; the quadtree handles the rest.

**Attraction** along edges:

```
F_attr = k_attr[kind] * log(1 + count) * (distance - restLength[kind])
```

Weights:

| Kind | Weight | Rest length |
|---|---|---|
| `calls` | 1.0 | 120 |
| `references` | 0.7 | 140 |
| `imports` | 0.4 | 220 |
| `implements`/`extends` | 0.6 | 180 |
| `depends_on` | 0.3 | 300 |
| `tests` | 0.2 | 200 |
| `reads`/`writes` | 0.15 | 100 |

Containment is not a force; it is a hard constraint (children inside parent).

**Gravity** to parent center:

```
F_grav = k_grav * (parentCenter - pos) * (1 + 1/sqrt(childCount))
```

Keeps clusters compact without collapsing them.

**Collision**:

- AABB separation with 8 units of padding.
- Resolved after force integration, using a sweep-and-prune along x per level.
- Deterministic tie-break by node ID.

**Boundary**:

- Children are clamped to the parent’s inner rect after each iteration.
- If a parent is too small, it grows and pushes siblings outward (a deterministic post-pass), not the other way around.

**Edge-length regularization**:

- Optional weak spring toward the median incident edge length prevents long chains from stretching across the canvas.

### 4.4 Coarsening

- Level 0: one node per package (plus external packages).
- Level 1: one node per directory/file group.
- Level 2: files.
- Level 3: types/modules.
- Level 4: members (only in Code LOD).
- A node is placed at the area-weighted centroid of its children when refining; the coarse node’s position seeds the cluster.

This is the standard multilevel graph-drawing approach, adapted to nested rectangles.

### 4.5 Initial placement

Before the first force iteration, nodes are placed deterministically:

- Root children on a golden-angle spiral sorted by `(kind, name, id)`.
- Within a parent, children on a sunflower/grid hybrid to avoid degenerate collinearity.
- The PRNG adds ≤ 2 units of jitter to break symmetry; the seed is fixed.

This avoids the “all nodes at the origin” singularity and speeds convergence.

### 4.6 Quench pass

After forces:

1. Sort nodes by area descending.
2. Resolve overlaps with a deterministic displacement pass (push the smaller node away along the center vector).
3. Align near-horizontal/vertical edges by nudging endpoints ≤ 6 units (optional).
4. Snap to 0.5 units.
5. Recompute container bounds.
6. If overlaps remain, run up to 3 additional passes; if still overlapping, enlarge the parent and repeat once.

### 4.7 Pseudocode

```rust
fn layout(graph: &Graph, tree: &LayoutTree, prev: &Positions, opts: &LayoutOpts) -> Layout {
    let mut rng = ChaCha8::from_seed(seed(graph, tree.root, opts.layout_version));
    let mut pos = multilevel_init(tree, prev, &mut rng);

    for level in (0..=tree.max_level()).rev() {
        let nodes = tree.nodes_at(level);
        for _ in 0..opts.iterations[level] {
            let mut force = vec![Vec2::ZERO; nodes.len()];
            repulsion_barnes_hut(&nodes, &pos, &mut force, opts.theta);
            attraction(&graph.edges, &nodes, &pos, &mut force);
            gravity(&tree, &nodes, &pos, &mut force);
            integrate(&nodes, &mut pos, &force, opts.damping);
            constrain_to_parents(&tree, &mut pos);
        }
        collision_resolve(&nodes, &mut pos);
    }

    quench(&tree, &mut pos);
    snap(&mut pos, 0.5);
    Layout { positions: pos, hash: hash(&pos) }
}
```

### 4.8 Complexity and budgets

| Graph size | Approach | Target |
|---|---|---|
| < 2k nodes | Full force, 400 iterations | < 150 ms |
| 2k–20k | Multilevel, 300/150/80 | < 1 s |
| 20k–100k | Multilevel + coarse-only refinement for offscreen clusters | < 5 s |
| > 100k | Cluster-level layout first; leaves laid out lazily per file on demand | < 8 s to first scene |

The sidecar lays out offscreen regions lazily but deterministically: a file’s internal layout depends only on its own subtree and the file’s position, so it can be computed on demand and cached.

---

## 5. Stability strategy

### 5.1 The rule

**Normal indexing never moves an existing node.** A save, an agent edit, or a background index may add, remove, or resize nodes, but unchanged nodes keep their persisted positions.

### 5.2 Incremental placement

For each revision:

1. Load persisted positions keyed by node UID.
2. Mark unchanged nodes as **pinned**.
3. For new nodes:
   - Compute the barycenter of placed neighbors (incoming + outgoing, weighted by edge kind).
   - Place at barycenter + deterministic jitter (seeded by UID).
   - If no neighbors, place in the nearest free space in the parent, scanning rings.
4. For resized nodes (signature changed, member count changed):
   - Grow/shrink around the center; push overlapping siblings outward.
5. Run a local relaxation only in **dirty clusters** (clusters containing new/deleted/resized nodes or changed edges), with pinned nodes fixed.
6. Clamp global drift: if the local relaxation would move a pinned node, it is not moved; instead the dirty node moves around it.
7. Persist only changed positions.

### 5.3 Tombstones

- Deleted node positions are kept for 30 days.
- If a node with the same UID returns (revert, branch switch), it is restored at its tombstone position.
- Tombstones are pruned by age and by a per-workspace cap (default 20k).

### 5.4 Explicit re-layout

- **Arrange map** runs a fresh global layout with a new `layoutVersion`, animating from current to new positions over 600 ms (reduced-motion: instant).
- It is undoable: the previous positions are stored as a layout snapshot.
- **Tidy selection** re-lays out a subtree with the same algorithm, keeping the subtree root fixed.
- **Pin position** marks a node as immovable; the layout routes around it.
- **Reset positions** clears positions for the canvas and runs a fresh layout.

### 5.5 Branch switches

- Positions are keyed by node UID, not by git revision, so switching branches keeps unchanged constructs in place.
- Nodes unique to the other branch get their tombstone or neighbor-based placement.
- A large branch switch may trigger a global re-layout only if > 40% of nodes are new (configurable); otherwise local relaxation.

---

## 6. Level-of-detail model

### 6.1 Bands and scene composition

| Band | Visible node kinds | Container detail | Edge detail | Text |
|---|---|---|---|---|
| Architecture | workspace, package, crate, directory, external_package, file chips | package/directory frames, file chips with name | aggregated ribbons + external deps | names, counts |
| Package | + file cards, top-level modules | file cards with loc/density strip; directory frames | file-level imports + aggregated calls | names, file paths |
| Module | + class/struct/interface/trait/enum/type/module/function/method/field/variant | file frames with member chips; type frames | member-level calls/references; containment nesting | names, signatures, badges |
| Code | same as Module + code lines for members | code cards with real lines; file frames | individual call sites with arrowheads at argument ranges | source text |

### 6.2 Thresholds and anchors

This is the only normative statement of LOD thresholds and anchor scales in the specification.

```
zoom < 0.25            -> architecture   anchor 0.12
0.25 <= zoom < 0.55    -> package        anchor 0.40
0.55 <= zoom < 1.10    -> module         anchor 1.00
zoom >= 1.10           -> code           anchor 1.60
```

Hysteresis (0.02) prevents flicker at boundaries. The level is chosen per canvas, not per node, to keep the visual language coherent. A node may opt out (e.g., an external package never shows code). Tab clicks and `Ctrl/Cmd+1..4` animate to the band's anchor while preserving the selected node's screen position.

### 6.3 Interpolation

- Switching bands cross-fades detail within 180 ms:
  - Container headers persist.
  - File cards expand from chips to cards.
  - Member chips fade in as blocks.
  - Code lines fade in with a 2-line stagger.
- Positions are shared; a node’s rect may change size, and its center is preserved where possible.
- Edges re-aggregate at band boundaries with a 120 ms opacity cross-fade.

### 6.4 Culling

- Viewport culling with a 200 px world margin (scaled by zoom) to avoid pop-in during pan.
- Containers whose screen size is < 6 px are drawn as solid chips.
- Labels are hidden below 7 px text height; at 7–9 px only the name; above 9 px name + kind badge.
- Code lines are hidden below 10 px line height.
- Edges whose both endpoints are offscreen are culled unless selected, on a path, or part of a diff/overlay.

---

## 7. Edge routing

### 7.1 Base routing

- Cubic Bézier from source boundary to target boundary.
- Control points offset perpendicular to the straight line by `clamp(distance * 0.18, 24, 160)`.
- If source and target are nested (containment), route around the shared ancestor’s inner edge with a short arc.
- If the straight line intersects an unrelated container, add one bend around the container’s nearest corner (a simple orthogonal detour, deterministic).
- Arrowhead at 88% of the curve, oriented to the tangent; small (6–8 px) and theme-colored.

### 7.2 Aggregated edges

At Architecture/Package:

- Group base edges by `(sourceContainer, targetContainer, kindFamily)`.
- Route a single ribbon between container boundaries.
- Width = `clamp(1 + log2(1 + count) * 1.5, 1, 14)`.
- Opacity = `clamp(0.15 + count / 200, 0.15, 0.6)`.
- Hover shows `12 calls, 4 imports, 2 implementations`.
- Clicking a ribbon opens a list of the underlying edges; selecting one zooms to its evidence.

### 7.3 Bundling

- Hierarchical edge bundling is optional (`tessera.map.bundleEdges`, default on at Architecture).
- Bundles follow the container hierarchy: edges sharing an ancestor merge into a trunk and split near the endpoints.
- Bundling is computed in the layout/scene builder, not the renderer, and cached per scene.
- At Module/Code, bundling is off by default to preserve call-site precision.

### 7.4 Edge emphasis

| State | Treatment |
|---|---|
| Default | 1–2 px, 25–45% opacity |
| Hover | 2.5 px, 80%, label with kind/count |
| Selected node incident | 2 px, 65%; direction arrows brighter |
| On trace path | 3 px accent, subtle glow |
| Diff added | Green, 2 px |
| Diff removed | Red dashed, 1.5 px |
| Removed target | Dashed, ends in tombstone diamond |
| AI path | Accent, animated dash, numbered |
| Heuristic (if shown) | Dotted, 40% |

### 7.5 Labels

- Node labels: inside the header, clipped; qualified names only in the tooltip/inspector.
- Edge labels: only on hover/selection, placed at the curve midpoint with a background pill.
- Aggregate labels: count at the ribbon midpoint when the scene is not crowded.
- Label placement is a separate worker pass:
  - Candidate positions per label (above/below/right).
  - Greedy collision resolution by priority (selection > hover > aggregate > node name).
  - Labels that cannot be placed are hidden, never overlapped.
- At high density, labels collapse to icons + tooltip.

---

## 8. Renderer

### 8.1 Stack

- **WebGL2** via PixiJS (major pinned in `02 §6.3`; `Application`, `Container`, custom shaders where needed).
- Fallback: Canvas2D renderer with the same `SceneRenderer` interface (reduced node caps, no glow, simpler text).
- React only for the surrounding DOM (top bar, tabs, sidebars, tooltip content, Trace/Diff/AI panels). The canvas itself is not React-rendered per node.

### 8.2 Layers (draw order)

1. Background surface + dot grid (shader or repeating texture).
2. Container fills (subtle tints).
3. Container borders + headers.
4. Edges (batched).
5. Edge arrowheads.
6. Node fills + borders + hatch patterns.
7. Node icons.
8. Node text (MSDF).
9. Code lines (text).
10. Selection/focus outlines.
11. Hover highlight.
12. Diff/AI overlay strokes, pins, path ribbons.
13. Marquee, lasso.
14. HUD is DOM, above the canvas.

### 8.3 Batching

- Rounded rectangles: one instanced geometry, per-instance `[x, y, w, h, radius, fill, border, borderWidth, hatch]`.
- Borders: SDF shader for crisp 1–2 px lines at any zoom.
- Hatches (diff modified): a screen-space diagonal pattern in the fragment shader, with a per-instance flag; no texture allocation per node.
- Edges: tessellated polylines into a triangle strip with width; batched by color/opacity bucket. Curves are tessellated adaptively (8–24 segments based on screen length).
- Arrowheads: instanced triangles.
- Text: one MSDF atlas per font/weight; glyph quads batched; dynamic atlas for code lines if needed.
- Icons: SDF atlas or a small texture atlas; per-instance UV.

Target: < 100 draw calls for a 50k-node scene.

### 8.4 Text rendering

- MSDF fonts: UI sans and monospace, generated at build time.
- Text is positioned in screen space at the current zoom, but snapped to device pixels.
- At low zoom, labels are rendered as simpler single-line glyphs; at high zoom, full signatures and code.
- Code lines use the same monospace atlas with syntax colors; no DOM per line.
- Truncation is computed on the CPU using font metrics and cached by `(nodeId, width, level)`.

### 8.5 Culling and LOD

- Spatial index (R-tree) over node AABBs, rebuilt per scene.
- Per-frame visible set = query(viewport + margin).
- Frustum culling for edges by endpoint visibility or path intersection.
- Nodes below 6 px are batched into container density strips, not drawn individually.
- Offscreen islands are not built into GPU buffers until they enter the margin.

### 8.6 Frame loop

- Render only when dirty: camera moved, hover changed, scene patched, theme changed, animation active.
- `requestAnimationFrame` with a dirty flag; no continuous render at idle.
- Animations use a small tween manager; durations come from `09 §3.5`, layout settle is 600 ms, overlay path 300 ms.
- During pan/zoom, use a lower-detail pass (no code lines, fewer labels) and settle to full detail after 80 ms of inactivity.

### 8.7 HiDPI and resizing

- Render buffers scale with `devicePixelRatio`, capped at 2.0.
- `ResizeObserver` updates the viewport and camera projection; no layout recompute.
- At very large windows (4K), cap the backing buffer and upscale if GPU memory is constrained.

---

## 9. Hit testing and interaction

### 9.1 Hit testing

- Nodes: R-tree query of the point; pick the smallest-area node containing it; container headers have priority over bodies.
- Edges: distance to the tessellated polyline < `max(6, 8/zoom)` world units; pick the nearest.
- Overlay pins/path markers: DOM hit areas or a separate R-tree; they take priority over nodes.
- Hover is throttled to one query per frame; results are cached for 100 ms.
- GPU picking is a fallback for pathological overlap; not the default.

### 9.2 Camera

| Action | Behavior |
|---|---|
| Wheel | Zoom at cursor (or pan with `Shift`) |
| Trackpad pinch | Zoom at cursor |
| Drag empty canvas | Pan |
| `Alt+Drag` | Pan from anywhere |
| `Space+Drag` | Pan |
| Double-click empty | Zoom in one band |
| Double-click block | Open source |
| `F` | Fit selection |
| `Shift+F` | Fit canvas |
| `Alt+F` | Toggle focus mode |
| `0` | Reset to 100% at center |
| `Ctrl/Cmd+0` | Fit canvas |
| Back/Forward | Camera + selection history |

- Zoom limits: 0.05–3.0; rubber-band beyond, snap back.
- Animated transitions interpolate center and zoom in log space; interruptions blend from the current state.
- “Follow editor” keeps the selected node in view with a 120 px margin; if it is offscreen, pan (do not zoom) unless configured.

### 9.3 Selection model

```ts
interface SelectionState {
  primary: NodeId | null;
  nodes: Set<NodeId>;
  edges: Set<EdgeId>;
  mode: "single" | "multi" | "subtree" | "path";
}
```

- Click: single select.
- Shift+Click: range/add.
- Ctrl/Cmd+Click: toggle.
- Marquee: select intersecting nodes (containers select their subtrees if “select subtree” is on).
- `Ctrl/Cmd+A`: select all visible.
- `Esc`: clear selection, then close overlay/trace, then go up a container.
- Selection is per canvas; switching canvases restores each selection.
- Editor sync: selection changes from the editor set `primary`; map changes call `revealRange` only if the user initiated the map action or follow mode is on.

### 9.4 Hover and tooltip

- Hover delay 250 ms; hide delay 120 ms.
- Tooltip content is DOM, positioned near the node with collision avoidance; it never covers the node.
- Moving onto the tooltip keeps it open.
- Hover does not change selection; it applies a temporary focus preview (if focus mode is on).
- Pinned tooltips remain until closed; multiple pins stack.

### 9.5 Keyboard navigation

- A spatial focus model: arrow keys move to the nearest node in that direction, weighted by alignment and distance.
- `Tab` traverses in reading order within the current container; `Ctrl+Tab` moves to the next container.
- `Enter` opens source; `Space` selects; `I` isolates; `Alt+F` focus; `T` trace; `E` explain; `D` diff (context-dependent).
- Typeahead jumps to a node by name within the canvas.
- The focused node has a visible focus ring distinct from selection (dashed outer ring).

### 9.6 Direct manipulation

- Drag a node: moves it and pins it (with a “pin” indicator); `Alt` disables pinning.
- Drag a container: moves its subtree.
- Drag a selection: moves all selected nodes.
- Resize a container: only if “manual layout” is enabled; otherwise layout owns sizes.
- Wires are not draggable; they are derived.
- `Ctrl/Cmd+Z` undoes manual position changes; `Ctrl/Cmd+Shift+Z` redoes.

---

## 10. Overlays and layers

The renderer receives a merged scene with overlay decorations, but keeps them in separate passes so they can be toggled without rebuilding base geometry.

```ts
interface OverlayDecoration {
  id: string;
  kind: "pin" | "halo" | "path" | "badge" | "step";
  nodeId?: NodeId;
  edgeId?: EdgeId;
  points?: [number, number][];
  label?: string;
  color: "ai" | "diff-added" | "diff-removed" | "diff-modified" | "trace";
  selected: boolean;
}
```

- AI overlays use dashed rings, numbered pins and a glowing path; they never alter base fills.
- Trace uses a teal/green path (or theme accent) with a soft glow.
- Diff uses green/red/orange and hatch patterns.
- Overlay layers can be toggled independently; toggling does not re-layout.
- Overlay hit areas are checked before base nodes so a pin can be clicked even over a block.

---

## 11. Webview lifecycle and security

### 11.1 Panels

- **Sidebar map**: `WebviewViewProvider` with `retainContextWhenHidden: false`; state is serialized to the extension on hide and restored on show.
- **Editor map**: `WebviewPanel` with `enableScripts: true`, `retainContextWhenHidden: false`, `localResourceRoots` limited to the webview build.
- **Custom editor** (`tessera.map`): optional, for `.tessera/layout.json` or saved canvases; a `CustomTextEditorProvider` is not appropriate (binary/JSON view), so use a `CustomEditorProvider` with a webview.
- **Serializer**: `WebviewPanelSerializer` restores camera, canvas ID and filters after a window reload.
- Multiple maps share one webview bundle; each panel has its own scene and state.

### 11.2 Content Security Policy

```
default-src 'none';
img-src ${webview.cspSource} data:;
style-src ${webview.cspSource} 'unsafe-inline';
script-src 'nonce-${nonce}';
font-src ${webview.cspSource};
connect-src 'none';
worker-src ${webview.cspSource} blob:;
```

- No remote scripts, no inline event handlers, no `eval`.
- All dynamic text is inserted with `textContent` or sanitized Markdown; never `innerHTML` for model/AI output.
- Worker scripts are bundled local resources with a nonce where required.

### 11.3 Message bridge

- The channel is the `tessera/webview` protocol (`06 §10.2`): one discriminated union per direction, versioned, validated with zod on both sides.
- The webview cannot request arbitrary files; it can only ask for node ranges, source excerpts for visible nodes, and scene tiles. The extension validates IDs against the current revision.
- Rate limits: scene requests are debounced (50 ms) and cancellable; source excerpt requests are capped per second.
- The webview never receives secrets, tokens, absolute paths outside the workspace, or environment variables.

### 11.4 Theme and accessibility sync

- `window.matchMedia('(prefers-color-scheme)')` plus VS Code theme class on `body` (`vscode-dark`, `vscode-light`, `vscode-high-contrast`).
- Listen to `onDidChangeActiveColorTheme` in the extension and post the new theme kind.
- CSS variables are injected by VS Code; the webview uses them directly.
- A hidden ARIA tree mirrors the visible scene; updates are throttled to 250 ms and announced via `aria-live="polite"` only for selection/diff changes.

---

## 12. Performance budgets and instrumentation

### 12.1 Budgets

User-facing performance targets and hard limits (activation, index, first scene, frame time, memory, idle CPU) are defined once in [06-vscode-protocol-nfr.md](06-vscode-protocol-nfr.md) §15. This table holds only renderer-internal budgets that §15 does not cover.

| Metric | Budget |
|---|---|
| Scene patch per edit | < 50 ms |
| Label layout | < 8 ms per frame, worker |
| GPU memory | < 300 MB at 100k nodes |
| JS heap (webview) | < 250 MB |
| Draw calls | < 100 |

### 12.2 Degradation ladder

1. Disable code lines during motion.
2. Reduce label density.
3. Disable edge bundling.
4. Collapse leaf blocks below 6 px into density strips.
5. Drop edge glow/hatch (keep color + badge).
6. Cap visible nodes to the largest 50k by area; show a “+N offscreen” chip.
7. Fall back to Canvas2D.

The user sees a small “performance mode” badge; the setting can force a level.

### 12.3 Instrumentation

- Frame time histogram (p50/p95/p99) in a dev HUD (`tessera.debug.stats`).
- Scene build time, node/edge counts, draw calls, GPU memory estimate.
- Long-task observer for > 50 ms tasks.
- Local counters only (node count, level, frame p95, crash type) for the dev HUD and a user-copied diagnostics bundle; never sent anywhere (`06 §18`).

---

## 13. Export

- **PNG**: render the current canvas at 2× (or a chosen scale), with background and overlays; tiled for very large extents; max 16k×16k.
- **SVG**: vector export of nodes, edges, labels and overlays; text as paths or `<text>` with a font-family fallback; deterministic order.
- **JSON**: the scene payload plus positions, for external tools.
- **Markdown**: an outline of the current selection/canvas with links to source ranges.
- Exports never include source code beyond what is visible in code cards, unless the user opts in.

---

## 14. Layout/render acceptance tests

### 14.1 Cross-platform determinism

Same repo + settings → the **quantized** layout hash is identical on Linux, macOS and Windows, and every position agrees within `|Δ| ≤ 0.5` units (font-independent geometry).

### 14.2 Incremental stability

Editing one function moves only that node and its immediate dirty cluster; 95% of nodes keep exact positions.

### 14.3 New-file placement

Adding a new file places it within 1.5× the median edge length of its nearest neighbor.

### 14.4 Branch switches

Switching branches keeps unchanged nodes pinned.

### 14.5 Frame budget at 50k nodes

50k visible nodes pan/zoom at the target frame time in `06 §15` (product acceptance: `07 §12.3` B10).

### 14.6 Text legibility

Text remains legible at 50% and 300% canvas zoom.

### 14.7 Theme screenshots

Dark/light/high-contrast screenshots pass visual regression.

### 14.8 Input never blocks on layout

A dropped frame during layout never blocks input for > 100 ms.

### 14.9 ARIA mirror parity

The ARIA mirror exposes the same visible nodes as the canvas.

### 14.10 Export fidelity

Export PNG/SVG matches the on-screen scene within a 1 px tolerance.
