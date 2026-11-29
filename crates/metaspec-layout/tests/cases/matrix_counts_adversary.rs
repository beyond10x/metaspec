//! Adversary cases of `cells: count` (story:region-matrix-counts, D236): on a graph of invented
//! words with nested regions, a cycle of `in`, self links, links with a missing or ghost end,
//! a duplicate link and a group whose id is taken by a part, every link the view selects is in
//! exactly one cell or listed entry, once; `total` is their number; every cell counts its links
//! and carries `ceil(4 * count / max)`; and each diagonal cell of a box holds exactly the links
//! inside it.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_layout::scene::Matrix;
use metaspec_layout::{Style, ViewSpec, layout, select, views_of};
use serde_json::{Value, json};

fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn many(from: &str, to: &str, name: &str, n: usize) -> Vec<Value> {
    (1..=n)
        .map(|k| json!({ "from": from, "to": to, "carries": format!("{name}.k{k:02}") }))
        .collect()
}

fn graph_of(class: &DocumentClass) -> Graph {
    let mut links: Vec<Value> = Vec::new();
    // Inside `inner` (and so inside `outer`): five links, more than any cell outside.
    links.extend(many("p1", "p2", "op", 5));
    links.push(json!({ "from": "p2", "to": "q1", "carries": "yo" }));
    links.push(json!({ "from": "q1", "to": "outer", "carries": "zu" }));
    links.push(json!({ "from": "outer", "to": "outer", "carries": "self" }));
    links.push(json!({ "from": "inner", "to": "p1", "carries": "own" }));
    links.push(json!({ "from": "a", "to": "p1", "carries": "op" }));
    links.push(json!({ "from": "a", "to": "p2", "carries": "op" }));
    links.extend(many("a", "hub", "op", 3));
    links.push(json!({ "from": "b", "to": "hub", "carries": "op" }));
    links.push(json!({ "from": "solo", "to": "solo", "carries": "self" }));
    links.push(json!({ "from": "cyc1", "to": "cyc2", "carries": "wa" }));
    links.push(json!({ "from": "p1", "to": "ghost", "carries": "vo" }));
    links.push(json!({ "from": "q1", "to": "ghost", "carries": "vo" }));
    links.push(json!({ "to": "hub", "carries": "nofrom" }));
    links.push(json!({ "from": "a", "to": "b", "carries": "op" }));
    links.push(json!({ "from": "a", "to": "b", "carries": "op" }));
    links.push(json!({ "from": "g1", "to": "g2", "carries": "tow" }));
    links.push(json!({ "from": "g2", "to": "g1", "carries": "tow" }));
    links.push(json!({ "from": "g1", "to": "hub", "carries": "tow" }));
    links.push(json!({ "from": "g2", "to": "hub", "carries": "tow" }));
    links.push(json!({ "from": "hub", "to": "a", "carries": "back" }));
    let doc = json!({
        "n": "x",
        "parts": {
            "outer": { "block": "kilo" },
            "inner": { "block": "kilo", "in": "outer" },
            "p1": { "block": "lima", "in": "inner" },
            "p2": { "block": "lima", "in": "inner" },
            "q1": { "block": "lima", "in": "outer" },
            "cyc1": { "block": "mike", "in": "cyc2" },
            "cyc2": { "block": "mike", "in": "cyc1" },
            "solo": { "block": "mike" },
            "hub": { "block": "mike" },
            "a": { "block": "lima" },
            "b": { "block": "lima" },
            "g1": { "block": "oscar" },
            "g2": { "block": "oscar" },
            "oscar": { "block": "mike" },
        },
        "links": links,
    });
    graph::read(class, "d/x.yaml", &doc)
}

/// The ids a matrix stands for: every cell's `links`, every listed link's `links` (a rolled-up
/// one) or its id.
fn drawn_ids(m: &Matrix) -> Vec<String> {
    let mut out: Vec<String> = m.cells.iter().flat_map(|c| c.links.clone()).collect();
    for l in &m.links {
        if l.links.is_empty() {
            out.push(l.id.clone());
        } else {
            out.extend(l.links.clone());
        }
    }
    out.sort();
    out
}

