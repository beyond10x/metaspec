//! Adversarial cases of the layout `sides` (story:focus-sections, D225 to D228): what the sides
//! cases do not say. On hand-written graphs of invented words: blocks `isle` and `beacon`, part
//! field `kind` with values `lamp` and `horn`, link names `flash` and `warn`, link field `signal`,
//! the containment field `on_isle`.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_core::tool::Finding;
use metaspec_layout::Style;
use metaspec_layout::scene::Scene;
use metaspec_layout::sides;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn class(sides: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: on_isle }}, focus: {{ sides: {sides} }} }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(c: &DocumentClass, parts: Value, links: Value) -> Graph {
    graph::read(
        c,
        "d/sound.yaml",
        &json!({ "n": "sound", "parts": parts, "links": links }),
    )
}

fn scene(c: &DocumentClass, g: &Graph, part: &str, findings: &[Finding]) -> Scene {
    scene_within(c, g, part, findings, None)
}

fn scene_within(
    c: &DocumentClass,
    g: &Graph,
    part: &str,
    findings: &[Finding],
    bound: Option<u32>,
) -> Scene {
    sides::layout(
        g,
        part,
        (c.focus_sides().expect("sides"), bound),
        &Style::default(),
        findings,
        "focus",
        "Neighbourhood",
    )
}

