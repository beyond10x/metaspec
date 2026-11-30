//! One comparison per predicate of the crate with its oracle. Each returns the mismatches it
//! found, each a line `<predicate> <arguments>: got ..., want ...`; the caller prefixes the
//! graph's name (a seed, or a fixture's pack and file).

use crate::cases::oracle::{self, Naive, naive};
use metaspec_graph::{
    Diff, Edge, EdgeTypes, Graph, LayerReport, Parent, Parents, TreeReport, cycles, diff, edges,
    layers, nodes, path, project, reachable, reaching, tree,
};
use std::collections::{BTreeMap, BTreeSet};

/// Records a mismatch; `what` names the call and is written only on a mismatch.
fn check<T: PartialEq + std::fmt::Debug>(
    out: &mut Vec<String>,
    what: impl FnOnce() -> String,
    got: T,
    want: T,
) {
    if got != want {
        out.push(format!("{}: got {got:?}, want {want:?}", what()));
    }
}

/// Every node, and one id that names no part.
fn probes(n: &Naive) -> Vec<String> {
    let mut ids = n.nodes.clone();
    ids.push("zz_gone0".to_string());
    ids
}

/// P1, and D584: equal to its run on the projection.
pub fn cycles_case(g: &Graph, types: &EdgeTypes) -> Vec<String> {
    let mut out = Vec::new();
    let want = naive(g, types).cycles();
    check(
        &mut out,
        || format!("cycles {types:?}"),
        cycles(g, types),
        want.clone(),
    );
    check(
        &mut out,
        || format!("cycles of project {types:?}"),
        cycles(&project(g, types), &EdgeTypes::All),
        want,
    );
    out
}

/// P2 and P3: the closure both ways, the witness, and `a` reaches `b` exactly when `b` is
/// reached from `a`.
pub fn reach_case(g: &Graph, types: &EdgeTypes) -> Vec<String> {
    let mut out = Vec::new();
    let n = naive(g, types);
    let projected = project(g, types);
    let ids = probes(&n);
    let reached_from: Vec<Vec<String>> = ids.iter().map(|b| reaching(g, b, types)).collect();
    for a in &ids {
        let forward = reachable(g, a, types);
        let backward = reaching(g, a, types);
        check(
            &mut out,
            || format!("reachable {a} {types:?}"),
            &forward,
            &n.reachable(a),
        );
        check(
            &mut out,
            || format!("reaching {a} {types:?}"),
            &backward,
            &n.reaching(a),
        );
        check(
            &mut out,
            || format!("reachable of project {a} {types:?}"),
            reachable(&projected, a, &EdgeTypes::All),
            n.reachable(a),
        );
        check(
            &mut out,
            || format!("reaching of project {a} {types:?}"),
            reaching(&projected, a, &EdgeTypes::All),
            n.reaching(a),
        );
        for (b, reaching_b) in ids.iter().zip(&reached_from) {
            check(
                &mut out,
                || format!("{a} reaches {b} vs {b} reached from {a} {types:?}"),
                forward.contains(b),
                reaching_b.contains(a),
            );
            let witness = path(g, a, b, types);
            if let Some(p) = &witness
                && let Some(problem) = not_a_path(&n, types, a, b, p)
            {
                out.push(format!("path {a} {b} {types:?}: {problem}: {p:?}"));
            }
            check(
                &mut out,
                || format!("path {a} {b} {types:?}"),
                witness,
                n.least_shortest(a, b)
                    .map(|p| p.iter().map(oracle::edge).collect::<Vec<_>>()),
            );
        }
    }
    out
}

/// What is wrong with a witness, checked on its own: its ends, its links, its types, its length.
fn not_a_path(n: &Naive, types: &EdgeTypes, a: &str, b: &str, p: &[Edge]) -> Option<String> {
    let mut at = a;
    for e in p {
        if e.from != at {
            return Some(format!("{} does not follow {at}", e.from));
        }
        if !types.contains(&e.carries) {
            return Some(format!("{} is not a chosen type", e.carries));
        }
        if !n
            .edges
            .iter()
            .any(|(f, t, c)| *f == e.from && *t == e.to && *c == e.carries)
        {
            return Some(format!("{e:?} is no edge"));
        }
        at = &e.to;
    }
    if at != b {
        return Some(format!("ends at {at}"));
    }
    if Some(p.len()) != n.distance(a, b) {
        return Some(format!("length {} is not the shortest", p.len()));
    }
    None
}

