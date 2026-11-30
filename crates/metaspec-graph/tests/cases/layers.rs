//! P4: the layer matrix (acceptance row 7, D586).

use crate::cases::compare::{assert_none, layers_case};
use crate::cases::generate::{Rng, SEEDS, graph, layering};
use metaspec_graph::{Edge, Graph, LayerReport, Link, Part, layers};
use std::collections::{BTreeMap, BTreeSet};

fn edge(from: &str, to: &str, carries: &str) -> Edge {
    Edge {
        from: from.to_string(),
        to: to.to_string(),
        carries: carries.to_string(),
    }
}

#[test]
fn only_listed_pairs_pass_and_unmapped_ends_are_named_not_returned() {
    let g = Graph::new(
        ["zz_top", "zz_mid", "zz_low", "zz_free", "zz_top2"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_top", "zz_mid", "zz_t0"),
            Link::new("zz_mid", "zz_low", "zz_t0"),
            Link::new("zz_low", "zz_top", "zz_t0"),
            Link::new("zz_top", "zz_top2", "zz_t0"),
            Link::new("zz_mid", "zz_mid", "zz_t1"),
            Link::new("zz_free", "zz_low", "zz_t0"),
            Link::new("zz_top", "zz_free", "zz_t1"),
        ],
    );
    let layer_of: BTreeMap<String, String> = [
        ("zz_top", "zz_l0"),
        ("zz_top2", "zz_l0"),
        ("zz_mid", "zz_l1"),
        ("zz_low", "zz_l2"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    let allowed: BTreeSet<(String, String)> = [("zz_l0", "zz_l1"), ("zz_l1", "zz_l2")]
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    assert_eq!(
        layers(&g, &layer_of, &allowed),
        LayerReport {
            violations: vec![
                edge("zz_low", "zz_top", "zz_t0"),
                edge("zz_mid", "zz_mid", "zz_t1"),
                edge("zz_top", "zz_top2", "zz_t0"),
            ],
            unmapped: vec!["zz_free".to_string()],
        }
    );
}

#[test]
fn generated_graphs_equal_the_oracle() {
    let mut mismatches = Vec::new();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let generated = graph(&mut rng);
        let (layer_of, allowed) = layering(&mut rng, &generated.graph);
        for m in layers_case(&generated.graph, &layer_of, &allowed) {
            mismatches.push(format!("seed {seed}: {m}"));
        }
    }
    assert_none(mismatches);
}
