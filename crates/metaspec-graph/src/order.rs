//! The one order of every output, and the index the predicates run on.
//!
//! Nodes are numbered in the byte order of their ids, so comparing two numbers compares the ids.
//! Edges are kept sorted by (from, to, carries) and without repeats; each node's outgoing edges
//! are sorted by (to, carries) and its incoming ones by (from, carries).

use crate::model::{Edge, EdgeTypes, Graph};

pub(crate) struct Index<'g> {
    /// The distinct part ids, sorted by bytes; a node is its position here.
    pub nodes: Vec<&'g str>,
    /// (from, to, carries), sorted, distinct.
    pub edges: Vec<(usize, usize, &'g str)>,
    /// Per node, the positions in `edges` of its outgoing edges.
    pub out: Vec<Vec<usize>>,
    /// Per node, the positions in `edges` of its incoming edges.
    pub inc: Vec<Vec<usize>>,
}

impl<'g> Index<'g> {
    pub fn new(graph: &'g Graph, types: &EdgeTypes) -> Self {
        let mut nodes: Vec<&str> = graph.parts.iter().map(|p| p.id.as_str()).collect();
        nodes.sort_unstable();
        nodes.dedup();
        let mut edges = Vec::with_capacity(graph.links.len());
        for link in &graph.links {
            let (Some(from), Some(to), Some(carries)) = (
                link.from.as_deref(),
                link.to.as_deref(),
                link.carries.as_deref(),
            ) else {
                continue;
            };
            if !types.contains(carries) {
                continue;
            }
            if let (Ok(f), Ok(t)) = (nodes.binary_search(&from), nodes.binary_search(&to)) {
                edges.push((f, t, carries));
            }
        }
        edges.sort_unstable();
        edges.dedup();
        let mut out = vec![Vec::new(); nodes.len()];
        let mut inc = vec![Vec::new(); nodes.len()];
        for (i, &(f, t, _)) in edges.iter().enumerate() {
            out[f].push(i);
            inc[t].push(i);
        }
        Index {
            nodes,
            edges,
            out,
            inc,
        }
    }

    pub fn node(&self, id: &str) -> Option<usize> {
        self.nodes.binary_search(&id).ok()
    }

    pub fn name(&self, node: usize) -> String {
        self.nodes[node].to_string()
    }

    pub fn names(&self, nodes: impl IntoIterator<Item = usize>) -> Vec<String> {
        nodes.into_iter().map(|n| self.name(n)).collect()
    }

    pub fn edge(&self, position: usize) -> Edge {
        let (f, t, carries) = self.edges[position];
        Edge {
            from: self.name(f),
            to: self.name(t),
            carries: carries.to_string(),
        }
    }
}

/// The nodes of a graph: its distinct part ids, sorted by bytes.
pub fn nodes(graph: &Graph) -> Vec<String> {
    let index = Index::new(graph, &EdgeTypes::Only(Default::default()));
    index.names(0..index.nodes.len())
}

/// The edges of a graph of the chosen types, sorted by (from, to, carries) and without repeats.
/// A link with a missing field, or with an end that names no part, is no edge.
pub fn edges(graph: &Graph, types: &EdgeTypes) -> Vec<Edge> {
    let index = Index::new(graph, types);
    (0..index.edges.len()).map(|i| index.edge(i)).collect()
}
