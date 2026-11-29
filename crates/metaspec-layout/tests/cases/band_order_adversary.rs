//! Band order, attacked (story:rows-band-order, D340, D344). A view's `order` moves whole bands
//! and changes nothing else; under `wrap_width` each band is cut against the band drawn above
//! it, whose labels its label row holds, so a band's split into `(k/m)` rows may differ from
//! the split without `order`. Driven here with `wrap_width` on a band cut only because of the
//! labels from the band above it. On hand-written graphs of invented words (blocks `kappa` and
//! `tau`, links of long `carries`).

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest;
use metaspec_layout::scene::{Band, Scene};
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

const CLASS: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [";

fn class_of(views: &str) -> manifest::DocumentClass {
    let text = format!("{CLASS}{views}] }}\n");
    manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{views}: {e:?}"))
        .documents[0]
        .clone()
}

fn spec(keys: &str) -> ViewSpec {
    let class = class_of(&format!("{{ id: v, title: V, layout: rows{keys} }}"));
    ViewSpec::from(&class.views[0])
}

/// `kappa` in the layer 3 `upper`, `tau` in the layer 1 `lower`.
fn style() -> Style {
    let layer = |number: u32, name: &str| BlockStyle {
        colour: String::from("slate"),
        icon: None,
        group: metaspec_layout::layer_title(number, name),
        layer: Some((number, name.to_string())),
        family: None,
        family_rank: Some(number),
    };
    Style {
        blocks: BTreeMap::from([
            (String::from("kappa"), layer(3, "upper")),
            (String::from("tau"), layer(1, "lower")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

/// One part `u1` in `upper`, two short parts `l1`, `l2` in `lower`, and a link of a long name
/// from `u1` to each: the two labels sit in the label row between the bands.
fn graph() -> Graph {
    let class = class_of("{ id: v, title: V, layout: rows }");
    let long = "a_link_of_a_rather_long_long_long_long_long_long_long_long_long_long_name";
    let doc = json!({
        "n": "x",
        "parts": {
            "u1": { "block": "kappa" },
            "l1": { "block": "tau" },
            "l2": { "block": "tau" },
        },
        "links": [
            { "from": "u1", "to": "l1", "carries": format!("{long}_one") },
            { "from": "u1", "to": "l2", "carries": format!("{long}_two") },
        ],
    });
    graph::read(&class, "d/x.yaml", &doc)
}

fn titles(s: &Scene) -> Vec<String> {
    s.rows.iter().map(|b| b.title.clone()).collect()
}

/// A band's title without ` (k/m)`, and the `(k, m)` of a row of a band that wrapped.
fn split(title: &str) -> (String, Option<(usize, usize)>) {
    if let Some(i) = title.rfind(" (")
        && let Some(inner) = title[i + 2..].strip_suffix(')')
        && let Some((k, m)) = inner.split_once('/')
        && let (Ok(k), Ok(m)) = (k.parse(), m.parse())
    {
        return (title[..i].to_string(), Some((k, m)));
    }
    (title.to_string(), None)
}

/// A band's word: its title without ` (k/m)` and without a leading number.
fn word(title: &str) -> String {
    let (t, _) = split(title);
    match t.split_once(' ') {
        Some((n, rest)) if n.chars().all(|c| c.is_ascii_digit()) => rest.to_string(),
        _ => t,
    }
}

/// The titles of `plain` moved by `order`, as the unit's documents state it.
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

/// The top-level boxes whose top lies in `row`.
fn ids_in(s: &Scene, row: &Band) -> BTreeSet<String> {
    s.boxes
        .iter()
        .filter(|b| b.parent.is_none() && b.y >= row.y && b.y < row.y + row.h)
        .map(|b| b.id.clone())
        .collect()
}

/// The bands of a scene, top to bottom: each band's title without ` (k/m)` and the parts of all
/// its rows. Asserts that the rows of a band follow one another and are numbered `1/m` to `m/m`.
fn bands(s: &Scene) -> Vec<(String, BTreeSet<String>)> {
    let mut out: Vec<(String, BTreeSet<String>)> = Vec::new();
    let mut rows: Vec<(usize, usize)> = Vec::new();
    for row in &s.rows {
        let (title, km) = split(&row.title);
        let next = out.last().is_none_or(|(t, _)| *t != title);
        if next {
            assert!(
                out.iter().all(|(t, _)| *t != title),
                "the rows of {title} follow one another: {:?}",
                titles(s)
            );
            out.push((title.clone(), BTreeSet::new()));
            rows.clear();
        }
        rows.extend(km);
        if let Some((k, m)) = km {
            assert_eq!(k, rows.len(), "{}: row {k} of {m}", row.title);
        }
        out.last_mut().unwrap().1.extend(ids_in(s, row));
    }
    out
}

/// Every row of boxes of `s` of more than one box lies within `bound`. The rows of labels are
/// not checked here: a link that crosses two rows draws its label in the label row nearest its
/// middle, which the cut does not count (D290), with or without `order`.
fn assert_fits(s: &Scene, bound: f64, what: &str) {
    for row in &s.rows {
        let ids = ids_in(s, row);
        if ids.len() < 2 {
            continue;
        }
        for b in s.boxes.iter().filter(|b| ids.contains(&b.id)) {
            assert!(
                b.x >= 0.0 && b.x + b.w <= bound,
                "{what}: box {} of {} past {bound}",
                b.id,
                row.title
            );
        }
    }
}

/// With `wrap_width` the band `lower` is cut because of the labels of the links from the band
/// above it. `order: [lower]` draws it first, so it is cut with no band above it: its split into
/// `(k/m)` rows may differ from the split without `order` (D344). What stays: the same bands in
/// the order the list gives, each holding the same parts, every row of boxes within the bound,
/// the same boxes of the same widths and the same edges.
#[test]
fn band_order_with_wrap_width_moves_whole_bands_and_cuts_each_against_the_band_above() {
    let g = graph();
    let bound = 700.0;
    let width = ", wrap_width: 700";
    let plain = layout(&g, &spec(width), &style(), &[]);
    assert_eq!(
        titles(&plain),
        ["3 upper", "1 lower (1/2)", "1 lower (2/2)"],
        "the scenario: without order the band lower wraps under the labels from upper"
    );
    let s = layout(
        &g,
        &spec(&format!("{width}, order: [lower]")),
        &style(),
        &[],
    );
    let want: Vec<(String, BTreeSet<String>)> = {
        let mut b = bands(&plain);
        b.sort_by_key(|(t, _)| usize::from(word(t) != "lower"));
        b
    };
    assert_eq!(
        bands(&s),
        want,
        "with order the bands are those without it, moved by the list, each with its parts"
    );
    assert_fits(&plain, bound, "without order");
    assert_fits(&s, bound, "with order");
    let boxes = |s: &Scene| -> BTreeMap<String, f64> {
        s.boxes.iter().map(|b| (b.id.clone(), b.w)).collect()
    };
    assert_eq!(
        boxes(&s),
        boxes(&plain),
        "the same boxes of the same widths"
    );
    let edges = |s: &Scene| -> BTreeSet<String> { s.edges.iter().map(|e| e.id.clone()).collect() };
    assert_eq!(edges(&s), edges(&plain), "the same edges");
}

/// Without `wrap_width` the cut of a band reads no band above it: the titles with `order` are
/// those without it, moved by the list, on the same graph.
#[test]
fn band_order_without_wrap_width_moves_the_titles_by_the_list() {
    let g = graph();
    for keys in ["", ", wrap: 2"] {
        let plain = layout(&g, &spec(keys), &style(), &[]);
        let s = layout(&g, &spec(&format!("{keys}, order: [lower]")), &style(), &[]);
        assert_eq!(
            titles(&s),
            moved(&titles(&plain), &["lower"]),
            "{keys:?}: with order the bands are those without it, moved by the list"
        );
    }
}
