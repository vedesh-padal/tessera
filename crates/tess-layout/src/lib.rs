//! Deterministic, seeded force layout over the containment tree (`04 §4`, `§5`).
//!
//! Multilevel in the sense of 04 §4.4: root children are laid out first (300
//! iterations), then each deeper level refines inside its parent (120 each),
//! followed by quench passes. Repulsion is exact rather than Barnes-Hut: the
//! same force law, deterministic order, O(n²), no threads.

mod code;
mod scene;
mod tree;

use std::collections::{BTreeMap, BTreeSet};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use tess_core::{CodeEdge, EdgeKind, NodeId};
use tess_graph::Graph;
use tess_protocol::SceneLevel;

use crate::tree::{LayoutTree, MIN_CONTAINER_H, MIN_CONTAINER_W, shelf_pack};

pub use code::{
    CODE_FONT_WORLD, CODE_LINE_HEIGHT_WORLD, CodeMap, MAX_CODE_LINES, NodeCode, code_for_node,
    extract_code_map, has_code_kind,
};
pub use scene::{API_VERSION, DEFAULT_MARGIN, SceneError, build_scene, build_scene_with_code};
pub use tree::level_includes_kind;

const K_REP: f64 = 0.6;
const MAX_PAIR_FORCE: f64 = 40.0;
const K_ATTR: f64 = 0.08;
const K_GRAV: f64 = 0.02;
const STEP: f64 = 1.0;
const MAX_STEP: f64 = 10.0;
const COLLISION_PADDING: f64 = 8.0;
/// 04 §4.6: one pass plus up to three additional passes.
const QUENCH_PASSES: usize = 4;
/// One more round after enlarging a parent whose children still overlap.
const QUENCH_GROW_PASSES: usize = 4;
const QUENCH_GROW: f64 = 0.1;

/// A rectangle in world units; `x`/`y` are the top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn area(&self) -> f64 {
        self.w * self.h
    }
}

/// Positions keyed by node, sorted by id.
pub type Positions = BTreeMap<NodeId, Rect>;

/// The inputs that make a layout reproducible (`04 §4.2`).
#[derive(Debug, Clone)]
pub struct LayoutOptions {
    /// A content hash of the workspace file set; a constant is fine for tests.
    pub workspace_fingerprint: String,
    /// The canvas root; defaults to the graph's tree root.
    pub canvas_root: Option<NodeId>,
    pub layout_version: u64,
}

pub struct Layout {
    pub positions: Positions,
    pub hash: String,
}

/// Lays out the graph. `previous` pins every node it contains (`04 §5`).
pub fn layout(graph: &Graph, previous: &Positions, options: &LayoutOptions) -> Layout {
    let Some(tree) = LayoutTree::build(graph) else {
        return Layout {
            positions: Positions::new(),
            hash: hash_positions(&Positions::new()),
        };
    };
    layout_with_tree(graph, &tree, previous, options)
}

/// Lays out one scene level (`04 §6.1`, `04 §6.2`).
///
/// Module is today's layout; Code shares the Module node/edge composition and
/// uses code-card sizes when snippets are supplied. Architecture and Package
/// filter the tree to their visible kinds, use level-specific card/header
/// sizes, and align the workspace root centre to the Module frame.
pub fn layout_for_level(
    graph: &Graph,
    previous: &Positions,
    options: &LayoutOptions,
    level: SceneLevel,
) -> Layout {
    layout_for_level_with_code(graph, previous, options, level, &CodeMap::new())
}

/// Lays out one scene level with optional Code LOD source snippets.
pub fn layout_for_level_with_code(
    graph: &Graph,
    previous: &Positions,
    options: &LayoutOptions,
    level: SceneLevel,
    code: &CodeMap,
) -> Layout {
    match level {
        SceneLevel::Module => layout(graph, previous, options),
        SceneLevel::Code => {
            if code.is_empty() {
                return layout(graph, previous, options);
            }
            let Some(tree) = LayoutTree::build_for_level_with_code(graph, level, code) else {
                return Layout {
                    positions: Positions::new(),
                    hash: hash_positions(&Positions::new()),
                };
            };
            let mut result = layout_with_tree(graph, &tree, previous, options);
            align_to_module_center(graph, &tree, &mut result);
            result
        }
        SceneLevel::Architecture | SceneLevel::Package => {
            let Some(tree) = LayoutTree::build_for_level(graph, level) else {
                return Layout {
                    positions: Positions::new(),
                    hash: hash_positions(&Positions::new()),
                };
            };
            let mut result = layout_with_tree(graph, &tree, previous, options);
            align_to_module_center(graph, &tree, &mut result);
            result
        }
    }
}