/// P5 and D584: the projection keeps all nodes and only chosen edges; `path` is found exactly
/// when the oracle finds one on the chosen edges.
pub fn project_case(g: &Graph, types: &EdgeTypes) -> Vec<String> {
    let mut out = Vec::new();
    let n = naive(g, types);
    let projected = project(g, types);
    check(
        &mut out,
        || format!("nodes of project {types:?}"),
        nodes(&projected),
        naive(g, &EdgeTypes::All).nodes,
    );
    check(
        &mut out,
        || format!("edges of project {types:?}"),
        edges(&projected, &EdgeTypes::All),
        n.edge_list(),
    );
    check(
        &mut out,
        || format!("edges {types:?}"),
        edges(g, types),
        n.edge_list(),
    );
    for a in &probes(&n) {
        for b in &probes(&n) {
            check(
                &mut out,
                || format!("path found {a} {b} {types:?}"),
                path(g, a, b, types).is_some(),
                n.distance(a, b).is_some(),
            );
        }
    }
    out
}

/// P4.
pub fn layers_case(
    g: &Graph,
    layer_of: &BTreeMap<String, String>,
    allowed: &BTreeSet<(String, String)>,
) -> Vec<String> {
    let mut out = Vec::new();
    let (violations, unmapped) = naive(g, &EdgeTypes::All).layers(layer_of, allowed);
    check(
        &mut out,
        || format!("layers {layer_of:?} {allowed:?}"),
        layers(g, layer_of, allowed),
        LayerReport {
            violations,
            unmapped,
        },
    );
    out
}

/// P6, and D584: equal to its run on the projection.
pub fn tree_case(g: &Graph, types: &EdgeTypes, parent: Parent) -> Vec<String> {
    let mut out = Vec::new();
    let n = naive(g, types);
    let parents = n.parents(parent == Parent::From);
    let want = TreeReport {
        cycles: n.cycles(),
        multiple_parents: parents
            .iter()
            .filter(|(_, p)| p.len() > 1)
            .map(|(node, p)| Parents {
                node: node.clone(),
                parents: p.clone(),
            })
            .collect(),
        roots: parents
            .iter()
            .filter(|(_, p)| p.is_empty())
            .map(|(node, _)| node.clone())
            .collect(),
    };
    let got = tree(g, types, parent);
    let passes = want.cycles.is_empty() && want.multiple_parents.is_empty();
    check(
        &mut out,
        || format!("tree passes {types:?} {parent:?}"),
        got.passes(),
        passes,
    );
    check(
        &mut out,
        || format!("tree of project {types:?} {parent:?}"),
        tree(&project(g, types), &EdgeTypes::All, parent),
        want.clone(),
    );
    check(&mut out, || format!("tree {types:?} {parent:?}"), got, want);
    out
}

/// P7.
pub fn diff_case(before: &Graph, after: &Graph) -> Vec<String> {
    let mut out = Vec::new();
    let (added_nodes, removed_nodes, added_edges, removed_edges) = oracle::diff(
        &naive(before, &EdgeTypes::All),
        &naive(after, &EdgeTypes::All),
    );
    let want = Diff {
        added_nodes,
        removed_nodes,
        added_edges,
        removed_edges,
    };
    let got = diff(before, after);
    check(
        &mut out,
        || "diff is empty".to_string(),
        got.is_empty(),
        want == Diff::default(),
    );
    check(&mut out, || "P7 diff".to_string(), got, want);
    out
}

/// Fails with the count of mismatches and the first 20, each already under its graph's name.
pub fn assert_none(mismatches: Vec<String>) {
    if mismatches.is_empty() {
        return;
    }
    let shown: Vec<&String> = mismatches.iter().take(20).collect();
    panic!(
        "{} mismatch(es), the first {}:\n{}",
        mismatches.len(),
        shown.len(),
        shown
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
}
