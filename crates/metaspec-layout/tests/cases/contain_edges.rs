//! Edges of a class that contains by `in` and by `per` at once, on hand-written graphs: the
//! same holder for both, an `in` container the view leaves out, and a cycle through both words.
//! Then the link from a container to a part directly inside it in `nested` (D315): a stub across
//! a gap under the container's head, its label beside it inside the gap.

use super::common::drawn;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Layout, RowsBy};
use metaspec_layout::scene::{Edge, Rect, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout};
use serde_json::json;
use std::collections::BTreeMap;

fn graph_of(parts: serde_json::Value) -> Graph {
    graph_with(parts, json!([]))
}

fn view(layout_: Layout, blocks: &[&str]) -> ViewSpec {
    ViewSpec {
        id: String::from("v"),
        title: String::from("V"),
        layout: layout_,
        rows: RowsBy::Layer,
        blocks: blocks.iter().map(|b| b.to_string()).collect(),
        carries: Vec::new(),
        r#where: Default::default(),
        hubs: None,
        collapse: None,
        region: None,
        group: None,
        apart: None,
        of: None,
        wrap: None,
        wrap_width: None,
        order: Vec::new(),
        route: metaspec_core::manifest::Route::Layered,
        targets: None,
        cells: None,
        implicit: false,
        bind: None,
        cards: None,
    }
}

fn draw(g: &Graph, v: &ViewSpec) -> Scene {
    layout(g, v, &Style::default(), &[])
}

fn one_box<'a>(s: &'a Scene, id: &str) -> &'a metaspec_layout::scene::SceneBox {
    let found: Vec<_> = s.boxes.iter().filter(|b| b.id == id && !b.ghost).collect();
    assert_eq!(
        found.len(),
        1,
        "{id}: {:?}",
        s.boxes.iter().map(|b| &b.id).collect::<Vec<_>>()
    );
    found[0]
}

#[test]
fn contain_both_same_holder_rows_line_does_not_repeat_the_host_it_is_drawn_in() {
    // A part that sits in and exists per the same part: rows draws it inside that host, so its
    // line names no containment the drawing already shows (nested does the same, `nested.rs`).
    let g = graph_of(json!({
        "echo": { "block": "alpha" },
        "delta": { "block": "bravo", "in": "echo", "per": "echo" },
    }));
    let s = draw(&g, &view(Layout::Rows, &[]));
    let delta = one_box(&s, "delta");
    assert_eq!(delta.parent.as_deref(), Some("echo"));
    assert!(
        !delta.label.ends_with(" · in echo"),
        "drawn inside echo, and its line says it again: {:?}",
        delta.label
    );
}

#[test]
fn contain_both_nested_in_container_not_shown_draws_it_in_its_per_and_notes_its_in() {
    // design/metaspec.md: inside its `in` container, "its `per` container when the `in` one is
    // not shown", and the other is written as a line of its box.
    let g = graph_of(json!({
        "host": { "block": "alpha" },
        "owner": { "block": "bravo" },
        "item": { "block": "bravo", "in": "host", "per": "owner" },
    }));
    let s = draw(&g, &view(Layout::Nested, &["bravo"]));
    let item = one_box(&s, "item");
    assert_eq!(item.parent.as_deref(), Some("owner"));
    assert!(
        item.lines.contains(&String::from("in host")),
        "{:?}",
        item.lines
    );
    assert!(
        !item.lines.contains(&String::from("per owner")),
        "{:?}",
        item.lines
    );
}

#[test]
fn contain_both_cycle_through_in_and_per_draws_every_part_once_and_nests_no_box_in_itself() {
    let g = graph_of(json!({
        "a": { "block": "x", "in": "b", "per": "c" },
        "b": { "block": "x", "per": "a" },
        "c": { "block": "x", "in": "a" },
    }));
    for v in [view(Layout::Nested, &[]), view(Layout::Rows, &[])] {
        let s = draw(&g, &v);
        for id in ["a", "b", "c"] {
            let mut seen = vec![id.to_string()];
            let mut cur = one_box(&s, id).parent.clone();
            while let Some(p) = cur {
                assert!(
                    !seen.contains(&p),
                    "{:?}: {id} is drawn inside itself via {seen:?}",
                    v.layout
                );
                seen.push(p.clone());
                cur = one_box(&s, &p).parent.clone();
            }
        }
    }
}

/// A graph of hand-written parts and links.
fn graph_with(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per } }\n";
    let m = manifest::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&m.documents[0], "d/x.yaml", &doc)
}