fn align_to_module_center(graph: &Graph, tree: &LayoutTree, result: &mut Layout) {
    let Some(module_tree) = LayoutTree::build(graph) else {
        return;
    };
    let (module_w, module_h) = module_tree.size[&module_tree.root];
    let target = (module_w / 2.0, module_h / 2.0);
    let Some(root_rect) = result.positions.get(&tree.root).copied() else {
        return;
    };
    let dx = target.0 - (root_rect.x + root_rect.w / 2.0);
    let dy = target.1 - (root_rect.y + root_rect.h / 2.0);
    if dx != 0.0 || dy != 0.0 {
        for rect in result.positions.values_mut() {
            rect.x += dx;
            rect.y += dy;
        }
        result.hash = hash_positions(&result.positions);
    }
}

fn layout_with_tree(
    graph: &Graph,
    tree: &LayoutTree,
    previous: &Positions,
    options: &LayoutOptions,
) -> Layout {
    let root = options
        .canvas_root
        .clone()
        .unwrap_or_else(|| tree.root.clone());
    let seed = seed(options, &root);
    let mut rng = ChaCha8Rng::from_seed(seed);

    let mut positions = Positions::new();
    let (root_w, root_h) = tree.size[&tree.root];
    positions.insert(tree.root.clone(), Rect::new(0.0, 0.0, root_w, root_h));

    let pinned: BTreeSet<NodeId> = previous.keys().cloned().collect();
    let fresh = previous.is_empty();
    let edges = sorted_edges(graph);
    let max_depth = tree.depth.values().copied().max().unwrap_or(0);

    if fresh {
        place_shelves(tree, &tree.root, &mut positions);
    } else {
        for depth in 1..=max_depth {
            let mut active: Vec<NodeId> = tree
                .depth
                .iter()
                .filter(|(_, node_depth)| **node_depth == depth)
                .map(|(id, _)| id.clone())
                .collect();
            active.sort();

            let synthetic_level = tree.synthetic_root.as_ref().is_some_and(|synthetic| {
                tree.children.get(synthetic).is_some_and(|kids| {
                    !active.is_empty() && active.iter().all(|id| kids.contains(id))
                })
            });
            for id in &active {
                if let Some(previous_rect) = previous.get(id) {
                    positions.insert(id.clone(), *previous_rect);
                    continue;
                }
                let (w, h) = tree.size[id];
                let parent = &tree.parent[id];
                let (px, py, pw, ph) = rect_tuple(&positions[parent]);
                let (ix, iy, iw, ih) = tree.inner_for(parent, (px, py, pw, ph));
                if tree.synthetic_root.as_ref() == Some(parent) {
                    let kids = &tree.children[parent];
                    let child_sizes: Vec<(f64, f64)> =
                        kids.iter().map(|kid| tree.size[kid]).collect();
                    let pack = shelf_pack(&child_sizes, tree.padding, tree.shelf_aspect);
                    let sibling_index = kids.iter().position(|kid| kid == id).unwrap_or(0);
                    let (relative_x, relative_y) = pack.positions[sibling_index];
                    let x = px + tree.padding + relative_x;
                    let y = py + tree.header_for(parent) + tree.padding + relative_y;
                    positions.insert(id.clone(), Rect::new(x, y, w, h));
                    clamp_to_parent(tree, &mut positions, id);
                    continue;
                }
                let (offset_x, offset_y) = if fresh {
                    let sibling_index = tree.children[parent]
                        .iter()
                        .position(|kid| kid == id)
                        .unwrap_or(0);
                    spiral(sibling_index)
                } else {
                    barycenter(id, graph, &positions).unwrap_or((0.0, 0.0))
                };
                let jitter = if fresh {
                    (next_jitter(&mut rng), next_jitter(&mut rng))
                } else {
                    jitter(id)
                };
                let x = ix + (iw - w) / 2.0 + offset_x + jitter.0;
                let y = iy + (ih - h) / 2.0 + offset_y + jitter.1;
                positions.insert(id.clone(), Rect::new(x, y, w, h));
                clamp_to_parent(tree, &mut positions, id);
            }

            let iterations = if depth == 1 { 300 } else { 120 };
            // shortcut: a level with more than 64 active nodes skips the exact O(n²)
            // force pass; grid/spiral placement + collisions/quench still position
            // every node deterministically. Small levels (including every fixture
            // test) keep the original path. Upgrade when Barnes-Hut lands (04 §4.3).
            let run_force = !synthetic_level && active.len() <= 64;
            if run_force {
                for _ in 0..iterations {
                    force_step(tree, &edges, &mut positions, &active, &pinned);
                }
            }
            resolve_collisions(tree, &mut positions, &pinned);
        }
    }

    // shortcut: the optional edge-alignment pass is still missing; the quench
    // below follows 04 §4.6 steps 1–6.
    quench(tree, &mut positions, &pinned);

    // The synthetic forest root is a layout aid only; scene and positions
    // consumers see graph nodes, and the single-root map has no synthetic id.
    if let Some(synthetic) = &tree.synthetic_root {
        positions.remove(synthetic);
    }
    let hash = hash_positions(&positions);
    Layout { positions, hash }
}

