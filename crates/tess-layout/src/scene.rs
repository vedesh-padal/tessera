//! Builds a `GraphScene` from the graph and its layout (`03 §9.2`, `04 §6`).

use std::collections::{BTreeMap, BTreeSet};
use tess_core::CodeNode;

use tess_core::{EdgeKind, NodeId, NodeKind};
use tess_graph::Graph;
use tess_protocol::{
    AggregateEdge, BoundaryStub, CameraState, CameraViewport, GraphScene, Rect, SceneEdge,
    SceneLevel, SceneMetrics, SceneNode, SceneRequest,
};

use crate::code::{CodeMap, has_code_kind};
use crate::{Positions, Rect as LayoutRect};

/// The payload version the scene carries.
pub const API_VERSION: u32 = 1;

/// World units of prefetch around the viewport (`04 §6.4`).
pub const DEFAULT_MARGIN: f64 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SceneError {
    /// Only Module LOD is implemented (`TASK-008`).
    UnsupportedLevel(SceneLevel),
}

/// Scene edges are the reference wires; containment is nesting, not a wire.
fn is_scene_edge(kind: EdgeKind) -> bool {
    matches!(
        kind,
        EdgeKind::Calls
            | EdgeKind::References
            | EdgeKind::Imports
            | EdgeKind::ReExports
            | EdgeKind::Implements
    )
}

/// Kinds rolled up into container-to-container aggregates (`04 §7.2`).
fn is_aggregate_kind(kind: EdgeKind) -> bool {
    matches!(
        kind,
        EdgeKind::Calls | EdgeKind::References | EdgeKind::Imports | EdgeKind::ReExports
    )
}

/// Builds the scene for one request (`04 §6.1`).
///
/// `positions` must come from `layout_for_level` for the requested level; the
/// Module/Code schemas keep their existing node and edge sets, while
/// Architecture/Package only expose nodes present in their filtered layout.
pub fn build_scene(
    graph: &Graph,
    positions: &Positions,
    revision: u64,
    canvas_id: &str,
    request: &SceneRequest,
) -> Result<GraphScene, SceneError> {
    build_scene_with_code(
        graph,
        positions,
        revision,
        canvas_id,
        request,
        &CodeMap::new(),
    )
}

