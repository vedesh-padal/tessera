//! The containment tree the layout walks (`04 §3.1`), plus bottom-up sizes (`04 §3.2`).

use std::collections::BTreeMap;

use tess_core::{CodeNode, EdgeKind, NodeId, NodeKind};
use tess_graph::Graph;

/// Container padding and header (`04 §3.2`, `09 §5.1`).
pub(crate) const PADDING: f64 = 10.0;
pub(crate) const HEADER: f64 = 24.0;
/// Minimums from `09 §5.1`; a leaf is one title row plus its padding.
pub(crate) const MIN_CONTAINER_W: f64 = 120.0;
pub(crate) const MIN_CONTAINER_H: f64 = 36.0;
const LEAF_MIN_W: f64 = 120.0;
const LEAF_MIN_H: f64 = 36.0;
const TITLE_ROW: f64 = 22.0;
const LEAF_PADDING: f64 = 8.0;
/// Conservative mono label metric (`TASK-044`): at zoom 0.55 the 9 px label
/// (glyph + space + name) fits inside `w * 0.55 - 16` at 0.62 em/char.
const LEAF_BASE_WIDTH: f64 = 44.0;
const LEAF_CHAR_WIDTH: f64 = 11.5;
/// Target width-to-height ratio used to choose a deterministic shelf width.
const SHELF_ASPECT: f64 = 1.6;

/// Deterministic shelf packing for a container's children in tree order.
pub(crate) struct ShelfPack {
    pub width: f64,
    pub height: f64,
    /// Top-left child positions relative to the packed bounding box.
    pub positions: Vec<(f64, f64)>,
}

/// Packs children into shelves in their existing deterministic order.
///
/// The shelf target is derived only from the child sizes, so `LayoutTree` and
/// the layout placer compute the same packing; items keep their actual sizes
/// and every gap is one `PADDING`.
pub(crate) fn shelf_pack(sizes: &[(f64, f64)]) -> ShelfPack {
    if sizes.is_empty() {
        return ShelfPack {
            width: 0.0,
            height: 0.0,
            positions: Vec::new(),
        };
    }
    let max_w = sizes
        .iter()
        .map(|(width, _)| *width)
        .fold(0.0_f64, f64::max);
    let area: f64 = sizes
        .iter()
        .map(|(width, height)| (*width + PADDING) * (*height + PADDING))
        .sum();
    let target = (area * SHELF_ASPECT).sqrt().max(max_w);

    let mut positions = Vec::with_capacity(sizes.len());
    let mut x: f64 = 0.0;
    let mut y: f64 = 0.0;
    let mut shelf_height: f64 = 0.0;
    let mut has_items = false;
    let mut width: f64 = 0.0;
    let mut height: f64 = 0.0;
    for (child_w, child_h) in sizes {
        if has_items && x + PADDING + child_w > target + 1e-9 {
            y += shelf_height + PADDING;
            x = 0.0;
            shelf_height = 0.0;
            has_items = false;
        }
        if has_items {
            x += PADDING;
        }
        positions.push((x, y));
        x += child_w;
        shelf_height = shelf_height.max(*child_h);
        width = width.max(x);
        height = height.max(y + child_h);
        has_items = true;
    }
    ShelfPack {
        width,
        height,
        positions,
    }
}

pub(crate) struct LayoutTree {
    pub root: NodeId,
    /// Present when the graph is a forest; never a graph node and never in the scene.
    pub synthetic_root: Option<NodeId>,
    pub parent: BTreeMap<NodeId, NodeId>,
    pub children: BTreeMap<NodeId, Vec<NodeId>>,
    pub depth: BTreeMap<NodeId, usize>,
    pub size: BTreeMap<NodeId, (f64, f64)>,
}

impl LayoutTree {
    /// Builds the tree from `contains` edges.
    ///
    /// A single-root graph uses that node as the root, unchanged. A forest gets
    /// a synthetic root that contains every real root, shelf-packed from their
    /// bottom-up sizes plus padding; `None` only for an empty/rootless graph.
    pub fn build(graph: &Graph) -> Option<Self> {
        let mut by_id: BTreeMap<&NodeId, &CodeNode> = BTreeMap::new();
        for node in graph.nodes() {
            by_id.insert(&node.id, node);
        }

        let mut parent: BTreeMap<NodeId, NodeId> = BTreeMap::new();
        let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        for edge in graph
            .edges()
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Contains)
        {
            parent.insert(edge.to.clone(), edge.from.clone());
            children
                .entry(edge.from.clone())
                .or_default()
                .push(edge.to.clone());
        }