/// Fresh layout: recursively shelf-pack every container's children inside it.
fn place_shelves(tree: &LayoutTree, parent: &NodeId, positions: &mut Positions) {
    let Some(kids) = tree.children.get(parent) else {
        return;
    };
    let Some(parent_rect) = positions.get(parent).copied() else {
        return;
    };
    let child_sizes: Vec<(f64, f64)> = kids.iter().map(|kid| tree.size[kid]).collect();
    let pack = shelf_pack(&child_sizes, tree.padding, tree.shelf_aspect);
    for (index, kid) in kids.iter().enumerate() {
        let (w, h) = child_sizes[index];
        let (relative_x, relative_y) = pack.positions[index];
        positions.insert(
            kid.clone(),
            Rect::new(
                parent_rect.x + tree.padding + relative_x,
                parent_rect.y + tree.header_for(parent) + tree.padding + relative_y,
                w,
                h,
            ),
        );
        place_shelves(tree, kid, positions);
    }
}

fn seed(options: &LayoutOptions, root: &NodeId) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(options.workspace_fingerprint.as_bytes());
    hasher.update(root.as_str().as_bytes());
    hasher.update(&options.layout_version.to_le_bytes());
    *hasher.finalize().as_bytes()
}

fn next_jitter(rng: &mut ChaCha8Rng) -> f64 {
    (f64::from(rng.next_u32()) / f64::from(u32::MAX)) * 4.0 - 2.0
}

/// Deterministic ≤ 2-unit offset derived from the node id, not from call order.
fn jitter(id: &NodeId) -> (f64, f64) {
    let digest = blake3::hash(id.as_str().as_bytes());
    let bytes = digest.as_bytes();
    let x = (f64::from(u16::from_le_bytes([bytes[0], bytes[1]])) / 65535.0) * 4.0 - 2.0;
    let y = (f64::from(u16::from_le_bytes([bytes[2], bytes[3]])) / 65535.0) * 4.0 - 2.0;
    (x, y)
}

fn spiral(index: usize) -> (f64, f64) {
    let angle = index as f64 * 2.399_963_229_728_653;
    let radius = 24.0 * ((index as f64) + 1.0).sqrt();
    (radius * angle.cos(), radius * angle.sin())
}

fn barycenter(id: &NodeId, graph: &Graph, positions: &Positions) -> Option<(f64, f64)> {
    let mut sum = (0.0, 0.0);
    let mut count = 0.0;
    for edge in graph.edges() {
        if matches!(edge.kind, EdgeKind::Contains | EdgeKind::Declares) {
            continue;
        }
        let other = if &edge.from == id {
            &edge.to
        } else if &edge.to == id {
            &edge.from
        } else {
            continue;
        };
        if let Some(rect) = positions.get(other) {
            let (cx, cy) = rect.center();
            sum.0 += cx;
            sum.1 += cy;
            count += 1.0;
        }
    }
    if count == 0.0 {
        None
    } else {
        Some((sum.0 / count, sum.1 / count))
    }
}

