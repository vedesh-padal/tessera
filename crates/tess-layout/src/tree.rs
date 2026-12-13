//! The containment tree the layout walks (`04 §3.1`), plus bottom-up sizes (`04 §3.2`).

use std::collections::BTreeMap;

use tess_core::{CodeNode, EdgeKind, NodeId, NodeKind};
use tess_graph::Graph;

const PADDING: f64 = 14.0;
const HEADER: f64 = 24.0;

pub(crate) struct LayoutTree {
    pub root: NodeId,
    pub parent: BTreeMap<NodeId, NodeId>,
    pub children: BTreeMap<NodeId, Vec<NodeId>>,
    pub depth: BTreeMap<NodeId, usize>,
    pub size: BTreeMap<NodeId, (f64, f64)>,
}

impl LayoutTree {
    /// Builds the tree from `contains` edges. `None` when the graph has no single root.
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
        if roots.len() != 1 {
            return None;
        }
        let root = roots.pop()?.clone();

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
            let node = by_id[&id];
            let (w, h) = match children.get(&id) {
                Some(kids) if !kids.is_empty() => {
                    let mut max_w: f64 = 0.0;
                    let mut max_h: f64 = 0.0;
                    for kid in kids {
                        let (kid_w, kid_h) = size[kid];
                        max_w = max_w.max(kid_w);
                        max_h = max_h.max(kid_h);
                    }
                    let count = kids.len() as f64;
                    let columns = count.sqrt().ceil().max(1.0);
                    let rows = (count / columns).ceil().max(1.0);
                    (
                        columns * max_w + (columns + 1.0) * PADDING,
                        HEADER + rows * max_h + (rows + 1.0) * PADDING,
                    )
                }
                _ => leaf_size(node.kind),
            };
            size.insert(id, (w, h));
        }

        Some(Self {
            root,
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

fn leaf_size(kind: NodeKind) -> (f64, f64) {
    match kind {
        NodeKind::File | NodeKind::Module => (240.0, 140.0),
        NodeKind::Struct
        | NodeKind::Union
        | NodeKind::Trait
        | NodeKind::Enum
        | NodeKind::Interface
        | NodeKind::Class => (160.0, 64.0),
        NodeKind::Function | NodeKind::Method | NodeKind::Constructor => (120.0, 44.0),
        NodeKind::Field | NodeKind::Variant => (90.0, 28.0),
        NodeKind::TypeAlias | NodeKind::Constant | NodeKind::Static => (110.0, 32.0),
        NodeKind::Macro => (120.0, 40.0),
        _ => (100.0, 36.0),
    }
}
