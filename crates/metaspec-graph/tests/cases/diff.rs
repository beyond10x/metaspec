//! P7: the diff of two graphs by nodes and edge triples (acceptance row 10, D582).

use crate::cases::compare::{assert_none, diff_case};
use crate::cases::generate::{Rng, SEEDS, graph, shuffled};
use metaspec_graph::{Diff, Edge, Graph, Link, Part, diff};

#[test]
fn a_graph_against_itself_is_empty() {
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let g = graph(&mut rng).graph;
        let d = diff(&g, &g);
        assert!(d.is_empty(), "seed {seed}: {d:?}");
        assert_eq!(d, Diff::default(), "seed {seed}");
        let copy = shuffled(&mut rng, &g);
        assert!(diff(&g, &copy).is_empty(), "seed {seed}: shuffled");
    }
}

#[test]
fn links_that_differ_only_in_their_repeat_number_give_no_diff() {
    let before: Graph = serde_json::from_str(
        r#"{"parts": [{"id": "zz_a"}, {"id": "zz_b"}],
            "links": [
              {"id": "zz_a->zz_b:zz_t0", "from": "zz_a", "to": "zz_b", "carries": "zz_t0"},
              {"id": "zz_a->zz_b:zz_t0#2", "from": "zz_a", "to": "zz_b", "carries": "zz_t0"}]}"#,
    )
    .expect("reads");
    let after: Graph = serde_json::from_str(
        r#"{"parts": [{"id": "zz_b"}, {"id": "zz_a"}],
            "links": [
              {"id": "zz_a->zz_b:zz_t0#2", "from": "zz_a", "to": "zz_b", "carries": "zz_t0"}]}"#,
    )
    .expect("reads");
    assert!(diff(&before, &after).is_empty());
}

#[test]
fn added_and_removed_nodes_and_edges_are_named_sorted() {
    let before = Graph::new(
        ["zz_c", "zz_a", "zz_b"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_c", "zz_a", "zz_t0"),
        ],
    );
    let after = Graph::new(
        ["zz_b", "zz_d", "zz_a"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_a", "zz_b", "zz_t1"),
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_d", "zz_a", "zz_t0"),
        ],
    );
    let e = |f: &str, t: &str, c: &str| Edge {
        from: f.to_string(),
        to: t.to_string(),
        carries: c.to_string(),
    };
    assert_eq!(
        diff(&before, &after),
        Diff {
            added_nodes: vec!["zz_d".to_string()],
            removed_nodes: vec!["zz_c".to_string()],
            added_edges: vec![e("zz_a", "zz_b", "zz_t1"), e("zz_d", "zz_a", "zz_t0")],
            removed_edges: vec![e("zz_c", "zz_a", "zz_t0")],
        }
    );
}

#[test]
fn generated_pairs_equal_the_oracle() {
    let mut mismatches = Vec::new();
    for seed in 0..SEEDS {
        let mut rng = Rng::new(seed);
        let a = graph(&mut rng).graph;
        let b = graph(&mut rng).graph;
        let mut edited = a.clone();
        if !edited.links.is_empty() {
            edited.links.remove(rng.below(edited.links.len()));
        }
        if !edited.parts.is_empty() {
            edited.parts.remove(rng.below(edited.parts.len()));
        }
        edited.parts.push(Part::new("zz_new"));
        edited.links.push(Link::new("zz_new", "zz_n0", "zz_t0"));
        for (name, before, after) in [("a b", &a, &b), ("a edited", &a, &edited)] {
            for m in diff_case(before, after) {
                mismatches.push(format!("seed {seed} {name}: {m}"));
            }
            for m in diff_case(after, before) {
                mismatches.push(format!("seed {seed} {name} reversed: {m}"));
            }
        }
    }
    assert_none(mismatches);
}
