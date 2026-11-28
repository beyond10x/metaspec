//! View selectors, attacked: a marked place, hubs counted on the selected links, a `per` host or
//! an `in` holder that `where` leaves out, a pattern and an exact name for one link, a pattern
//! that names no link, a group split by the field `where` reads, and a name no part has. On
//! hand-written graphs of invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_layout::{Style, ViewSpec, layout, select, views_of};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// A class of an invented pack with `contain: { in: in, per: per }` and the views `views`.
fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in, per: per }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(class: &DocumentClass, doc: Value) -> Graph {
    graph::read(class, "d/x.yaml", &doc)
}

fn view_of<'a>(views: &'a [ViewSpec], id: &str) -> &'a ViewSpec {
    views
        .iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("no view {id}"))
}

fn part_ids(g: &Graph, parts: &[usize]) -> BTreeSet<String> {
    parts.iter().map(|&i| g.parts[i].id.clone()).collect()
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

fn drawn(g: &Graph, v: &ViewSpec) -> (BTreeSet<String>, BTreeSet<String>) {
    let s = layout(g, v, &Style::default(), &[]);
    let boxes = s
        .boxes
        .iter()
        .filter(|b| !b.ghost)
        .map(|b| b.id.clone())
        .collect();
    let ghosts = s
        .boxes
        .iter()
        .filter(|b| b.ghost)
        .map(|b| b.id.clone())
        .collect();
    (boxes, ghosts)
}

#[test]
fn view_where_reads_a_marked_place_by_its_value() {
    let c = class("{ id: v, title: V, layout: rows, where: { zone: [east] } }");
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": {
                "m1": { "block": "mike", "zone": { "value": "east", "vary": ["east", "west"] } },
                "m2": { "block": "mike", "zone": { "value": "west", "vary": ["east", "west"] } },
            },
        }),
    );
    let s = select(&g, view_of(&views_of(&c, &g), "v"));
    assert_eq!(part_ids(&g, &s.parts), set(&["m1"]));
}

#[test]
fn view_hubs_in_degree_counts_the_selected_links_only() {
    let doc = json!({
        "n": "x",
        "parts": {
            "t": { "block": "mike", "zone": "east" },
            "s1": { "block": "mike", "zone": "east" },
            "s2": { "block": "mike", "zone": "east" },
            "s3": { "block": "mike", "zone": "west" },
        },
        "links": [
            { "from": "s1", "to": "t", "carries": "op.a" },
            { "from": "s2", "to": "t", "carries": "op.b" },
            { "from": "s3", "to": "t", "carries": "op.c" },
        ],
    });
    let three =
        class("{ id: v, title: V, layout: rows, where: { zone: [east] }, hubs: { in_degree: 3 } }");
    let g = graph_of(&three, doc.clone());
    let views = views_of(&three, &g);
    assert!(
        !views.iter().any(|v| v.id == "v/edges"),
        "t has 2 selected links in: no hub, nothing elided"
    );
    let two =
        class("{ id: v, title: V, layout: rows, where: { zone: [east] }, hubs: { in_degree: 2 } }");
    let g = graph_of(&two, doc);
    let views = views_of(&two, &g);
    assert!(views.iter().any(|v| v.id == "v/edges"), "t is a hub at 2");
    let s = layout(&g, view_of(&views, "v"), &Style::default(), &[]);
    assert_eq!(s.badges.len(), 2, "two badges, from s1 and s2");
}

#[test]
fn view_where_leaving_a_per_host_out_draws_its_guest_alone() {
    let c = class("{ id: v, title: V, layout: rows, where: { zone: [east] } }");
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": {
                "host": { "block": "mike", "zone": "west" },
                "guest": { "block": "mike", "zone": "east", "per": "host" },
                "peer": { "block": "mike", "zone": "east" },
            },
            "links": [ { "from": "peer", "to": "guest", "carries": "op.a" } ],
        }),
    );
    let (boxes, ghosts) = drawn(&g, view_of(&views_of(&c, &g), "v"));
    assert_eq!(boxes, set(&["guest", "peer"]));
    assert!(ghosts.is_empty(), "{ghosts:?}");
}

