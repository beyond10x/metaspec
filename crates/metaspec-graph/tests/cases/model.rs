//! The input and its edges (D582, D583): a whole `metaspec-graph/1` document reads in; nodes
//! are the distinct part ids by bytes; an edge is a triple, parallel links collapse, and a link
//! with a missing field or an end that names no part is no edge.

use metaspec_graph::{Edge, EdgeTypes, Graph, Link, Part, edges, nodes};

#[test]
fn a_whole_graph_document_reads_in() {
    let g: Graph = serde_json::from_str(
        r#"{"format": "metaspec-graph/1", "document": "zz.yaml", "class": "zz_class",
            "name": "zz", "groups": [], "border": [], "markers": [],
            "parts": [{"id": "zz_a", "block": "zz_block", "fields": {}, "on_border": false,
                       "markers": []}],
            "links": [{"id": "zz_a->?:zz_t0", "from": "zz_a", "carries": "zz_t0",
                       "fields": {}, "markers": []}]}"#,
    )
    .expect("a metaspec-graph/1 document reads in");
    assert_eq!(
        g,
        Graph::new(
            vec![Part::new("zz_a")],
            vec![Link::partial(Some("zz_a"), None, Some("zz_t0"))],
        )
    );
}

#[test]
fn nodes_are_distinct_part_ids_in_byte_order() {
    let g = Graph::new(
        ["zz_n9", "zz_n10", "zz_N", "zz_n9"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![],
    );
    assert_eq!(
        nodes(&g),
        vec![
            "zz_N".to_string(),
            "zz_n10".to_string(),
            "zz_n9".to_string()
        ]
    );
}

#[test]
fn parallel_links_collapse_and_incomplete_or_dangling_links_are_no_edge() {
    let g = Graph::new(
        ["zz_b", "zz_a"].into_iter().map(Part::new).collect(),
        vec![
            Link::new("zz_b", "zz_a", "zz_t1"),
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_a", "zz_b", "zz_t0"),
            Link::new("zz_a", "zz_b", "zz_t1"),
            Link::new("zz_a", "zz_gone", "zz_t0"),
            Link::new("zz_gone", "zz_a", "zz_t0"),
            Link::partial(Some("zz_a"), Some("zz_b"), None),
            Link::partial(None, Some("zz_b"), Some("zz_t0")),
        ],
    );
    let e = |f: &str, t: &str, c: &str| Edge {
        from: f.to_string(),
        to: t.to_string(),
        carries: c.to_string(),
    };
    assert_eq!(
        edges(&g, &EdgeTypes::All),
        vec![
            e("zz_a", "zz_b", "zz_t0"),
            e("zz_a", "zz_b", "zz_t1"),
            e("zz_b", "zz_a", "zz_t1")
        ]
    );
    assert_eq!(
        edges(&g, &EdgeTypes::only(["zz_t1"])),
        vec![e("zz_a", "zz_b", "zz_t1"), e("zz_b", "zz_a", "zz_t1")]
    );
    assert_eq!(
        edges(&g, &EdgeTypes::Only(Default::default())),
        Vec::<Edge>::new()
    );
}

/// The example of `README.md`, so it stays true.
#[test]
fn the_readme_example_holds() {
    use metaspec_graph::{cycles, path};
    let graph = Graph::new(
        ["zz_a", "zz_b", "zz_c"]
            .into_iter()
            .map(Part::new)
            .collect(),
        vec![
            Link::new("zz_a", "zz_b", "zz_calls"),
            Link::new("zz_b", "zz_a", "zz_calls"),
            Link::new("zz_b", "zz_c", "zz_reads"),
        ],
    );
    assert_eq!(
        cycles(&graph, &EdgeTypes::All),
        vec![vec!["zz_a".to_string(), "zz_b".to_string()]]
    );
    assert_eq!(
        path(&graph, "zz_a", "zz_c", &EdgeTypes::only(["zz_calls"])),
        None
    );
}
