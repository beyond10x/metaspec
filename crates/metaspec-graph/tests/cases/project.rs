//! P5: the projection on chosen edge types and `path` on it (acceptance row 8, D584).

use crate::cases::compare::{assert_none, project_case};
use crate::cases::generate::{Rng, SEEDS, graph, type_choices};
use metaspec_graph::{EdgeTypes, Graph, Link, Part, nodes, path, project};

#[test]
fn project_keeps_every_node_and_only_the_chosen_edges() {
    let g = Graph::new(
        ["zz_b", "zz_a", "zz_c", "zz_alone"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_b", "zz_c", "zz_t1"),
            Link::new("zz_a", "zz_c", "zz_t2"),
        ],
    );
    let chosen = EdgeTypes::only(["zz_t0", "zz_t1"]);
    let p = project(&g, &chosen);
    assert_eq!(
        p,
        Graph::new(
            ["zz_a", "zz_alone", "zz_b", "zz_c"]
                .into_iter()
                .map(Part::new)
                .collect(),
            vec![
                Link::new("zz_a", "zz_b", "zz_t0"),
                Link::new("zz_b", "zz_c", "zz_t1"),
            ],
        )
    );
    assert_eq!(nodes(&p), nodes(&g));
    assert_eq!(path(&g, "zz_a", "zz_c", &chosen).map(|p| p.len()), Some(2));
    assert_eq!(
        path(&g, "zz_a", "zz_c", &EdgeTypes::only(["zz_t0", "zz_t2"])).map(|p| p.len()),
        Some(1)
    );
    assert_eq!(path(&g, "zz_a", "zz_c", &EdgeTypes::only(["zz_t0"])), None);
}

#[test]
fn generated_graphs_equal_the_oracle() {
    let mut mismatches = Vec::new();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let generated = graph(&mut rng);
        for types in type_choices(&mut rng, &generated.types) {
            for m in project_case(&generated.graph, &types) {
                mismatches.push(format!("seed {seed}: {m}"));
            }
        }
    }
    assert_none(mismatches);
}
