//! P2, P3 and P5: reachability both ways, the shortest witness, and the projection on chosen
//! edge types. Breadth-first over sorted adjacency.

use crate::model::{Edge, EdgeTypes, Graph, Link, Part};
use crate::order::Index;
use std::collections::VecDeque;

const NONE: usize = usize::MAX;

/// Breadth-first from `start`, forward over outgoing edges or backward over incoming ones,
/// stopping once `goal` is reached. Returns, per node, whether it was reached and the position
/// of the edge it was first reached by.
fn search(
    index: &Index,
    start: usize,
    forward: bool,
    goal: Option<usize>,
) -> (Vec<bool>, Vec<usize>) {
    let n = index.nodes.len();
    let mut reached = vec![false; n];
    let mut via = vec![NONE; n];
    let mut queue = VecDeque::from([start]);
    reached[start] = true;
    while let Some(v) = queue.pop_front() {
        if Some(v) == goal {
            break;
        }
        let adjacent = if forward {
            &index.out[v]
        } else {
            &index.inc[v]
        };
        for &e in adjacent {
            let (f, t, _) = index.edges[e];
            let w = if forward { t } else { f };
            if !reached[w] {
                reached[w] = true;
                via[w] = e;
                queue.push_back(w);
            }
        }
    }
    (reached, via)
}

fn reached_names(index: &Index, start: &str, forward: bool) -> Vec<String> {
    let Some(start) = index.node(start) else {
        return Vec::new();
    };
    let (reached, _) = search(index, start, forward, None);
    index.names((0..reached.len()).filter(|&v| reached[v]))
}

/// The nodes `from` reaches over the chosen edge types, `from` included, sorted by bytes. Empty
/// when `from` is no node.
pub fn reachable(graph: &Graph, from: &str, types: &EdgeTypes) -> Vec<String> {
    reached_names(&Index::new(graph, types), from, true)
}

/// The nodes that reach `to` over the chosen edge types, `to` included, sorted by bytes. Empty
/// when `to` is no node.
pub fn reaching(graph: &Graph, to: &str, types: &EdgeTypes) -> Vec<String> {
    reached_names(&Index::new(graph, types), to, false)
}

/// A shortest path from `from` to `to` whose every edge is of a chosen type, its edges in path
/// order: of all shortest paths the least by its sequence of node ids, then by its sequence of
/// edge types. `Some(vec![])` when `from` is `to`; `None` when there is no such path or either
/// end is no node.
pub fn path(graph: &Graph, from: &str, to: &str, types: &EdgeTypes) -> Option<Vec<Edge>> {
    let index = Index::new(graph, types);
    let (start, goal) = (index.node(from)?, index.node(to)?);
    // Breadth-first over adjacency sorted by (to, carries) reaches each node first from the
    // earliest node of the previous level, which carries the least path: so the first edge to
    // a node is the last edge of its least shortest path.
    let (reached, via) = search(&index, start, true, Some(goal));
    if !reached[goal] {
        return None;
    }
    let mut edges = Vec::new();
    let mut at = goal;
    while at != start {
        let e = via[at];
        edges.push(index.edge(e));
        at = index.edges[e].0;
    }
    edges.reverse();
    Some(edges)
}

/// The graph with every node and only the edges of the chosen types: parts sorted by id, one
/// link per edge in edge order. Every predicate run with `types` equals its run on this graph
/// with [`EdgeTypes::All`].
pub fn project(graph: &Graph, types: &EdgeTypes) -> Graph {
    let index = Index::new(graph, types);
    Graph {
        parts: index.nodes.iter().map(|&id| Part::new(id)).collect(),
        links: (0..index.edges.len())
            .map(|e| {
                let Edge { from, to, carries } = index.edge(e);
                Link::new(from, to, carries)
            })
            .collect(),
    }
}
