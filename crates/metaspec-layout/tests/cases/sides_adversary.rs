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
    sides::layout(
        g,
        part,
        c.focus_sides().expect("sides"),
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