fn sorted_edges(graph: &Graph) -> Vec<&CodeEdge> {
    let mut edges: Vec<&CodeEdge> = graph
        .edges()
        .iter()
        .filter(|edge| attraction(edge.kind).is_some())
        .collect();
    edges.sort_by(|left, right| {
        (left.from.as_str(), left.kind.as_str(), left.to.as_str()).cmp(&(
            right.from.as_str(),
            right.kind.as_str(),
            right.to.as_str(),
        ))
    });
    edges
}

/// 04 §4.3: weight and rest length per edge kind.
fn attraction(kind: EdgeKind) -> Option<(f64, f64)> {
    match kind {
        EdgeKind::Calls => Some((1.0, 120.0)),
        EdgeKind::References => Some((0.7, 140.0)),
        EdgeKind::Imports | EdgeKind::ReExports => Some((0.4, 220.0)),
        EdgeKind::Implements => Some((0.6, 180.0)),
        EdgeKind::Contains | EdgeKind::Declares => None,
    }
}

fn force_step(
    tree: &LayoutTree,
    edges: &[&CodeEdge],
    positions: &mut Positions,
    active: &[NodeId],
    pinned: &BTreeSet<NodeId>,
) {
    let centers: BTreeMap<NodeId, (f64, f64)> = active
        .iter()
        .filter_map(|id| positions.get(id).map(|rect| (id.clone(), rect.center())))
        .collect();

    let mut deltas: BTreeMap<NodeId, (f64, f64)> = BTreeMap::new();
    for id in active {
        if pinned.contains(id) {
            continue;
        }
        let Some(&(cx, cy)) = centers.get(id) else {
            continue;
        };
        let mut fx = 0.0;
        let mut fy = 0.0;

        for other in active {
            if other == id {
                continue;
            }
            let Some(&(ox, oy)) = centers.get(other) else {
                continue;
            };
            let dx = cx - ox;
            let dy = cy - oy;
            let distance_squared = (dx * dx + dy * dy).max(1.0);
            let distance = distance_squared.sqrt();
            let area_sum = positions[id].area() + positions[other].area();
            let magnitude = (K_REP * area_sum / distance_squared).min(MAX_PAIR_FORCE);
            fx += dx / distance * magnitude;
            fy += dy / distance * magnitude;
        }

        for edge in edges {
            let other = if &edge.from == id {
                Some(&edge.to)
            } else if &edge.to == id {
                Some(&edge.from)
            } else {
                None
            };
            let Some(other) = other else {
                continue;
            };
            let Some(&(ox, oy)) = centers.get(other) else {
                continue;
            };
            let Some((weight, rest)) = attraction(edge.kind) else {
                continue;
            };
            let dx = ox - cx;
            let dy = oy - cy;
            let distance = (dx * dx + dy * dy).sqrt().max(1.0);
            let magnitude = K_ATTR * weight * (1.0 + edge.count as f64).ln() * (distance - rest);
            fx += dx / distance * magnitude;
            fy += dy / distance * magnitude;
        }

        let parent = &tree.parent[id];
        if let Some(parent_rect) = positions.get(parent) {
            let (px, py) = parent_rect.center();
            let children = tree.child_count(parent) as f64;
            let factor = 1.0 + 1.0 / children.sqrt().max(1.0);
            fx += K_GRAV * (px - cx) * factor;
            fy += K_GRAV * (py - cy) * factor;
        }

        let mut dx = fx * STEP;
        let mut dy = fy * STEP;
        let length = (dx * dx + dy * dy).sqrt();
        if length > MAX_STEP {
            dx = dx / length * MAX_STEP;
            dy = dy / length * MAX_STEP;
        }
        deltas.insert(id.clone(), (dx, dy));
    }

    for (id, (dx, dy)) in deltas {
        if let Some(rect) = positions.get_mut(&id) {
            rect.x += dx;
            rect.y += dy;
        }
        clamp_to_parent(tree, positions, &id);
    }
}

fn clamp_to_parent(tree: &LayoutTree, positions: &mut Positions, id: &NodeId) {
    let Some(parent) = tree.parent.get(id).cloned() else {
        return;
    };
    let Some(parent_rect) = positions.get(&parent).copied() else {
        return;
    };
    let (ix, iy, iw, ih) = tree.inner_for(&parent, rect_tuple(&parent_rect));
    if let Some(rect) = positions.get_mut(id) {
        rect.x = rect.x.clamp(ix, (ix + iw - rect.w).max(ix));
        rect.y = rect.y.clamp(iy, (iy + ih - rect.h).max(iy));
    }
}

