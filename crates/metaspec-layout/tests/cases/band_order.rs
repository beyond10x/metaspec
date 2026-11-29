//! Band order (story:rows-band-order, D340 to D344): a `rows` view with `order: [<word>, ...]`
//! draws the bands the list names first, in its order, and the others after them in the order of
//! their layers; a band's word is its title without the number (and without `(k/m)`). A band
//! that wrapped stays together. Nothing else of the scene moves: the same boxes of the same
//! widths, the same edges. Under `wrap_width` a band's split into `(k/m)` rows may differ
//! (D344; `band_order_adversary`); no view here has it. On hand-written graphs of invented words,
//! and on the rows views of both fixture packs, each drawn with its bands reversed.

use super::common::drawn;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Layout};
use metaspec_layout::scene::Scene;
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout, views_of};
use serde_json::json;
use std::collections::BTreeMap;

const CLASS: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per }, views: [";

/// The declared views `views` (each a flow mapping) of a class, read as the layout reads them.
fn class_of(views: &str) -> manifest::DocumentClass {
    let text = format!("{CLASS}{views}] }}\n");
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{views}: {e:?}"));
    m.documents[0].clone()
}

/// The view `v` of layout rows with the keys `keys` (`, key: value` each).
fn spec(keys: &str) -> ViewSpec {
    let class = class_of(&format!("{{ id: v, title: V, layout: rows{keys} }}"));
    ViewSpec::from(&class.views[0])
}

fn graph_of(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let class = class_of("{ id: v, title: V, layout: rows }");
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&class, "d/x.yaml", &doc)
}

