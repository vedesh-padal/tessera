//! Deterministic, seeded force layout over the containment tree (`04 §4`, `§5`).
//!
//! Multilevel in the sense of 04 §4.4: root children are laid out first (300
//! iterations), then each deeper level refines inside its parent (120 each),
//! followed by quench passes. Repulsion is exact rather than Barnes-Hut: the
//! same force law, deterministic order, O(n²), no threads.

mod scene;
mod tree;

use std::collections::{BTreeMap, BTreeSet};

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};
use tess_core::{CodeEdge, EdgeKind, NodeId};
use tess_graph::Graph;

use crate::tree::{HEADER, LayoutTree, MIN_CONTAINER_H, MIN_CONTAINER_W, PADDING};

pub use scene::{API_VERSION, DEFAULT_MARGIN, SceneError, build_scene};

const K_REP: f64 = 0.6;
const MAX_PAIR_FORCE: f64 = 40.0;
const K_ATTR: f64 = 0.08;
const K_GRAV: f64 = 0.02;
const STEP: f64 = 1.0;
const MAX_STEP: f64 = 10.0;
const COLLISION_PADDING: f64 = 8.0;
const QUENCH_PASSES: usize = 3;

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

    for depth in 1..=max_depth {
        let mut active: Vec<NodeId> = tree
            .depth
            .iter()
            .filter(|(_, node_depth)| **node_depth == depth)
            .map(|(id, _)| id.clone())
            .collect();
        active.sort();

        for id in &active {
            if let Some(previous_rect) = previous.get(id) {
                positions.insert(id.clone(), *previous_rect);
                continue;
            }
            let (w, h) = tree.size[id];
            let parent = &tree.parent[id];
            let (px, py, pw, ph) = rect_tuple(&positions[parent]);
            let (ix, iy, iw, ih) = tree.inner((px, py, pw, ph));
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
            clamp_to_parent(&tree, &mut positions, id);
        }

        let iterations = if depth == 1 { 300 } else { 120 };
        for _ in 0..iterations {
            force_step(&tree, &edges, &mut positions, &active, &pinned);
        }
        resolve_collisions(&tree, &mut positions, &pinned);
    }

    // shortcut: quench is collision-only; the area-sorted displacement and edge
    // alignment passes are still missing. Container bounds are recomputed below
    // (04 §4.6 step 5).
    for _ in 0..QUENCH_PASSES {
        resolve_collisions(&tree, &mut positions, &pinned);
    }
    recompute_bounds(&tree, &mut positions);
    for rect in positions.values_mut() {
        rect.x = snap(rect.x);
        rect.y = snap(rect.y);
    }

    let hash = hash_positions(&positions);
    Layout { positions, hash }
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
    let (ix, iy, iw, ih) = tree.inner(rect_tuple(&parent_rect));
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
        let width = snap_size((bbox.w + 2.0 * PADDING).max(MIN_CONTAINER_W));
        let height = snap_size((bbox.h + 2.0 * PADDING + HEADER).max(MIN_CONTAINER_H));
        positions.insert(
            id,
            Rect::new(bbox.x - PADDING, bbox.y - PADDING - HEADER, width, height),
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