fn apart(r: &Rect, x: f64, y: f64, w: f64, h: f64) -> bool {
    r.x + r.w <= x || x + w <= r.x || r.y + r.h <= y || y + h <= r.y
}

fn within(r: &Rect, b: &SceneBox) -> bool {
    r.x >= b.x && r.x + r.w <= b.x + b.w && r.y >= b.y && r.y + r.h <= b.y + b.h
}

/// The container and the member of an edge between a box and a box directly inside it.
fn member_pair<'a>(s: &'a Scene, e: &Edge) -> Option<(&'a SceneBox, &'a SceneBox)> {
    let of = |id: &str| s.boxes.iter().find(|b| b.id == id && !b.ghost);
    let (a, b) = (of(&e.from)?, of(&e.to)?);
    if b.parent.as_deref() == Some(a.id.as_str()) {
        Some((a, b))
    } else if a.parent.as_deref() == Some(b.id.as_str()) {
        Some((b, a))
    } else {
        None
    }
}

/// The edges of `s` between a container and a part directly inside it, and what is wrong with
/// each (D315): its stub is shorter than its label is high; its label is not inside the
/// container, covers the container's head (`head` gives the height of a container's head),
/// covers a box the container is not inside, or covers another label.
fn member_label_faults(s: &Scene, head: &dyn Fn(&str) -> f64) -> (usize, Vec<String>) {
    let mut n = 0;
    let mut faults = Vec::new();
    for e in &s.edges {
        let Some((outer, _)) = member_pair(s, e) else {
            continue;
        };
        n += 1;
        let r = &e.label_at;
        let long: f64 = e
            .points
            .windows(2)
            .map(|p| ((p[1][0] - p[0][0]).powi(2) + (p[1][1] - p[0][1]).powi(2)).sqrt())
            .sum();
        if long < r.h {
            faults.push(format!(
                "{}: stub {long} shorter than its label {}",
                e.id, r.h
            ));
        }
        if !within(r, outer) {
            faults.push(format!("{}: label {r:?} not inside {}", e.id, outer.id));
        }
        if r.y < outer.y + head(&outer.id) {
            faults.push(format!(
                "{}: label {r:?} covers the head of {}",
                e.id, outer.id
            ));
        }
        let mut holders = vec![outer.id.clone()];
        let mut cur = outer.parent.clone();
        while let Some(p) = cur {
            holders.push(p.clone());
            cur = s
                .boxes
                .iter()
                .find(|b| b.id == p)
                .and_then(|b| b.parent.clone());
        }
        for b in &s.boxes {
            if !holders.contains(&b.id) && !apart(r, b.x, b.y, b.w, b.h) {
                faults.push(format!("{}: label {r:?} covers the box {}", e.id, b.id));
            }
        }
        for o in &s.edges {
            let q = &o.label_at;
            if o.id != e.id && !apart(r, q.x, q.y, q.w, q.h) {
                faults.push(format!("{}: label covers the label of {}", e.id, o.id));
            }
        }
    }
    (n, faults)
}

/// The height of the head of each container of `s`: from its top to its highest part.
fn heads(s: &Scene) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for c in s.boxes.iter().filter(|b| b.container) {
        let top = s
            .boxes
            .iter()
            .filter(|b| b.parent.as_deref() == Some(c.id.as_str()))
            .map(|b| b.y)
            .fold(f64::INFINITY, f64::min);
        out.insert(c.id.clone(), top - c.y);
    }
    out
}

#[test]
fn member_links_a_container_linked_to_two_members_draws_both_labels_in_its_gap_apart() {
    // D315: the container keeps a gap under its head; each stub spans it and each label sits
    // beside its stub inside the gap, clear of the other label and of every box text. The
    // labels are wider than half a member, so they cannot both sit right of their stubs.
    let parts = json!({
        "hold": { "block": "alpha" },
        "left": { "block": "bravo", "in": "hold" },
        "right": { "block": "bravo", "in": "hold" },
    });
    let links = json!([
        { "from": "hold", "to": "left", "carries": "a_rather_long_contract/1" },
        { "from": "hold", "to": "right", "carries": "another_long_contract/2" },
    ]);
    let s = draw(
        &graph_with(parts.clone(), links),
        &view(Layout::Nested, &[]),
    );
    // The head of the container is what it is without the links.
    let bare = heads(&draw(
        &graph_with(parts, json!([])),
        &view(Layout::Nested, &[]),
    ));
    let (n, faults) = member_label_faults(&s, &|id| bare[id]);
    assert_eq!(
        n,
        2,
        "{:?}",
        s.edges.iter().map(|e| &e.id).collect::<Vec<_>>()
    );
    assert_eq!(faults, Vec::<String>::new());
}

