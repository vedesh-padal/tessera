//! The graph node store. Edges, layout and metrics arrive with their own tasks.

use tess_core::CodeNode;

/// All nodes for one revision. Order is the order the adapters produced them.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    nodes: Vec<CodeNode>,
}

impl Graph {
    pub fn new(nodes: Vec<CodeNode>) -> Self {
        Self { nodes }
    }

    pub fn nodes(&self) -> &[CodeNode] {
        &self.nodes
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