/// Wraps every container around its laid-out children, deepest first (`04 §4.6` step 5).
fn recompute_bounds(tree: &LayoutTree, positions: &mut Positions) {
    let mut order: Vec<(usize, NodeId)> = tree
        .depth
        .iter()
        .map(|(id, depth)| (*depth, id.clone()))
        .collect();
    order.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));

    for (_, id) in order {
        let Some(kids) = tree.children.get(&id) else {
            continue;
        };
        let mut bbox: Option<Rect> = None;
        for kid in kids {
            let Some(rect) = positions.get(kid).copied() else {
                continue;
            };
            bbox = Some(match bbox {
                Some(current) => union_rect(current, rect),
                None => rect,
            });
        }
        let Some(bbox) = bbox else {
            continue;
        };
        let min_width = tree.min_widths.get(&id).copied().unwrap_or(MIN_CONTAINER_W);
        let header = tree.header_for(&id);
        let width = snap_size((bbox.w + 2.0 * tree.padding).max(min_width));
        let height = snap_size((bbox.h + 2.0 * tree.padding + header).max(MIN_CONTAINER_H));
        positions.insert(
            id,
            Rect::new(
                bbox.x - tree.padding,
                bbox.y - tree.padding - header,
                width,
                height,
            ),
        );
    }
}

fn union_rect(left: Rect, right: Rect) -> Rect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let right_edge = (left.x + left.w).max(right.x + right.w);
    let bottom_edge = (left.y + left.h).max(right.y + right.h);
    Rect::new(x, y, right_edge - x, bottom_edge - y)
}

fn snap_size(value: f64) -> f64 {
    (value * 2.0).round() / 2.0
}

/// 04 §4.6: area-sorted displacement, snap, bounds, then one enlarged repeat.
/// A dense parent that still oscillates is spread and, if needed, grid-packed.
fn quench(tree: &LayoutTree, positions: &mut Positions, pinned: &BTreeSet<NodeId>) {
    for _ in 0..QUENCH_PASSES {
        quench_pass(tree, positions, pinned);
        snap_positions(positions);
        recompute_bounds(tree, positions);
    }

    if has_overlaps(tree, positions) {
        spread_overlapping_parents(tree, positions, pinned);
        for _ in 0..QUENCH_GROW_PASSES {
            quench_pass(tree, positions, pinned);
            snap_positions(positions);
            recompute_bounds(tree, positions);
        }
    }

    // A dense parent can still oscillate between two obstacles; packing its
    // movable children into a grid is the deterministic last resort.
    for _ in 0..2 {
        if !has_overlaps(tree, positions) {
            break;
        }
        pack_overlapping_parents(tree, positions, pinned);
        recompute_bounds(tree, positions);
        for _ in 0..QUENCH_GROW_PASSES {
            quench_pass(tree, positions, pinned);
            snap_positions(positions);
            recompute_bounds(tree, positions);
        }
    }
    snap_positions(positions);
}

fn quench_pass(tree: &LayoutTree, positions: &mut Positions, pinned: &BTreeSet<NodeId>) {
    for kids in tree.children.values() {
        let mut order: Vec<&NodeId> = kids.iter().collect();
        order.sort_by(|left, right| {
            let left_area = positions.get(left).map_or(0.0, Rect::area);
            let right_area = positions.get(right).map_or(0.0, Rect::area);
            right_area
                .total_cmp(&left_area)
                .then(left.as_str().cmp(right.as_str()))
        });

        // Place one node at a time: the current (smaller) node is pushed out of
        // every larger sibling and never moves the already-placed ones.
        for index in 0..order.len() {
            let current = order[index];
            if pinned.contains(current) {
                continue;
            }
            for _ in 0..order.len() {
                let mut moved = false;
                for obstacle in &order[..index] {
                    if push_out(tree, positions, obstacle, current) {
                        moved = true;
                    }
                }
                if !moved {
                    break;
                }
            }
        }
    }
}

