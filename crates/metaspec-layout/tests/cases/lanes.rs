//! The layout `lanes` (story:journey-lanes, D217, D220): one band per sequence of the document,
//! titled with its name, start, links along the path and findings bound to it; the boxes of a
//! lane in one row in path order, start first, a part as often as the path names it; straight
//! edges labelled as a link is, a `?` edge to a dashed box for a step that names no link; a
//! finding bound to the lane marks its part there only, with its reason. Invented words only:
//! blocks `lock` and `rider`, a key `trips` of entries `{label, rider, route}`, link names
//! `flow` and `drain`, finding fields `trip`, `stop`, `why`.

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Band, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A class with trips bound to findings and the views `views`, and a check that maps the fields.
fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, sequences: {{ at: trips, name: label, start: rider, steps: route, findings: {{ by: trip, part: stop, reason: why }} }}, views: [{views}] }}\ntool:\n  run: [t]\n  verbs:\n    check:\n      findings:\n        - {{ at: /items, rule: \"{{/r}}\", gate: false, message: m, subject: {{ id: \"{{/s}}\" }}, fields: {{ trip: /trip, stop: /stop, why: /why }} }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

/// A rider `r1`, locks `l1`, `b1`, `l2`; links `r1 -> l1` and `l1 -> b1` (flow), `b1 -> l2` and
/// `b1 -> l1` (drain). Trip `t1` runs the whole way; `t2` starts at the rider and then at `l1`,
/// which it reaches twice; `t3` ends at a step that names no link.
fn document() -> Value {
    json!({
        "n": "canal",
        "parts": {
            "r1": {"block": "rider"},
            "l1": {"block": "lock"},
            "b1": {"block": "lock"},
            "l2": {"block": "lock"},
        },
        "links": [
            {"from": "r1", "to": "l1", "carries": "flow"},
            {"from": "l1", "to": "b1", "carries": "flow"},
            {"from": "b1", "to": "l2", "carries": "drain"},
            {"from": "b1", "to": "l1", "carries": "drain"},
        ],
        "trips": [
            {"label": "t1", "rider": "r1", "route": ["r1->l1", "l1->b1:flow", "b1->l2"]},
            {"label": "t2", "rider": "r1", "route": ["l1->b1", "b1->l1", "l1->b1"]},
            {"label": "t3", "rider": "r1", "route": ["r1->l1", "l1->x9"]},
        ],
    })
}

fn graph_of(c: &DocumentClass, doc: &Value) -> Graph {
    graph::read(c, "d/x.yaml", doc)
}

fn finding(subject: &str, fields: &[(&str, &str)]) -> Finding {
    Finding {
        rule: String::from("q"),
        gate: false,
        subject: subject.to_string(),
        message: String::from("m"),
        not_run: false,
        outcome: None,
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn view_of<'a>(views: &'a [ViewSpec], id: &str) -> &'a ViewSpec {
    views.iter().find(|v| v.id == id).unwrap_or_else(|| {
        panic!(
            "no view {id} in {:?}",
            views.iter().map(|v| &v.id).collect::<Vec<_>>()
        )
    })
}

/// The scene of the view `v` of a class whose only view is `view`, checked against the schema.
fn scene(view: &str, doc: &Value, findings: &[Finding]) -> Scene {
    let c = class(view);
    let g = graph_of(&c, doc);
    let views = views_of(&c, &g);
    let s = layout(&g, view_of(&views, "v"), &Style::default(), findings);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    s
}

/// The boxes inside a band, left to right.
fn boxes_in<'a>(s: &'a Scene, band: &Band) -> Vec<&'a SceneBox> {
    let mut out: Vec<&SceneBox> = s
        .boxes
        .iter()
        .filter(|b| b.y >= band.y && b.y < band.y + band.h)
        .collect();
    out.sort_by(|a, b| a.x.total_cmp(&b.x));
    out
}

fn ids<'a>(boxes: &[&'a SceneBox]) -> Vec<&'a str> {
    boxes.iter().map(|b| b.id.as_str()).collect()
}

const LANES: &str = "{ id: v, title: Trips, layout: lanes }";