/// Builds a scene with optional Code LOD source snippets (`09 §5.3`).
pub fn build_scene_with_code(
    graph: &Graph,
    positions: &Positions,
    revision: u64,
    canvas_id: &str,
    request: &SceneRequest,
    code: &CodeMap,
) -> Result<GraphScene, SceneError> {
    let level = request.level.unwrap_or(SceneLevel::Module);
    let parents = parents(graph);
    let by_id: BTreeMap<&NodeId, &CodeNode> =
        graph.nodes().iter().map(|node| (&node.id, node)).collect();
    let has_children: BTreeSet<NodeId> = parents.values().cloned().collect();
    let depths = depths(graph, &parents);
    let viewport = request
        .camera
        .map(|camera| world_viewport(&camera, request.margin.unwrap_or(DEFAULT_MARGIN)));
    let architecture = if level == SceneLevel::Architecture {
        Some(architecture_stats(graph))
    } else {
        None
    };

    let mut nodes = Vec::new();
    let mut included: BTreeSet<NodeId> = BTreeSet::new();
    let mut extent: Option<LayoutRect> = None;

    let mut ordered: Vec<&NodeId> = graph.nodes().iter().map(|node| &node.id).collect();
    ordered.sort();

    for id in ordered {
        let Some(node) = graph.nodes().iter().find(|node| &node.id == id) else {
            continue;
        };
        let Some(rect) = positions.get(id) else {
            continue;
        };
        if !crate::level_includes_kind(level, node.kind) {
            continue;
        }
        // shortcut: childless file nodes are hidden at Module/Code; Package
        // shows them as file cards and Architecture has no file nodes at all.
        if matches!(level, SceneLevel::Module | SceneLevel::Code)
            && node.kind == NodeKind::File
            && !has_children.contains(id)
        {
            continue;
        }
        extent = Some(match extent {
            Some(current) => union(current, *rect),
            None => *rect,
        });

        if let Some(viewport) = viewport
            && !intersects(*rect, viewport)
        {
            continue;
        }
        included.insert(id.clone());
        let (metrics, file_count, density) = match &architecture {
            Some(stats) => {
                let (files, ticks, fan_in, fan_out) =
                    stats.get(id).cloned().unwrap_or((0, Vec::new(), 0, 0));
                (
                    SceneMetrics {
                        loc: 0,
                        complexity: 0,
                        fan_in,
                        fan_out,
                    },
                    Some(files),
                    Some(ticks),
                )
            }
            None => (
                SceneMetrics {
                    loc: 0,
                    complexity: 0,
                    fan_in: 0,
                    fan_out: 0,
                },
                None,
                None,
            ),
        };
        let (code_lines, code_start_line) = if level == SceneLevel::Code && has_code_kind(node.kind)
        {
            match code.get(id) {
                Some(snippet) => (Some(snippet.lines.clone()), Some(snippet.start_line)),
                None => (None, None),
            }
        } else {
            (None, None)
        };
        nodes.push(SceneNode {
            id: id.as_str().to_owned(),
            kind: node.kind,
            name: node.name.clone(),
            qualified_name: node.qualified_name.clone(),
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: rect.h,
            parent_id: parents.get(id).map(|parent| parent.as_str().to_owned()),
            depth: depths.get(id).copied().unwrap_or(0) as u32,
            flags: node.flags,
            visibility: node.visibility,
            signature: None,
            code_lines,
            code_start_line,
            metrics,
            file_count,
            density,
            diff: None,
            overlay: None,
        });
    }

    let aggregates_visible = matches!(level, SceneLevel::Architecture | SceneLevel::Package);
    let mut edges = Vec::new();
    let aggregates = if aggregates_visible {
        aggregated_edges(graph, &included, level, &parents, &by_id)
    } else {
        for edge in graph.edges() {
            if !is_scene_edge(edge.kind) {
                continue;
            }
            if !included.contains(&edge.from) || !included.contains(&edge.to) {
                continue;
            }
            let (Some(from), Some(to)) = (positions.get(&edge.from), positions.get(&edge.to))
            else {
                continue;
            };
            let points = route(*from, *to);
            edges.push(SceneEdge {
                id: edge.id.as_str().to_owned(),
                from: edge.from.as_str().to_owned(),
                to: edge.to.as_str().to_owned(),
                kind: edge.kind,
                confidence: edge.confidence,
                points,
                width: width(edge.kind),
                count: edge.count as u32,
            });
        }
        Vec::new()
    };

    let extent = extent.map_or(
        Rect {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        },
        |rect| Rect {
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: rect.h,
        },
    );

    let camera = request.camera.unwrap_or_else(|| CameraState {
        x: extent.x + extent.w / 2.0,
        y: extent.y + extent.h / 2.0,
        zoom: 1.0,
        viewport: CameraViewport {
            width: extent.w.max(1.0),
            height: extent.h.max(1.0),
        },
        dpr: 1.0,
    });

    Ok(GraphScene {
        api_version: API_VERSION,
        revision,
        canvas_id: canvas_id.to_owned(),
        level,
        camera,
        nodes,
        edges,
        aggregates,
        boundaries: Vec::<BoundaryStub>::new(),
        extent,
    })
}

/// Rolls base reference edges up to visible containers for Architecture or
/// Package (`04 §7.2`). Only aggregates whose two endpoint containers are in
/// the loaded scene are emitted.
fn aggregated_edges(
    graph: &Graph,
    included: &BTreeSet<NodeId>,
    level: SceneLevel,
    parents: &BTreeMap<NodeId, NodeId>,
    by_id: &BTreeMap<&NodeId, &CodeNode>,
) -> Vec<AggregateEdge> {
    let mut merged: BTreeMap<(NodeId, NodeId, EdgeKind), (u32, tess_core::Confidence)> =
        BTreeMap::new();
    for edge in graph.edges() {
        if !is_aggregate_kind(edge.kind) {
            continue;
        }
        let from = if level == SceneLevel::Architecture {
            architecture_container(&edge.from, parents, by_id)
        } else {
            package_container(&edge.from, parents, by_id)
        };
        let to = if level == SceneLevel::Architecture {
            architecture_container(&edge.to, parents, by_id)
        } else {
            package_container(&edge.to, parents, by_id)
        };
        let (Some(from), Some(to)) = (from, to) else {
            continue;
        };
        if from == to || !included.contains(&from) || !included.contains(&to) {
            continue;
        }
        let contribution = u32::try_from(edge.count).unwrap_or(u32::MAX);
        match merged.get_mut(&(from.clone(), to.clone(), edge.kind)) {
            Some((count, confidence)) => {
                *count = count.saturating_add(contribution);
                *confidence = confidence.weaker(edge.confidence);
            }
            None => {
                merged.insert((from, to, edge.kind), (contribution, edge.confidence));
            }
        }
    }
    merged
        .into_iter()
        .map(|((from, to, kind), (count, confidence))| AggregateEdge {
            from: from.as_str().to_owned(),
            to: to.as_str().to_owned(),
            kind,
            count,
            confidence,
        })
        .collect()
}