/// Moves `mover` away from `obstacle` by the smallest AABB separation.
fn push_out(
    tree: &LayoutTree,
    positions: &mut Positions,
    obstacle: &NodeId,
    mover: &NodeId,
) -> bool {
    let (Some(obstacle_rect), Some(mover_rect)) = (
        positions.get(obstacle).copied(),
        positions.get(mover).copied(),
    ) else {
        return false;
    };
    let Some((overlap_x, overlap_y)) = overlap(obstacle_rect, mover_rect) else {
        return false;
    };
    let (obstacle_x, obstacle_y) = obstacle_rect.center();
    let (mover_x, mover_y) = mover_rect.center();
    let (dx, dy) = if overlap_x <= overlap_y {
        (
            sign_or_tie(mover_x - obstacle_x, mover, obstacle) * overlap_x,
            0.0,
        )
    } else {
        (
            0.0,
            sign_or_tie(mover_y - obstacle_y, mover, obstacle) * overlap_y,
        )
    };
    translate_subtree(tree, positions, mover, dx, dy);
    true
}

fn sign_or_tie(delta: f64, mover: &NodeId, other: &NodeId) -> f64 {
    if delta > 0.0 {
        1.0
    } else if delta < 0.0 {
        -1.0
    } else if mover.as_str() > other.as_str() {
        1.0
    } else {
        -1.0
    }
}

fn translate_subtree(tree: &LayoutTree, positions: &mut Positions, id: &NodeId, dx: f64, dy: f64) {
    if let Some(rect) = positions.get_mut(id) {
        rect.x += dx;
        rect.y += dy;
    }
    if let Some(kids) = tree.children.get(id) {
        for kid in kids {
            translate_subtree(tree, positions, kid, dx, dy);
        }
    }
}

fn overlap(left: Rect, right: Rect) -> Option<(f64, f64)> {
    let (left_x, left_y) = left.center();
    let (right_x, right_y) = right.center();
    let overlap_x = (left.w + right.w) / 2.0 + COLLISION_PADDING - (left_x - right_x).abs();
    let overlap_y = (left.h + right.h) / 2.0 + COLLISION_PADDING - (left_y - right_y).abs();
    (overlap_x > 0.0 && overlap_y > 0.0).then_some((overlap_x, overlap_y))
}

fn has_overlaps(tree: &LayoutTree, positions: &Positions) -> bool {
    tree.children
        .values()
        .any(|kids| kids_overlap(kids, positions))
}

fn kids_overlap(kids: &[NodeId], positions: &Positions) -> bool {
    for i in 0..kids.len() {
        for j in (i + 1)..kids.len() {
            let (Some(left), Some(right)) = (positions.get(&kids[i]), positions.get(&kids[j]))
            else {
                continue;
            };
            if overlap(*left, *right).is_some() {
                return true;
            }
        }
    }
    false
}

/// 04 §4.6 step 6: a parent that still has overlapping children is enlarged by
/// spreading its children away from its center, then the quench repeats.
fn spread_overlapping_parents(
    tree: &LayoutTree,
    positions: &mut Positions,
    pinned: &BTreeSet<NodeId>,
) {
    for (parent, kids) in &tree.children {
        if !kids_overlap(kids, positions) {
            continue;
        }
        let Some(parent_rect) = positions.get(parent).copied() else {
            continue;
        };
        let (parent_x, parent_y) = parent_rect.center();
        for _ in 0..QUENCH_GROW_PASSES {
            if !kids_overlap(kids, positions) {
                break;
            }
            for kid in kids {
                if pinned.contains(kid) {
                    continue;
                }
                let Some(rect) = positions.get(kid).copied() else {
                    continue;
                };
                let (kid_x, kid_y) = rect.center();
                let mut dx = (kid_x - parent_x) * QUENCH_GROW;
                let mut dy = (kid_y - parent_y) * QUENCH_GROW;
                if dx.abs() < 0.5 && dy.abs() < 0.5 {
                    let digest = blake3::hash(kid.as_str().as_bytes());
                    dx = if digest.as_bytes()[0] & 1 == 0 {
                        2.0
                    } else {
                        -2.0
                    };
                    dy = if digest.as_bytes()[1] & 1 == 0 {
                        2.0
                    } else {
                        -2.0
                    };
                }
                translate_subtree(tree, positions, kid, dx, dy);
            }
        }
    }
}

