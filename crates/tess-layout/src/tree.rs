//! The containment tree the layout walks (`04 §3.1`), plus bottom-up sizes (`04 §3.2`).

use std::collections::BTreeMap;

use tess_core::{CodeNode, EdgeKind, NodeId, NodeKind};
use tess_graph::Graph;
use tess_protocol::SceneLevel;

use crate::code::{CodeMap, NodeCode, code_area_height, code_content_width, code_leaf_size};

/// Module/Code container padding and header (`04 §3.2`, `09 §5.1`).
pub(crate) const PADDING: f64 = 10.0;
pub(crate) const HEADER: f64 = 24.0;
/// Minimums from `09 §5.1`; a leaf is one title row plus its padding.
pub(crate) const MIN_CONTAINER_W: f64 = 120.0;
pub(crate) const MIN_CONTAINER_H: f64 = 36.0;
const LEAF_MIN_W: f64 = 120.0;
const LEAF_MIN_H: f64 = 36.0;
const TITLE_ROW: f64 = 22.0;
const LEAF_PADDING: f64 = 8.0;
/// Conservative mono label metric (TASK-044/034): a glyph symbol + space +
/// name at 0.62 em per character at the band's anchor font size.
const MONO_EM: f64 = 0.62;
const LABEL_PADDING: f64 = 16.0;
const COUNT_GAP: f64 = 6.0;

/// Module/Code leaf width: enough for 9 px labels at zoom 0.55.
const LEAF_BASE_WIDTH: f64 = 44.0;
const LEAF_CHAR_WIDTH: f64 = 11.5;
/// Architecture cards are sized for the 0.12 anchor: taller header and large
/// world-unit cards so labels stay legible at the far-out view.
const ARCH_PADDING: f64 = 20.0;
const ARCH_HEADER: f64 = 480.0;
const ARCH_LEAF_BASE_WIDTH: f64 = 1700.0;
const ARCH_LEAF_CHAR_WIDTH: f64 = 20.0;
const ARCH_LEAF_HEIGHT: f64 = 560.0;
const ARCH_ANCHOR: f64 = 0.12;
const ARCH_FONT: f64 = 9.0;
/// Package cards are sized for the 0.40 anchor with an 11 px minimum label.
const PACKAGE_PADDING: f64 = 12.0;
const PACKAGE_HEADER: f64 = 36.0;
const PACKAGE_LEAF_BASE_WIDTH: f64 = 90.0;
const PACKAGE_LEAF_CHAR_WIDTH: f64 = 18.0;
const PACKAGE_LEAF_HEIGHT: f64 = 56.0;
const PACKAGE_ANCHOR: f64 = 0.40;
const PACKAGE_FONT: f64 = 11.0;
/// Target width-to-height ratio used to choose a deterministic shelf width.
const MODULE_SHELF_ASPECT: f64 = 1.6;
const ARCH_SHELF_ASPECT: f64 = 1.6;
const PACKAGE_SHELF_ASPECT: f64 = 3.2;

/// Whether a node kind appears in the scene at `level` (`04 §6.1`).
pub fn level_includes_kind(level: SceneLevel, kind: NodeKind) -> bool {
    match level {
        SceneLevel::Architecture => matches!(
            kind,
            NodeKind::Workspace
                | NodeKind::Package
                | NodeKind::Crate
                | NodeKind::Directory
                | NodeKind::ExternalPackage
        ),
        SceneLevel::Package => matches!(
            kind,
            NodeKind::Workspace
                | NodeKind::Package
                | NodeKind::Crate
                | NodeKind::Directory
                | NodeKind::ExternalPackage
                | NodeKind::File
                | NodeKind::Module
        ),
        SceneLevel::Module | SceneLevel::Code => true,
    }
}

/// ASCII glyph width in characters from `nodeKindStyle` (max is `{}` = 2).
fn glyph_chars(kind: NodeKind) -> usize {
    match kind {
        NodeKind::Package | NodeKind::Crate | NodeKind::Module => 2,
        _ => 1,
    }
}

/// Deterministic shelf packing for a container's children in tree order.
pub(crate) struct ShelfPack {
    pub width: f64,
    pub height: f64,
    /// Top-left child positions relative to the packed bounding box.
    pub positions: Vec<(f64, f64)>,
}