fn architecture_container(
    id: &NodeId,
    parents: &BTreeMap<NodeId, NodeId>,
    by_id: &BTreeMap<&NodeId, &CodeNode>,
) -> Option<NodeId> {
    let mut current = id.clone();
    loop {
        let node = by_id.get(&current)?;
        if node.kind == NodeKind::Crate {
            return Some(current);
        }
        current = parents.get(&current)?.clone();
    }
}

/// Nearest module ancestor wins over its file; otherwise the nearest file is
/// the Package container. The endpoint itself is a candidate if it is a
/// module or file.
fn package_container(
    id: &NodeId,
    parents: &BTreeMap<NodeId, NodeId>,
    by_id: &BTreeMap<&NodeId, &CodeNode>,
) -> Option<NodeId> {
    let mut current = id.clone();
    let mut nearest_file: Option<NodeId> = None;
    loop {
        let node = by_id.get(&current)?;
        if node.kind == NodeKind::Module {
            return Some(current);
        }
        if node.kind == NodeKind::File && nearest_file.is_none() {
            nearest_file = Some(current.clone());
        }
        match parents.get(&current) {
            Some(parent) => current = parent.clone(),
            None => return nearest_file,
        }
    }
}

type ArchStats = (u32, Vec<NodeKind>, u32, u32);

/// File count, density ticks and cross-boundary in/out reference counts for
/// every node visible at Architecture (`09 §5.3`).
fn architecture_stats(graph: &Graph) -> BTreeMap<NodeId, ArchStats> {
    let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for edge in graph
        .edges()
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Contains)
    {
        children
            .entry(edge.from.clone())
            .or_default()
            .push(edge.to.clone());
    }
    for kids in children.values_mut() {
        kids.sort();
    }
    let by_id: BTreeMap<&NodeId, &CodeNode> =
        graph.nodes().iter().map(|node| (&node.id, node)).collect();
    let architecture_ids: BTreeSet<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| crate::level_includes_kind(SceneLevel::Architecture, node.kind))
        .map(|node| node.id.clone())
        .collect();

    let descendants = |id: &NodeId| -> BTreeSet<NodeId> {
        let mut set = BTreeSet::new();
        let mut stack = vec![id.clone()];
        while let Some(current) = stack.pop() {
            if !set.insert(current.clone()) {
                continue;
            }
            if let Some(kids) = children.get(&current) {
                stack.extend(kids.iter().cloned());
            }
        }
        set
    };

    let descendant_sets: BTreeMap<NodeId, BTreeSet<NodeId>> = architecture_ids
        .iter()
        .map(|id| (id.clone(), descendants(id)))
        .collect();
    let reference_edges: Vec<&tess_core::CodeEdge> = graph
        .edges()
        .iter()
        .filter(|edge| is_scene_edge(edge.kind))
        .collect();

    let mut out = BTreeMap::new();
    for id in &architecture_ids {
        let set = &descendant_sets[id];
        let mut files: Vec<&CodeNode> = set
            .iter()
            .filter_map(|member| by_id.get(member).copied())
            .filter(|node| node.kind == NodeKind::File)
            .collect();
        files.sort_by(|left, right| {
            left.qualified_name
                .cmp(&right.qualified_name)
                .then_with(|| left.id.cmp(&right.id))
        });

        let mut dominant: Vec<NodeKind> = Vec::new();
        for file in &files {
            let mut counts: BTreeMap<NodeKind, u32> = BTreeMap::new();
            let mut stack = vec![file.id.clone()];
            let mut seen = BTreeSet::new();
            while let Some(current) = stack.pop() {
                if !seen.insert(current.clone()) {
                    continue;
                }
                if let Some(node) = by_id.get(&current)
                    && node.kind != NodeKind::File
                {
                    *counts.entry(node.kind).or_insert(0) += 1;
                }
                if let Some(kids) = children.get(&current) {
                    stack.extend(kids.iter().cloned());
                }
            }
            let kind = counts
                .iter()
                .max_by(|(left_kind, left_count), (right_kind, right_count)| {
                    left_count
                        .cmp(right_count)
                        .then_with(|| right_kind.cmp(left_kind))
                })
                .map(|(kind, _)| *kind)
                .unwrap_or(NodeKind::File);
            dominant.push(kind);
        }
        let ticks: Vec<NodeKind> = if dominant.len() <= 12 {
            dominant
        } else {
            (0..12)
                .map(|index| dominant[index * dominant.len() / 12])
                .collect()
        };

        let mut fan_in: u32 = 0;
        let mut fan_out: u32 = 0;
        for edge in &reference_edges {
            let from_inside = set.contains(&edge.from);
            let to_inside = set.contains(&edge.to);
            if from_inside && !to_inside {
                fan_out += 1;
            } else if to_inside && !from_inside {
                fan_in += 1;
            }
        }

        out.insert(id.clone(), (files.len() as u32, ticks, fan_in, fan_out));
    }
    out
}