fn finding(subject: &str) -> Finding {
    Finding {
        rule: String::from("zz_rule"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("too dim"),
        not_run: false,
        outcome: None,
        fields: BTreeMap::new(),
    }
}

/// D225: an edge is labelled by the first listed link field that holds a scalar. The link's
/// `carries` is a field of the link as the document writes it, and packs/cloudspec.yaml lists it
/// in `label`; listed first, it labels the edge, ahead of a later field.
#[test]
fn sides_adv_label_listing_carries_first_reads_carries() {
    let c = class("{ by: kind, label: [carries, signal] }");
    let g = graph_of(
        &c,
        json!({
            "a": { "block": "beacon", "kind": "lamp" },
            "b": { "block": "beacon", "kind": "lamp" }
        }),
        json!([{ "from": "a", "to": "b", "carries": "flash", "signal": "radio" }]),
    );
    let s = scene(&c, &g, "b", &[]);
    let labels: Vec<&str> = s.edges.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(
        labels,
        ["flash"],
        "`label: [carries, signal]`: carries is listed first and holds a scalar"
    );
}

/// D226 rolls the parts of one holder into one box; their findings must not vanish from the
/// drawing. The group's edge carries the findings of its links (its `links`); the group's box
/// carries the findings of its parts, as a collapsed group of `fold` does.
#[test]
fn sides_adv_a_grouped_parts_finding_is_marked_on_its_group() {
    let c = class("{ by: kind, group_over: 2 }");
    let g = graph_of(
        &c,
        json!({
            "i1": { "block": "isle" },
            "w1": { "block": "beacon", "kind": "lamp", "on_isle": "i1" },
            "w2": { "block": "beacon", "kind": "lamp", "on_isle": "i1" },
            "w3": { "block": "beacon", "kind": "lamp" },
            "b": { "block": "beacon", "kind": "lamp" }
        }),
        json!([
            { "from": "w1", "to": "b", "carries": "flash" },
            { "from": "w2", "to": "b", "carries": "flash" },
            { "from": "w3", "to": "b", "carries": "flash" }
        ]),
    );
    let findings = [finding("part:w2"), finding("link:w1->b:flash")];
    let s = scene(&c, &g, "b", &findings);
    let group = s
        .boxes
        .iter()
        .find(|b| b.id == "group:i1")
        .expect("w1 and w2 share i1 on a side of 3 > 2 parts");
    assert_eq!(group.members, ["w1", "w2"]);
    let edge = s
        .edges
        .iter()
        .find(|e| e.from == "group:i1")
        .expect("the group's edge");
    assert_eq!(
        edge.findings,
        [2],
        "the link finding is carried by the edge"
    );
    let marked: Vec<usize> = s.marks.iter().map(|m| m.finding).collect();
    assert!(
        marked.contains(&1),
        "the finding about the grouped part w2 is marked on the scene: marks {marked:?}, group box findings {:?}",
        group.findings
    );
}

/// D323 on every shape of a page: callers only, callees only, both, and two finding lines. A
/// bound 50 px under the scene's width is kept, every finding line is cut, and none else.
#[test]
fn sides_adv_width_keeps_to_the_bound_on_one_side_or_two() {
    let c = class("{ by: kind }");
    let long = |n: usize| Finding {
        message: format!("the beam {n} reaches no further than the inner harbour wall tonight"),
        ..finding("part:b")
    };
    let parts = json!({
        "a": { "block": "beacon", "kind": "lamp" },
        "b": { "block": "beacon", "kind": "lamp" },
        "d": { "block": "beacon", "kind": "horn" }
    });
    let shapes = [
        (
            "callers only",
            json!([{ "from": "a", "to": "b", "carries": "flash" }]),
        ),
        (
            "callees only",
            json!([{ "from": "b", "to": "d", "carries": "warn" }]),
        ),
        (
            "both",
            json!([
                { "from": "a", "to": "b", "carries": "flash" },
                { "from": "b", "to": "d", "carries": "warn" }
            ]),
        ),
    ];
    for (name, links) in shapes {
        let g = graph_of(&c, parts.clone(), links);
        for findings in [vec![long(1)], vec![long(1), long(2)]] {
            let plain = scene(&c, &g, "b", &findings);
            let bound = plain.width as u32 - 50;
            let s = scene_within(&c, &g, "b", &findings, Some(bound));
            assert!(
                s.width <= f64::from(bound),
                "{name}, {} findings: {} px over {bound}",
                findings.len(),
                s.width
            );
            let mid = s.boxes.iter().find(|b| b.id == "b").unwrap();
            let was = plain.boxes.iter().find(|b| b.id == "b").unwrap();
            let n = mid.lines.len();
            assert_eq!(n, was.lines.len());
            for (i, (line, whole)) in mid.lines.iter().zip(&was.lines).enumerate() {
                if i + findings.len() >= n {
                    assert!(line.ends_with('…'), "{name}: line {i} cut: {line}");
                } else {
                    assert_eq!(line, whole, "{name}: line {i} kept");
                }
            }
        }
    }
}

/// D225 draws one edge per link, so a neighbour with several links to the part has several edges
/// leaving its box; their labels must not lie on top of each other.
#[test]
fn sides_adv_labels_of_one_neighbours_edges_do_not_overlap() {
    let c = class("{ by: kind }");
    for n in 2..=6 {
        let links: Vec<Value> = (0..n)
            .map(|k| json!({ "from": "a", "to": "b", "carries": format!("flash{k}") }))
            .chain((0..n).map(|k| json!({ "from": "b", "to": "d", "carries": format!("warn{k}") })))
            .collect();
        let g = graph_of(
            &c,
            json!({
                "a": { "block": "beacon", "kind": "lamp" },
                "b": { "block": "beacon", "kind": "lamp" },
                "d": { "block": "beacon", "kind": "horn" }
            }),
            Value::Array(links),
        );
        let s = scene(&c, &g, "b", &[]);
        assert_eq!(s.edges.len(), 2 * n);
        for (i, x) in s.edges.iter().enumerate() {
            for y in &s.edges[i + 1..] {
                let (p, q) = (&x.label_at, &y.label_at);
                let apart =
                    p.x + p.w <= q.x || q.x + q.w <= p.x || p.y + p.h <= q.y || q.y + q.h <= p.y;
                assert!(
                    apart,
                    "{n} links: the labels of {} and {} overlap: {p:?} {q:?}",
                    x.id, y.id
                );
            }
        }
    }
}

/// D323 narrows the card down to its width without findings, which has no marks; D255 puts one
/// mark per finding at the card's top right corner. A part with five findings (numbers past 99,
/// as in a document with many findings) and no callers: without a bound the card is as wide as
/// its finding lines and every mark lies on it. Under a bound the card must still hold its
/// marks: none may reach left of the card, and none may leave the drawing.
#[test]
fn sides_adv_width_cut_card_keeps_its_finding_marks_on_it() {
    let c = class("{ by: kind }");
    let g = graph_of(
        &c,
        json!({
            "a": { "block": "beacon", "kind": "lamp" },
            "b": { "block": "beacon", "kind": "lamp" },
            "d": { "block": "beacon", "kind": "horn" }
        }),
        json!([{ "from": "b", "to": "d", "carries": "warn" }]),
    );
    let mut findings: Vec<Finding> = (0..99).map(|_| finding("part:a")).collect();
    findings.extend((0..5).map(|k| Finding {
        message: format!("the beam {k} reaches no further than the inner harbour wall tonight"),
        ..finding("part:b")
    }));
    let on_card = |s: &Scene| -> Vec<(usize, f64, f64)> {
        let card = s.boxes.iter().find(|b| b.id == "b").expect("the card");
        s.marks
            .iter()
            .filter(|m| m.subject == "part:b")
            .map(|m| (m.finding, m.x - m.w / 2.0 - card.x, m.x - m.w / 2.0))
            .collect()
    };
    let plain = scene(&c, &g, "b", &findings);
    assert_eq!(on_card(&plain).len(), 5);
    for (n, from_card, _) in on_card(&plain) {
        assert!(from_card >= 0.0, "without a bound mark {n} is on the card");
    }
    let s = scene_within(&c, &g, "b", &findings, Some(400));
    assert!(s.width < plain.width, "the bound cuts the card");
    for (n, from_card, x) in on_card(&s) {
        assert!(
            from_card >= 0.0 && x >= 0.0,
            "wrap_width 400: mark {n} starts {from_card} px from the card's left edge, at x {x} \
             in a drawing 0..{} px wide",
            s.width
        );
    }
}
