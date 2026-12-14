//! Scene request and payload (`03 §9.2`, `03 §9.4`, `04 §6`).

use serde::{Deserialize, Serialize};
use tess_core::{Confidence, EdgeKind, NodeFlags, NodeKind, Visibility};

/// Camera in world units (`04 §2`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct CameraState {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    pub viewport: CameraViewport,
    pub dpr: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CameraViewport {
    pub width: f64,
    pub height: f64,
}

/// `Visibility | "all"`, so the wire keeps the spec's spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum VisibilityFilter {
    All,
    Public,
    Crate,
    Module,
    Private,
    Protected,
    Unknown,
}

/// `DiffStatus | "all"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum DiffFilter {
    All,
    Added,
    Removed,
    Modified,
    Moved,
    Renamed,
    Unchanged,
    Conflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub enum Heatmap {
    None,
    Complexity,
    Churn,
    FanIn,
}

/// Filters carried by the canvas (`01 §8.3`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct CanvasFilters {
    /// `null` means every kind.
    pub kinds: Option<Vec<NodeKind>>,
    pub edge_kinds: Vec<EdgeKind>,
    pub visibility: VisibilityFilter,
    pub languages: Vec<String>,
    pub tests: bool,
    pub external: bool,
    pub diff: DiffFilter,
    pub heatmap: Heatmap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum SceneLevel {
    Architecture,
    Package,
    Module,
    Code,
}

/// `layout/scene` params (`03 §9.4`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct SceneRequest {
    pub canvas_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    /// Absent means "the whole scene": all visible nodes and the full extent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera: Option<CameraState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<SceneLevel>,
    pub filters: CanvasFilters,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct SceneMetrics {
    pub loc: u32,
    pub complexity: u32,
    pub fan_in: u32,
    pub fan_out: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum DiffStatus {
    Added,
    Removed,
    Modified,
    Moved,
    Renamed,
    Unchanged,
    Conflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum ChangeBit {
    Signature,
    Body,
    Visibility,
    Documentation,
    Flags,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct DiffState {
    pub status: DiffStatus,
    pub bits: Vec<ChangeBit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct OverlayAnchorState {
    pub overlay_path: String,
    pub claim_ids: Vec<String>,
    pub unanchored: bool,
}

/// One block in the scene (`03 §9.2`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct SceneNode {
    pub id: String,
    pub kind: NodeKind,
    pub name: String,
    pub qualified_name: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub parent_id: Option<String>,
    pub depth: u32,
    pub flags: NodeFlags,
    pub visibility: Visibility,
    pub signature: Option<String>,
    pub code_lines: Option<Vec<String>>,
    /// Absolute 1-based source line of `code_lines[0]` on Code cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_start_line: Option<u32>,
    pub metrics: SceneMetrics,
    /// Indexed files under this node; set on Architecture cards only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_count: Option<u32>,
    /// Up to 12 dominant declaration kinds for the density strip (Architecture).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<Vec<NodeKind>>,
    pub diff: Option<DiffState>,
    pub overlay: Option<OverlayAnchorState>,
}

/// One routed wire (`03 §9.2`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct SceneEdge {
    pub id: String,
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub confidence: Confidence,
    /// Cubic Bézier control points: `[start, c1, c2, end]`.
    pub points: Vec<[f64; 2]>,
    pub width: f64,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct AggregateEdge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub count: u32,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "snake_case"))]
pub enum BoundaryDirection {
    In,
    Out,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct BoundaryStub {
    pub id: String,
    pub target_id: Option<String>,
    pub label: String,
    pub direction: BoundaryDirection,
    pub count: u32,
}

/// The scene the webview draws (`03 §9.2`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename_all = "camelCase"))]
pub struct GraphScene {
    pub api_version: u32,
    pub revision: u64,
    pub canvas_id: String,
    pub level: SceneLevel,
    pub camera: CameraState,
    pub nodes: Vec<SceneNode>,
    pub edges: Vec<SceneEdge>,
    pub aggregates: Vec<AggregateEdge>,
    pub boundaries: Vec<BoundaryStub>,
    pub extent: Rect,
}
