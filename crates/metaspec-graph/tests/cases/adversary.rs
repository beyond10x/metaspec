//! Adversary pass 1 on story:graph-predicates: each case asserts one documented rule of the
//! crate (README, the docs of `lib.rs`, D580 to D591) on an input built to break it.

use metaspec_graph::{
    Diff, Edge, EdgeTypes, Graph, LayerReport, Link, Parent, Parents, Part, cycles, diff, edges,
    layers, nodes, path, project, reachable, reaching, tree,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

fn edge(from: &str, to: &str, carries: &str) -> Edge {
    Edge {
        from: from.to_string(),
        to: to.to_string(),
        carries: carries.to_string(),
    }
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn parts(ids: &[&str]) -> Vec<Part> {
    ids.iter().copied().map(Part::new).collect()
}

/// D585: the least shortest path by node ids is not the one a greedy choice of the least next
/// node gives. Level 2 holds `zz_d` (reached from `zz_a`) and `zz_c` (from `zz_b`); `zz_c`
/// sorts first by bytes, the least path goes through `zz_a` and so through `zz_d`.
#[test]
fn the_witness_is_least_by_the_whole_node_sequence_not_by_the_least_next_node() {
    let g = Graph::new(
        parts(&["zz_z", "zz_d", "zz_c", "zz_b", "zz_a", "zz_s"]),
        vec![
            Link::new("zz_c", "zz_z", "zz_t0"),
            Link::new("zz_b", "zz_c", "zz_t0"),
            Link::new("zz_s", "zz_b", "zz_t0"),
            Link::new("zz_d", "zz_z", "zz_t0"),
            Link::new("zz_a", "zz_d", "zz_t0"),
            Link::new("zz_s", "zz_a", "zz_t0"),
        ],
    );
    assert_eq!(
        path(&g, "zz_s", "zz_z", &EdgeTypes::All),
        Some(vec![
            edge("zz_s", "zz_a", "zz_t0"),
            edge("zz_a", "zz_d", "zz_t0"),
            edge("zz_d", "zz_z", "zz_t0"),
        ])
    );
}

/// D585: node ids decide before types; among the paths of the least node sequence the least
/// types decide, step by step.
#[test]
fn node_ids_decide_before_types_and_then_the_least_type_per_step() {
    let g = Graph::new(
        parts(&["zz_s", "zz_a", "zz_b", "zz_z"]),
        vec![
            Link::new("zz_s", "zz_b", "zz_t0"),
            Link::new("zz_b", "zz_z", "zz_t0"),
            Link::new("zz_a", "zz_z", "zz_t9"),
            Link::new("zz_s", "zz_a", "zz_t9"),
            Link::new("zz_a", "zz_z", "zz_t1"),
        ],
    );
    assert_eq!(
        path(&g, "zz_s", "zz_z", &EdgeTypes::All),
        Some(vec![
            edge("zz_s", "zz_a", "zz_t9"),
            edge("zz_a", "zz_z", "zz_t1"),
        ])
    );
}

/// Runs `body` on a thread with a small stack, so a recursion over the depth of a chain fails.
fn on_small_stack(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(body)
        .expect("a thread")
        .join()
        .expect("no overflow on a small stack");
}

/// README "Size" and D588: a long chain does not overflow a small stack. The suite's longest
/// chain has 1,000 nodes on the test thread's 2 MiB, which a recursive search also passes.
#[test]
fn a_chain_of_50000_nodes_runs_on_a_128_kib_stack() {
    const N: usize = 50_000;
    let id = |i: usize| format!("zz_c{i:06}");
    let mut links: Vec<Link> = (0..N - 1)
        .map(|i| Link::new(id(i), id(i + 1), "zz_in"))
        .collect();
    links.push(Link::new(id(N - 1), id(0), "zz_back"));
    let g = Graph::new((0..N).rev().map(|i| Part::new(id(i))).collect(), links);
    on_small_stack(move || {
        let all = cycles(&g, &EdgeTypes::All);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].len(), N);
        assert!(cycles(&g, &EdgeTypes::only(["zz_in"])).is_empty());
        let report = tree(&g, &EdgeTypes::only(["zz_in"]), Parent::From);
        assert!(report.passes(), "{:?}", report.cycles.len());
        assert_eq!(report.roots, vec![id(0)]);
        assert!(!tree(&g, &EdgeTypes::All, Parent::To).passes());
        let witness = path(&g, &id(0), &id(N - 1), &EdgeTypes::only(["zz_in"]));
        assert_eq!(witness.map(|p| p.len()), Some(N - 1));
        assert_eq!(reaching(&g, &id(N - 1), &EdgeTypes::All).len(), N);
        assert_eq!(
            reachable(&g, &id(1), &EdgeTypes::only(["zz_in"])).len(),
            N - 1
        );
    });
}