#[test]
fn lane_scene_has_one_lane_per_sequence() {
    let s = scene(LANES, &document(), &[]);
    assert_eq!(s.view.layout, "lanes");
    let titles: Vec<&str> = s.rows.iter().map(|b| b.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "t1 · r1 · 3 links · 0 findings",
            "t2 · r1 · 3 links · 0 findings",
            "t3 · r1 · 1 link · 0 findings"
        ]
    );
    assert_eq!(ids(&boxes_in(&s, &s.rows[0])), ["r1", "l1", "b1", "l2"]);
    // A path whose first step does not leave the start begins a new box; a part the path names
    // twice is two boxes.
    assert_eq!(
        ids(&boxes_in(&s, &s.rows[1])),
        ["r1", "l1", "b1", "l1", "b1"]
    );
    for band in &s.rows {
        let row = boxes_in(&s, band);
        assert!(
            row.iter().all(|b| b.y == row[0].y),
            "one row: {:?}",
            row.iter().map(|b| (b.id.as_str(), b.y)).collect::<Vec<_>>()
        );
        assert!(
            row.windows(2).all(|w| w[0].x + w[0].w < w[1].x),
            "no two boxes overlap"
        );
    }
    assert_eq!(s.edges.len(), 3 + 3 + 2, "one edge per step");
    assert!(s.width <= 1600.0, "{}", s.width);
}

#[test]
fn lane_arrows_are_straight_and_labelled_or_dashed() {
    let s = scene(LANES, &document(), &[]);
    let lane = |n: usize| -> Vec<(&str, &str, &str)> {
        let band = &s.rows[n];
        s.edges
            .iter()
            .filter(|e| e.points[0][1] >= band.y && e.points[0][1] < band.y + band.h)
            .map(|e| (e.from.as_str(), e.to.as_str(), e.label.as_str()))
            .collect()
    };
    assert_eq!(
        lane(0),
        [
            ("r1", "l1", "flow"),
            ("l1", "b1", "flow"),
            ("b1", "l2", "drain")
        ]
    );
    assert_eq!(
        lane(1),
        [
            ("l1", "b1", "flow"),
            ("b1", "l1", "drain"),
            ("l1", "b1", "flow")
        ]
    );
    assert_eq!(lane(2), [("r1", "l1", "flow"), ("l1", "x9", "?")]);
    for e in &s.edges {
        assert_eq!(e.points.len(), 2, "{}: a straight two-point edge", e.id);
        assert_eq!(e.points[0][1], e.points[1][1], "{}: level in one row", e.id);
        assert!(e.points[0][0] < e.points[1][0], "{}: left to right", e.id);
    }
    // The edge of a step is the link it names; a step that names no link keeps its text.
    let ids: Vec<&str> = s.edges.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(&ids[..3], ["r1->l1:flow", "l1->b1:flow", "b1->l2:drain"]);
    assert_eq!(ids[7], "l1->x9");
    let ghost = s
        .boxes
        .iter()
        .find(|b| b.id == "x9")
        .expect("the box of x9");
    assert!(
        ghost.ghost,
        "a step that names no link ends at a dashed box"
    );
    // The svg draws each edge of a lanes scene as a straight line, no curve.
    let svg = metaspec_layout::svg::svg(&s, "p");
    let from = svg.find("<g class=\"edges\">").unwrap();
    let to = svg.find("<g class=\"marks\">").unwrap();
    let paths: Vec<&str> = svg[from..to]
        .split(" d=\"")
        .skip(1)
        .map(|d| &d[..d.find('"').unwrap()])
        .collect();
    assert_eq!(paths.len(), s.edges.len());
    assert!(paths.iter().all(|d| !d.contains('C')), "{paths:?}");
}

#[test]
fn lane_warning_outlines_its_part_with_the_reason() {
    let findings = [
        finding("part:l1", &[]),
        finding(
            "part:b1",
            &[("trip", "t1"), ("stop", "b1"), ("why", "low water")],
        ),
    ];
    let s = scene(LANES, &document(), &findings);
    assert_eq!(s.rows[0].title, "t1 · r1 · 3 links · 1 finding");
    assert_eq!(s.rows[1].title, "t2 · r1 · 3 links · 0 findings");
    let marked: Vec<(&str, f64, &[usize])> = s
        .boxes
        .iter()
        .filter(|b| !b.findings.is_empty())
        .map(|b| (b.id.as_str(), b.y, b.findings.as_slice()))
        .collect();
    assert_eq!(marked.len(), 1, "{marked:?}");
    let b1 = boxes_in(&s, &s.rows[0])[2];
    assert_eq!((b1.id.as_str(), b1.findings.as_slice()), ("b1", &[2][..]));
    assert!(b1.lines.iter().any(|l| l == "low water"), "{:?}", b1.lines);
    assert!(b1.title.contains("low water"), "{}", b1.title);
    for b in boxes_in(&s, &s.rows[1]) {
        assert!(b.findings.is_empty(), "{} in t2", b.id);
        assert!(!b.lines.iter().any(|l| l == "low water"));
    }
    assert_eq!(s.marks.len(), 1);
    assert_eq!(
        (s.marks[0].finding, s.marks[0].subject.as_str()),
        (2, "part:b1")
    );
    assert_eq!(s.marked().into_iter().collect::<Vec<_>>(), [2]);
}

