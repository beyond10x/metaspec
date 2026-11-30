//! Direct routes (story:rows-route-direct, D360 to D369): a `rows` view with `route: direct`
//! draws each link as one curve of two points, from a port on the lower side of the upper box to
//! a port on the upper side of the lower box (a link inside one row an arc over or under it),
//! with no label and no gap in any row, so a row is as wide as its boxes. No pill unless the edge
//! has a finding; the line is wider by the links it stands for (`weight`); the edges are drawn
//! before the boxes. Without `route` (or with `route: layered`) the scene is as before. On
//! hand-written graphs of invented words and on the rows views of both fixture packs.

use super::common::{drawn, golden, schema_errors};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Layout, Route};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Edge, Rect, Scene, SceneBox};
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout, svg, views_of};
use serde_json::json;
use std::collections::BTreeMap;

const CLASS: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per }, views: [";

fn class_of(views: &str) -> manifest::DocumentClass {
    let text = format!("{CLASS}{views}] }}\n");
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{views}: {e:?}"));
    m.documents[0].clone()
}

/// The view `v` of layout `layout_` with the keys `keys` (`, key: value` each).
fn spec_of(layout_: &str, keys: &str) -> ViewSpec {
    let class = class_of(&format!("{{ id: v, title: V, layout: {layout_}{keys} }}"));
    ViewSpec::from(&class.views[0])
}

fn graph_of(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let class = class_of("{ id: v, title: V, layout: rows }");
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&class, "d/x.yaml", &doc)
}

/// Four layers: `kappa` 4 `crest`, `sigma` 3 `ridge`, `tau` 2 `slope`, `omega` 1 `floor`.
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
            (String::from("kappa"), layer(4, "crest")),
            (String::from("sigma"), layer(3, "ridge")),
            (String::from("tau"), layer(2, "slope")),
            (String::from("omega"), layer(1, "floor")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

/// Five parts in each of four layers, links that skip layers and cross, two links inside one
/// row, one upward and one to itself, each with a name of its own length.
fn tangled() -> Graph {
    let mut parts = serde_json::Map::new();
    for (prefix, block) in [("k", "kappa"), ("s", "sigma"), ("t", "tau"), ("o", "omega")] {
        for n in 0..5 {
            parts.insert(format!("{prefix}{n}"), json!({ "block": block }));
        }
    }
    let mut links = Vec::new();
    let pairs = [
        ("k0", "o4"),
        ("k1", "s3"),
        ("k2", "t0"),
        ("k3", "o1"),
        ("k4", "s0"),
        ("k0", "t4"),
        ("s0", "o2"),
        ("s1", "t3"),
        ("s2", "o0"),
        ("s3", "t1"),
        ("s4", "o3"),
        ("t0", "o4"),
        ("t2", "o0"),
        ("t4", "o1"),
        ("k1", "o2"),
        ("s4", "t2"),
        ("k2", "k4"),
        ("t1", "t3"),
        ("o3", "k3"),
        ("s2", "s2"),
    ];
    for (k, (from, to)) in pairs.iter().enumerate() {
        links.push(
            json!({ "from": from, "to": to, "carries": format!("wire_{}", "x".repeat(k % 7)) }),
        );
    }
    graph_of(serde_json::Value::Object(parts), json!(links))
}

fn draw(g: &Graph, view: &ViewSpec, findings: &[Finding]) -> Scene {
    layout(g, view, &style(), findings)
}

fn with_route(view: &ViewSpec, route: Route) -> ViewSpec {
    ViewSpec {
        route,
        ..view.clone()
    }
}

fn edge_ids(s: &Scene) -> Vec<&str> {
    s.edges.iter().map(|e| e.id.as_str()).collect()
}

fn box_of<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    s.boxes
        .iter()
        .find(|b| b.id == id)
        .map(|b| match &b.parent {
            // A part drawn inside its host: the edge ends on the host.
            Some(host) => box_of(s, host),
            None => b,
        })
        .unwrap_or_else(|| panic!("a box {id}"))
}

