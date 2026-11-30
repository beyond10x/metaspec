//! P1: cycles as strongly connected components, by an iterative Tarjan (no recursion, so a long
//! chain does not overflow a small stack).

use crate::model::{EdgeTypes, Graph};
use crate::order::Index;

/// The cycles over the chosen edge types: every strongly connected component of more than one
/// node, and every node with an edge to itself, each once. Members are sorted by bytes; the
/// cycles are sorted by their first member.
pub fn cycles(graph: &Graph, types: &EdgeTypes) -> Vec<Vec<String>> {
    let index = Index::new(graph, types);
    components(&index)
        .into_iter()
        .map(|c| index.names(c))
        .collect()
}

/// The cyclic components of an index, members ascending, sorted.
pub(crate) fn components(index: &Index) -> Vec<Vec<usize>> {
    const UNSEEN: usize = usize::MAX;
    let n = index.nodes.len();
    let mut order = vec![UNSEEN; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut calls: Vec<(usize, usize)> = Vec::new();
    let mut next = 0;
    let mut found = Vec::new();
    for root in 0..n {
        if order[root] != UNSEEN {
            continue;
        }
        order[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        calls.push((root, 0));
        while let Some(&(v, at)) = calls.last() {
            if let Some(&e) = index.out[v].get(at) {
                if let Some(top) = calls.last_mut() {
                    top.1 += 1;
                }
                let w = index.edges[e].1;
                if order[w] == UNSEEN {
                    order[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    calls.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(order[w]);
                }
                continue;
            }
            calls.pop();
            if let Some(&(u, _)) = calls.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == order[v] {
                let mut component = Vec::new();
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component.push(w);
                    if w == v {
                        break;
                    }
                }
                let self_loop = index.out[v].iter().any(|&e| index.edges[e].1 == v);
                if component.len() > 1 || self_loop {
                    component.sort_unstable();
                    found.push(component);
                }
            }
        }
    }
    found.sort_unstable();
    found
}
