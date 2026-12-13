//! The graph: nodes plus edges. Layout, metrics and queries arrive later.

use tess_core::{CodeEdge, CodeNode};

/// All nodes and edges for one revision.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    nodes: Vec<CodeNode>,
    edges: Vec<CodeEdge>,
}

impl Graph {
    /// A graph with nodes only; edges arrive with their own task.
    pub fn new(nodes: Vec<CodeNode>) -> Self {
        Self {
            nodes,
            edges: Vec::new(),
        }
    }

    pub fn with_edges(nodes: Vec<CodeNode>, edges: Vec<CodeEdge>) -> Self {
        Self { nodes, edges }
    }

    pub fn nodes(&self) -> &[CodeNode] {
        &self.nodes
    }

    pub fn edges(&self) -> &[CodeEdge] {
        &self.edges
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