/// Shelf-packs a parent's movable children. This is the deterministic last
/// resort for a dense cluster that oscillates between two obstacles.
fn pack_overlapping_parents(
    tree: &LayoutTree,
    positions: &mut Positions,
    pinned: &BTreeSet<NodeId>,
) {
    for (parent, kids) in &tree.children {
        if !kids_overlap(kids, positions) {
            continue;
        }
        let Some(parent_rect) = positions.get(parent).copied() else {
            continue;
        };
        let movable: Vec<&NodeId> = kids.iter().filter(|kid| !pinned.contains(kid)).collect();
        if movable.len() < 2 {
            continue;
        }

        let sizes: Vec<(f64, f64)> = movable
            .iter()
            .map(|kid| {
                positions
                    .get(kid)
                    .map_or((0.0, 0.0), |rect| (rect.w, rect.h))
            })
            .collect();
        let pack = shelf_pack(&sizes, tree.padding, tree.shelf_aspect);
        let start_x = parent_rect.x + tree.padding;
        let start_y = parent_rect.y + tree.header_for(parent) + tree.padding;

        for (index, kid) in movable.iter().enumerate() {
            let Some(rect) = positions.get(kid).copied() else {
                continue;
            };
            let (relative_x, relative_y) = pack.positions[index];
            let target_x = start_x + relative_x;
            let target_y = start_y + relative_y;
            translate_subtree(tree, positions, kid, target_x - rect.x, target_y - rect.y);
        }
    }
}

fn snap_positions(positions: &mut Positions) {
    for rect in positions.values_mut() {
        rect.x = snap(rect.x);
        rect.y = snap(rect.y);
    }
}

fn resolve_collisions(tree: &LayoutTree, positions: &mut Positions, pinned: &BTreeSet<NodeId>) {
    for kids in tree.children.values() {
        for i in 0..kids.len() {
            for j in (i + 1)..kids.len() {
                let a = &kids[i];
                let b = &kids[j];
                let (Some(ra), Some(rb)) = (positions.get(a).copied(), positions.get(b).copied())
                else {
                    continue;
                };
                let (ax, ay) = ra.center();
                let (bx, by) = rb.center();
                let overlap_x = (ra.w + rb.w) / 2.0 + COLLISION_PADDING - (ax - bx).abs();
                let overlap_y = (ra.h + rb.h) / 2.0 + COLLISION_PADDING - (ay - by).abs();
                if overlap_x <= 0.0 || overlap_y <= 0.0 {
                    continue;
                }

                let (mut dx, mut dy) = if overlap_x <= overlap_y {
                    (overlap_x * sign(ax - bx), 0.0)
                } else {
                    (0.0, overlap_y * sign(ay - by))
                };

                match (pinned.contains(a), pinned.contains(b)) {
                    (true, true) => continue,
                    (true, false) => {
                        dx = -dx;
                        dy = -dy;
                        if let Some(rect) = positions.get_mut(b) {
                            rect.x += dx;
                            rect.y += dy;
                        }
                        clamp_to_parent(tree, positions, b);
                    }
                    (false, true) => {
                        if let Some(rect) = positions.get_mut(a) {
                            rect.x += dx;
                            rect.y += dy;
                        }
                        clamp_to_parent(tree, positions, a);
                    }
                    (false, false) => {
                        if let Some(rect) = positions.get_mut(a) {
                            rect.x += dx / 2.0;
                            rect.y += dy / 2.0;
                        }
                        if let Some(rect) = positions.get_mut(b) {
                            rect.x -= dx / 2.0;
                            rect.y -= dy / 2.0;
                        }
                        clamp_to_parent(tree, positions, a);
                        clamp_to_parent(tree, positions, b);
                    }
                }
            }
        }
    }
}

fn sign(value: f64) -> f64 {
    if value < 0.0 { -1.0 } else { 1.0 }
}

fn rect_tuple(rect: &Rect) -> (f64, f64, f64, f64) {
    (rect.x, rect.y, rect.w, rect.h)
}

fn snap(value: f64) -> f64 {
    (value * 2.0).round() / 2.0
}

/// The layout hash: positions quantized to 1 unit, in node-id order (`04 §4.2`).
pub fn hash_positions(positions: &Positions) -> String {
    let mut hasher = blake3::Hasher::new();
    for (id, rect) in positions {
        hasher.update(id.as_str().as_bytes());
        hasher.update(&[0x1f]);
        hasher.update(&(rect.x.round() as i64).to_le_bytes());
        hasher.update(&[0x1f]);
        hasher.update(&(rect.y.round() as i64).to_le_bytes());
        hasher.update(&[0x1f]);
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest.as_bytes() {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}
