//! Adversary cases for the root rule of `collapse: all` (`metaspec_core::graph::collapse_roots`).
//! Hand-written graphs of invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_layout::{Style, layout, select, views_of};
use serde_json::json;
use std::collections::BTreeMap;

fn class(layout: Layout) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{{ id: v, title: V, layout: {}, collapse: all }}] }}\n",
        layout.as_str()
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(class: &DocumentClass, parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    let fields = [String::from(manifest::DEFAULT_BLOCK_FIELD)];
    graph::read_with_aliases(class, "d/x.yaml", &doc, &fields, &BTreeMap::new())
}

const LAYOUTS: [Layout; 4] = [Layout::Rows, Layout::Nested, Layout::Matrix, Layout::Cards];

fn collapsed(parts: &serde_json::Value, links: &serde_json::Value) -> Vec<(Layout, Vec<String>)> {
    LAYOUTS
        .into_iter()
        .map(|l| {
            let c = class(l);
            let g = graph_of(&c, parts.clone(), links.clone());
            let views = views_of(&c, &g);
            let sel = select(&g, &views[0]);
            (l, sel.collapsed.iter().map(|r| r.id.clone()).collect())
        })
        .collect()
}

/// `u` and `w` sit in each other, and every other part sits in `w` at some depth. A part on a
/// cycle of `in` sits in a part that is no root, so neither is a root (the guard "in no shown
/// part but the roots before it"); with no root, `all` takes the regions in no region, and
/// every holder here sits in one: nothing is collapsed, as before D284. Without the guard `u`
/// and `w` are roots and `a` is collapsed (a probe of the rule with the guard dropped gives
/// roots [u, w] and collapses [a]).
#[test]
fn collapse_root_adv_a_cycle_holding_everything_is_no_root() {
    let parts = json!({
        "u": { "block": "kilo", "in": "w" },
        "w": { "block": "kilo", "in": "u" },
        "a": { "block": "kilo", "in": "w" },
        "a1": { "block": "lima", "in": "a" },
        "b": { "block": "lima", "in": "w" },
    });
    let links = json!([]);
    for (l, ids) in collapsed(&parts, &links) {
        assert!(ids.is_empty(), "{l:?}: a cycle makes no root: {ids:?}");
    }
    let names = ["u", "w", "a", "a1", "b"];
    let mut parents: BTreeMap<&str, &str> = BTreeMap::new();
    for (k, v) in [("u", "w"), ("w", "u"), ("a", "w"), ("a1", "a"), ("b", "w")] {
        parents.insert(k, v);
    }
    assert!(
        graph::collapse_roots(&parents, &names).is_empty(),
        "no root on a cycle"
    );
}

/// A link to a name that is no part draws a ghost box outside the root; the root rule reads
/// shown parts only, so `top` is still a root and `a` is collapsed. Each layout that draws
/// boxes draws each of `top`, `a`, `c` once, the ghost once, and nothing of `a1`.
#[test]
fn collapse_root_adv_a_ghost_outside_the_root_keeps_it_and_no_box_is_drawn_twice() {
    let parts = json!({
        "top": { "block": "kilo" },
        "a": { "block": "kilo", "in": "top" },
        "a1": { "block": "lima", "in": "a" },
        "c": { "block": "lima", "in": "top" },
    });
    let links = json!([
        { "from": "c", "to": "zz_elsewhere", "carries": "x" },
        { "from": "a1", "to": "c", "carries": "y" },
        { "from": "top", "to": "a1", "carries": "z" },
    ]);
    for (l, ids) in collapsed(&parts, &links) {
        assert_eq!(ids, vec!["a"], "{l:?}");
    }
    for l in [Layout::Rows, Layout::Nested, Layout::Cards] {
        let c = class(l);
        let g = graph_of(&c, parts.clone(), links.clone());
        let views = views_of(&c, &g);
        let s = layout(&g, &views[0], &Style::default(), &[]);
        let mut ids: Vec<&str> = s.boxes.iter().map(|b| b.id.as_str()).collect();
        ids.sort();
        let want: Vec<&str> = if l == Layout::Cards {
            vec!["a", "c", "top"]
        } else {
            vec!["a", "c", "top", "zz_elsewhere"]
        };
        assert_eq!(ids, want, "{l:?}: each box once");
        let top = s.boxes.iter().find(|b| b.id == "top").expect("top");
        assert!(top.collapsed.is_none(), "{l:?}: the root is no region box");
        let a = s.boxes.iter().find(|b| b.id == "a").expect("a");
        assert!(a.collapsed.is_some(), "{l:?}: a is a region box");
    }
}
