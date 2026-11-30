//! P4: the layer matrix.

use crate::model::{Edge, EdgeTypes, Graph};
use crate::order::Index;
use std::collections::{BTreeMap, BTreeSet};

/// What [`layers`] found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerReport {
    /// The edges whose (layer of `from`, layer of `to`) is not an allowed pair, in edge order.
    pub violations: Vec<Edge>,
    /// The ends of edges that have no layer, sorted by bytes. Their edges are no violation.
    pub unmapped: Vec<String>,
}

/// The edges of every type that break the layer matrix. `layer_of` maps a node id to its layer;
/// `allowed` lists the (from layer, to layer) pairs an edge may join. Only listed pairs are
/// allowed: an edge within one layer is allowed only when that pair is listed. An edge with an
/// end that has no layer is no violation, and that end is named in `unmapped`. For a subset of
/// edge types, run it on [`crate::project`].
pub fn layers(
    graph: &Graph,
    layer_of: &BTreeMap<String, String>,
    allowed: &BTreeSet<(String, String)>,
) -> LayerReport {
    let index = Index::new(graph, &EdgeTypes::All);
    let layer: Vec<Option<&String>> = index.nodes.iter().map(|&id| layer_of.get(id)).collect();
    let mut violations = Vec::new();
    let mut unmapped = BTreeSet::new();
    for (e, &(f, t, _)) in index.edges.iter().enumerate() {
        match (layer[f], layer[t]) {
            (Some(a), Some(b)) => {
                if !allowed.contains(&(a.clone(), b.clone())) {
                    violations.push(index.edge(e));
                }
            }
            (a, b) => {
                if a.is_none() {
                    unmapped.insert(f);
                }
                if b.is_none() {
                    unmapped.insert(t);
                }
            }
        }
    }
    LayerReport {
        violations,
        unmapped: index.names(unmapped),
    }
}
