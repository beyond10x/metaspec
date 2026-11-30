//! Naive oracles: the definitions of the story written the slow, obvious way (distance and
//! closure matrices, every shortest path enumerated, set differences), sharing no code with the
//! crate but its input types.

use metaspec_graph::{Edge, EdgeTypes, Graph};
use std::collections::{BTreeMap, BTreeSet};

pub type Triple = (String, String, String);

/// The nodes and chosen edges of a graph, with all-pairs distances and positive closure.
pub struct Naive {
    pub nodes: Vec<String>,
    pub edges: Vec<Triple>,
    dist: Vec<Vec<Option<usize>>>,
    plus: Vec<Vec<bool>>,
}

fn chosen(types: &EdgeTypes, carries: &str) -> bool {
    match types {
        EdgeTypes::All => true,
        EdgeTypes::Only(set) => set.iter().any(|t| t == carries),
    }
}

pub fn naive(graph: &Graph, types: &EdgeTypes) -> Naive {
    let nodes: BTreeSet<String> = graph.parts.iter().map(|p| p.id.clone()).collect();
    let mut edges: BTreeSet<Triple> = BTreeSet::new();
    for link in &graph.links {
        if let (Some(f), Some(t), Some(c)) = (&link.from, &link.to, &link.carries)
            && nodes.contains(f)
            && nodes.contains(t)
            && chosen(types, c)
        {
            edges.insert((f.clone(), t.clone(), c.clone()));
        }
    }
    let nodes: Vec<String> = nodes.into_iter().collect();
    let edges: Vec<Triple> = edges.into_iter().collect();
    let n = nodes.len();
    let at = |id: &str| nodes.iter().position(|x| x == id).expect("a node");
    let mut dist = vec![vec![None; n]; n];
    let mut plus = vec![vec![false; n]; n];
    for (i, row) in dist.iter_mut().enumerate() {
        row[i] = Some(0);
    }
    for (f, t, _) in &edges {
        let (i, j) = (at(f), at(t));
        plus[i][j] = true;
        if i != j {
            dist[i][j] = Some(1);
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if plus[i][k] && plus[k][j] {
                    plus[i][j] = true;
                }
                if let (Some(a), Some(b)) = (dist[i][k], dist[k][j])
                    && dist[i][j].is_none_or(|d| a + b < d)
                {
                    dist[i][j] = Some(a + b);
                }
            }
        }
    }
    Naive {
        nodes,
        edges,
        dist,
        plus,
    }
}

pub fn edge((from, to, carries): &Triple) -> Edge {
    Edge {
        from: from.clone(),
        to: to.clone(),
        carries: carries.clone(),
    }
}