/// The widest row by its boxes alone: per band, the boxes drawn in it (no box inside another),
/// their widths, the 32 px between two and the 16 px margins.
fn boxes_width(s: &Scene) -> f64 {
    s.rows
        .iter()
        .map(|band| {
            let ws: Vec<f64> = s
                .boxes
                .iter()
                .filter(|b| b.parent.is_none() && b.y >= band.y && b.y < band.y + band.h)
                .map(|b| b.w)
                .collect();
            if ws.is_empty() {
                0.0
            } else {
                32.0 + ws.iter().sum::<f64>() + 32.0 * (ws.len() - 1) as f64
            }
        })
        .fold(0.0, f64::max)
}

/// The width a scene has whatever its boxes: its two margins, and each band's title (11 px
/// bold, with the margins and 8 px).
fn least_width(s: &Scene) -> f64 {
    s.rows
        .iter()
        .map(|b| metaspec_layout::text::width(&b.title, 11.0, true) + 40.0)
        .fold(32.0, f64::max)
}

/// `id` as the SVG writes it in an attribute.
fn attr(id: &str) -> String {
    metaspec_layout::text::esc(id)
}

/// The SVG of each edge, from its `<g class="edge` to its `</g>`, by its id as written: in the
/// layer of the edges, before the marks (where a direct edge with a finding has its pill).
fn edge_svgs(svg: &str) -> Vec<(String, String)> {
    let svg = svg.split("<g class=\"marks\">").next().unwrap_or_default();
    svg.split("<g class=\"edge")
        .skip(1)
        .filter(|p| !p.starts_with("s\""))
        .map(|p| {
            let id = p
                .split("data-id=\"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .unwrap_or_default()
                .to_string();
            (id, p.split("</g>").next().unwrap_or_default().to_string())
        })
        .collect()
}

/// A cubic from `a` to `b` with control points `c1`, `c2`, sampled at 23 steps.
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

/// The line svg.rs draws for an edge of a rows scene, sampled: an edge with a `bend` is a cubic
/// with both control points at that height; any other pair of points a vertical line or a cubic
/// with its control points at the middle height.
fn drawn_line(e: &Edge) -> Vec<[f64; 2]> {
    let p = &e.points;
    if let (Some(y), 2) = (e.bend, p.len()) {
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

/// The crossings of a scene counted on its lines as drawn, arcs included (D368): pairs of edges
/// whose drawn lines cross properly.
fn crossings(s: &Scene) -> usize {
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
    let mut n = 0;
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            let crossed = lines[i].windows(2).any(|x| {
                lines[j].windows(2).any(|y| {
                    orient(x[0], x[1], y[0]) * orient(x[0], x[1], y[1]) < 0
                        && orient(y[0], y[1], x[0]) * orient(y[0], y[1], x[1]) < 0
                })
            });
            if crossed {
                n += 1;
            }
        }
    }
    n
}

/// The text of each band's title as svg.rs writes it: 11 px bold from x 12, its baseline 16 px
/// below the top of the band; from its cap height to its descenders.
fn title_rects(s: &Scene) -> Vec<Rect> {
    s.rows
        .iter()
        .map(|b| Rect {
            x: 12.0,
            y: b.y + 16.0 - 9.0,
            w: metaspec_layout::text::width(&b.title, 11.0, true),
            h: 12.0,
        })
        .collect()
}

fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

/// Whether a sampled line has a point in `r`, or a segment across it.
fn meets(line: &[[f64; 2]], r: &Rect) -> bool {
    let inside = |p: [f64; 2]| p[0] >= r.x && p[0] <= r.x + r.w && p[1] >= r.y && p[1] <= r.y + r.h;
    line.windows(2).any(|s| {
        (0..=8).any(|k| {
            let t = f64::from(k) / 8.0;
            inside([
                s[0][0] + t * (s[1][0] - s[0][0]),
                s[0][1] + t * (s[1][1] - s[0][1]),
            ])
        })
    })
}

/// The edge's end on the box `b`: on its lower side, its upper side, or neither.
fn side(p: [f64; 2], b: &SceneBox) -> &'static str {
    let inside = p[0] >= b.x - 0.05 && p[0] <= b.x + b.w + 0.05;
    if inside && (p[1] - (b.y + b.h)).abs() < 0.06 {
        "lower"
    } else if inside && (p[1] - b.y).abs() < 0.06 {
        "upper"
    } else {
        "neither"
    }
}