/// README "The order": ids by their bytes, not by chars of UTF-16 or by a normal form. U+FFFF
/// (EF BF BF) sorts before U+1F600 (F0 9F 98 80), though UTF-16 puts the surrogate D83D first;
/// a decomposed `e` with U+0301 is another node than the composed U+00E9.
#[test]
fn unicode_ids_are_ordered_by_their_bytes() {
    let ring = ["zz_\u{1F600}", "zz_\u{FFFF}", "zz_\u{E9}", "zz_z", "zz_E"];
    let g = Graph::new(
        ring.iter()
            .copied()
            .chain(["zz_e\u{301}"])
            .map(Part::new)
            .collect(),
        (0..ring.len())
            .map(|i| Link::new(ring[i], ring[(i + 1) % ring.len()], "zz_t0"))
            .collect(),
    );
    let sorted = strings(&[
        "zz_E",
        "zz_e\u{301}",
        "zz_z",
        "zz_\u{E9}",
        "zz_\u{FFFF}",
        "zz_\u{1F600}",
    ]);
    assert_eq!(nodes(&g), sorted);
    let mut members = sorted.clone();
    members.remove(1);
    assert_eq!(cycles(&g, &EdgeTypes::All), vec![members.clone()]);
    assert_eq!(reachable(&g, "zz_z", &EdgeTypes::All), members);
    assert_eq!(
        reachable(&g, "zz_e\u{301}", &EdgeTypes::All),
        strings(&["zz_e\u{301}"])
    );
}

/// D581: a whole document reads in, unknown fields at every level ignored, a `null` end read as
/// a missing one, a link's `id` of any type ignored.
#[test]
fn json_with_unknown_fields_and_null_ends_reads_in() {
    let g: Graph = serde_json::from_str(
        r#"{"zz_top": {"zz_deep": [1, {"x": null}]}, "format": "zz_not_a_format",
            "parts": [{"id": "zz_a", "zz_extra": [1, 2], "fields": {"from": "zz_b"}},
                      {"id": "zz_b", "markers": "zz_not_a_list"},
                      {"id": "zz_a"}],
            "links": [{"id": 5, "from": "zz_a", "to": "zz_b", "carries": "zz_t0",
                       "fields": {"carries": "zz_t9"}},
                      {"from": null, "to": "zz_b", "carries": "zz_t0"},
                      {"from": "zz_b", "to": "zz_a", "carries": null},
                      {"from": "zz_b", "to": "zz_a"},
                      {"id": "zz_a->zz_b:zz_t0#2", "from": "zz_a", "to": "zz_b",
                       "carries": "zz_t0", "zz_more": true}]}"#,
    )
    .expect("reads in");
    assert_eq!(nodes(&g), strings(&["zz_a", "zz_b"]));
    assert_eq!(
        edges(&g, &EdgeTypes::All),
        vec![edge("zz_a", "zz_b", "zz_t0")]
    );
}

/// D585 and the docs of `reachable`, `reaching` and `path`: an id that is a link end but no
/// part is no node, though a link leaves from it.
#[test]
fn a_link_end_that_is_no_part_reaches_nothing_and_is_reached_by_nothing() {
    let g = Graph::new(
        parts(&["zz_a", "zz_b"]),
        vec![
            Link::new("zz_gone", "zz_a", "zz_t0"),
            Link::new("zz_a", "zz_gone", "zz_t0"),
            Link::new("zz_a", "zz_b", "zz_t0"),
        ],
    );
    assert_eq!(
        reachable(&g, "zz_gone", &EdgeTypes::All),
        Vec::<String>::new()
    );
    assert_eq!(
        reaching(&g, "zz_gone", &EdgeTypes::All),
        Vec::<String>::new()
    );
    assert_eq!(
        reachable(&g, "zz_a", &EdgeTypes::All),
        strings(&["zz_a", "zz_b"])
    );
    assert_eq!(reaching(&g, "zz_a", &EdgeTypes::All), strings(&["zz_a"]));
    assert_eq!(path(&g, "zz_gone", "zz_a", &EdgeTypes::All), None);
    assert_eq!(path(&g, "zz_a", "zz_gone", &EdgeTypes::All), None);
}