#[test]
fn lane_without_a_start_has_no_start_in_its_title() {
    let mut doc = document();
    doc["trips"] = json!([{"label": "t1", "route": ["r1->l1", "l1->b1:flow"]}]);
    let s = scene(LANES, &doc, &[]);
    assert_eq!(s.rows.len(), 1);
    assert_eq!(s.rows[0].title, "t1 · 2 links · 0 findings");
    assert_eq!(ids(&boxes_in(&s, &s.rows[0])), ["r1", "l1", "b1"]);
}

#[test]
fn lane_missing_part_is_shown() {
    let mut doc = document();
    doc["trips"] = json!([{"label": "t1", "rider": "nobody", "route": ["nobody->l1", "l1->b1", "b1->x9", "x9->l2"]}]);
    let s = scene(LANES, &doc, &[]);
    let row = boxes_in(&s, &s.rows[0]);
    assert_eq!(ids(&row), ["nobody", "l1", "b1", "x9", "l2"]);
    let ghosts: Vec<(&str, bool)> = row.iter().map(|b| (b.id.as_str(), b.ghost)).collect();
    assert_eq!(
        ghosts,
        [
            ("nobody", true),
            ("l1", true),
            ("b1", false),
            ("x9", true),
            ("l2", true)
        ]
    );
    assert_eq!(s.rows[0].title, "t1 · nobody · 1 link · 0 findings");
    assert_eq!(s.edges.len(), 4);
}

#[test]
fn lane_wraps_after_n_boxes() {
    let mut parts = serde_json::Map::new();
    let mut links = Vec::new();
    let mut route = Vec::new();
    for i in 0..9 {
        parts.insert(format!("s{i}"), json!({"block": "lock"}));
        if i > 0 {
            links.push(
                json!({"from": format!("s{}", i - 1), "to": format!("s{i}"), "carries": "flow"}),
            );
            route.push(format!("s{}->s{i}", i - 1));
        }
    }
    let doc = json!({
        "n": "long",
        "parts": parts,
        "links": links,
        "trips": [
            {"label": "t1", "rider": "s0", "route": route},
            {"label": "t2", "rider": "s0", "route": ["s0->s1"]},
        ],
    });
    let s = scene("{ id: v, title: Trips, layout: lanes, wrap: 4 }", &doc, &[]);
    let titles: Vec<&str> = s.rows.iter().map(|b| b.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "t1 · s0 · 8 links · 0 findings (1/3)",
            "t1 · s0 · 8 links · 0 findings (2/3)",
            "t1 · s0 · 8 links · 0 findings (3/3)",
            "t2 · s0 · 1 link · 0 findings"
        ]
    );
    let counts: Vec<usize> = s.rows.iter().map(|b| boxes_in(&s, b).len()).collect();
    assert_eq!(counts, [4, 4, 1, 2]);
    assert_eq!(
        ids(&boxes_in(&s, &s.rows[1])),
        ["s4", "s5", "s6", "s7"],
        "path order across rows"
    );
    assert_eq!(
        s.edges.len(),
        9,
        "one edge per step, across a row break too"
    );
    let unwrapped = scene(LANES, &doc, &[]);
    assert_eq!(unwrapped.rows.len(), 2);
    assert!(!unwrapped.rows[0].title.contains('('));
}

#[test]
fn lane_view_is_dropped_without_sequences_and_left_out_of_coverage() {
    let c = class(LANES);
    let g = graph_of(&c, &document());
    let views = views_of(&c, &g);
    let shown: Vec<(&str, Layout)> = views.iter().map(|v| (v.id.as_str(), v.layout)).collect();
    assert_eq!(
        shown,
        [("v", Layout::Lanes), ("all", Layout::Rows)],
        "a lanes view covers no part: the view of every part follows"
    );
    let mut doc = document();
    doc.as_object_mut().unwrap().remove("trips");
    let g = graph_of(&c, &doc);
    let views = views_of(&c, &g);
    let ids: Vec<&str> = views.iter().map(|v| v.id.as_str()).collect();
    assert_eq!(ids, ["all"]);
}