#[test]
fn view_where_leaving_an_in_holder_out_draws_no_box_for_it_in_nested() {
    let c = class("{ id: v, title: V, layout: nested, where: { zone: [east] } }");
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": {
                "holder": { "block": "mike", "zone": "west" },
                "member": { "block": "mike", "zone": "east", "in": "holder" },
                "peer": { "block": "mike", "zone": "east" },
            },
            "links": [ { "from": "peer", "to": "member", "carries": "op.a" } ],
        }),
    );
    let (boxes, ghosts) = drawn(&g, view_of(&views_of(&c, &g), "v"));
    assert_eq!(boxes, set(&["member", "peer"]));
    assert!(ghosts.is_empty(), "{ghosts:?}");
}

#[test]
fn view_pattern_and_exact_entry_select_one_link_once() {
    let c = class("{ id: v, title: V, layout: rows, carries: ['op.*', op.a, 'op.a*'] }");
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": { "a": { "block": "mike" }, "b": { "block": "mike" } },
            "links": [
                { "from": "a", "to": "b", "carries": "op.a" },
                { "from": "b", "to": "a", "carries": "opx" },
            ],
        }),
    );
    let s = select(&g, view_of(&views_of(&c, &g), "v"));
    assert_eq!(s.links, vec![0]);
    let scene = layout(&g, view_of(&views_of(&c, &g), "v"), &Style::default(), &[]);
    assert_eq!(scene.edges.len(), 1);
}

#[test]
fn view_pattern_naming_no_link_shows_every_part_and_no_link() {
    let c = class("{ id: v, title: V, layout: rows, carries: ['zz.*'] }");
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": { "a": { "block": "mike" }, "b": { "block": "mike" } },
            "links": [ { "from": "a", "to": "b", "carries": "zz" } ],
        }),
    );
    let views = views_of(&c, &g);
    let s = select(&g, view_of(&views, "v"));
    assert_eq!(part_ids(&g, &s.parts), set(&["a", "b"]));
    assert!(s.links.is_empty());
    assert!(views.iter().any(|v| v.implicit), "the link is left out");
}

#[test]
fn view_group_by_the_field_where_reads_makes_one_box_of_the_selected_value() {
    let c = class(
        "{ id: v, title: V, layout: rows, where: { zone: [east] }, collapse: { groups: [{ block: mike, by: zone }] } }",
    );
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": {
                "a": { "block": "mike", "zone": "east" },
                "b": { "block": "mike", "zone": "east" },
                "c": { "block": "mike", "zone": "west" },
                "d": { "block": "mike", "zone": "west" },
            },
        }),
    );
    let views = views_of(&c, &g);
    let s = select(&g, view_of(&views, "v"));
    let groups: Vec<String> = s.collapsed.iter().map(|r| r.id.clone()).collect();
    assert_eq!(groups, vec!["mike=east"]);
    assert!(!views.iter().any(|v| v.id == "v/mike=west"));
}

#[test]
fn view_where_keeps_a_link_to_a_name_no_part_has_as_a_ghost() {
    let c = class("{ id: v, title: V, layout: rows, where: { zone: [east] } }");
    let g = graph_of(
        &c,
        json!({
            "n": "x",
            "parts": {
                "a": { "block": "mike", "zone": "east" },
                "w": { "block": "mike", "zone": "west" },
            },
            "links": [
                { "from": "a", "to": "nowhere", "carries": "op.a" },
                { "from": "a", "to": "w", "carries": "op.a" },
            ],
        }),
    );
    let s = select(&g, view_of(&views_of(&c, &g), "v"));
    assert_eq!(s.ghosts, vec!["nowhere"]);
    assert_eq!(
        s.links,
        vec![0],
        "the link to w, which where leaves out, is not shown"
    );
}