/// The checks of a direct scene against the same view without the key, `plain`.
fn assert_direct(direct: &Scene, plain: &Scene, what: &str) {
    assert_eq!(edge_ids(direct), edge_ids(plain), "{what}: the same edges");
    let titles = |s: &Scene| s.rows.iter().map(|b| b.title.clone()).collect::<Vec<_>>();
    assert_eq!(titles(direct), titles(plain), "{what}: the same rows");
    for e in &direct.edges {
        assert_eq!(
            e.points.len(),
            2,
            "{what}: {} is one curve of two points",
            e.id
        );
        assert!(e.weight.is_some(), "{what}: {} has a weight", e.id);
        let (from, to) = (box_of(direct, &e.from), box_of(direct, &e.to));
        let (a, b) = (e.points[0], e.points[1]);
        if (from.y - to.y).abs() < 0.05 {
            let bend = e
                .bend
                .unwrap_or_else(|| panic!("{what}: {} inside one row bends", e.id));
            // Over the row from the upper sides, or under it from the lower sides (D368).
            let want = if bend < a[1] {
                (("upper", "upper"), a[1].min(b[1]) - 32.0)
            } else {
                (("lower", "lower"), a[1].max(b[1]) + 32.0)
            };
            assert_eq!(
                (side(a, from), side(b, to)),
                want.0,
                "{what}: {} inside one row bends at {bend}",
                e.id
            );
            assert_eq!(bend, want.1, "{what}: {} bends 32 px off its ends", e.id);
        } else if from.y < to.y {
            assert_eq!(
                (side(a, from), side(b, to)),
                ("lower", "upper"),
                "{what}: {} down",
                e.id
            );
        } else {
            assert_eq!(
                (side(a, from), side(b, to)),
                ("upper", "lower"),
                "{what}: {} up",
                e.id
            );
        }
    }
    for e in &plain.edges {
        assert_eq!(e.weight, None, "{what}: a layered edge has no weight");
        assert_eq!(e.bend, None, "{what}: a layered edge has no bend");
    }
    // D366 and D369: no arc meets a band's title, and the pill of an edge with a finding
    // overlaps no box but its ends and no band's title.
    let titles = title_rects(direct);
    for e in &direct.edges {
        if e.bend.is_some() {
            let line = drawn_line(e);
            for t in &titles {
                assert!(
                    !meets(&line, t),
                    "{what}: the arc {} meets the title {t:?}",
                    e.id
                );
            }
        }
        if e.findings.is_empty() {
            continue;
        }
        let ends = [&box_of(direct, &e.from).id, &box_of(direct, &e.to).id];
        for b in direct
            .boxes
            .iter()
            .filter(|b| b.parent.is_none() && !ends.contains(&&b.id))
        {
            let r = Rect {
                x: b.x,
                y: b.y,
                w: b.w,
                h: b.h,
            };
            assert!(
                !overlaps(&e.label_at, &r),
                "{what}: the pill of {} at {:?} is over the box {}",
                e.id,
                e.label_at,
                b.id
            );
        }
        for t in &titles {
            assert!(
                !overlaps(&e.label_at, t),
                "{what}: the pill of {} at {:?} covers the title {t:?}",
                e.id,
                e.label_at
            );
        }
    }
    let bound = boxes_width(plain).max(least_width(plain));
    assert!(
        direct.width <= bound.ceil(),
        "{what}: width {} within the widest row by its boxes, {bound}",
        direct.width
    );
    assert!(
        direct.height <= plain.height,
        "{what}: height {} within {}",
        direct.height,
        plain.height
    );
    // No bound on the crossings here: rows as wide as their boxes leave a chord no room to go
    // around, and a scene whose rows are full (the tangled graph: 9 against 3 layered, counted
    // as drawn) may cross more than its layered drawing (D362). The consumer's overview is held
    // to its layered count by the acceptance row route:groups-crossings.
}

#[test]
fn route_direct_draws_each_link_as_one_curve_and_rows_as_wide_as_their_boxes() {
    let g = tangled();
    let view = spec_of("rows", "");
    assert_eq!(view.route, Route::Layered, "layered by default");
    let plain = draw(&g, &view, &[]);
    let direct = draw(&g, &spec_of("rows", ", route: direct"), &[]);
    assert_eq!(edge_ids(&plain).len(), 20);
    assert_direct(&direct, &plain, "tangled");
    // `route: layered` is the default, byte for byte.
    let layered = draw(&g, &spec_of("rows", ", route: layered"), &[]);
    assert_eq!(
        serde_json::to_string(&layered).unwrap(),
        serde_json::to_string(&plain).unwrap()
    );
    assert_eq!(svg::svg(&layered, "v"), svg::svg(&plain, "v"));
    assert!(
        !serde_json::to_string(&plain)
            .unwrap()
            .contains("\"weight\""),
        "a layered scene writes no weight"
    );
}

