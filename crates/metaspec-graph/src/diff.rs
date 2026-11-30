//! P7: the diff of two graphs by nodes and edge triples.

use crate::model::{Edge, EdgeTypes, Graph};
use crate::order::{edges, nodes};
use std::collections::BTreeSet;

/// What [`diff`] found, each list sorted (nodes by bytes, edges in edge order).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diff {
    pub added_nodes: Vec<String>,
    pub removed_nodes: Vec<String>,
    pub added_edges: Vec<Edge>,
    pub removed_edges: Vec<Edge>,
}

impl Diff {
    /// Nothing was added or removed.
    pub fn is_empty(&self) -> bool {
        self.added_nodes.is_empty()
            && self.removed_nodes.is_empty()
            && self.added_edges.is_empty()
            && self.removed_edges.is_empty()
    }
}

/// The nodes and edges (of every type) that `after` adds to `before` and removes from it. Edges
/// are compared as (from, to, carries) triples, never by a link's `id`, whose repeat number
/// `#<n>` depends on the position of the link.
pub fn diff(before: &Graph, after: &Graph) -> Diff {
    fn split<T: Ord + Clone>(before: Vec<T>, after: Vec<T>) -> (Vec<T>, Vec<T>) {
        let (b, a): (BTreeSet<T>, BTreeSet<T>) =
            (before.into_iter().collect(), after.into_iter().collect());
        (
            a.difference(&b).cloned().collect(),
            b.difference(&a).cloned().collect(),
        )
    }
    let (added_nodes, removed_nodes) = split(nodes(before), nodes(after));
    let (added_edges, removed_edges) = split(
        edges(before, &EdgeTypes::All),
        edges(after, &EdgeTypes::All),
    );
    Diff {
        added_nodes,
        removed_nodes,
        added_edges,
        removed_edges,
    }
}
