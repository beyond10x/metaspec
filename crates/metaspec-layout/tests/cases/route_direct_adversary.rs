//! Adversary cases of story:rows-route-direct (D360 to D365), on hand-written graphs of invented
//! words: what a direct scene shows once drawn, read from the scene and the SVG that svg.rs
//! writes for it.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest;
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Edge, Rect, Scene};
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout, svg, views_of};
use serde_json::json;
use std::collections::BTreeMap;

const CLASS: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per }, views: [";

fn class_of(views: &str) -> manifest::DocumentClass {
    let text = format!("{CLASS}{views}] }}\n");
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{views}: {e:?}"));
    m.documents[0].clone()
}

fn spec_of(keys: &str) -> ViewSpec {
    let class = class_of(&format!("{{ id: v, title: V, layout: rows{keys} }}"));
    ViewSpec::from(&class.views[0])
}

fn graph_of(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let class = class_of("{ id: v, title: V, layout: rows }");
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&class, "d/x.yaml", &doc)
}

/// Three layers: `kappa` 3 `crest`, `sigma` 2 `ridge`, `tau` 1 `floor`.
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
            (String::from("kappa"), layer(3, "crest")),
            (String::from("sigma"), layer(2, "ridge")),
            (String::from("tau"), layer(1, "floor")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

fn finding(subject: &str) -> Finding {
    Finding {
        rule: String::from("sample.rule"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("a finding"),
        not_run: false,
        outcome: None,
        fields: BTreeMap::new(),
    }
}

fn overlaps(a: &Rect, x: f64, y: f64, w: f64, h: f64) -> bool {
    a.x < x + w && a.x + a.w > x && a.y < y + h && a.y + a.h > y
}

/// P3, D363 and D364: an edge with a finding keeps a pill at the middle of its curve and the
/// edges are drawn before the boxes. A link over one row has its middle in that row, so a box of
/// that row under the curve is drawn over the pill: the label is hidden and the mark, drawn on
/// top, sits on a box that is not its subject. A consumer's render with `route: direct` shows it
/// on five of its documents.
#[test]
fn route_direct_pill_of_a_marked_edge_is_not_under_a_box() {
    let g = graph_of(
        json!({
            "k0": { "block": "kappa" },
            "s0": { "block": "sigma" },
            "t0": { "block": "tau" },
        }),
        json!([
            { "from": "k0", "to": "s0", "carries": "aa" },
            { "from": "s0", "to": "t0", "carries": "bb" },
            { "from": "k0", "to": "t0", "carries": "cc" },
        ]),
    );
    let marked = g.links[2].id.clone();
    let s = layout(
        &g,
        &spec_of(", route: direct"),
        &style(),
        &[finding(&format!("link:{marked}"))],
    );
    let e: &Edge = s
        .edges
        .iter()
        .find(|e| e.id == marked)
        .expect("marked edge");
    assert_eq!(e.findings, vec![1]);
    let text = svg::svg(&s, "v");
    let pill = text
        .find("<rect class=\"pill\"")
        .expect("the pill is drawn");
    let boxes = text.find("<g class=\"boxes\">").expect("boxes");
    // D366: the pill and its mark are drawn over the boxes, in the layer of the marks.
    let marks = text.find("<g class=\"marks\">").expect("marks");
    assert!(
        pill > boxes && pill > marks,
        "direct: the pill is drawn over the boxes, with the marks"
    );
    let under: Vec<&str> = s
        .boxes
        .iter()
        .filter(|b| b.id != e.from && b.id != e.to)
        .filter(|b| overlaps(&e.label_at, b.x, b.y, b.w, b.h))
        .map(|b| b.id.as_str())
        .collect();
    let mark = s.marks.iter().find(|m| m.finding == 1).expect("its mark");
    assert!(
        under.is_empty(),
        "the pill of {marked} at {:?} is drawn under the boxes {under:?}, which hide it; its mark at ({}, {}) sits on them",
        e.label_at,
        mark.x,
        mark.y
    );
}

/// The stroke width an edge's path gets: its inline `stroke-width`, else the CSS of the scene
/// (`.edge.marked>path` for a marked edge, `.edge>path` otherwise).
fn drawn_stroke(text: &str, e: &Edge) -> f64 {
    let id = metaspec_layout::text::esc(&e.id);
    let part = text
        .split("<g class=\"edge")
        .find(|p| p.contains(&format!("data-id=\"{id}\"")))
        .expect("the edge in the SVG");
    let path = part.split("<path ").nth(1).unwrap_or_default();
    let path = path.split("/>").next().unwrap_or_default();
    if let Some(v) = path
        .split("stroke-width:")
        .nth(1)
        .and_then(|r| r.split(['"', ';']).next())
        .and_then(|v| v.parse::<f64>().ok())
    {
        return v;
    }
    let rule = if e.findings.is_empty() {
        "svg.scene .edge>path{"
    } else {
        "svg.scene .edge.marked>path{"
    };
    svg::CSS
        .split(rule)
        .nth(1)
        .and_then(|r| r.split("stroke-width:").nth(1))
        .and_then(|r| r.split([';', '}']).next())
        .and_then(|v| v.parse::<f64>().ok())
        .expect("the CSS rule")
}

/// P4: line width by count. A marked edge draws its line 2.4 px by the CSS; the inline width of
/// a direct edge of 2 links (2.2) replaces it, so a marked edge of 2 links is drawn thinner than
/// a marked edge of 1 link. A consumer's render with `route: direct` shows it on a rolled edge.
#[test]
fn route_direct_marked_edge_of_two_links_is_not_thinner_than_of_one() {
    let g = graph_of(
        json!({
            "r": { "block": "sigma" },
            "a": { "block": "tau", "in": "r" },
            "b": { "block": "tau", "in": "r" },
            "f": { "block": "tau" },
            "h": { "block": "kappa" },
        }),
        json!([
            { "from": "a", "to": "f", "carries": "pipe" },
            { "from": "b", "to": "f", "carries": "pipe" },
            { "from": "h", "to": "f", "carries": "hose" },
        ]),
    );
    let findings = [
        finding(&format!("link:{}", g.links[0].id)),
        finding(&format!("link:{}", g.links[2].id)),
    ];
    let views = views_of(
        &class_of("{ id: v, title: V, layout: rows, collapse: [r], route: direct }"),
        &g,
    );
    let s = layout(
        &g,
        views.iter().find(|v| v.id == "v").expect("v"),
        &style(),
        &findings,
    );
    let text = svg::svg(&s, "v");
    let of = |w: usize| {
        s.edges
            .iter()
            .find(|e| e.weight == Some(w) && !e.findings.is_empty())
            .unwrap_or_else(|| panic!("a marked edge of weight {w}: {:?}", s.edges))
    };
    let (two, one) = (of(2), of(1));
    let (w2, w1) = (drawn_stroke(&text, two), drawn_stroke(&text, one));
    assert!(
        w2 >= w1,
        "marked edge {} of 2 links is drawn {w2} px, marked edge {} of 1 link {w1} px",
        two.id,
        one.id
    );
}

/// A cubic from `a` to `b` with control points `c1`, `c2`, sampled.
fn cubic(a: [f64; 2], c1: [f64; 2], c2: [f64; 2], b: [f64; 2]) -> Vec<[f64; 2]> {
    (0..=23)
        .map(|k| {
            let t = f64::from(k) / 23.0;
            let u = 1.0 - t;
            let f = |i: usize| {
                u * u * u * a[i]
                    + 3.0 * u * u * t * c1[i]
                    + 3.0 * u * t * t * c2[i]
                    + t * t * t * b[i]
            };
            [f(0), f(1)]
        })
        .collect()
}

/// The line svg.rs draws for an edge of a rows scene, sampled: a direct edge whose two points lie
/// in one row is an arc with its control points `rows::ARC` above its ends; any other pair of
/// points is a vertical line or a cubic with its control points at the middle height.
fn drawn_line(e: &Edge) -> Vec<[f64; 2]> {
    let p = &e.points;
    // D368: an arc has the height of its control points in `bend`, over the row or under it.
    if let (Some(y), 2) = (e.bend, p.len()) {
        return cubic(p[0], [p[0][0], y], [p[1][0], y], p[1]);
    }
    if e.weight.is_some() && p.len() == 2 && (p[0][1] - p[1][1]).abs() < 0.05 {
        let y = p[0][1] - metaspec_layout::rows::ARC;
        return cubic(p[0], [p[0][0], y], [p[1][0], y], p[1]);
    }
    let mut out = vec![p[0]];
    for w in p.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (a[0] - b[0]).abs() < 0.05 {
            out.push(b);
        } else {
            let my = (a[1] + b[1]) / 2.0;
            out.extend(cubic(a, [a[0], my], [b[0], my], b).into_iter().skip(1));
        }
    }
    out
}

/// Pairs of edges whose drawn lines cross properly.
fn drawn_crossings(s: &Scene) -> Vec<(String, String)> {
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let v = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if v > 1e-9 {
            1
        } else if v < -1e-9 {
            -1
        } else {
            0
        }
    };
    let lines: Vec<Vec<[f64; 2]>> = s.edges.iter().map(drawn_line).collect();
    let mut out = Vec::new();
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            let crossed = lines[i].windows(2).any(|x| {
                lines[j].windows(2).any(|y| {
                    orient(x[0], x[1], y[0]) * orient(x[0], x[1], y[1]) < 0
                        && orient(y[0], y[1], x[0]) * orient(y[0], y[1], x[1]) < 0
                })
            });
            if crossed {
                out.push((s.edges[i].id.clone(), s.edges[j].id.clone()));
            }
        }
    }
    out
}

