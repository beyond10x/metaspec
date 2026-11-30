//! P1: cycles as strongly connected components (acceptance row 5, D584).

use crate::cases::compare::{assert_none, cycles_case};
use crate::cases::generate::{Rng, SEEDS, graph, type_choices};
use metaspec_graph::{EdgeTypes, Graph, Link, Part, cycles};

/// A self-loop on `zz_a` (type `zz_self`), a 2-cycle `zz_n9`, `zz_n10` closed by `zz_close2`
/// and a 3-cycle `zz_f`, `zz_d`, `zz_e` closed by `zz_close3`; parts written out of order.
fn three_cycles() -> Graph {
    Graph::new(
        ["zz_f", "zz_n9", "zz_e", "zz_a", "zz_n10", "zz_d", "zz_x"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_f", "zz_d", "zz_close3"),
            Link::new("zz_a", "zz_a", "zz_self"),
            Link::new("zz_n9", "zz_n10", "zz_t0"),
            Link::new("zz_e", "zz_f", "zz_t0"),
            Link::new("zz_n10", "zz_n9", "zz_close2"),
            Link::new("zz_d", "zz_e", "zz_t0"),
            Link::new("zz_x", "zz_d", "zz_t0"),
        ],
    )
}

fn ids(groups: &[&[&str]]) -> Vec<Vec<String>> {
    groups
        .iter()
        .map(|g| g.iter().map(|s| s.to_string()).collect())
        .collect()
}

#[test]
fn a_self_loop_a_two_cycle_and_a_three_cycle_are_three_sorted_cycles() {
    assert_eq!(
        cycles(&three_cycles(), &EdgeTypes::All),
        ids(&[&["zz_a"], &["zz_d", "zz_e", "zz_f"], &["zz_n10", "zz_n9"]])
    );
}

#[test]
fn removing_a_closing_edge_type_removes_its_cycle() {
    let g = three_cycles();
    assert_eq!(
        cycles(&g, &EdgeTypes::only(["zz_t0", "zz_close2", "zz_close3"])),
        ids(&[&["zz_d", "zz_e", "zz_f"], &["zz_n10", "zz_n9"]])
    );
    assert_eq!(
        cycles(&g, &EdgeTypes::only(["zz_t0", "zz_self", "zz_close3"])),
        ids(&[&["zz_a"], &["zz_d", "zz_e", "zz_f"]])
    );
    assert_eq!(
        cycles(&g, &EdgeTypes::only(["zz_t0", "zz_self", "zz_close2"])),
        ids(&[&["zz_a"], &["zz_n10", "zz_n9"]])
    );
    assert_eq!(
        cycles(&g, &EdgeTypes::Only(Default::default())),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn generated_graphs_equal_the_oracle() {
    let mut mismatches = Vec::new();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let generated = graph(&mut rng);
        for types in type_choices(&mut rng, &generated.types) {
            for m in cycles_case(&generated.graph, &types) {
                mismatches.push(format!("seed {seed}: {m}"));
            }
        }
    }
    assert_none(mismatches);
}
