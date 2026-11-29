//! `collapse: all` passes through a root: a part that holds every other shown part of the
//! document (directly or deeper) is not collapsed, and the outermost regions inside it are,
//! again through a root inside it. A document without a root collapses as before. Hand-written
//! graphs of invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_layout::{Style, layout, select, views_of};
use serde_json::json;
use std::collections::BTreeMap;

/// A class of an invented pack with `contain: { in: in }` and one view of `layout` that
/// collapses `all`.
fn class(layout: Layout) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{{ id: v, title: V, layout: {}, collapse: all }}] }}\n",
        layout.as_str()
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(class: &DocumentClass, parts: serde_json::Value) -> Graph {
    let doc = json!({ "n": "x", "parts": parts, "links": [] });
    let fields = [String::from(manifest::DEFAULT_BLOCK_FIELD)];
    graph::read_with_aliases(class, "d/x.yaml", &doc, &fields, &BTreeMap::new())
}

const LAYOUTS: [Layout; 4] = [Layout::Rows, Layout::Nested, Layout::Matrix, Layout::Cards];

/// The ids of the regions the first view collapses, in the graph's order.
fn collapsed(parts: serde_json::Value) -> Vec<(Layout, Vec<String>)> {
    LAYOUTS
        .into_iter()
        .map(|l| {
            let c = class(l);
            let g = graph_of(&c, parts.clone());
            let views = views_of(&c, &g);
            let sel = select(&g, &views[0]);
            (l, sel.collapsed.iter().map(|r| r.id.clone()).collect())
        })
        .collect()
}

/// One level: `top` holds every other part; its regions `a` and `b` are collapsed, `top` is
/// not, and the cards view draws `top`, `a`, `b` and `c` as four cards.
#[test]
fn collapse_root_one_level_collapses_the_regions_inside_it() {
    let parts = json!({
        "top": { "block": "kilo" },
        "a": { "block": "kilo", "in": "top" },
        "a1": { "block": "lima", "in": "a" },
        "a2": { "block": "lima", "in": "a" },
        "b": { "block": "kilo", "in": "top" },
        "b1": { "block": "lima", "in": "b" },
        "c": { "block": "lima", "in": "top" },
    });
    for (l, ids) in collapsed(parts.clone()) {
        assert_eq!(ids, vec!["a", "b"], "{l:?}");
    }
    let c = class(Layout::Cards);
    let g = graph_of(&c, parts.clone());
    let views = views_of(&c, &g);
    let s = layout(&g, &views[0], &Style::default(), &[]);
    let mut cards: Vec<&str> = s.boxes.iter().map(|b| b.id.as_str()).collect();
    cards.sort();
    assert_eq!(cards, vec!["a", "b", "c", "top"]);
    let top = s.boxes.iter().find(|b| b.id == "top").expect("top");
    assert!(top.collapsed.is_none(), "top is a plain card");
    // The nested view draws `top` as a container of the boxes of `a`, `b` and `c`.
    let c = class(Layout::Nested);
    let g = graph_of(&c, parts);
    let views = views_of(&c, &g);
    let s = layout(&g, &views[0], &Style::default(), &[]);
    for id in ["a", "b", "c"] {
        let b = s.boxes.iter().find(|b| b.id == id).expect("a box");
        assert_eq!(b.parent.as_deref(), Some("top"), "{id}");
    }
}

/// Two levels: `top` holds only `mid`, which holds every other part; the region `a` inside
/// `mid` is collapsed, `top` and `mid` are not.
#[test]
fn collapse_root_two_levels_pass_through_both() {
    let parts = json!({
        "top": { "block": "kilo" },
        "mid": { "block": "kilo", "in": "top" },
        "a": { "block": "kilo", "in": "mid" },
        "a1": { "block": "lima", "in": "a" },
        "c": { "block": "lima", "in": "mid" },
    });
    for (l, ids) in collapsed(parts) {
        assert_eq!(ids, vec!["a"], "{l:?}");
    }
}

/// No root: a stray part outside the holder, two holders side by side, and a chain of `in`
/// that closes a cycle collapse as before.
#[test]
fn collapse_root_none_collapses_the_outermost_regions_as_before() {
    let stray = json!({
        "top": { "block": "kilo" },
        "a": { "block": "kilo", "in": "top" },
        "a1": { "block": "lima", "in": "a" },
        "x": { "block": "lima" },
    });
    for (l, ids) in collapsed(stray) {
        assert_eq!(ids, vec!["top"], "{l:?}: a stray part, no root");
    }
    let two = json!({
        "p": { "block": "kilo" },
        "p1": { "block": "lima", "in": "p" },
        "q": { "block": "kilo" },
        "q1": { "block": "lima", "in": "q" },
    });
    for (l, ids) in collapsed(two) {
        assert_eq!(ids, vec!["p", "q"], "{l:?}");
    }
    let cycle = json!({
        "u": { "block": "kilo", "in": "w" },
        "w": { "block": "kilo", "in": "u" },
        "w1": { "block": "lima", "in": "w" },
    });
    for (l, ids) in collapsed(cycle) {
        assert!(ids.is_empty(), "{l:?}: a cycle names no region: {ids:?}");
    }
}

/// A root that holds no region inside it: nothing is collapsed, the document is drawn as
/// without collapse.
#[test]
fn collapse_root_without_regions_inside_collapses_nothing() {
    let parts = json!({
        "top": { "block": "kilo" },
        "c": { "block": "lima", "in": "top" },
        "d": { "block": "lima", "in": "top" },
    });
    for (l, ids) in collapsed(parts) {
        assert!(ids.is_empty(), "{l:?}: {ids:?}");
    }
}
