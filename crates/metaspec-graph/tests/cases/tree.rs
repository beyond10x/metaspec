//! P6: the tree check of a containment edge type (acceptance row 9, D587).

use crate::cases::compare::{assert_none, tree_case};
use crate::cases::generate::{Rng, SEEDS, graph, type_choices};
use metaspec_graph::{EdgeTypes, Graph, Link, Parent, Parents, Part, tree};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn parts(ids: &[&str]) -> Vec<Part> {
    ids.iter().copied().map(Part::new).collect()
}

#[test]
fn a_tree_and_a_forest_pass() {
    let g = Graph::new(
        parts(&["zz_root", "zz_a", "zz_b", "zz_c", "zz_other"]),
        vec![
            Link::new("zz_root", "zz_a", "zz_in"),
            Link::new("zz_root", "zz_b", "zz_in"),
            Link::new("zz_a", "zz_c", "zz_in"),
            Link::new("zz_c", "zz_root", "zz_t0"),
        ],
    );
    let report = tree(&g, &EdgeTypes::only(["zz_in"]), Parent::From);
    assert!(report.passes(), "{report:?}");
    assert_eq!(report.roots, strings(&["zz_other", "zz_root"]));
    assert!(report.cycles.is_empty() && report.multiple_parents.is_empty());
}

#[test]
fn a_node_with_two_parents_is_named_with_both() {
    let g = Graph::new(
        parts(&["zz_p2", "zz_p1", "zz_child"]),
        vec![
            Link::new("zz_p2", "zz_child", "zz_in"),
            Link::new("zz_p1", "zz_child", "zz_in"),
        ],
    );
    let report = tree(&g, &EdgeTypes::only(["zz_in"]), Parent::From);
    assert!(!report.passes());
    assert_eq!(
        report.multiple_parents,
        vec![Parents {
            node: "zz_child".to_string(),
            parents: strings(&["zz_p1", "zz_p2"]),
        }]
    );
    assert_eq!(report.roots, strings(&["zz_p1", "zz_p2"]));
    let flipped = tree(&g, &EdgeTypes::only(["zz_in"]), Parent::To);
    assert!(flipped.passes(), "{flipped:?}");
    assert_eq!(flipped.roots, strings(&["zz_child"]));
}

#[test]
fn a_cycle_on_the_chosen_type_is_reported_and_one_on_another_type_is_not() {
    let g = Graph::new(
        parts(&["zz_a", "zz_b", "zz_c", "zz_d"]),
        vec![
            Link::new("zz_a", "zz_b", "zz_in"),
            Link::new("zz_b", "zz_a", "zz_in"),
            Link::new("zz_c", "zz_d", "zz_t0"),
            Link::new("zz_d", "zz_c", "zz_t0"),
        ],
    );
    let report = tree(&g, &EdgeTypes::only(["zz_in"]), Parent::From);
    assert!(!report.passes());
    assert_eq!(report.cycles, vec![strings(&["zz_a", "zz_b"])]);
    assert_eq!(report.roots, strings(&["zz_c", "zz_d"]));
}

#[test]
fn generated_graphs_equal_the_oracle() {
    let mut mismatches = Vec::new();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let generated = graph(&mut rng);
        for types in type_choices(&mut rng, &generated.types) {
            for parent in [Parent::From, Parent::To] {
                for m in tree_case(&generated.graph, &types, parent) {
                    mismatches.push(format!("seed {seed}: {m}"));
                }
            }
        }
    }
    assert_none(mismatches);
}
