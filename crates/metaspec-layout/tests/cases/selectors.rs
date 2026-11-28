//! View selectors: `carries` entries that end in `*` select links by prefix, and `where` selects
//! parts by a field they write. Selection happens before collapse, roll-up and wrap, and the
//! views made of a view select the same. On hand-written graphs of invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_layout::{Style, ViewSpec, layout, select, views_of};
use serde_json::json;
use std::collections::BTreeSet;

/// A class of an invented pack with `contain: { in: in }` and the views `views`.
fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

/// Parts of the blocks `kilo` (a region) and `lima`, some with the field `zone`, linked by
/// `op.read`, `op.write` and `ping`.
fn graph_of(class: &DocumentClass) -> Graph {
    let doc = json!({
        "n": "x",
        "parts": {
            "hold_a": { "block": "kilo", "zone": "east" },
            "a1": { "block": "lima", "in": "hold_a", "zone": "east" },
            "a2": { "block": "lima", "in": "hold_a", "zone": "west" },
            "a3": { "block": "lima", "in": "hold_a", "zone": "east" },
            "f1": { "block": "lima", "zone": "east", "size": "s" },
            "f2": { "block": "lima", "zone": "east", "size": "s" },
            "f3": { "block": "lima", "zone": "west", "size": "s" },
            "bare": { "block": "lima" },
        },
        "links": [
            { "from": "f1", "to": "a1", "carries": "op.read" },
            { "from": "f1", "to": "a3", "carries": "op.write" },
            { "from": "f2", "to": "a1", "carries": "ping" },
            { "from": "f3", "to": "a1", "carries": "op.read" },
            { "from": "f1", "to": "f2", "carries": "op.read" },
            { "from": "bare", "to": "f1", "carries": "op.read" },
            { "from": "a1", "to": "a3", "carries": "op.read" },
            { "from": "a1", "to": "a2", "carries": "op.read" },
        ],
    });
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

fn link_ids(g: &Graph, links: &[usize]) -> BTreeSet<String> {
    links.iter().map(|&i| g.links[i].id.clone()).collect()
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| s.to_string()).collect()
}

#[test]
fn view_selection_shows_the_parts_where_selects_and_the_links_a_prefix_names() {
    let c = class("{ id: v, title: V, layout: rows, carries: ['op.*'], where: { zone: [east] } }");
    let g = graph_of(&c);
    let views = views_of(&c, &g);
    let s = select(&g, view_of(&views, "v"));
    assert_eq!(
        part_ids(&g, &s.parts),
        set(&["hold_a", "a1", "a3", "f1", "f2"]),
        "the parts whose zone is east; a part without the field is not selected"
    );
    assert_eq!(
        link_ids(&g, &s.links),
        set(&[
            "f1->a1:op.read",
            "f1->a3:op.write",
            "f1->f2:op.read",
            "a1->a3:op.read"
        ]),
        "both ends shown and the name starts with op.: not ping, not a link to a2, f3 or bare"
    );
    assert!(s.ghosts.is_empty(), "a part left out by where is no ghost");
    assert!(
        views.iter().any(|v| v.implicit),
        "the view leaves parts out, so the view of every part and link follows"
    );
}

#[test]
fn view_blocks_and_where_both_hold() {
    let c =
        class("{ id: v, title: V, layout: rows, blocks: [lima], where: { zone: [east, west] } }");
    let g = graph_of(&c);
    let s = select(&g, view_of(&views_of(&c, &g), "v"));
    assert_eq!(
        part_ids(&g, &s.parts),
        set(&["a1", "a2", "a3", "f1", "f2", "f3"])
    );
}

#[test]
fn view_where_region_drill_down_holds_only_selected_members() {
    let c = class("{ id: v, title: V, layout: rows, where: { zone: [east] }, collapse: all }");
    let g = graph_of(&c);
    let views = views_of(&c, &g);
    let s = select(&g, view_of(&views, "v"));
    assert_eq!(s.collapsed.len(), 1, "one region");
    assert_eq!(s.collapsed[0].id, "hold_a");
    assert_eq!(
        part_ids(&g, &s.collapsed[0].inside),
        set(&["a1", "a3"]),
        "the region holds the selected parts only: selection before collapse"
    );
    let drill = view_of(&views, "v/hold_a");
    assert_eq!(
        drill.r#where,
        view_of(&views, "v").r#where,
        "the drill-down has the view's where"
    );
    let d = select(&g, drill);
    assert_eq!(part_ids(&g, &d.parts), set(&["hold_a", "a1", "a3"]));
    assert_eq!(link_ids(&g, &d.links), set(&["a1->a3:op.read"]));
    let scene = layout(&g, drill, &Style::default(), &[]);
    let drawn: BTreeSet<String> = scene
        .boxes
        .iter()
        .filter(|b| !b.ghost)
        .map(|b| b.id.clone())
        .collect();
    assert_eq!(drawn, set(&["hold_a", "a1", "a3"]));

    // The roll-up stands for the selected links only: f3 -> a1 (f3 is west) rolls up into no
    // edge, selection before roll-up.
    let main = layout(&g, view_of(&views, "v"), &Style::default(), &[]);
    let rolled: BTreeSet<String> = main
        .edges
        .iter()
        .filter(|e| e.to == "hold_a" || e.from == "hold_a")
        .flat_map(|e| {
            if e.links.is_empty() {
                vec![e.id.clone()]
            } else {
                e.links.clone()
            }
        })
        .collect();
    assert_eq!(
        rolled,
        set(&["f1->a1:op.read", "f1->a3:op.write", "f2->a1:ping"])
    );
}

#[test]
fn view_where_with_groups_groups_only_selected_parts() {
    let c = class(
        "{ id: v, title: V, layout: rows, carries: ['op.*'], where: { zone: [east] }, collapse: { groups: [{ block: lima, by: size }] } }",
    );
    let g = graph_of(&c);
    let views = views_of(&c, &g);
    let s = select(&g, view_of(&views, "v"));
    let groups: Vec<(String, BTreeSet<String>)> = s
        .collapsed
        .iter()
        .filter(|r| r.is_group())
        .map(|r| (r.id.clone(), part_ids(&g, &r.inside)))
        .collect();
    assert_eq!(
        groups,
        vec![(String::from("lima=s"), set(&["f1", "f2"]))],
        "f3 (west) and bare (no zone) are no members"
    );
    let drill = select(&g, view_of(&views, "v/lima=s"));
    assert_eq!(part_ids(&g, &drill.parts), set(&["f1", "f2"]));
    assert_eq!(link_ids(&g, &drill.links), set(&["f1->f2:op.read"]));
}

#[test]
fn view_selectors_reach_the_edges_view_of_a_view_with_hubs() {
    let c = class(
        "{ id: v, title: V, layout: rows, carries: ['op.*'], where: { zone: [east] }, hubs: { parts: [a1] } }",
    );
    let g = graph_of(&c);
    let views = views_of(&c, &g);
    let edges = view_of(&views, "v/edges");
    assert_eq!(edges.carries, vec!["op.*"]);
    let s = select(&g, edges);
    assert_eq!(
        part_ids(&g, &s.parts),
        set(&["hold_a", "a1", "a3", "f1", "f2"])
    );
    assert_eq!(
        link_ids(&g, &s.links),
        set(&[
            "f1->a1:op.read",
            "f1->a3:op.write",
            "f1->f2:op.read",
            "a1->a3:op.read"
        ])
    );
}
