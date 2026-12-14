//! Code LOD source snippets and world-space card metrics (`09 §5.3`, TASK-047).

use std::collections::BTreeMap;

use tess_core::{CodeNode, NodeId, NodeKind};

/// Default/maximum source lines shown on a Code card (`09 §5.3` default 6).
pub const MAX_CODE_LINES: usize = 6;

/// World-space mono font size for code cards; at anchor 1.6 -> ~11 px screen.
pub const CODE_FONT_WORLD: f64 = 7.0;
/// World-space line height; at anchor 1.6 -> ~14 px screen.
pub const CODE_LINE_HEIGHT_WORLD: f64 = 9.0;
/// World-space title row above the code surface.
pub const CODE_TITLE_ROW_WORLD: f64 = 24.0;
/// World-space horizontal padding inside a code card.
pub const CODE_PADDING_X_WORLD: f64 = 8.0;
/// World-space vertical padding above/below the code lines.
pub const CODE_PADDING_Y_WORLD: f64 = 6.0;
/// World-space gap between the line-number gutter and code text.
pub const CODE_GUTTER_GAP_WORLD: f64 = 8.0;
/// Conservative mono glyph width, matching the label-fit metric.
pub const CODE_MONO_EM: f64 = 0.62;
pub const CODE_CHAR_WIDTH_WORLD: f64 = CODE_FONT_WORLD * CODE_MONO_EM;

/// The source surface for one declaration node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeCode {
    pub lines: Vec<String>,
    /// Absolute 1-based source line of `lines[0]`.
    pub start_line: u32,
}

/// Code snippets keyed by declaration node id.
pub type CodeMap = BTreeMap<NodeId, NodeCode>;

/// Declaration kinds that carry a source surface at Code LOD.
pub fn has_code_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function
            | NodeKind::Method
            | NodeKind::Constructor
            | NodeKind::Struct
            | NodeKind::Enum
            | NodeKind::Trait
            | NodeKind::Union
            | NodeKind::TypeAlias
    )
}

fn common_indent(lines: &[&str]) -> String {
    let mut prefix: Option<String> = None;
    for line in lines.iter().filter(|line| !line.trim().is_empty()) {
        let indent: String = line
            .chars()
            .take_while(|character| *character == ' ' || *character == '\t')
            .collect();
        prefix = Some(match prefix {
            None => indent,
            Some(current) => current
                .chars()
                .zip(indent.chars())
                .take_while(|(left, right)| left == right)
                .map(|(left, _)| left)
                .collect(),
        });
    }
    prefix.unwrap_or_default()
}

/// Extracts the first up-to-six dedented source lines within `node.range`.
///
/// UTF-8 safe: ranges that are not char boundaries or exceed the source are
/// rejected instead of panicking. Non-code kinds return `None`.
pub fn code_for_node(node: &CodeNode, source: &str) -> Option<NodeCode> {
    if !has_code_kind(node.kind) {
        return None;
    }
    let start = node.range.start;
    let end = node.range.end;
    if start >= end
        || end > source.len()
        || !source.is_char_boundary(start)
        || !source.is_char_boundary(end)
    {
        return None;
    }
    let start_line = u32::try_from(
        source
            .get(..start)?
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count()
            + 1,
    )
    .ok()?;
    let raw: Vec<&str> = source
        .get(start..end)?
        .lines()
        .take(MAX_CODE_LINES)
        .collect();
    if raw.is_empty() {
        return None;
    }
    let common = common_indent(&raw);
    let lines: Vec<String> = raw
        .iter()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                line.strip_prefix(common.as_str())
                    .unwrap_or(line)
                    .trim_end()
                    .to_owned()
            }
        })
        .collect();
    if lines.iter().all(|line| line.is_empty()) {
        return None;
    }
    Some(NodeCode { lines, start_line })
}

/// Builds the Code snippet map for the indexed graph from retained sources.
pub fn extract_code_map(nodes: &[CodeNode], sources: &BTreeMap<&str, &str>) -> CodeMap {
    let mut code = CodeMap::new();
    for node in nodes {
        if !has_code_kind(node.kind) {
            continue;
        }
        let Some(source) = sources.get(node.file.as_str()) else {
            continue;
        };
        if let Some(snippet) = code_for_node(node, source) {
            code.insert(node.id.clone(), snippet);
        }
    }
    code
}

/// Absolute line-number digit count for this snippet's gutter.
pub fn gutter_digits(start_line: u32, line_count: usize) -> usize {
    let start = usize::try_from(start_line).unwrap_or(usize::MAX).max(1);
    let last = start.saturating_add(line_count.saturating_sub(1));
    last.to_string().len()
}

pub fn gutter_width_world(snippet: &NodeCode) -> f64 {
    gutter_digits(snippet.start_line, snippet.lines.len()) as f64 * CODE_CHAR_WIDTH_WORLD
}

/// World width fitting the line-number gutter plus the longest shown line.
pub fn code_content_width(snippet: &NodeCode) -> f64 {
    let longest = snippet
        .lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as f64;
    CODE_PADDING_X_WORLD * 2.0
        + gutter_width_world(snippet)
        + CODE_GUTTER_GAP_WORLD
        + longest * CODE_CHAR_WIDTH_WORLD
}

/// World height below the title row for padding + all code lines.
pub fn code_area_height(snippet: &NodeCode) -> f64 {
    CODE_PADDING_Y_WORLD * 2.0 + snippet.lines.len() as f64 * CODE_LINE_HEIGHT_WORLD
}

/// Card size for a declaration leaf with a source surface.
pub fn code_leaf_size(title_width: f64, snippet: &NodeCode, min_height: f64) -> (f64, f64) {
    let width = title_width.max(code_content_width(snippet)).ceil();
    let height = (CODE_TITLE_ROW_WORLD + code_area_height(snippet)).max(min_height);
    (width, height)
}