#[test]
fn member_links_a_container_without_one_keeps_its_size() {
    // D315: only a container with a shown link to a direct member has the gap.
    let parts = json!({
        "hold": { "block": "alpha" },
        "left": { "block": "bravo", "in": "hold" },
        "away": { "block": "bravo" },
    });
    let bare = draw(
        &graph_with(parts.clone(), json!([])),
        &view(Layout::Nested, &[]),
    );
    let linked = draw(
        &graph_with(
            parts,
            json!([{ "from": "away", "to": "left", "carries": "c" }]),
        ),
        &view(Layout::Nested, &[]),
    );
    for id in ["hold", "left"] {
        let (a, b) = (one_box(&bare, id), one_box(&linked, id));
        assert_eq!((a.y, a.h), (b.y, b.h), "{id}");
    }
}

#[test]
fn member_links_every_fixture_link_to_a_direct_member_has_a_stub_and_its_label_in_the_gap() {
    // On both fixture packs, every nested scene: an edge between a container and a part
    // directly inside it is a stub at least its label high, and its label lies inside the
    // container below its head, over no other box and no other label.
    let mut n = 0;
    let mut faults = Vec::new();
    for d in drawn() {
        for v in d.views.iter().filter(|v| v.layout == Layout::Nested) {
            let s = layout(&d.graph, v, &d.style, &d.findings);
            // The head of a container is what it is without its links to its members.
            let mut bare = d.graph.clone();
            bare.links.retain(|l| {
                !s.edges
                    .iter()
                    .any(|e| e.id == l.id && member_pair(&s, e).is_some())
            });
            let head = heads(&layout(&bare, v, &d.style, &d.findings));
            let (k, f) = member_label_faults(&s, &|id| head[id]);
            n += k;
            faults.extend(
                f.into_iter()
                    .map(|f| format!("{} {}: {f}", d.graph.document, v.id)),
            );
        }
    }
    assert!(n >= 1, "no fixture scene has a link to a direct member");
    assert_eq!(faults, Vec::<String>::new());
}

/// Each label of an edge that is not one to a member, with the boxes whose border it crosses.
fn crossings(s: &Scene) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for e in s.edges.iter().filter(|e| member_pair(s, e).is_none()) {
        let r = &e.label_at;
        let crossed: Vec<String> = s
            .boxes
            .iter()
            .filter(|b| !apart(r, b.x, b.y, b.w, b.h) && !within(r, b))
            .map(|b| b.id.clone())
            .collect();
        out.insert(e.id.clone(), crossed);
    }
    out
}

#[test]
fn member_links_a_label_that_loses_its_place_to_the_gap_crosses_no_border_when_it_need_not() {
    // D370, with invented names: a container of three parts with a link between two of them,
    // and the container's link to its first part, which takes the gap. The label of the link
    // between the parts lost its place above them to the gap; below the container, inside the
    // box around it, a place is free, so it crosses no border. No label crosses a border it does
    // not cross without the link to the member.
    let parts = json!({
        "host": { "block": "alpha" },
        "group": { "block": "bravo", "in": "host" },
        "first": { "block": "charlie", "in": "group" },
        "second": { "block": "charlie", "in": "group" },
        "third": { "block": "charlie", "in": "group" },
        "caller_with_a_longer_name": { "block": "charlie", "in": "host" },
    });
    let others = json!([
        { "from": "caller_with_a_longer_name", "to": "group", "carries": "uses/1" },
        { "from": "second", "to": "third", "carries": "pooled_contract/1" },
        { "from": "first", "to": "second", "carries": "endpoint_contract/1" },
    ]);
    let mut all = others.as_array().unwrap().clone();
    all.push(json!({ "from": "group", "to": "first", "carries": "endpoint_contract/1" }));
    let v = view(Layout::Nested, &[]);
    let without = crossings(&draw(&graph_with(parts.clone(), others), &v));
    let with = crossings(&draw(&graph_with(parts, json!(all)), &v));
    let new: Vec<String> = with
        .iter()
        .flat_map(|(id, boxes)| {
            boxes
                .iter()
                .filter(|b| !without[id].contains(b))
                .map(move |b| format!("{id} across {b}"))
        })
        .collect();
    assert_eq!(
        new,
        Vec::<String>::new(),
        "with {with:?}, without {without:?}"
    );
    assert_eq!(
        with["second->third:pooled_contract/1"],
        Vec::<String>::new(),
        "{with:?}"
    );
}