/// Checks every matrix view of `views` (the declared view and the views made of it).
fn check(views: &str) -> usize {
    let c = class(views);
    let g = graph_of(&c);
    let specs: Vec<ViewSpec> = views_of(&c, &g)
        .into_iter()
        .filter(|v| v.layout == Layout::Matrix)
        .collect();
    assert!(!specs.is_empty());
    let mut diagonals = 0;
    for spec in &specs {
        let sel = select(&g, spec);
        let mut want: Vec<String> = sel
            .links
            .iter()
            .chain(sel.collapsed.iter().flat_map(|r| r.links.iter()))
            .map(|&i| g.links[i].id.clone())
            .collect();
        want.sort();
        let s = layout(&g, spec, &Style::default(), &[]);
        let m = s.matrix.as_ref().expect("a matrix");
        let got = drawn_ids(m);
        assert_eq!(
            got, want,
            "{}: every selected link once, in a cell or listed",
            spec.id
        );
        assert_eq!(m.total, Some(want.len()), "{}: the total", spec.id);
        let max = m.cells.iter().filter_map(|c| c.count).max().unwrap_or(0);
        for cell in &m.cells {
            let n = cell.links.len();
            assert_eq!(cell.count, Some(n), "{}: {cell:?}", spec.id);
            assert_eq!(
                cell.shade,
                Some((4 * n).div_ceil(max)),
                "{}: {cell:?}",
                spec.id
            );
        }
        for r in &sel.collapsed {
            if r.links.is_empty() {
                continue;
            }
            let mut inside: Vec<String> = r.links.iter().map(|&i| g.links[i].id.clone()).collect();
            inside.sort();
            let cell = m
                .cells
                .iter()
                .find(|c| c.caller == r.id && c.target == r.id)
                .unwrap_or_else(|| panic!("{}: no diagonal cell of {}", spec.id, r.id));
            let mut got = cell.links.clone();
            got.sort();
            assert_eq!(got, inside, "{}: the diagonal of {}", spec.id, r.id);
            diagonals += 1;
        }
    }
    diagonals
}

#[test]
fn matrix_counts_adv_every_selected_link_once_under_collapse_all() {
    let n = check(
        "{ id: m, title: M, layout: matrix, collapse: all, targets: { in_degree: 1 }, cells: count }",
    );
    assert!(n >= 1);
}

#[test]
fn matrix_counts_adv_every_selected_link_once_with_an_inner_region_collapsed() {
    let n = check(
        "{ id: m, title: M, layout: matrix, collapse: [inner], targets: { in_degree: 1 }, cells: count }",
    );
    assert!(n >= 1);
}

#[test]
fn matrix_counts_adv_every_selected_link_once_with_a_group_named_like_a_part() {
    let n = check(
        "{ id: m, title: M, layout: matrix, collapse: { blocks: [kilo], groups: [{ block: oscar }] }, targets: { in_degree: 2 }, cells: count }",
    );
    assert!(n >= 2, "the region and the group oscar#2");
}

#[test]
fn matrix_counts_adv_every_selected_link_once_without_collapse_and_with_a_selection() {
    check("{ id: m, title: M, layout: matrix, targets: { in_degree: 3 }, cells: count }");
    check(
        "{ id: m, title: M, layout: matrix, collapse: all, targets: { parts: [hub] }, carries: [op*], cells: count }",
    );
}

/// A diagonal cell that is the fullest sets the shade of every other cell.
#[test]
fn matrix_counts_adv_the_diagonal_can_be_the_fullest_cell() {
    let c = class(
        "{ id: m, title: M, layout: matrix, collapse: all, targets: { in_degree: 1 }, cells: count }",
    );
    let g = graph_of(&c);
    let spec = views_of(&c, &g).into_iter().find(|v| v.id == "m").unwrap();
    let s = layout(&g, &spec, &Style::default(), &[]);
    let m = s.matrix.as_ref().unwrap();
    let diagonal = m
        .cells
        .iter()
        .find(|c| c.caller == "outer" && c.target == "outer")
        .expect("the diagonal of outer");
    // p1 -> p2 five times, p2 -> q1, q1 -> outer, outer -> outer, inner -> p1.
    assert_eq!(diagonal.count, Some(9));
    assert_eq!(diagonal.shade, Some(4));
    let hub = m
        .cells
        .iter()
        .find(|c| c.caller == "a" && c.target == "hub")
        .unwrap();
    assert_eq!(hub.count, Some(3));
    assert_eq!(hub.shade, Some(2), "ceil(12 / 9)");
}
