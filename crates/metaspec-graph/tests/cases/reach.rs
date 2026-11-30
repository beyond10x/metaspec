//! P2 and P3: reachability both ways with a shortest witness least by node ids, then by
//! carries (acceptance row 6, D585).

use crate::cases::compare::{assert_none, reach_case};
use crate::cases::generate::{Rng, SEEDS, graph, type_choices};
use metaspec_graph::{Edge, EdgeTypes, Graph, Link, Part, path, reachable, reaching};

fn edge(from: &str, to: &str, carries: &str) -> Edge {
    Edge {
        from: from.to_string(),
        to: to.to_string(),
        carries: carries.to_string(),
    }
}

/// Two shortest ways from `zz_s` to `zz_z`, through `zz_n9` and through `zz_n10` (which sorts
/// first by bytes), each with two parallel types, and a longer way of one type.
fn diamond() -> Graph {
    Graph::new(
        ["zz_z", "zz_n9", "zz_s", "zz_n10", "zz_long"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_s", "zz_n9", "zz_t0"),
            Link::new("zz_n9", "zz_z", "zz_t0"),
            Link::new("zz_s", "zz_n10", "zz_t1"),
            Link::new("zz_s", "zz_n10", "zz_t0"),
            Link::new("zz_n10", "zz_z", "zz_t1"),
            Link::new("zz_s", "zz_long", "zz_t2"),
            Link::new("zz_long", "zz_n9", "zz_t2"),
            Link::new("zz_n9", "zz_z", "zz_t2"),
        ],
    )
}

#[test]
fn the_witness_is_shortest_and_least_by_node_ids_then_by_carries() {
    let g = diamond();
    assert_eq!(
        path(&g, "zz_s", "zz_z", &EdgeTypes::All),
        Some(vec![
            edge("zz_s", "zz_n10", "zz_t0"),
            edge("zz_n10", "zz_z", "zz_t1")
        ])
    );
    assert_eq!(
        path(&g, "zz_s", "zz_z", &EdgeTypes::only(["zz_t0"])),
        Some(vec![
            edge("zz_s", "zz_n9", "zz_t0"),
            edge("zz_n9", "zz_z", "zz_t0")
        ])
    );
    assert_eq!(
        path(&g, "zz_s", "zz_z", &EdgeTypes::only(["zz_t2"])),
        Some(vec![
            edge("zz_s", "zz_long", "zz_t2"),
            edge("zz_long", "zz_n9", "zz_t2"),
            edge("zz_n9", "zz_z", "zz_t2")
        ])
    );
    assert_eq!(path(&g, "zz_s", "zz_s", &EdgeTypes::All), Some(vec![]));
    assert_eq!(path(&g, "zz_z", "zz_s", &EdgeTypes::All), None);
    assert_eq!(path(&g, "zz_gone", "zz_gone", &EdgeTypes::All), None);
}

#[test]
fn reachable_and_reaching_include_the_start_and_are_sorted() {
    let g = diamond();
    assert_eq!(
        reachable(&g, "zz_n9", &EdgeTypes::All),
        vec!["zz_n9".to_string(), "zz_z".to_string()]
    );
    assert_eq!(
        reaching(&g, "zz_n9", &EdgeTypes::only(["zz_t0"])),
        vec!["zz_n9".to_string(), "zz_s".to_string()]
    );
    assert_eq!(
        reachable(&g, "zz_gone", &EdgeTypes::All),
        Vec::<String>::new()
    );
}

#[test]
fn generated_graphs_equal_the_oracle() {
    let mut mismatches = Vec::new();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let generated = graph(&mut rng);
        for types in type_choices(&mut rng, &generated.types) {
            for m in reach_case(&generated.graph, &types) {
                mismatches.push(format!("seed {seed}: {m}"));
            }
        }
    }
    assert_none(mismatches);
}