/// `kappa` in the layer 3 `upper`, `sigma` in 2 `middle`, `tau` in 1 `lower`; `omega` in no
/// layer; `rho` in the family `east` (layer 2), `phi` in the family `west` (layer 1).
fn style() -> Style {
    let layer = |number: u32, name: &str| BlockStyle {
        colour: String::from("slate"),
        icon: None,
        group: metaspec_layout::layer_title(number, name),
        layer: Some((number, name.to_string())),
        family: None,
        family_rank: Some(number),
    };
    let family = |number: u32, name: &str, family: &str| BlockStyle {
        group: family.to_string(),
        family: Some(family.to_string()),
        ..layer(number, name)
    };
    Style {
        blocks: BTreeMap::from([
            (String::from("kappa"), layer(3, "upper")),
            (String::from("sigma"), layer(2, "middle")),
            (String::from("tau"), layer(1, "lower")),
            (
                String::from("omega"),
                BlockStyle {
                    group: String::from("no layer"),
                    layer: None,
                    family_rank: None,
                    ..layer(0, "none")
                },
            ),
            (String::from("rho"), family(2, "middle", "east")),
            (String::from("phi"), family(1, "lower", "west")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

/// Three layers, a part of no layer, of a block the style does not have, of no block, and a
/// link to a name no part has.
fn layered() -> Graph {
    graph_of(
        json!({
            "a1": { "block": "kappa" },
            "a2": { "block": "kappa" },
            "a3": { "block": "kappa" },
            "b1": { "block": "sigma" },
            "c1": { "block": "tau" },
            "o1": { "block": "omega" },
            "z1": { "block": "zulu" },
            "n1": {},
        }),
        json!([
            { "from": "a1", "to": "b1", "carries": "x" },
            { "from": "a2", "to": "c1", "carries": "x" },
            { "from": "a3", "to": "b1", "carries": "y" },
            { "from": "b1", "to": "c1", "carries": "y" },
            { "from": "c1", "to": "o1", "carries": "z" },
            { "from": "o1", "to": "z1", "carries": "z" },
            { "from": "z1", "to": "n1", "carries": "z" },
            { "from": "n1", "to": "ghost", "carries": "z" },
        ]),
    )
}

fn titles(s: &Scene) -> Vec<String> {
    s.rows.iter().map(|b| b.title.clone()).collect()
}

/// A band's word read from its title: without ` (k/m)` and without a leading number.
fn word(title: &str) -> String {
    let t = match title.rfind(" (") {
        Some(i) if title.ends_with(')') && title[i + 2..title.len() - 1].contains('/') => {
            &title[..i]
        }
        _ => title,
    };
    match t.split_once(' ') {
        Some((n, rest)) if n.chars().all(|c| c.is_ascii_digit()) => rest.to_string(),
        _ => t.to_string(),
    }
}

/// The titles of `plain` moved by `order`: those whose word the list names first, in its
/// order, the others after them in their order.
fn moved(plain: &[String], order: &[&str]) -> Vec<String> {
    let mut out: Vec<(usize, usize, String)> = plain
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let at = order
                .iter()
                .position(|w| *w == word(t))
                .unwrap_or(order.len());
            (at, i, t.clone())
        })
        .collect();
    out.sort();
    out.into_iter().map(|(_, _, t)| t).collect()
}

/// Every box (id, width, height, parent), every edge id and every badge id, sorted.
fn kept(s: &Scene) -> (Vec<String>, Vec<String>) {
    let mut boxes: Vec<String> = s
        .boxes
        .iter()
        .map(|b| format!("{} {} {} {:?}", b.id, b.w, b.h, b.parent))
        .collect();
    boxes.sort();
    let mut edges: Vec<String> = s
        .edges
        .iter()
        .map(|e| e.id.clone())
        .chain(s.badges.iter().map(|b| format!("badge {}", b.id)))
        .collect();
    edges.sort();
    (boxes, edges)
}

fn order_key(words: &[&str]) -> String {
    let list: Vec<String> = words.iter().map(|w| format!("'{w}'")).collect();
    format!(", order: [{}]", list.join(", "))
}

#[test]
fn band_order_moves_the_named_bands_first() {
    let g = layered();
    let plain = layout(&g, &spec(""), &style(), &[]);
    assert_eq!(
        titles(&plain),
        [
            "3 upper",
            "2 middle",
            "1 lower",
            "block the pack does not have",
            "no block",
            "no layer",
            "names no part has",
        ],
        "the bands without order"
    );
    // Every band that is no layer is a word `metaspec pack check` takes.
    for t in titles(&plain).iter().skip(3) {
        assert!(manifest::BAND_WORDS.contains(&t.as_str()), "{t}");
    }
    for order in [
        &["lower", "upper"][..],
        &["middle"],
        &[
            "names no part has",
            "no layer",
            "block the pack does not have",
            "no block",
        ],
        &["no band of this view", "lower", "also none"],
        &["upper", "middle", "lower"],
    ] {
        let s = layout(&g, &spec(&order_key(order)), &style(), &[]);
        assert_eq!(titles(&s), moved(&titles(&plain), order), "{order:?}");
        assert_eq!(kept(&s), kept(&plain), "{order:?}: same boxes, same edges");
    }
}

#[test]
fn band_order_without_effect_draws_the_same_scene() {
    let g = layered();
    let plain = serde_json::to_string(&layout(&g, &spec(""), &style(), &[])).unwrap();
    for order in [&["no band of this view"][..], &["upper", "middle"]] {
        let s = layout(&g, &spec(&order_key(order)), &style(), &[]);
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            plain,
            "{order:?}: the bands in their own order draw the scene byte for byte"
        );
    }
}

#[test]
fn band_order_keeps_a_wrapped_band_together() {
    let g = layered();
    let plain = layout(&g, &spec(", wrap: 2"), &style(), &[]);
    assert_eq!(
        &titles(&plain)[..3],
        ["3 upper (1/2)", "3 upper (2/2)", "2 middle"],
        "the band upper wraps"
    );
    for order in [&["lower", "upper"][..], &["middle", "no layer"], &["upper"]] {
        let s = layout(
            &g,
            &spec(&format!(", wrap: 2{}", order_key(order))),
            &style(),
            &[],
        );
        let got = titles(&s);
        assert_eq!(got, moved(&titles(&plain), order), "{order:?}");
        let at = got.iter().position(|t| t == "3 upper (1/2)").unwrap();
        assert_eq!(got[at + 1], "3 upper (2/2)", "{order:?}: {got:?}");
        assert_eq!(kept(&s), kept(&plain), "{order:?}");
    }
}

#[test]
fn band_order_takes_family_words() {
    let g = graph_of(
        json!({
            "e1": { "block": "rho" },
            "w1": { "block": "phi" },
            "u1": { "block": "kappa" },
        }),
        json!([
            { "from": "u1", "to": "e1", "carries": "x" },
            { "from": "e1", "to": "w1", "carries": "x" },
        ]),
    );
    let plain = layout(&g, &spec(", rows: family"), &style(), &[]);
    assert_eq!(titles(&plain), ["3 upper", "east", "west"]);
    let s = layout(
        &g,
        &spec(&format!(", rows: family{}", order_key(&["west", "upper"]))),
        &style(),
        &[],
    );
    assert_eq!(titles(&s), ["west", "3 upper", "east"]);
    assert_eq!(kept(&s), kept(&plain));
    // By layer the family's blocks are in the bands of their layers.
    let s = layout(&g, &spec(&order_key(&["lower", "west"])), &style(), &[]);
    assert_eq!(titles(&s), ["1 lower", "3 upper", "2 middle"]);
}

#[test]
fn band_order_takes_the_word_hubs() {
    let g = layered();
    let hubs = ", hubs: { parts: [c1] }";
    let plain = layout(&g, &spec(hubs), &style(), &[]);
    assert_eq!(titles(&plain).last().map(String::as_str), Some("hubs"));
    assert!(manifest::BAND_WORDS.contains(&"hubs"));
    assert!(!plain.badges.is_empty(), "a link to the hub is a badge");
    let s = layout(
        &g,
        &spec(&format!("{hubs}{}", order_key(&["hubs", "middle"]))),
        &style(),
        &[],
    );
    assert_eq!(titles(&s), moved(&titles(&plain), &["hubs", "middle"]));
    assert_eq!(&titles(&s)[..2], ["hubs", "2 middle"]);
    assert_eq!(kept(&s), kept(&plain));
}

#[test]
fn band_order_is_shared_by_the_views_made_of_a_view_and_kept_by_rows_alone() {
    let g = graph_of(
        json!({
            "r1": { "block": "kappa" },
            "a1": { "block": "kappa", "in": "r1" },
            "b1": { "block": "sigma", "in": "r1" },
            "c1": { "block": "tau" },
            "c2": { "block": "tau" },
        }),
        json!([
            { "from": "a1", "to": "b1", "carries": "x" },
            { "from": "b1", "to": "c1", "carries": "x" },
            { "from": "c2", "to": "c1", "carries": "y" },
        ]),
    );
    let order = order_key(&["lower", "middle"]);
    let class = class_of(&format!(
        "{{ id: v, title: V, layout: rows, hubs: {{ parts: [c1] }}, collapse: [r1]{order} }}, {{ id: n, title: N, layout: nested{order} }}, {{ id: m, title: M, layout: matrix{order} }}, {{ id: k, title: K, layout: cards, collapse: all{order} }}"
    ));
    let views = views_of(&class, &g);
    let want: Vec<String> = vec![String::from("lower"), String::from("middle")];
    let made: Vec<&ViewSpec> = views
        .iter()
        .filter(|v| v.of.as_deref() == Some("v"))
        .collect();
    assert!(
        made.iter().any(|v| v.edges_of() == Some("v")) && made.iter().any(|v| v.region.is_some()),
        "an edges view and a region view: {:?}",
        views.iter().map(|v| &v.id).collect::<Vec<_>>()
    );
    for v in views
        .iter()
        .filter(|v| v.id == "v" || v.of.as_deref() == Some("v"))
    {
        assert_eq!(v.order, want, "{}", v.id);
    }
    for v in views
        .iter()
        .filter(|v| !(v.id == "v" || v.of.as_deref() == Some("v")))
    {
        assert!(
            v.order.is_empty(),
            "{} ({:?}) keeps no order",
            v.id,
            v.layout
        );
    }
    for layout_ in [Layout::Nested, Layout::Matrix, Layout::Cards, Layout::Lanes] {
        let class = class_of(&format!(
            "{{ id: v, title: V, layout: {}{order} }}",
            layout_.as_str()
        ));
        assert!(
            ViewSpec::from(&class.views[0]).order.is_empty(),
            "{layout_:?}"
        );
    }
    // The region's view draws its parts in rows with the shared order.
    let region = views.iter().find(|v| v.region.is_some()).unwrap();
    let s = layout(&g, region, &style(), &[]);
    let plain = layout(
        &g,
        &ViewSpec {
            order: Vec::new(),
            ..region.clone()
        },
        &style(),
        &[],
    );
    assert_eq!(titles(&s), moved(&titles(&plain), &["lower", "middle"]));
}

#[test]
fn band_order_on_the_fixture_packs_reverses_every_rows_view() {
    let mut drawn_scenes = 0;
    for d in drawn() {
        for view in d.views.iter().filter(|v| v.layout == Layout::Rows) {
            let plain = layout(&d.graph, view, &d.style, &d.findings);
            let mut words: Vec<String> = titles(&plain).iter().map(|t| word(t)).collect();
            words.dedup();
            words.reverse();
            let order: Vec<&str> = words.iter().map(String::as_str).collect();
            let s = layout(
                &d.graph,
                &ViewSpec {
                    order: words.clone(),
                    ..view.clone()
                },
                &d.style,
                &d.findings,
            );
            let at = format!("{} {} {}", d.pack, d.graph.document, view.id);
            assert_eq!(titles(&s), moved(&titles(&plain), &order), "{at}");
            assert_eq!(kept(&s), kept(&plain), "{at}");
            drawn_scenes += 1;
        }
    }
    assert!(drawn_scenes > 0, "a rows view of a fixture pack");
}