/// A graph that can be drawn without a crossing is drawn direct without one: links over one row
/// and over two, named so that the order the links first name the parts crosses them.
#[test]
fn route_direct_draws_an_uncrossable_graph_without_a_crossing() {
    let g = graph_of(
        json!({
            "k0": { "block": "kappa" }, "k1": { "block": "kappa" }, "k2": { "block": "kappa" },
            "s0": { "block": "sigma" }, "s1": { "block": "sigma" }, "s2": { "block": "sigma" },
            "o0": { "block": "omega" }, "o1": { "block": "omega" }, "o2": { "block": "omega" },
        }),
        json!([
            { "from": "k0", "to": "o2", "carries": "a" },
            { "from": "k1", "to": "s1", "carries": "b" },
            { "from": "k2", "to": "s0", "carries": "c" },
            { "from": "s1", "to": "o1", "carries": "d" },
            { "from": "s0", "to": "o0", "carries": "e" },
            { "from": "k2", "to": "o0", "carries": "f" },
            { "from": "s2", "to": "o2", "carries": "g" },
        ]),
    );
    let direct = draw(&g, &spec_of("rows", ", route: direct"), &[]);
    assert_eq!(direct.edges.len(), 7);
    assert_eq!(
        crossings(&direct),
        0,
        "{:?}",
        direct
            .edges
            .iter()
            .map(|e| (&e.id, &e.points))
            .collect::<Vec<_>>()
    );
}

#[test]
fn route_direct_wrap_width_is_exact() {
    let g = tangled();
    for bound in [300_u32, 420, 640] {
        let keys = format!(", wrap_width: {bound}");
        let plain = draw(&g, &spec_of("rows", &keys), &[]);
        let direct = draw(&g, &spec_of("rows", &format!("{keys}, route: direct")), &[]);
        assert!(
            direct.width <= f64::from(bound),
            "{bound}: width {}",
            direct.width
        );
        assert!(
            boxes_width(&direct) <= f64::from(bound),
            "{bound}: every row's boxes fit"
        );
        let titles = |s: &Scene| s.rows.iter().map(|b| b.title.clone()).collect::<Vec<_>>();
        assert!(
            titles(&direct).len() <= titles(&plain).len(),
            "{bound}: no label row cuts a row: {:?} against {:?}",
            titles(&direct),
            titles(&plain)
        );
    }
}

/// A region `r` of four parts, each with a link to `f` of one name, one more of another name, a
/// part above and one below.
fn rolled() -> Graph {
    graph_of(
        json!({
            "r": { "block": "sigma" },
            "a": { "block": "tau", "in": "r" },
            "b": { "block": "tau", "in": "r" },
            "c": { "block": "tau", "in": "r" },
            "d": { "block": "tau", "in": "r" },
            "f": { "block": "omega" },
            "h": { "block": "kappa" },
        }),
        json!([
            { "from": "a", "to": "f", "carries": "pipe" },
            { "from": "b", "to": "f", "carries": "pipe" },
            { "from": "c", "to": "f", "carries": "pipe" },
            { "from": "d", "to": "f", "carries": "pipe" },
            { "from": "a", "to": "f", "carries": "hose" },
            { "from": "h", "to": "f", "carries": "hose" },
        ]),
    )
}

/// The stroke width of each edge of an SVG, by its id as written: the `stroke-width` of its
/// path's style, else 1.4, the CSS of a scene.
fn strokes(svg: &str) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for (id, part) in edge_svgs(svg) {
        let path = part.split("<path ").nth(1).unwrap_or_default();
        let path = path.split("/>").next().unwrap_or_default();
        let w = path
            .split("stroke-width:")
            .nth(1)
            .and_then(|r| r.split(['"', ';']).next())
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(1.4);
        out.insert(id, w);
    }
    out
}