        let mut roots: Vec<&NodeId> = by_id
            .keys()
            .filter(|id| !parent.contains_key(**id))
            .copied()
            .collect();
        if roots.is_empty() {
            return None;
        }
        roots.sort_by(|left, right| {
            let a = by_id[left];
            let b = by_id[right];
            (a.kind, a.name.as_str(), a.id.as_str()).cmp(&(b.kind, b.name.as_str(), b.id.as_str()))
        });

        let synthetic_root = if roots.len() == 1 {
            None
        } else {
            let mut disambiguator = String::new();
            let synthetic = loop {
                let candidate = NodeId::derive(
                    "tessera",
                    "__workspace__",
                    "__workspace_root__",
                    NodeKind::Workspace,
                    &disambiguator,
                );
                if !by_id.contains_key(&candidate) {
                    break candidate;
                }
                disambiguator.push('_');
            };
            for real_root in &roots {
                parent.insert((*real_root).clone(), synthetic.clone());
            }
            children.insert(
                synthetic.clone(),
                roots.iter().map(|real_root| (*real_root).clone()).collect(),
            );
            Some(synthetic)
        };
        let root = synthetic_root.clone().unwrap_or_else(|| roots[0].clone());

        for ids in children.values_mut() {
            ids.sort_by(|left, right| {
                let a = by_id[left];
                let b = by_id[right];
                (a.kind, a.name.as_str(), a.id.as_str()).cmp(&(
                    b.kind,
                    b.name.as_str(),
                    b.id.as_str(),
                ))
            });
        }

        let mut depth: BTreeMap<NodeId, usize> = BTreeMap::new();
        depth.insert(root.clone(), 0);
        let mut frontier = vec![root.clone()];
        while let Some(current) = frontier.pop() {
            let current_depth = depth[&current];
            if let Some(kids) = children.get(&current) {
                for kid in kids {
                    depth.insert(kid.clone(), current_depth + 1);
                    frontier.push(kid.clone());
                }
            }
        }

        let mut size: BTreeMap<NodeId, (f64, f64)> = BTreeMap::new();
        let mut order: Vec<(usize, NodeId)> = depth
            .iter()
            .map(|(id, node_depth)| (*node_depth, id.clone()))
            .collect();
        // Deepest first, so a child's size is known before its parent's.
        order.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
        for (_, id) in order {
            let (w, h) = match children.get(&id) {
                Some(kids) if !kids.is_empty() => {
                    let child_sizes: Vec<(f64, f64)> = kids.iter().map(|kid| size[kid]).collect();
                    let pack = shelf_pack(&child_sizes);
                    (
                        (pack.width + 2.0 * PADDING).max(MIN_CONTAINER_W),
                        (HEADER + pack.height + 2.0 * PADDING).max(MIN_CONTAINER_H),
                    )
                }
                _ => match by_id.get(&id) {
                    Some(node) => leaf_size(node),
                    None => continue,
                },
            };
            size.insert(id, (w, h));
        }

        Some(Self {
            root,
            synthetic_root,
            parent,
            children,
            depth,
            size,
        })
    }

    pub fn inner(&self, rect: (f64, f64, f64, f64)) -> (f64, f64, f64, f64) {
        let (x, y, w, h) = rect;
        (
            x + PADDING,
            y + HEADER,
            (w - 2.0 * PADDING).max(0.0),
            (h - HEADER - PADDING).max(0.0),
        )
    }

    pub fn child_count(&self, id: &NodeId) -> usize {
        self.children.get(id).map_or(0, Vec::len)
    }
}

/// A deterministic, font-free estimate of the label's width (`09 §5.1`).
///
/// The name is the only text a Module-LOD leaf shows. Width grows at 11.5 px
/// per name character above a 44 px base (120 px minimum, no cap), enough for
/// glyph + space + name at the 9 px conservative mono metric at zoom 0.55.
fn leaf_size(node: &CodeNode) -> (f64, f64) {
    let characters = node.name.chars().count() as f64;
    let width = (LEAF_BASE_WIDTH + characters * LEAF_CHAR_WIDTH).max(LEAF_MIN_W);
    let height = LEAF_MIN_H.max(TITLE_ROW + LEAF_PADDING);
    (width, height)
}