/// Packs children into shelves in their existing deterministic order.
///
/// The shelf target is derived only from the child sizes and the level's gap,
/// so `LayoutTree` and the layout placer compute the same packing; items keep
/// their actual sizes and every gap is one `padding`.
pub(crate) fn shelf_pack(sizes: &[(f64, f64)], padding: f64, aspect: f64) -> ShelfPack {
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
        .map(|(width, height)| (*width + padding) * (*height + padding))
        .sum();
    let target = (area * aspect).sqrt().max(max_w);

    let mut positions = Vec::with_capacity(sizes.len());
    let mut x: f64 = 0.0;
    let mut y: f64 = 0.0;
    let mut shelf_height: f64 = 0.0;
    let mut has_items = false;
    let mut width: f64 = 0.0;
    let mut height: f64 = 0.0;
    for (child_w, child_h) in sizes {
        if has_items && x + padding + child_w > target + 1e-9 {
            y += shelf_height + padding;
            x = 0.0;
            shelf_height = 0.0;
            has_items = false;
        }
        if has_items {
            x += padding;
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
    pub padding: f64,
    pub header: f64,
    /// Extra header height for containers that also show a Code surface.
    pub extra_headers: BTreeMap<NodeId, f64>,
    pub shelf_aspect: f64,
    /// Minimum width for containers after header-label fitting.
    pub min_widths: BTreeMap<NodeId, f64>,
}

struct LevelMetrics {
    padding: f64,
    header: f64,
    anchor: f64,
    anchor_font: f64,
    shelf_aspect: f64,
}

fn metrics(level: SceneLevel) -> LevelMetrics {
    match level {
        SceneLevel::Architecture => LevelMetrics {
            padding: ARCH_PADDING,
            header: ARCH_HEADER,
            anchor: ARCH_ANCHOR,
            anchor_font: ARCH_FONT,
            shelf_aspect: ARCH_SHELF_ASPECT,
        },
        SceneLevel::Package => LevelMetrics {
            padding: PACKAGE_PADDING,
            header: PACKAGE_HEADER,
            anchor: PACKAGE_ANCHOR,
            anchor_font: PACKAGE_FONT,
            shelf_aspect: PACKAGE_SHELF_ASPECT,
        },
        SceneLevel::Module | SceneLevel::Code => LevelMetrics {
            padding: PADDING,
            header: HEADER,
            anchor: 1.0,
            // renderer fontFor(1.0) = round(10 * sqrt(1)) = 10 px
            anchor_font: (10.0 * (1.0_f64).sqrt()).round().clamp(9.0, 13.0),
            shelf_aspect: MODULE_SHELF_ASPECT,
        },
    }
}

/// Minimum container width so `glyph + " " + name` and the child count fit
/// inside the header at the band anchor (`04 §6.2`, `09 §5.1`).
fn container_min_width(node: &CodeNode, child_count: usize, metric: &LevelMetrics) -> f64 {
    let count_font = (metric.anchor_font - 1.0).max(9.0);
    let label_chars = node.name.chars().count() as f64 + 1.0 + glyph_chars(node.kind) as f64;
    let count_digits = child_count.to_string().len() as f64;
    let label_px = label_chars * MONO_EM * metric.anchor_font;
    let count_px = count_digits * MONO_EM * count_font + COUNT_GAP;
    let world = (label_px + count_px + LABEL_PADDING) / metric.anchor;
    (world + 1.0).ceil().max(MIN_CONTAINER_W)
}

impl LayoutTree {
    /// Builds the Module tree from `contains` edges.
    pub fn build(graph: &Graph) -> Option<Self> {
        Self::build_for_level(graph, SceneLevel::Module)
    }

    /// Builds the containment tree for one scene level.
    ///
    /// A single-root graph uses that node as the root, unchanged. A forest gets
    /// a synthetic root that contains every real root, shelf-packed from their
    /// bottom-up sizes plus padding; `None` only for an empty/rootless graph.
    pub fn build_for_level(graph: &Graph, level: SceneLevel) -> Option<Self> {
        Self::build_for_level_with_code(graph, level, &CodeMap::new())
    }

    /// Builds the containment tree for one level, sizing Code cards from the
    /// source snippet map at Code LOD. Other levels ignore `code`.
    pub(crate) fn build_for_level_with_code(
        graph: &Graph,
        level: SceneLevel,
        code: &CodeMap,
    ) -> Option<Self> {
        let metric = metrics(level);
        let mut by_id: BTreeMap<&NodeId, &CodeNode> = BTreeMap::new();
        for node in graph.nodes() {
            if level_includes_kind(level, node.kind) {
                by_id.insert(&node.id, node);
            }
        }

        let mut parent: BTreeMap<NodeId, NodeId> = BTreeMap::new();
        let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        for edge in graph
            .edges()
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Contains)
        {
            if !by_id.contains_key(&edge.from) || !by_id.contains_key(&edge.to) {
                continue;
            }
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
        let mut min_widths: BTreeMap<NodeId, f64> = BTreeMap::new();
        let mut extra_headers: BTreeMap<NodeId, f64> = BTreeMap::new();
        let snippet_for = |id: &NodeId| -> Option<&NodeCode> {
            if level == SceneLevel::Code {
                code.get(id)
            } else {
                None
            }
        };
        let mut order: Vec<(usize, NodeId)> = depth
            .iter()
            .map(|(id, node_depth)| (*node_depth, id.clone()))
            .collect();
        // Deepest first, so a child's size is known before its parent's.
        order.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
        for (_, id) in order {
            let snippet = snippet_for(&id);
            let (w, h) = match children.get(&id) {
                Some(kids) if !kids.is_empty() => {
                    let child_sizes: Vec<(f64, f64)> = kids.iter().map(|kid| size[kid]).collect();
                    let pack = shelf_pack(&child_sizes, metric.padding, metric.shelf_aspect);
                    let header_floor = by_id.get(&id).map_or(MIN_CONTAINER_W, |node| {
                        container_min_width(node, kids.len(), &metric)
                    });
                    let code_extra = snippet.map(code_area_height).unwrap_or(0.0);
                    if code_extra > 0.0 {
                        extra_headers.insert(id.clone(), code_extra);
                    }
                    let code_width = snippet.map(code_content_width).unwrap_or(0.0);
                    let width = (pack.width + 2.0 * metric.padding)
                        .max(MIN_CONTAINER_W)
                        .max(header_floor)
                        .max(code_width);
                    min_widths.insert(id.clone(), width);
                    (
                        width,
                        (metric.header + code_extra + pack.height + 2.0 * metric.padding)
                            .max(MIN_CONTAINER_H),
                    )
                }
                _ => match by_id.get(&id) {
                    Some(node) => match snippet {
                        Some(snippet) if level == SceneLevel::Code => {
                            code_leaf_size(module_title_width(node), snippet, LEAF_MIN_H)
                        }
                        _ => leaf_size(node, level),
                    },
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
            padding: metric.padding,
            header: metric.header,
            extra_headers,
            shelf_aspect: metric.shelf_aspect,
            min_widths,
        })
    }

    /// Header height for one container, including its Code surface if any.
    pub fn header_for(&self, id: &NodeId) -> f64 {
        self.header + self.extra_headers.get(id).copied().unwrap_or(0.0)
    }

    pub fn inner_for(&self, id: &NodeId, rect: (f64, f64, f64, f64)) -> (f64, f64, f64, f64) {
        let (x, y, w, h) = rect;
        let header = self.header_for(id);
        (
            x + self.padding,
            y + header,
            (w - 2.0 * self.padding).max(0.0),
            (h - header - self.padding).max(0.0),
        )
    }

    pub fn child_count(&self, id: &NodeId) -> usize {
        self.children.get(id).map_or(0, Vec::len)
    }
}

fn module_title_width(node: &CodeNode) -> f64 {
    let characters = node.name.chars().count() as f64;
    (LEAF_BASE_WIDTH + characters * LEAF_CHAR_WIDTH).max(LEAF_MIN_W)
}

/// A deterministic, font-free estimate of the leaf card's size at `level`.
fn leaf_size(node: &CodeNode, level: SceneLevel) -> (f64, f64) {
    let characters = node.name.chars().count() as f64;
    match level {
        SceneLevel::Architecture => (
            (ARCH_LEAF_BASE_WIDTH + characters * ARCH_LEAF_CHAR_WIDTH).max(LEAF_MIN_W),
            ARCH_LEAF_HEIGHT,
        ),
        SceneLevel::Package => (
            (PACKAGE_LEAF_BASE_WIDTH + characters * PACKAGE_LEAF_CHAR_WIDTH).max(LEAF_MIN_W),
            PACKAGE_LEAF_HEIGHT,
        ),
        SceneLevel::Module | SceneLevel::Code => (
            module_title_width(node),
            LEAF_MIN_H.max(TITLE_ROW + LEAF_PADDING),
        ),
    }
}