#[test]
fn route_direct_weight_is_the_count_and_widens_the_line() {
    let g = rolled();
    let keys = ", collapse: [r]";
    let views = views_of(
        &class_of(&format!(
            "{{ id: v, title: V, layout: rows{keys}, route: direct }}"
        )),
        &g,
    );
    let direct_view = views.iter().find(|v| v.id == "v").expect("v");
    assert_eq!(direct_view.route, Route::Direct);
    let region = views
        .iter()
        .find(|v| v.id == "v/r")
        .expect("the region's view");
    assert_eq!(
        region.route,
        Route::Direct,
        "the views made of a view share it"
    );
    let plain = draw(&g, &with_route(direct_view, Route::Layered), &[]);
    let direct = draw(&g, direct_view, &[]);
    assert_eq!(edge_ids(&direct), edge_ids(&plain));
    let counts: BTreeMap<&str, Option<usize>> = plain
        .edges
        .iter()
        .map(|e| (e.id.as_str(), e.count))
        .collect();
    for e in &direct.edges {
        assert_eq!(
            e.weight,
            Some(counts[e.id.as_str()].unwrap_or(1)),
            "{}: the weight is the count without the key",
            e.id
        );
    }
    let heavy: &Edge = direct
        .edges
        .iter()
        .find(|e| e.weight == Some(4))
        .expect("an edge of weight 4");
    let light: &Edge = direct
        .edges
        .iter()
        .find(|e| e.weight == Some(1))
        .expect("an edge of weight 1");
    let drawn = strokes(&svg::svg(&direct, "v"));
    assert!(
        drawn[&attr(&heavy.id)] > drawn[&attr(&light.id)],
        "the weight-4 line {} is wider than the weight-1 line {}",
        drawn[&attr(&heavy.id)],
        drawn[&attr(&light.id)]
    );
    assert_eq!(drawn[&attr(&light.id)], 1.4, "one link keeps 1.4 px");
    assert_eq!(drawn[&attr(&heavy.id)], 3.0, "1.4 + 0.8 * log2(4)");
    let plain_drawn = strokes(&svg::svg(&plain, "v"));
    assert!(
        plain_drawn.values().all(|&w| w == 1.4),
        "a layered scene draws every line alike: {plain_drawn:?}"
    );
    // D367: with a finding on every link, a marked line is max(2.4, its weight's width): the
    // CSS draws 2.4 px where no style says more.
    let findings: Vec<Finding> = g
        .links
        .iter()
        .map(|l| finding(&format!("link:{}", l.id)))
        .collect();
    let marked = draw(&g, direct_view, &findings);
    let drawn = strokes(&svg::svg(&marked, "v"));
    for e in &marked.edges {
        assert!(!e.findings.is_empty(), "{}: marked", e.id);
        let w = e.weight.expect("a weight");
        // strokes() reads 1.4 where the path has no style: the CSS of a marked edge is 2.4.
        let styled = drawn[&attr(&e.id)];
        let got = if styled == 1.4 { 2.4 } else { styled };
        let want = svg::stroke_width(w).max(2.4);
        assert_eq!(got, want, "{} of weight {w}", e.id);
    }
    assert!(
        marked.edges.iter().any(|e| e.weight == Some(4)),
        "a marked edge of weight 4, drawn 3 px"
    );
}