impl Naive {
    fn at(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|x| x == id)
    }

    pub fn edge_list(&self) -> Vec<Edge> {
        self.edges.iter().map(edge).collect()
    }

    pub fn distance(&self, from: &str, to: &str) -> Option<usize> {
        self.dist[self.at(from)?][self.at(to)?]
    }

    /// Every node with a path from `from`, `from` included.
    pub fn reachable(&self, from: &str) -> Vec<String> {
        let Some(i) = self.at(from) else {
            return Vec::new();
        };
        (0..self.nodes.len())
            .filter(|&j| self.dist[i][j].is_some())
            .map(|j| self.nodes[j].clone())
            .collect()
    }

    /// Every node with a path to `to`, `to` included.
    pub fn reaching(&self, to: &str) -> Vec<String> {
        let Some(j) = self.at(to) else {
            return Vec::new();
        };
        (0..self.nodes.len())
            .filter(|&i| self.dist[i][j].is_some())
            .map(|i| self.nodes[i].clone())
            .collect()
    }

    /// The sets of nodes on a common cycle, each sorted, sorted.
    pub fn cycles(&self) -> Vec<Vec<String>> {
        let n = self.nodes.len();
        let mut out: BTreeSet<Vec<String>> = BTreeSet::new();
        for i in 0..n {
            if self.plus[i][i] {
                let members: Vec<String> = (0..n)
                    .filter(|&j| self.plus[i][j] && self.plus[j][i])
                    .map(|j| self.nodes[j].clone())
                    .collect();
                out.insert(members);
            }
        }
        out.into_iter().collect()
    }

    /// Every shortest path from `from` to `to`, then the least by its node sequence, then by
    /// its carries sequence.
    pub fn least_shortest(&self, from: &str, to: &str) -> Option<Vec<Triple>> {
        let length = self.distance(from, to)?;
        let mut all: Vec<Vec<Triple>> = Vec::new();
        let mut current: Vec<Triple> = Vec::new();
        self.walk(from, from, to, length, &mut current, &mut all);
        all.into_iter().min_by_key(|path| {
            let nodes: Vec<String> = path.iter().map(|(_, t, _)| t.clone()).collect();
            let carries: Vec<String> = path.iter().map(|(_, _, c)| c.clone()).collect();
            (nodes, carries)
        })
    }

    fn walk(
        &self,
        start: &str,
        at: &str,
        goal: &str,
        length: usize,
        current: &mut Vec<Triple>,
        all: &mut Vec<Vec<Triple>>,
    ) {
        let depth = current.len();
        if depth == length {
            if at == goal {
                all.push(current.clone());
            }
            return;
        }
        for e in self.edges.iter().filter(|(f, _, _)| f == at) {
            let next = &e.1;
            if self.distance(start, next) == Some(depth + 1)
                && self.distance(next, goal) == Some(length - depth - 1)
            {
                current.push(e.clone());
                self.walk(start, next, goal, length, current, all);
                current.pop();
            }
        }
    }

    /// The chosen edges whose layer pair is not allowed, and the ends of edges without a layer.
    pub fn layers(
        &self,
        layer_of: &BTreeMap<String, String>,
        allowed: &BTreeSet<(String, String)>,
    ) -> (Vec<Edge>, Vec<String>) {
        let mut bad = Vec::new();
        let mut unmapped = BTreeSet::new();
        for e in &self.edges {
            match (layer_of.get(&e.0), layer_of.get(&e.1)) {
                (Some(a), Some(b)) => {
                    if !allowed.contains(&(a.clone(), b.clone())) {
                        bad.push(edge(e));
                    }
                }
                (a, b) => {
                    if a.is_none() {
                        unmapped.insert(e.0.clone());
                    }
                    if b.is_none() {
                        unmapped.insert(e.1.clone());
                    }
                }
            }
        }
        (bad, unmapped.into_iter().collect())
    }

    /// Per node its distinct parents; `parent_is_from` reads `from` as the parent.
    pub fn parents(&self, parent_is_from: bool) -> Vec<(String, Vec<String>)> {
        self.nodes
            .iter()
            .map(|node| {
                let parents: BTreeSet<String> = self
                    .edges
                    .iter()
                    .filter_map(|(f, t, _)| {
                        let (parent, child) = if parent_is_from { (f, t) } else { (t, f) };
                        (child == node).then(|| parent.clone())
                    })
                    .collect();
                (node.clone(), parents.into_iter().collect())
            })
            .collect()
    }
}

/// (added nodes, removed nodes, added edges, removed edges) from `before` to `after`.
pub fn diff(before: &Naive, after: &Naive) -> (Vec<String>, Vec<String>, Vec<Edge>, Vec<Edge>) {
    let only = |a: &Vec<String>, b: &Vec<String>| -> Vec<String> {
        a.iter().filter(|x| !b.contains(x)).cloned().collect()
    };
    let only_edges = |a: &Vec<Triple>, b: &Vec<Triple>| -> Vec<Edge> {
        a.iter().filter(|x| !b.contains(x)).map(edge).collect()
    };
    (
        only(&after.nodes, &before.nodes),
        only(&before.nodes, &after.nodes),
        only_edges(&after.edges, &before.edges),
        only_edges(&before.edges, &after.edges),
    )
}