fn parents(graph: &Graph) -> BTreeMap<NodeId, NodeId> {
    let mut parents = BTreeMap::new();
    for edge in graph.edges() {
        if edge.kind == EdgeKind::Contains {
            parents.insert(edge.to.clone(), edge.from.clone());
        }
    }
    parents
}

fn depths(graph: &Graph, parents: &BTreeMap<NodeId, NodeId>) -> BTreeMap<NodeId, usize> {
    let mut depths = BTreeMap::new();
    let mut frontier: Vec<NodeId> = graph
        .nodes()
        .iter()
        .filter(|node| !parents.contains_key(&node.id))
        .map(|node| node.id.clone())
        .collect();
    for id in &frontier {
        depths.insert(id.clone(), 0);
    }
    while let Some(current) = frontier.pop() {
        let depth = depths[&current];
        for edge in graph.edges() {
            if edge.kind == EdgeKind::Contains && edge.from == current {
                depths.insert(edge.to.clone(), depth + 1);
                frontier.push(edge.to.clone());
            }
        }
    }
    depths
}

fn world_viewport(camera: &CameraState, margin: f64) -> LayoutRect {
    let zoom = camera.zoom.max(0.05);
    let half_width = camera.viewport.width / zoom / 2.0 + margin;
    let half_height = camera.viewport.height / zoom / 2.0 + margin;
    LayoutRect::new(
        camera.x - half_width,
        camera.y - half_height,
        half_width * 2.0,
        half_height * 2.0,
    )
}

fn intersects(rect: LayoutRect, viewport: LayoutRect) -> bool {
    rect.x < viewport.x + viewport.w
        && viewport.x < rect.x + rect.w
        && rect.y < viewport.y + viewport.h
        && viewport.y < rect.y + rect.h
}

fn union(left: LayoutRect, right: LayoutRect) -> LayoutRect {
    let x = left.x.min(right.x);
    let y = left.y.min(right.y);
    let right_edge = (left.x + left.w).max(right.x + right.w);
    let bottom_edge = (left.y + left.h).max(right.y + right.h);
    LayoutRect::new(x, y, right_edge - x, bottom_edge - y)
}

fn width(kind: EdgeKind) -> f64 {
    match kind {
        EdgeKind::Calls | EdgeKind::Implements => 1.5,
        _ => 1.0,
    }
}

/// Cubic Bézier control points from the source boundary to the target boundary
/// (`04 §7.1`): perpendicular offset clamped to 24..160.
fn route(from: LayoutRect, to: LayoutRect) -> Vec<[f64; 2]> {
    let (fx, fy) = center(from);
    let (tx, ty) = center(to);
    let start = boundary(from, (tx, ty));
    let end = boundary(to, (fx, fy));

    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let distance = (dx * dx + dy * dy).sqrt().max(1.0);
    let offset = (distance * 0.18).clamp(24.0, 160.0);
    let normal = (-dy / distance, dx / distance);

    let control = |t: f64| {
        [
            start.0 + dx * t + normal.0 * offset,
            start.1 + dy * t + normal.1 * offset,
        ]
    };
    vec![
        [start.0, start.1],
        control(0.33),
        control(0.66),
        [end.0, end.1],
    ]
}

fn center(rect: LayoutRect) -> (f64, f64) {
    (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
}

/// Where the segment from the rect's centre toward `toward` leaves the rect.
fn boundary(rect: LayoutRect, toward: (f64, f64)) -> (f64, f64) {
    let (cx, cy) = center(rect);
    let dx = toward.0 - cx;
    let dy = toward.1 - cy;
    let tx = if dx.abs() > f64::EPSILON {
        (rect.w / 2.0) / dx.abs()
    } else {
        f64::INFINITY
    };
    let ty = if dy.abs() > f64::EPSILON {
        (rect.h / 2.0) / dy.abs()
    } else {
        f64::INFINITY
    };
    let t = tx.min(ty).min(1.0);
    (cx + dx * t, cy + dy * t)
}