#[test]
fn route_direct_stroke_is_capped() {
    // 1.4 + 0.8 * log2(n), at most 6 px.
    let mut parts = serde_json::Map::new();
    parts.insert(String::from("r"), json!({ "block": "sigma" }));
    parts.insert(String::from("f"), json!({ "block": "omega" }));
    let mut links = Vec::new();
    for k in 0..300 {
        parts.insert(format!("m{k}"), json!({ "block": "tau", "in": "r" }));
        links.push(json!({ "from": format!("m{k}"), "to": "f", "carries": "pipe" }));
    }
    let g = graph_of(serde_json::Value::Object(parts), json!(links));
    let views = views_of(
        &class_of("{ id: v, title: V, layout: rows, collapse: [r], route: direct }"),
        &g,
    );
    let s = draw(&g, views.iter().find(|v| v.id == "v").expect("v"), &[]);
    let e = s
        .edges
        .iter()
        .find(|e| e.weight == Some(300))
        .expect("one edge of 300 links");
    assert_eq!(strokes(&svg::svg(&s, "v"))[&attr(&e.id)], 6.0);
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

#[test]
fn route_direct_draws_a_pill_only_for_an_edge_with_a_finding_and_edges_before_boxes() {
    let g = tangled();
    let marked = g.links[3].id.clone();
    let findings = [finding(&format!("link:{marked}"))];
    let plain = draw(&g, &spec_of("rows", ""), &findings);
    let direct = draw(&g, &spec_of("rows", ", route: direct"), &findings);
    let e = direct
        .edges
        .iter()
        .find(|e| e.id == marked)
        .expect("the marked edge");
    assert_eq!(e.findings, vec![1]);
    let mark = direct
        .marks
        .iter()
        .find(|m| m.finding == 1)
        .expect("its mark");
    assert!(
        mark.x >= e.label_at.x && mark.x <= e.label_at.x + e.label_at.w,
        "the mark sits in the edge's pill"
    );
    // The pill sits on the curve (D366): at its middle, or at the first of the points evenly
    // spaced from there where it is clear of the boxes (assert_direct checks that).
    let (a, b) = (e.points[0], e.points[1]);
    let my = (a[1] + b[1]) / 2.0;
    let at = |t: f64| {
        let u = 1.0 - t;
        if (a[0] - b[0]).abs() < 0.05 {
            return [a[0], u * a[1] + t * b[1]];
        }
        let f = |i: usize, c: [f64; 2], d: [f64; 2]| {
            u * u * u * a[i] + 3.0 * u * u * t * c[i] + 3.0 * u * t * t * d[i] + t * t * t * b[i]
        };
        let (c, d) = ([a[0], my], [b[0], my]);
        [f(0, c, d), f(1, c, d)]
    };
    let cx = e.label_at.x + e.label_at.w / 2.0;
    let cy = e.label_at.y + e.label_at.h / 2.0;
    assert!(
        (1..16).any(|k| {
            let p = at(f64::from(k) / 16.0);
            (p[0] - cx).abs() <= 0.15 && (p[1] - cy).abs() <= 0.15
        }),
        "the pill at ({cx}, {cy}) sits on the curve {:?}",
        e.points
    );
    assert_direct(&direct, &plain, "tangled with a finding");

    let text = svg::svg(&direct, "v");
    assert_eq!(
        text.matches("<rect class=\"pill\"").count(),
        1,
        "one pill, the marked edge's"
    );
    // The pill and its mark are drawn over the boxes, in the layer of the marks (D366); the
    // edge's line keeps no pill of its own.
    let marks_layer = &text[text.find("<g class=\"marks\">").expect("the marks")..];
    assert!(
        marks_layer.contains(&format!(
            "<g class=\"edge marked\" data-id=\"{}\"><title>{}</title><rect class=\"pill\"",
            attr(&marked),
            attr(&e.title)
        )),
        "the marked edge keeps its pill over the boxes"
    );
    let edges = edge_svgs(&text[..text.find("<g class=\"marks\">").unwrap()]);
    let pill_of = |id: &str| {
        edges
            .iter()
            .find(|(i, _)| *i == attr(id))
            .map(|(_, p)| p.contains("class=\"pill\""))
            .expect("the edge in the SVG")
    };
    for e in &direct.edges {
        assert!(!pill_of(&e.id), "{}: no pill under the boxes", e.id);
        assert!(
            text.contains(&format!("<title>{}</title>", attr(&e.title))),
            "{}: its label stays in its title",
            e.id
        );
    }
    assert!(text.contains("class=\"mark\""), "the mark is drawn");
    let at = |s: &str, what: &str| s.find(what).unwrap_or_else(|| panic!("{what}"));
    assert!(
        at(&text, "<g class=\"edges\">") < at(&text, "<g class=\"boxes\">"),
        "direct: edges behind the boxes"
    );
    assert!(
        text.contains("markerUnits=\"userSpaceOnUse\""),
        "direct: a heavy line keeps a small head"
    );
    let layered = svg::svg(&plain, "v");
    assert!(at(&layered, "<g class=\"boxes\">") < at(&layered, "<g class=\"edges\">"));
    assert!(!layered.contains("markerUnits"));
    assert_eq!(
        layered.matches("<rect class=\"pill\"").count(),
        plain.edges.len(),
        "layered: a pill per edge"
    );
}

/// D361 and D368: a link inside one row is an arc over the row, or under it where that crosses
/// fewer edges; its `bend` is the height of its control points, and svg.rs draws it there.
#[test]
fn route_direct_draws_a_link_inside_one_row_as_an_arc_over_or_under_it() {
    let g = tangled();
    let direct = draw(&g, &spec_of("rows", ", route: direct"), &[]);
    let text = svg::svg(&direct, "v");
    let mut level = 0;
    for e in &direct.edges {
        let (a, b) = (e.points[0], e.points[1]);
        let (from, to) = (box_of(&direct, &e.from), box_of(&direct, &e.to));
        if (from.y - to.y).abs() > 0.05 {
            assert_eq!(e.bend, None, "{}: between two rows", e.id);
            continue;
        }
        level += 1;
        let bend = e.bend.expect("an arc bends");
        let over = bend < a[1];
        let path = edge_svgs(&text)
            .into_iter()
            .find(|(i, _)| *i == attr(&e.id))
            .and_then(|(_, p)| {
                p.split(" d=\"")
                    .nth(1)
                    .and_then(|r| r.split('"').next())
                    .map(String::from)
            })
            .expect("its path");
        let ys: Vec<f64> = path
            .split(['M', 'C', 'L', ' '])
            .filter(|t| !t.is_empty())
            .filter_map(|t| t.parse::<f64>().ok())
            .skip(1)
            .step_by(2)
            .collect();
        assert!(path.contains('C'), "{}: a curve {path}", e.id);
        assert_eq!(
            ys.iter().filter(|&&y| y == bend).count(),
            2,
            "{}: both control points at its bend {bend}: {path}",
            e.id
        );
        let cy = e.label_at.y + e.label_at.h / 2.0;
        if over {
            assert!(cy < from.y, "{}: its pill sits over the row", e.id);
        } else {
            assert!(cy > a[1].min(b[1]), "{}: its pill sits under the row", e.id);
        }
    }
    assert_eq!(level, 3, "two links inside one row and one to itself");
}

/// D369: an arc stays clear of a band's title text, and the pill of a marked arc covers no
/// band's title. Three boxes in a row under a title wider than two of them, each linked to the
/// other two, so every order puts an arc's end under the title; a long title on the row below
/// too, and a link through it.
#[test]
fn route_direct_arcs_and_their_pills_stay_clear_of_the_band_titles() {
    let mut style = style();
    let long = |number: u32, name: &str| BlockStyle {
        colour: String::from("slate"),
        icon: None,
        group: metaspec_layout::layer_title(number, name),
        layer: Some((number, name.to_string())),
        family: None,
        family_rank: Some(number),
    };
    style.blocks.insert(
        String::from("sigma"),
        long(3, "ridge of a long and winding name above every box"),
    );
    style.blocks.insert(
        String::from("omega"),
        long(1, "floor of a long and winding name below every box"),
    );
    let g = graph_of(
        json!({
            "k0": { "block": "kappa" },
            "s0": { "block": "sigma" }, "s1": { "block": "sigma" }, "s2": { "block": "sigma" },
            "o0": { "block": "omega" }, "o1": { "block": "omega" },
        }),
        json!([
            { "from": "s0", "to": "s1", "carries": "aa" },
            { "from": "s1", "to": "s2", "carries": "bb" },
            { "from": "s0", "to": "s2", "carries": "cc" },
            { "from": "k0", "to": "s1", "carries": "dd" },
            { "from": "s2", "to": "o0", "carries": "ee" },
            { "from": "s0", "to": "o1", "carries": "ff" },
        ]),
    );
    let view = spec_of("rows", ", route: direct");
    for marked in [0, 1, 2] {
        let findings = [finding(&format!("link:{}", g.links[marked].id))];
        let plain = layout(&g, &spec_of("rows", ""), &style, &findings);
        let direct = layout(&g, &view, &style, &findings);
        let what = format!("a finding on {}", g.links[marked].id);
        let title = metaspec_layout::text::width(&direct.rows[1].title, 11.0, true);
        let under = ["s0", "s1", "s2"]
            .iter()
            .filter(|id| box_of(&direct, id).x < 12.0 + title)
            .count();
        assert!(
            under >= 2,
            "{what}: the title of the row ({title} px) is over {under} of its boxes"
        );
        // assert_direct holds every arc clear of the titles and every marked pill clear of the
        // titles and of the boxes but its ends.
        assert_direct(&direct, &plain, &what);
        let e = direct
            .edges
            .iter()
            .find(|e| e.id == g.links[marked].id)
            .expect("the marked edge");
        assert_eq!(e.findings, vec![1], "{what}");
        assert!(
            direct
                .edges
                .iter()
                .any(|e| e.bend.is_some_and(|b| b > e.points[0][1])),
            "{what}: an arc that would meet the title bends under the row"
        );
        let text = svg::svg(&direct, "v");
        let marks_layer = &text[text.find("<g class=\"marks\">").expect("the marks")..];
        assert!(
            marks_layer.contains("<rect class=\"pill\""),
            "{what}: its pill is drawn over the boxes"
        );
    }
}

#[test]
fn route_is_kept_by_rows_only() {
    for l in ["nested", "matrix", "lanes", "cards"] {
        let keys = if l == "cards" {
            ", route: direct, collapse: all, cards: { summary: s }"
        } else {
            ", route: direct"
        };
        assert_eq!(spec_of(l, keys).route, Route::Layered, "{l} drops route");
    }
    assert_eq!(spec_of("rows", ", route: direct").route, Route::Direct);
    let c = class_of(
        "{ id: v, title: V, layout: cards, collapse: all, route: direct, cards: { summary: s } }",
    );
    let g = rolled();
    for v in views_of(&c, &g) {
        assert_eq!(
            v.route,
            Route::Layered,
            "{}: a card's view takes no route",
            v.id
        );
        if v.layout == Layout::Rows {
            let s = layout(&g, &v, &style(), &[]);
            assert!(s.edges.iter().all(|e| e.weight.is_none()), "{}", v.id);
        }
    }
}

#[test]
fn route_direct_on_the_rows_views_of_both_fixture_packs() {
    let mut n = 0;
    for d in drawn() {
        for view in d.views.iter().filter(|v| v.layout == Layout::Rows) {
            let plain = layout(&d.graph, view, &d.style, &d.findings);
            let direct = layout(
                &d.graph,
                &with_route(view, Route::Direct),
                &d.style,
                &d.findings,
            );
            let what = format!("{} {} {}", d.pack, d.graph.document, view.id);
            assert_direct(&direct, &plain, &what);
            let errors = schema_errors(
                "metaspec-scene-1.schema.json",
                &serde_json::to_value(&direct).unwrap(),
            );
            assert!(errors.is_empty(), "{what}: {errors:?}");
            assert_eq!(
                direct.marks.len(),
                plain.marks.len(),
                "{what}: every mark stays"
            );
            assert_eq!(
                direct
                    .boxes
                    .iter()
                    .map(|b| (&b.id, b.w, b.h))
                    .collect::<Vec<_>>(),
                plain
                    .boxes
                    .iter()
                    .map(|b| (&b.id, b.w, b.h))
                    .collect::<Vec<_>>(),
                "{what}: the same boxes"
            );
            n += 1;
        }
    }
    assert!(n >= 4, "rows scenes of the fixture packs: {n}");
}

/// Two direct scenes and their SVG, committed under `fixtures/expected/route-direct/`: the
/// tangled graph with a finding on one link (arcs, a pill, a mark) and the rolled region (lines
/// by weight). web/ui draws the same scenes and compares itself with these SVGs.
#[test]
fn route_direct_scenes_are_committed() {
    let g = tangled();
    let marked = g.links[3].id.clone();
    let tangled_scene = draw(
        &g,
        &spec_of("rows", ", route: direct"),
        &[finding(&format!("link:{marked}"))],
    );
    let g = rolled();
    let views = views_of(
        &class_of("{ id: v, title: V, layout: rows, collapse: [r], route: direct }"),
        &g,
    );
    let rolled_scene = draw(&g, views.iter().find(|v| v.id == "v").expect("v"), &[]);
    for (name, s) in [("tangled", &tangled_scene), ("rolled", &rolled_scene)] {
        let value = serde_json::to_value(s).unwrap();
        assert_eq!(
            schema_errors("metaspec-scene-1.schema.json", &value),
            Vec::<String>::new()
        );
        golden(
            &format!("route-direct/{name}.json"),
            &(serde_json::to_string_pretty(s).unwrap() + "\n"),
        );
        golden(
            &format!("route-direct/{name}.svg"),
            &(svg::svg(s, "v") + "\n"),
        );
    }
}