/// D361 and D362: a link inside one row is an arc above it, and it gives the sweeps nothing (no
/// point of no width, no neighbour), so a box between its ends stays there and every edge into
/// that box from above crosses the arc. Counted on the points (the unit's tests and the row
/// route:groups-crossings), the arc lies flat on the box tops and crosses nothing. Three boxes in
/// a row, each with a link from a box above, and a link between two of them, draw without a
/// crossing (the rows in the orders ka kb k0 and s0 s2 s1).
#[test]
fn route_direct_draws_an_uncrossable_graph_with_a_link_inside_a_row_without_a_crossing() {
    let g = graph_of(
        json!({
            "s0": { "block": "sigma" }, "s1": { "block": "sigma" }, "s2": { "block": "sigma" },
            "ka": { "block": "kappa" }, "k0": { "block": "kappa" }, "kb": { "block": "kappa" },
        }),
        json!([
            { "from": "ka", "to": "s0", "carries": "aa" },
            { "from": "k0", "to": "s1", "carries": "bb" },
            { "from": "kb", "to": "s2", "carries": "cc" },
            { "from": "s0", "to": "s2", "carries": "dd" },
        ]),
    );
    let s = layout(&g, &spec_of(", route: direct"), &style(), &[]);
    let boxes: Vec<(&str, f64)> = s.boxes.iter().map(|b| (b.id.as_str(), b.x)).collect();
    assert_eq!(
        drawn_crossings(&s),
        Vec::<(String, String)>::new(),
        "boxes {boxes:?}, edges {:?}",
        s.edges
            .iter()
            .map(|e| (&e.id, &e.points))
            .collect::<Vec<_>>()
    );
}
