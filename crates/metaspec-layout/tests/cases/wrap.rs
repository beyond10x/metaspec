//! Band wrap: a `rows` view with `wrap: <n>` draws each band of more than `n` boxes in rows of at
//! most `n` boxes, the next `n` boxes of the node order in each row; a band that wrapped is
//! titled `<title> (<k>/<m>)` on each of its rows. On hand-written graphs of invented words, and
//! on the views without `wrap` of both fixture packs, drawn with and without a `wrap` no band
//! reaches.

use super::common::drawn;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Hubs, Layout, RowsBy};
use metaspec_layout::scene::{Band, Scene, SceneBox};
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout, views_of};
use serde_json::json;
use std::collections::BTreeMap;

fn graph_of(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per } }\n";
    let m = manifest::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&m.documents[0], "d/x.yaml", &doc)
}

fn view(wrap: Option<usize>) -> ViewSpec {
    ViewSpec {
        id: String::from("v"),
        title: String::from("V"),
        layout: Layout::Rows,
        rows: RowsBy::Layer,
        blocks: Vec::new(),
        carries: Vec::new(),
        r#where: Default::default(),
        hubs: None,
        collapse: None,
        region: None,
        group: None,
        apart: None,
        of: None,
        wrap,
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

/// A style in which the block `kappa` is in the layer 2 `upper` and `sigma` in the layer 1
/// `lower`.
fn style() -> Style {
    let block = |number: u32, name: &str| BlockStyle {
        colour: String::from("slate"),
        icon: None,
        group: metaspec_layout::layer_title(number, name),
        layer: Some((number, name.to_string())),
        family: None,
        family_rank: Some(number),
    };
    Style {
        blocks: BTreeMap::from([
            (String::from("kappa"), block(2, "upper")),
            (String::from("sigma"), block(1, "lower")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

fn draw(g: &Graph, v: &ViewSpec) -> Scene {
    layout(g, v, &style(), &[])
}

/// The parts `ids`, each of `block`, in that order.
fn parts(block: &str, ids: &[&str]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for id in ids {
        map.insert(id.to_string(), json!({ "block": block }));
    }
    serde_json::Value::Object(map)
}

/// Joins two maps of parts, `a` first.
fn join(a: serde_json::Value, b: serde_json::Value) -> serde_json::Value {
    let mut map = a.as_object().unwrap().clone();
    map.extend(b.as_object().unwrap().clone());
    serde_json::Value::Object(map)
}

/// The top-level boxes of a scene (not drawn inside a host).
fn tops(s: &Scene) -> Vec<&SceneBox> {
    s.boxes.iter().filter(|b| b.parent.is_none()).collect()
}

/// The ids of the top-level boxes inside `band`, in the order of `x`.
fn in_band(s: &Scene, band: &Band) -> Vec<String> {
    let mut found: Vec<&SceneBox> = tops(s)
        .into_iter()
        .filter(|b| b.y >= band.y && b.y + b.h <= band.y + band.h + 0.05)
        .collect();
    found.sort_by(|a, b| a.x.total_cmp(&b.x));
    found.iter().map(|b| b.id.clone()).collect()
}

/// The ids of the top-level boxes of each band of the scene, sorted, top to bottom.
fn rows_of(s: &Scene) -> Vec<Vec<String>> {
    s.rows
        .iter()
        .map(|band| {
            let mut ids = in_band(s, band);
            ids.sort();
            ids
        })
        .collect()
}

fn titles(s: &Scene) -> Vec<String> {
    s.rows.iter().map(|b| b.title.clone()).collect()
}

fn one<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    let found: Vec<&SceneBox> = s.boxes.iter().filter(|b| b.id == id).collect();
    assert_eq!(found.len(), 1, "{id} drawn once");
    found[0]
}

fn overlap(a: &SceneBox, b: &SceneBox) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn wrap_band_splits_after_n_boxes() {
    let names = ["p1", "p2", "p3", "p4", "p5", "p6", "p7"];
    let g = graph_of(parts("kappa", &names), json!([]));
    let plain = draw(&g, &view(None));
    let s = draw(&g, &view(Some(3)));
    assert_eq!(plain.rows.len(), 1, "one band without wrap");
    assert_eq!(s.rows.len(), 3, "{:?}", titles(&s));
    let counts: Vec<usize> = s.rows.iter().map(|b| in_band(&s, b).len()).collect();
    assert_eq!(counts, vec![3, 3, 1]);
    assert!(
        s.rows.windows(2).all(|w| w[0].y < w[1].y),
        "the rows go down: {:?}",
        s.rows
    );
    let boxes = tops(&s);
    for (i, a) in boxes.iter().enumerate() {
        for b in &boxes[i + 1..] {
            assert!(!overlap(a, b), "{} and {} overlap", a.id, b.id);
        }
    }
    assert_eq!(boxes.len(), names.len());
    assert!(
        s.width < plain.width,
        "{} narrower than {}",
        s.width,
        plain.width
    );
}

#[test]
fn wrap_band_that_fits_keeps_its_title_and_its_row() {
    let g = graph_of(
        join(
            parts("kappa", &["k1", "k2", "k3"]),
            parts("sigma", &["s1", "s2", "s3", "s4"]),
        ),
        json!([]),
    );
    let plain = draw(&g, &view(None));
    let s = draw(&g, &view(Some(3)));
    let t = titles(&plain);
    assert_eq!(t.len(), 2, "{t:?}");
    assert_eq!(
        titles(&s),
        vec![
            t[0].clone(),
            format!("{} (1/2)", t[1]),
            format!("{} (2/2)", t[1])
        ]
    );
    assert_eq!(
        rows_of(&s),
        vec![
            ids(&["k1", "k2", "k3"]),
            ids(&["s1", "s2", "s3"]),
            ids(&["s4"])
        ]
    );
    assert_eq!(s.rows[0], plain.rows[0], "the band that fits keeps its row");
    let fits = graph_of(parts("kappa", &["k1", "k2", "k3"]), json!([]));
    assert_eq!(
        draw(&fits, &view(Some(3))),
        draw(&fits, &view(None)),
        "a view in which every band fits draws the scene without wrap"
    );
}

#[test]
fn wrap_order_is_deterministic_and_kept() {
    // `p4` and `q` are named by the link first, then the rest in the document's order.
    let links = json!([{ "from": "p4", "to": "q", "carries": "x" }]);
    let g = graph_of(
        join(
            parts("kappa", &["p1", "p2", "p3", "p4", "p5"]),
            parts("sigma", &["q"]),
        ),
        links.clone(),
    );
    let v = view(Some(2));
    let one = serde_json::to_string_pretty(&draw(&g, &v)).unwrap();
    let two = serde_json::to_string_pretty(&draw(&g, &v)).unwrap();
    assert_eq!(one, two, "the same input gives the same bytes");
    let s = draw(&g, &v);
    assert_eq!(
        rows_of(&s),
        vec![
            ids(&["p1", "p4"]),
            ids(&["p2", "p3"]),
            ids(&["p5"]),
            ids(&["q"])
        ]
    );
    // `p5` moved before `p1` in the document moves it into the first row.
    let moved = graph_of(
        join(
            parts("kappa", &["p5", "p1", "p2", "p3", "p4"]),
            parts("sigma", &["q"]),
        ),
        links,
    );
    assert_eq!(
        rows_of(&draw(&moved, &v)),
        vec![
            ids(&["p4", "p5"]),
            ids(&["p1", "p2"]),
            ids(&["p3"]),
            ids(&["q"])
        ]
    );
}

#[test]
fn wrap_edge_between_rows_of_one_band_is_labelled_between_them() {
    // The links name a, b, c in that order: rows [a, b] and [c].
    let g = graph_of(
        parts("kappa", &["a", "b", "c"]),
        json!([
            { "from": "a", "to": "b", "carries": "x" },
            { "from": "a", "to": "c", "carries": "y" },
        ]),
    );
    let s = draw(&g, &view(Some(2)));
    assert_eq!(rows_of(&s), vec![ids(&["a", "b"]), ids(&["c"])]);
    let (a, c) = (one(&s, "a"), one(&s, "c"));
    let e = s.edges.iter().find(|e| e.id == "a->c:y").expect("a->c");
    let first = e.points.first().unwrap();
    let last = e.points.last().unwrap();
    assert!(
        (first[1] - (a.y + a.h)).abs() < 0.11,
        "{first:?} at the bottom of a"
    );
    assert!((last[1] - c.y).abs() < 0.11, "{last:?} at the top of c");
    let upper = s.rows[0].y + s.rows[0].h;
    let lower = s.rows[1].y;
    assert!(
        e.label_at.y >= upper - 0.05 && e.label_at.y + e.label_at.h <= lower + 0.05,
        "the label {:?} lies between the rows ({upper}, {lower})",
        e.label_at
    );
}

#[test]
fn wrap_edge_inside_one_row_goes_up_to_the_label_above() {
    // The links name x, y, a, b in that order: rows [x, y] and [a, b].
    let g = graph_of(
        parts("kappa", &["x", "y", "a", "b"]),
        json!([
            { "from": "x", "to": "y", "carries": "u" },
            { "from": "a", "to": "b", "carries": "w" },
        ]),
    );
    let s = draw(&g, &view(Some(2)));
    assert_eq!(rows_of(&s), vec![ids(&["x", "y"]), ids(&["a", "b"])]);
    let e = s.edges.iter().find(|e| e.id == "a->b:w").expect("a->b");
    let (a, b) = (one(&s, "a"), one(&s, "b"));
    let row_top = a.y.min(b.y);
    let above = s.rows[0].y + s.rows[0].h;
    assert!(
        e.label_at.y >= above - 0.05 && e.label_at.y + e.label_at.h <= row_top + 0.05,
        "the label {:?} lies in the gap below the first row ({above}) and above the second ({row_top})",
        e.label_at
    );
    for p in [e.points.first().unwrap(), e.points.last().unwrap()] {
        assert!(
            (p[1] - row_top).abs() < 0.11,
            "{p:?}: both ends on the top side"
        );
    }
    let first = s.edges.iter().find(|e| e.id == "x->y:u").expect("x->y");
    assert!(
        first.label_at.y + first.label_at.h <= s.rows[0].y + 0.05,
        "the label of the first row lies above it: {:?}",
        first.label_at
    );
}

#[test]
fn wrap_ghosts_wrap_too() {
    let g = graph_of(
        parts("kappa", &["p"]),
        json!([
            { "from": "p", "to": "g1", "carries": "x" },
            { "from": "p", "to": "g2", "carries": "x" },
            { "from": "p", "to": "g3", "carries": "x" },
            { "from": "p", "to": "g4", "carries": "x" },
            { "from": "p", "to": "g5", "carries": "x" },
        ]),
    );
    let plain = draw(&g, &view(None));
    let s = draw(&g, &view(Some(2)));
    let ghosts = "names no part has";
    assert_eq!(
        titles(&s),
        vec![
            titles(&plain)[0].clone(),
            format!("{ghosts} (1/3)"),
            format!("{ghosts} (2/3)"),
            format!("{ghosts} (3/3)")
        ]
    );
    assert_eq!(
        rows_of(&s),
        vec![
            ids(&["p"]),
            ids(&["g1", "g2"]),
            ids(&["g3", "g4"]),
            ids(&["g5"])
        ]
    );
    assert!(s.boxes.iter().filter(|b| b.ghost).count() == 5);
}

#[test]
fn wrap_hubs_wrap_too() {
    let g = graph_of(
        join(
            parts("kappa", &["c1"]),
            parts("sigma", &["h1", "h2", "h3", "h4", "h5"]),
        ),
        json!([
            { "from": "c1", "to": "h1", "carries": "uses" },
            { "from": "c1", "to": "h2", "carries": "uses" },
            { "from": "c1", "to": "h3", "carries": "uses" },
            { "from": "c1", "to": "h4", "carries": "uses" },
            { "from": "c1", "to": "h5", "carries": "uses" },
        ]),
    );
    let mut v = view(Some(2));
    v.hubs = Some(Hubs {
        parts: ids(&["h1", "h2", "h3", "h4", "h5"]),
        ..Default::default()
    });
    let s = draw(&g, &v);
    let plain = draw(
        &g,
        &ViewSpec {
            wrap: None,
            ..v.clone()
        },
    );
    assert_eq!(
        titles(&s),
        vec![
            titles(&plain)[0].clone(),
            String::from("hubs (1/3)"),
            String::from("hubs (2/3)"),
            String::from("hubs (3/3)")
        ]
    );
    assert_eq!(
        rows_of(&s),
        vec![
            ids(&["c1"]),
            ids(&["h1", "h2"]),
            ids(&["h3", "h4"]),
            ids(&["h5"])
        ]
    );
    for h in ["h1", "h2", "h3", "h4", "h5"] {
        assert!(one(&s, h).hub, "{h} drawn once, a hub");
    }
    assert_eq!(s.badges.len(), 5);
    assert!(s.badges.iter().all(|b| b.from == "c1"));
    assert!(s.edges.is_empty());
}

#[test]
fn wrap_generated_views_inherit_it() {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per }, views: [{ id: one, title: One, layout: rows, wrap: 2, blocks: [kilo, lima, mike, november], hubs: { in_degree: 2 }, collapse: { blocks: [kilo], groups: [{ block: november }] } }] }\n";
    let m = manifest::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = json!({
        "n": "x",
        "parts": {
            "r": { "block": "kilo" },
            "a": { "block": "lima", "in": "r" },
            "b": { "block": "lima", "in": "r" },
            "c": { "block": "mike" },
            "d": { "block": "mike" },
            "e": { "block": "mike" },
            "n1": { "block": "november" },
            "n2": { "block": "november" },
            "o": { "block": "oscar" },
        },
        "links": [
            { "from": "c", "to": "e", "carries": "x" },
            { "from": "d", "to": "e", "carries": "x" },
        ],
    });
    let g = graph::read(&m.documents[0], "d/x.yaml", &doc);
    let views = views_of(&m.documents[0], &g);
    let got: Vec<(&str, Option<usize>, bool)> = views
        .iter()
        .map(|v| (v.id.as_str(), v.wrap, v.implicit))
        .collect();
    assert_eq!(
        got,
        vec![
            ("one", Some(2), false),
            ("one/edges", Some(2), false),
            ("one/r", Some(2), false),
            ("one/november", Some(2), false),
            ("all", None, true),
        ]
    );
}

/// Every view without `wrap` of both fixture packs, drawn as declared and with a `wrap` larger
/// than any band can be (more than the parts and link ends of the document), gives one scene:
/// a band that fits takes the path without `wrap`. This compares two fresh layouts and reads no
/// committed file, so `METASPEC_BLESS=1` cannot pass it; the scenes test holds the bytes.
#[test]
fn wrap_larger_than_every_band_draws_the_scene_without_wrap() {
    let mut n = 0;
    let mut rows = 0;
    let mut packs = std::collections::BTreeSet::new();
    for d in drawn() {
        let larger = d.graph.parts.len() + 2 * d.graph.links.len() + 1;
        for v in d.views.iter().filter(|v| v.wrap.is_none()) {
            let declared = layout(&d.graph, v, &d.style, &d.findings);
            let wide = ViewSpec {
                wrap: Some(larger),
                ..v.clone()
            };
            assert_eq!(
                declared,
                layout(&d.graph, &wide, &d.style, &d.findings),
                "{} {}",
                d.graph.document,
                v.id
            );
            n += 1;
            if v.layout == Layout::Rows && !declared.rows.is_empty() {
                rows += 1;
            }
            packs.insert(d.pack.clone());
        }
    }
    assert!(n >= 20, "{n} scenes");
    assert!(rows >= 10, "{rows} scenes of layout rows with bands");
    assert_eq!(packs.len(), 2, "both fixture packs");
}
