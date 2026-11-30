//! Every predicate gives equal values on two runs and on a shuffled copy of the same graph
//! (acceptance row 11).

use crate::cases::generate::{Rng, SEEDS, graph, layering, shuffled, type_choices};
use metaspec_graph::{
    EdgeTypes, Graph, Parent, cycles, diff, edges, layers, nodes, path, project, reachable,
    reaching, tree,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Every answer of every predicate on `g`, written out.
fn answers(
    g: &Graph,
    choices: &[EdgeTypes],
    layer_of: &BTreeMap<String, String>,
    allowed: &BTreeSet<(String, String)>,
    other: &Graph,
) -> String {
    let mut out = String::new();
    let ids = nodes(g);
    writeln!(out, "nodes {ids:?}").unwrap();
    for types in choices {
        writeln!(out, "edges {:?}", edges(g, types)).unwrap();
        writeln!(out, "cycles {:?}", cycles(g, types)).unwrap();
        writeln!(out, "project {:?}", project(g, types)).unwrap();
        for parent in [Parent::From, Parent::To] {
            writeln!(out, "tree {:?}", tree(g, types, parent)).unwrap();
        }
        for a in &ids {
            writeln!(out, "reachable {a} {:?}", reachable(g, a, types)).unwrap();
            writeln!(out, "reaching {a} {:?}", reaching(g, a, types)).unwrap();
            for b in &ids {
                writeln!(out, "path {a} {b} {:?}", path(g, a, b, types)).unwrap();
            }
        }
    }
    writeln!(out, "layers {:?}", layers(g, layer_of, allowed)).unwrap();
    writeln!(out, "diff {:?}", diff(g, other)).unwrap();
    writeln!(out, "diff back {:?}", diff(other, g)).unwrap();
    out
}

#[test]
fn every_predicate_is_equal_on_two_runs_and_on_a_shuffled_copy() {
    // Every pair of nodes under every type choice, three times: a quarter of the seeds.
    for seed in 0..SEEDS / 4 {
        let mut rng = Rng::new(seed);
        let generated = graph(&mut rng);
        let other = graph(&mut rng).graph;
        let g = &generated.graph;
        let choices = type_choices(&mut rng, &generated.types);
        let (layer_of, allowed) = layering(&mut rng, g);
        let first = answers(g, &choices, &layer_of, &allowed, &other);
        let second = answers(g, &choices, &layer_of, &allowed, &other);
        assert_eq!(first, second, "seed {seed}: two runs");
        let copy = shuffled(&mut rng, g);
        let other_copy = shuffled(&mut rng, &other);
        let third = answers(&copy, &choices, &layer_of, &allowed, &other_copy);
        assert_eq!(first, third, "seed {seed}: a shuffled copy");
    }
}
