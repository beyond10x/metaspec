//! Adversary cases of story:graph-nested-expand: a part that nests a document, on hand-built
//! graphs with stub digests and invented words.

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::DocumentClass;
use metaspec_layout::nests::{Nestable, Nests, layout_nesting};
use metaspec_layout::scene::{Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn class(contain: Value, layout: &str) -> DocumentClass {
    serde_json::from_value(json!({
        "class": "c",
        "title": "C",
        "paths": ["*.yaml"],
        "shape": "parts-links/1",
        "name": "name",
        "contain": contain,
        "nests": { "field": "holds" },
        "views": [{ "id": "v", "title": "V", "layout": layout }]
    }))
    .unwrap()
}

fn stub(n: u8) -> String {
    format!("sha256:{}", format!("{n:02x}").repeat(32))
}

/// The nested document: two parts and a link.
fn inner(class: &DocumentClass) -> Graph {
    graph::read(
        class,
        "inner.yaml",
        &json!({
            "name": "inner",
            "parts": { "p": { "block": "x" }, "q": { "block": "y" } },
            "links": [{ "from": "p", "to": "q", "carries": "z" }]
        }),
    )
}

fn nests_with(class: &DocumentClass, digest: &str) -> Nests {
    let g = inner(class);
    let view = views_of(class, &g).into_iter().next();
    let mut documents = BTreeMap::new();
    documents.insert(digest.to_string(), Nestable { graph: g, view });
    Nests { documents }
}

fn first_view(class: &DocumentClass, g: &Graph) -> ViewSpec {
    views_of(class, g).into_iter().next().unwrap()
}

fn shown<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    s.boxes
        .iter()
        .find(|b| b.id == id && !b.ghost)
        .unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn an_empty_nests_field_gives_a_graph_that_follows_the_graph_schema() {
    // A part whose `nests` field is the empty text names no document. The graph schema says a
    // part's `nests` is a text of at least one character, so the graph must not carry it.
    let c = class(json!({ "in": "within" }), "nested");
    let g = graph::read(
        &c,
        "outer.yaml",
        &json!({
            "name": "outer",
            "parts": { "a": { "block": "x", "holds": "" }, "b": { "block": "y" } },
            "links": [{ "from": "b", "to": "a", "carries": "z" }]
        }),
    );
    let value = serde_json::to_value(&g).unwrap();
    assert_eq!(
        schema_errors("metaspec-graph-1.schema.json", &value),
        Vec::<String>::new()
    );
}

#[test]
fn a_part_drawn_inside_its_host_by_rows_holds_the_document_it_nests() {
    // D461: the part's box grows by the room "in the layouts nested and rows". A part that exists
    // once per instance of another is drawn inside its host by `rows`; it nests a document the
    // pack has, so its box carries the drawing (or the scene says why not).
    let c = class(json!({ "per": "each" }), "rows");
    let d = stub(7);
    let g = graph::read(
        &c,
        "outer.yaml",
        &json!({
            "name": "outer",
            "parts": {
                "host": { "block": "x" },
                "a": { "block": "y", "each": "host", "holds": d },
                "b": { "block": "x" }
            },
            "links": [{ "from": "b", "to": "host", "carries": "z" }]
        }),
    );
    let nests = nests_with(&c, &d);
    assert!(nests.findings(&g).is_empty(), "the digest is known");
    let s = layout_nesting(
        &g,
        &first_view(&c, &g),
        &Style::default(),
        &[],
        &nests,
        None,
    );
    let a = shown(&s, "a");
    assert!(
        a.nested.is_some(),
        "part a nests a known document and is drawn with no drawing and no finding: {a:?}"
    );
}

#[test]
fn no_edge_of_the_outer_scene_enters_the_room_of_a_container_that_nests() {
    // D463: an edge to or from a part that nests ends on the part's box, the room inside it, so
    // showing the drawing moves no edge and no edge crosses it. Here the part that nests is a
    // container, with a link to the part inside it.
    let c = class(json!({ "in": "within" }), "nested");
    let d = stub(8);
    let g = graph::read(
        &c,
        "outer.yaml",
        &json!({
            "name": "outer",
            "parts": {
                "a": { "block": "x", "holds": d },
                "m": { "block": "y", "within": "a" },
                "b": { "block": "x" }
            },
            "links": [
                { "from": "a", "to": "m", "carries": "z" },
                { "from": "b", "to": "a", "carries": "z" }
            ]
        }),
    );
    let nests = nests_with(&c, &d);
    let s = layout_nesting(
        &g,
        &first_view(&c, &g),
        &Style::default(),
        &[],
        &nests,
        None,
    );
    let n = shown(&s, "a").nested.as_ref().expect("a holds the drawing");
    for e in &s.edges {
        for p in &e.points {
            let inside = p[0] > n.x && p[0] < n.x + n.w && p[1] > n.y && p[1] < n.y + n.h;
            assert!(
                !inside,
                "edge {} has the point {p:?} inside the room x {} y {} w {} h {}",
                e.id, n.x, n.y, n.w, n.h
            );
        }
    }
}