/// D586: only edge ends are named in `unmapped`; an isolated part without a layer and the
/// end of a link that is no edge are not. A same-layer edge breaks unless its pair is listed.
#[test]
fn layers_name_only_edge_ends_and_list_same_layer_pairs_explicitly() {
    let g = Graph::new(
        parts(&["zz_a", "zz_b", "zz_c", "zz_alone", "zz_x"]),
        vec![
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_b", "zz_c", "zz_t0"),
            Link::new("zz_c", "zz_c", "zz_t0"),
            Link::new("zz_x", "zz_a", "zz_t0"),
            Link::new("zz_gone", "zz_a", "zz_t0"),
            Link::partial(Some("zz_a"), Some("zz_alone"), None),
        ],
    );
    let layer_of: BTreeMap<String, String> = [
        ("zz_a", "zz_l0"),
        ("zz_b", "zz_l0"),
        ("zz_c", "zz_l1"),
        ("zz_gone", "zz_l0"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    let allowed: BTreeSet<(String, String)> = [("zz_l0", "zz_l1"), ("zz_l1", "zz_l1")]
        .into_iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    assert_eq!(
        layers(&g, &layer_of, &allowed),
        LayerReport {
            violations: vec![edge("zz_a", "zz_b", "zz_t0")],
            unmapped: strings(&["zz_x"]),
        }
    );
}

/// D583: an empty `Only` follows no edge, in every predicate.
#[test]
fn an_empty_only_set_follows_no_edge_anywhere() {
    let g = Graph::new(
        parts(&["zz_b", "zz_a"]),
        vec![
            Link::new("zz_a", "zz_a", "zz_t0"),
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_b", "zz_a", "zz_t1"),
        ],
    );
    let none = EdgeTypes::Only(BTreeSet::new());
    assert!(cycles(&g, &none).is_empty());
    assert_eq!(reachable(&g, "zz_a", &none), strings(&["zz_a"]));
    assert_eq!(reaching(&g, "zz_a", &none), strings(&["zz_a"]));
    assert_eq!(path(&g, "zz_a", "zz_a", &none), Some(vec![]));
    assert_eq!(path(&g, "zz_a", "zz_b", &none), None);
    assert_eq!(
        project(&g, &none),
        Graph::new(parts(&["zz_a", "zz_b"]), vec![],)
    );
    let report = tree(&g, &none, Parent::From);
    assert!(report.passes());
    assert_eq!(report.roots, strings(&["zz_a", "zz_b"]));
    assert_eq!(
        cycles(&g, &EdgeTypes::All),
        vec![strings(&["zz_a", "zz_b"])]
    );
}

/// D587: one parent through parallel links (repeated, or of two chosen types) is one parent,
/// in both orientations; two parents are named sorted in both.
#[test]
fn parallel_links_from_one_parent_are_one_parent_in_both_orientations() {
    let g = Graph::new(
        parts(&["zz_p", "zz_q", "zz_k", "zz_m"]),
        vec![
            Link::new("zz_p", "zz_k", "zz_in"),
            Link::new("zz_p", "zz_k", "zz_in"),
            Link::new("zz_p", "zz_k", "zz_on"),
            Link::new("zz_k", "zz_q", "zz_in"),
            Link::new("zz_k", "zz_q", "zz_on"),
            Link::new("zz_m", "zz_q", "zz_on"),
            Link::new("zz_m", "zz_p", "zz_on"),
        ],
    );
    let chosen = EdgeTypes::only(["zz_in", "zz_on"]);
    let down = tree(&g, &chosen, Parent::From);
    assert_eq!(
        down.multiple_parents,
        vec![Parents {
            node: "zz_q".to_string(),
            parents: strings(&["zz_k", "zz_m"]),
        }]
    );
    assert_eq!(down.roots, strings(&["zz_m"]));
    let up = tree(&g, &chosen, Parent::To);
    assert_eq!(
        up.multiple_parents,
        vec![Parents {
            node: "zz_m".to_string(),
            parents: strings(&["zz_p", "zz_q"]),
        }]
    );
    assert_eq!(up.roots, strings(&["zz_q"]));
    assert!(tree(&g, &EdgeTypes::only(["zz_in"]), Parent::From).passes());
}

/// D582: an edge whose end part is gone in `after` is removed, though its link stays.
#[test]
fn an_edge_whose_end_part_is_removed_is_a_removed_edge() {
    let before = Graph::new(
        parts(&["zz_a", "zz_b"]),
        vec![Link::new("zz_a", "zz_b", "zz_t0")],
    );
    let after = Graph::new(
        parts(&["zz_a", "zz_a"]),
        vec![Link::new("zz_a", "zz_b", "zz_t0")],
    );
    assert_eq!(
        diff(&before, &after),
        Diff {
            added_nodes: vec![],
            removed_nodes: strings(&["zz_b"]),
            added_edges: vec![],
            removed_edges: vec![edge("zz_a", "zz_b", "zz_t0")],
        }
    );
}

const LIMIT: Duration = Duration::from_secs(5);

fn timed<T>(what: &str, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let value = run();
    let took = start.elapsed();
    println!("{what}: {took:?}");
    assert!(took < LIMIT, "{what} took {took:?}");
    value
}

/// Story row 12 on a shape built to be hard: a dense core of 138 nodes (every pair and every
/// self-loop, 19,044 edges of `zz_t0`), a ring through all 1,000 nodes (`zz_t1`) and a fan-out
/// from `zz_n0000` to every other node (`zz_t2`), 21,043 edges; 20,000 repeated links on top.
#[test]
fn a_dense_core_a_long_ring_and_a_fan_out_answer_in_time() {
    const NODES: usize = 1_000;
    const CORE: usize = 138;
    let id = |i: usize| format!("zz_n{i:04}");
    let mut links = Vec::new();
    for a in 0..CORE {
        for b in 0..CORE {
            links.push(Link::new(id(a), id(b), "zz_t0"));
        }
    }
    for i in 0..NODES {
        links.push(Link::new(id(i), id((i + 1) % NODES), "zz_t1"));
    }
    for i in 1..NODES {
        links.push(Link::new(id(0), id(i), "zz_t2"));
    }
    for i in 0..20_000 {
        links.push(links[i % 5_000].clone());
    }
    links.reverse();
    let g = Graph::new((0..NODES).rev().map(|i| Part::new(id(i))).collect(), links);
    let all = EdgeTypes::All;
    assert_eq!(edges(&g, &all).len(), CORE * CORE + NODES + NODES - 1);
    let found = timed("cycles", || cycles(&g, &all));
    assert_eq!(found, vec![(0..NODES).map(id).collect::<Vec<_>>()]);
    let core = timed("cycles core", || cycles(&g, &EdgeTypes::only(["zz_t0"])));
    assert_eq!(core, vec![(0..CORE).map(id).collect::<Vec<_>>()]);
    let ring = EdgeTypes::only(["zz_t1"]);
    let witness = timed("path ring", || path(&g, &id(1), &id(0), &ring));
    assert_eq!(witness.map(|p| p.len()), Some(NODES - 1));
    let short = timed("path all", || path(&g, &id(1), &id(0), &all));
    assert_eq!(short, Some(vec![edge(&id(1), &id(0), "zz_t0")]));
    assert_eq!(
        timed("reachable", || reachable(&g, &id(500), &all)).len(),
        NODES
    );
    assert_eq!(
        timed("reaching", || reaching(&g, &id(500), &all)).len(),
        NODES
    );
    let fan = timed("tree fan", || {
        tree(&g, &EdgeTypes::only(["zz_t2"]), Parent::From)
    });
    assert!(fan.passes());
    assert_eq!(fan.roots, vec![id(0)]);
    let dense = timed("tree all", || tree(&g, &all, Parent::From));
    assert_eq!(dense.multiple_parents.len(), NODES);
    let layer_of: BTreeMap<String, String> = (0..NODES)
        .map(|i| (id(i), format!("zz_l{}", i % 7)))
        .collect();
    let report = timed("layers", || layers(&g, &layer_of, &BTreeSet::new()));
    assert_eq!(report.violations.len(), CORE * CORE + NODES + NODES - 1);
    let projected = timed("project", || project(&g, &ring));
    assert_eq!(projected.links.len(), NODES);
    let d = timed("diff", || diff(&g, &projected));
    assert_eq!(d.removed_edges.len(), CORE * CORE + NODES - 1);
}
