//! P6: the tree check of a containment edge type.

use crate::model::{EdgeTypes, Graph};
use crate::order::Index;
use crate::scc::components;

/// Which end of an edge is the parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parent {
    /// `from` contains `to`.
    From,
    /// `to` contains `from`.
    To,
}

/// A node with more than one parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parents {
    pub node: String,
    /// Its distinct parents, sorted by bytes.
    pub parents: Vec<String>,
}

/// What [`tree`] found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TreeReport {
    /// The cycles over the chosen types, as [`crate::cycles`] gives them.
    pub cycles: Vec<Vec<String>>,
    /// The nodes with more than one distinct parent, sorted by node.
    pub multiple_parents: Vec<Parents>,
    /// The nodes without a parent, sorted by bytes. Every node of the graph is counted, so an
    /// isolated node is a root.
    pub roots: Vec<String>,
}

impl TreeReport {
    /// The edges form a forest: no cycle and no node with two parents.
    pub fn passes(&self) -> bool {
        self.cycles.is_empty() && self.multiple_parents.is_empty()
    }
}

/// Whether the edges of the chosen types form a forest, read as containment: `parent` says which
/// end contains the other. A node's parents are its distinct parent nodes, so two parallel edges
/// of different types from one parent count once.
pub fn tree(graph: &Graph, types: &EdgeTypes, parent: Parent) -> TreeReport {
    let index = Index::new(graph, types);
    let mut multiple_parents = Vec::new();
    let mut roots = Vec::new();
    for node in 0..index.nodes.len() {
        // Incoming edges are sorted by from, outgoing ones by to: repeats are adjacent.
        let mut parents: Vec<usize> = match parent {
            Parent::From => index.inc[node].iter().map(|&e| index.edges[e].0).collect(),
            Parent::To => index.out[node].iter().map(|&e| index.edges[e].1).collect(),
        };
        parents.dedup();
        match parents.len() {
            0 => roots.push(node),
            1 => {}
            _ => multiple_parents.push(Parents {
                node: index.name(node),
                parents: index.names(parents),
            }),
        }
    }
    TreeReport {
        cycles: components(&index)
            .into_iter()
            .map(|c| index.names(c))
            .collect(),
        multiple_parents,
        roots: index.names(roots),
    }
}
