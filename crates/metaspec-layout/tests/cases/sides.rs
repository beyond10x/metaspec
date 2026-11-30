//! The layout `sides` of a focus page (story:focus-sections, D223 to D228): callers left, the part
//! in the middle as a card, callees right; each side in sections by a part field; one straight
//! edge per link, labelled by the first named link field that holds a scalar, else as
//! `link_label` labels it; a side of more than `group_over` parts with the parts that share their
//! `in` holder as one box. Invented words only: blocks `isle`, `beacon` and `shoal`, part field
//! `kind` with values `lamp`, `horn`, `buoy`, link names `flash` and `warn`, link field `signal`,
//! part fields `depth` and `crew`, the containment field `on_isle`.

use super::common::{golden, schema_errors};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, FocusSides};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Scene, SceneBox};
use metaspec_layout::sides;
use metaspec_layout::{PAD, Style, text};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// A class whose focus pages draw in sides with `sides` (the text of its mapping).
fn class(sides: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: on_isle }}, focus: {{ sides: {sides} }} }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn spec(c: &DocumentClass) -> FocusSides {
    c.focus_sides().expect("the class draws sides").clone()
}

/// A document of `parts` (id, fields) and `links` (each a mapping).
fn document(parts: &[(&str, Value)], links: &[Value]) -> Value {
    let mut map = Map::new();
    for (id, fields) in parts {
        map.insert(id.to_string(), fields.clone());
    }
    json!({ "n": "sound", "parts": map, "links": links })
}

fn link(from: &str, to: &str, carries: Option<&str>, signal: Option<Value>) -> Value {
    let mut l = json!({ "from": from, "to": to });
    if let Some(c) = carries {
        l["carries"] = json!(c);
    }
    if let Some(s) = signal {
        l["signal"] = s;
    }
    l
}

fn beacon(kind: Option<&str>) -> Value {
    match kind {
        Some(k) => json!({ "block": "beacon", "kind": k }),
        None => json!({ "block": "beacon" }),
    }
}

fn graph_of(c: &DocumentClass, doc: &Value) -> Graph {
    graph::read(c, "d/sound.yaml", doc)
}

fn finding(subject: &str, fields: &[(&str, &str)]) -> Finding {
    Finding {
        rule: String::from("zz_rule"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("too dim"),
        not_run: false,
        outcome: None,
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// The sides scene of `part`, checked against the scene schema.
fn scene(c: &DocumentClass, g: &Graph, part: &str, findings: &[Finding]) -> Scene {
    scene_within(c, g, part, findings, None)
}

/// [`scene`] with the focus view's `wrap_width` `bound`.
fn scene_within(
    c: &DocumentClass,
    g: &Graph,
    part: &str,
    findings: &[Finding],
    bound: Option<u32>,
) -> Scene {
    let s = sides::layout(
        g,
        part,
        (&spec(c), bound),
        &Style::default(),
        findings,
        "focus",
        "Neighbourhood",
    );
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    assert_eq!(s.view.layout, "sides");
    s
}

/// The boxes of a part or a group on the side `side`, in drawing order: the boxes inside the
/// sections `side:<side>:<value>`.
fn on_side<'a>(s: &'a Scene, side: &str) -> Vec<&'a SceneBox> {
    let prefix = format!("side:{side}:");
    s.boxes
        .iter()
        .filter(|b| b.parent.as_deref().is_some_and(|p| p.starts_with(&prefix)))
        .collect()
}

fn ids<'a>(boxes: &[&'a SceneBox]) -> Vec<&'a str> {
    boxes.iter().map(|b| b.id.as_str()).collect()
}

/// The section boxes of a side, top to bottom, with the ids of the boxes inside each.
fn sections<'a>(s: &'a Scene, side: &str) -> Vec<(&'a str, Vec<&'a str>)> {
    let prefix = format!("side:{side}:");
    let mut out: Vec<&SceneBox> = s
        .boxes
        .iter()
        .filter(|b| b.id.starts_with(&prefix))
        .collect();
    out.sort_by(|a, b| a.y.total_cmp(&b.y));
    out.into_iter()
        .map(|sec| {
            let inside = s
                .boxes
                .iter()
                .filter(|b| b.parent.as_deref() == Some(sec.id.as_str()))
                .map(|b| b.id.as_str())
                .collect();
            (sec.id.as_str(), inside)
        })
        .collect()
}

/// The middle box: the part's own box, in no section.
fn middle<'a>(s: &'a Scene, part: &str) -> &'a SceneBox {
    let found: Vec<&SceneBox> = s
        .boxes
        .iter()
        .filter(|b| b.id == part && b.parent.is_none())
        .collect();
    assert_eq!(found.len(), 1, "one middle box {part}: {:?}", s.boxes);
    found[0]
}

#[test]
fn sides_put_callers_left_and_callees_right_with_straight_edges() {
    let c = class("{ by: kind }");
    let doc = document(
        &[
            ("a1", beacon(Some("lamp"))),
            ("a2", beacon(Some("lamp"))),
            ("b", beacon(Some("lamp"))),
            ("c1", beacon(Some("horn"))),
        ],
        &[
            link("a1", "b", Some("flash"), None),
            link("a2", "b", Some("flash"), None),
            link("b", "c1", Some("warn"), None),
            link("a1", "a2", Some("warn"), None),
        ],
    );
    let g = graph_of(&c, &doc);
    let s = scene(&c, &g, "b", &[]);
    let mid = middle(&s, "b");
    let left = on_side(&s, "callers");
    let right = on_side(&s, "callees");
    assert_eq!(ids(&left), ["a1", "a2"]);
    assert_eq!(ids(&right), ["c1"]);
    for b in &left {
        assert!(b.x + b.w < mid.x, "{} left of the middle", b.id);
    }
    for b in &right {
        assert!(b.x > mid.x + mid.w, "{} right of the middle", b.id);
    }
    let edges: Vec<(&str, &str)> = s
        .edges
        .iter()
        .map(|e| (e.from.as_str(), e.to.as_str()))
        .collect();
    assert_eq!(edges, [("a1", "b"), ("a2", "b"), ("b", "c1")]);
    for e in &s.edges {
        assert_eq!(e.points.len(), 2, "a straight edge: {e:?}");
    }
    assert!(
        !s.edges.iter().any(|e| e.id.starts_with("a1->a2")),
        "a link between two neighbours is not drawn"
    );
}

#[test]
fn sides_sections_follow_order_then_the_document_then_other() {
    let c = class("{ by: kind, order: [lamp, bell, horn] }");
    let doc = document(
        &[
            ("w1", beacon(Some("buoy"))),
            ("w2", beacon(Some("lamp"))),
            ("w3", beacon(Some("horn"))),
            ("w4", beacon(None)),
            ("w5", beacon(Some("lamp"))),
            ("b", beacon(Some("lamp"))),
        ],
        &[
            link("w1", "b", Some("flash"), None),
            link("w2", "b", Some("flash"), None),
            link("w3", "b", Some("flash"), None),
            link("w4", "b", Some("flash"), None),
            link("w5", "b", Some("flash"), None),
        ],
    );
    let g = graph_of(&c, &doc);
    let s = scene(&c, &g, "b", &[]);
    assert_eq!(
        sections(&s, "callers"),
        [
            ("side:callers:lamp", vec!["w2", "w5"]),
            ("side:callers:horn", vec!["w3"]),
            ("side:callers:buoy", vec!["w1"]),
            ("side:callers:other", vec!["w4"]),
        ],
        "order first (a value no part has is no section), then the document's order, then other"
    );
    assert!(
        sections(&s, "callees").is_empty(),
        "a side without parts has no section"
    );

    // Without `by` a side is one section.
    let c = class("{ card: [depth] }");
    let s = scene(&c, &graph_of(&c, &doc), "b", &[]);
    assert_eq!(
        sections(&s, "callers"),
        [("side:callers:all", vec!["w1", "w2", "w3", "w4", "w5"])]
    );
}

#[test]
fn sides_put_a_two_way_neighbour_on_both_sides_and_draw_no_self_link() {
    let c = class("{ by: kind }");
    let doc = document(
        &[("a", beacon(Some("lamp"))), ("b", beacon(Some("horn")))],
        &[
            link("a", "b", Some("flash"), None),
            link("b", "a", Some("warn"), None),
            link("b", "b", Some("warn"), None),
        ],
    );
    let g = graph_of(&c, &doc);
    let s = scene(&c, &g, "b", &[]);
    assert_eq!(ids(&on_side(&s, "callers")), ["a"]);
    assert_eq!(ids(&on_side(&s, "callees")), ["a"]);
    let edges: Vec<&str> = s.edges.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(
        edges,
        ["a->b:flash", "b->a:warn"],
        "the self link is not drawn"
    );
    let mid = middle(&s, "b");
    assert!(
        mid.lines.contains(&String::from("1 caller")),
        "{:?}",
        mid.lines
    );
    assert!(
        mid.lines.contains(&String::from("1 callee")),
        "{:?}",
        mid.lines
    );
}

#[test]
fn sides_label_reads_the_link_field_then_the_link_name() {
    let c = class("{ by: kind, label: [signal] }");
    let doc = document(
        &[
            ("a1", beacon(Some("lamp"))),
            ("a2", beacon(Some("lamp"))),
            ("a3", beacon(Some("lamp"))),
            ("a4", beacon(Some("lamp"))),
            ("b", beacon(Some("lamp"))),
        ],
        &[
            link("a1", "b", Some("flash"), Some(json!("radio"))),
            link("a2", "b", Some("flash"), None),
            link("a3", "b", None, None),
            link("a4", "b", Some("warn"), Some(json!(["radio", "cable"]))),
        ],
    );
    let g = graph_of(&c, &doc);
    let s = scene(&c, &g, "b", &[]);
    let labels: Vec<(&str, &str)> = s
        .edges
        .iter()
        .map(|e| (e.from.as_str(), e.label.as_str()))
        .collect();
    assert_eq!(
        labels,
        [
            ("a1", "radio"),
            ("a2", "flash"),
            ("a3", "?"),
            ("a4", "warn")
        ],
        "a field that holds no scalar is passed over"
    );
}

/// A part `b` with `n` callers: `isles[k]` of them in the isle `i<k+1>`, the rest in none; the
/// first three of the first isle with the signals radio, radio and cable.
fn grouped(n: usize, isles: &[usize]) -> (DocumentClass, Graph) {
    let c = class("{ by: kind, label: [signal], card: [depth], group_over: 8 }");
    let mut parts: Vec<(String, Value)> = Vec::new();
    for (k, _) in isles.iter().enumerate() {
        parts.push((format!("i{}", k + 1), json!({ "block": "isle" })));
    }
    let mut links = Vec::new();
    let mut w = 0;
    for (k, &count) in isles.iter().enumerate() {
        for j in 0..count {
            w += 1;
            let id = format!("w{w}");
            parts.push((
                id.clone(),
                json!({ "block": "beacon", "kind": "lamp", "on_isle": format!("i{}", k + 1) }),
            ));
            let signal = match (k, j) {
                (0, 0) | (0, 1) => Some(json!("radio")),
                (0, 2) => Some(json!("cable")),
                _ => None,
            };
            links.push(link(&id, "b", Some("flash"), signal));
        }
    }
    while w < n {
        w += 1;
        let id = format!("w{w}");
        parts.push((id.clone(), beacon(Some("lamp"))));
        links.push(link(&id, "b", Some("flash"), None));
    }
    parts.push((
        String::from("b"),
        json!({ "block": "shoal", "kind": "lamp", "depth": 4 }),
    ));
    let borrowed: Vec<(&str, Value)> = parts.iter().map(|(i, v)| (i.as_str(), v.clone())).collect();
    let g = graph_of(&c, &document(&borrowed, &links));
    (c, g)
}

#[test]
fn sides_group_over_n_makes_one_box_per_holder_with_one_edge() {
    let (c, g) = grouped(9, &[6, 2]);
    let s = scene(&c, &g, "b", &[]);
    let left = on_side(&s, "callers");
    assert_eq!(ids(&left), ["group:i1", "group:i2", "w9"]);
    assert_eq!(left[0].members, ["w1", "w2", "w3", "w4", "w5", "w6"]);
    assert_eq!(left[1].members, ["w7", "w8"]);
    assert!(left[2].members.is_empty());
    let one = s
        .edges
        .iter()
        .find(|e| e.from == "group:i1")
        .expect("one edge from the group");
    assert_eq!(one.to, "b");
    assert_eq!(one.label, "cable, flash, radio ×6");
    assert_eq!(one.count, Some(6));
    assert_eq!(one.links.len(), 6);
    assert_eq!(
        s.edges.len(),
        3,
        "one edge per group and one per single part"
    );
    let mid = middle(&s, "b");
    assert!(
        mid.lines.contains(&String::from("9 callers")),
        "counted before grouping: {:?}",
        mid.lines
    );

    // A side of 8 parts or fewer is not grouped.
    let (c, g) = grouped(8, &[6, 2]);
    let s = scene(&c, &g, "b", &[]);
    assert_eq!(on_side(&s, "callers").len(), 8);
    assert!(s.boxes.iter().all(|b| b.members.is_empty()));

    // A holder of one part on the side makes no group.
    let (c, g) = grouped(10, &[1, 1]);
    let s = scene(&c, &g, "b", &[]);
    assert_eq!(on_side(&s, "callers").len(), 10);
}

#[test]
fn sides_card_lists_the_fields_the_counts_and_the_findings() {
    let c = class("{ by: kind, card: [depth, crew, zz_absent] }");
    let doc = document(
        &[
            ("a1", beacon(Some("lamp"))),
            ("a2", beacon(Some("lamp"))),
            ("a3", beacon(Some("horn"))),
            (
                "b",
                json!({ "block": "beacon", "kind": "lamp", "depth": 4, "crew": 2 }),
            ),
            ("c1", beacon(Some("buoy"))),
            ("c2", beacon(Some("buoy"))),
        ],
        &[
            link("a1", "b", Some("flash"), None),
            link("a2", "b", Some("flash"), None),
            link("a3", "b", Some("warn"), None),
            link("a3", "b", Some("flash"), None),
            link("b", "c1", Some("warn"), None),
            link("b", "c2", Some("warn"), None),
        ],
    );
    let g = graph_of(&c, &doc);
    let findings = [
        finding("part:a1", &[]),
        finding("part:b", &[("zz_trip", "t1")]),
        finding("link:b->c1:warn", &[]),
    ];
    let s = scene(&c, &g, "b", &findings);
    let mid = middle(&s, "b");
    assert_eq!(mid.label, "b");
    assert_eq!(
        mid.lines,
        [
            "depth: 4",
            "crew: 2",
            "3 callers",
            "2 callees",
            "zz_rule: too dim · zz_trip: t1"
        ],
        "a card field the part does not hold has no line; distinct parts are counted"
    );
    assert_eq!(mid.findings, [2]);
    let marked: Vec<(usize, &str)> = s
        .marks
        .iter()
        .map(|m| (m.finding, m.subject.as_str()))
        .collect();
    assert_eq!(
        marked,
        [(1, "part:a1"), (2, "part:b"), (3, "link:b->c1:warn")]
    );
}

#[test]
fn sides_group_of_a_holder_with_two_kinds_stays_in_each_section() {
    // D253: the parts of i1 are two lamps and two horns; a group never crosses a section, so i1
    // makes one group in the section lamp and one in the section horn. A holder with one part of
    // a kind on the side (i2: one lamp, one horn) makes no group.
    let c = class("{ by: kind, order: [lamp, horn], group_over: 2 }");
    let isle = |id: &str, kind: &str, on: &str| {
        (
            id.to_string(),
            json!({ "block": "beacon", "kind": kind, "on_isle": on }),
        )
    };
    let parts = [
        (String::from("i1"), json!({ "block": "isle" })),
        (String::from("i2"), json!({ "block": "isle" })),
        isle("w1", "lamp", "i1"),
        isle("w2", "horn", "i1"),
        isle("w3", "lamp", "i1"),
        isle("w4", "horn", "i1"),
        isle("w5", "lamp", "i2"),
        isle("w6", "horn", "i2"),
        (String::from("b"), beacon(Some("buoy"))),
    ];
    let borrowed: Vec<(&str, Value)> = parts.iter().map(|(i, v)| (i.as_str(), v.clone())).collect();
    let links: Vec<Value> = (1..=6)
        .map(|k| link(&format!("w{k}"), "b", Some("flash"), None))
        .collect();
    let g = graph_of(&c, &document(&borrowed, &links));
    let s = scene(&c, &g, "b", &[]);
    assert_eq!(
        sections(&s, "callers"),
        [
            ("side:callers:lamp", vec!["group:i1:lamp", "w5"]),
            ("side:callers:horn", vec!["group:i1:horn", "w6"]),
        ],
        "each kind keeps its section"
    );
    let groups: Vec<(&str, &[String])> = on_side(&s, "callers")
        .iter()
        .filter(|b| !b.members.is_empty())
        .map(|b| (b.parent.as_deref().unwrap(), b.members.as_slice()))
        .collect();
    assert_eq!(
        groups,
        [
            (
                "side:callers:lamp",
                &[String::from("w1"), String::from("w3")][..]
            ),
            (
                "side:callers:horn",
                &[String::from("w2"), String::from("w4")][..]
            ),
        ]
    );
    let edges: Vec<(&str, &str, Option<usize>)> = s
        .edges
        .iter()
        .map(|e| (e.from.as_str(), e.label.as_str(), e.count))
        .collect();
    assert_eq!(
        edges,
        [
            ("group:i1:lamp", "flash ×2", Some(2)),
            ("w5", "flash", None),
            ("group:i1:horn", "flash ×2", Some(2)),
            ("w6", "flash", None),
        ]
    );
    let mid = middle(&s, "b");
    assert!(
        mid.lines.contains(&String::from("6 callers")),
        "{:?}",
        mid.lines
    );
}

#[test]
fn sides_box_ids_of_a_scene_are_unique_with_a_holder_in_two_sections() {
    // D257: i1 has a group of lamps and one of horns among the callers and one of lamps among
    // the callees, so its groups are named by their section's value, and by their side as well
    // for the value lamp it has on both sides; i3 has one group on the page and keeps
    // `group:i3`. No part is both caller and callee here, so every box id is unique.
    let c = class("{ by: kind, order: [lamp, horn], group_over: 2 }");
    let isle = |id: &str, kind: &str, on: &str| {
        (
            id.to_string(),
            json!({ "block": "beacon", "kind": kind, "on_isle": on }),
        )
    };
    let parts = [
        (String::from("i1"), json!({ "block": "isle" })),
        (String::from("i3"), json!({ "block": "isle" })),
        isle("w1", "lamp", "i1"),
        isle("w2", "horn", "i1"),
        isle("w3", "lamp", "i1"),
        isle("w4", "horn", "i1"),
        isle("v1", "lamp", "i1"),
        isle("v2", "lamp", "i1"),
        isle("v3", "horn", "i3"),
        isle("v4", "horn", "i3"),
        (String::from("b"), beacon(Some("buoy"))),
    ];
    let borrowed: Vec<(&str, Value)> = parts.iter().map(|(i, v)| (i.as_str(), v.clone())).collect();
    let mut links: Vec<Value> = (1..=4)
        .map(|k| link(&format!("w{k}"), "b", Some("flash"), None))
        .collect();
    links.extend((1..=4).map(|k| link("b", &format!("v{k}"), Some("warn"), None)));
    let g = graph_of(&c, &document(&borrowed, &links));
    let s = scene(&c, &g, "b", &[]);
    let mut seen = std::collections::BTreeSet::new();
    for b in &s.boxes {
        assert!(seen.insert(b.id.as_str()), "box id {} twice", b.id);
    }
    let mut edge_ids = std::collections::BTreeSet::new();
    for e in &s.edges {
        assert!(edge_ids.insert(e.id.as_str()), "edge id {} twice", e.id);
    }
    assert_eq!(
        sections(&s, "callers"),
        [
            ("side:callers:lamp", vec!["group:i1:callers:lamp"]),
            ("side:callers:horn", vec!["group:i1:horn"]),
        ]
    );
    assert_eq!(
        sections(&s, "callees"),
        [
            ("side:callees:lamp", vec!["group:i1:callees:lamp"]),
            ("side:callees:horn", vec!["group:i3"]),
        ]
    );
    for b in s.boxes.iter().filter(|b| !b.members.is_empty()) {
        assert_eq!(b.label, b.id, "a group box is labelled by its id");
    }
    let from_to: Vec<(&str, &str)> = s
        .edges
        .iter()
        .map(|e| (e.from.as_str(), e.to.as_str()))
        .collect();
    assert_eq!(
        from_to,
        [
            ("group:i1:callers:lamp", "b"),
            ("group:i1:horn", "b"),
            ("b", "group:i1:callees:lamp"),
            ("b", "group:i3"),
        ]
    );
}

/// The focus view's `wrap_width` (story:focus-wrap-width, D317, D323): a part `b` whose card
/// holds a finding line of 72 characters, two callers and one callee. The card field `crew` is
/// longer than the counts, so the card without findings is wider than the least box width.
fn wide_card() -> (DocumentClass, Graph, Vec<Finding>) {
    let c = class("{ by: kind, card: [depth, crew] }");
    let doc = document(
        &[
            ("a1", beacon(Some("lamp"))),
            ("a2", beacon(Some("horn"))),
            (
                "b",
                json!({ "block": "beacon", "kind": "lamp", "depth": 4, "crew": "twelve sailors and one cook" }),
            ),
            ("c1", beacon(Some("buoy"))),
        ],
        &[
            link("a1", "b", Some("flash"), None),
            link("a2", "b", Some("warn"), None),
            link("b", "c1", Some("warn"), None),
        ],
    );
    let g = graph_of(&c, &doc);
    let findings = vec![
        finding("part:a1", &[]),
        finding(
            "part:b",
            &[
                ("zz_trip", "t1"),
                (
                    "zz_reach",
                    "far beyond the outer shoal and past the northern reef",
                ),
            ],
        ),
    ];
    (c, g, findings)
}

fn bytes(s: &Scene) -> String {
    serde_json::to_string_pretty(s).unwrap() + "\n"
}

/// Asserts that `line` is `whole` cut to `room` px of text with `…`: it fits, and one more
/// character of `whole` would not.
fn fills(line: &str, whole: &str, room: f64) {
    let wide = |s: &str| text::width(s, 11.0, false);
    assert!(line.ends_with('…'), "the finding line is cut: {line}");
    let kept: String = line.chars().take(line.chars().count() - 1).collect();
    assert!(whole.starts_with(&kept), "{line} is the start of {whole}");
    assert!(wide(line) <= room, "{line} fits {room} px");
    let next = whole
        .chars()
        .nth(kept.chars().count())
        .expect("a character was cut");
    assert!(
        wide(&format!("{kept}{next}…")) > room,
        "{line} is cut short of the room {room} px"
    );
}

/// D317: without a bound the scene is the one the layout drew before the bound existed, byte
/// for byte (the committed scene was written by the layout without `wrap_width`).
#[test]
fn sides_width_without_a_bound_equals_the_committed_scene() {
    let (c, g, findings) = wide_card();
    golden(
        "sides/wide-card.json",
        &bytes(&scene(&c, &g, "b", &findings)),
    );
}

/// D317: a bound no focus drawing reaches leaves the scene as it is, byte for byte.
#[test]
fn sides_width_a_bound_not_reached_leaves_the_scene() {
    let (c, g, findings) = wide_card();
    let plain = scene(&c, &g, "b", &findings);
    let w = plain.width as u32;
    for bound in [w, w + 1, 5000] {
        assert_eq!(
            bytes(&scene_within(&c, &g, "b", &findings, Some(bound))),
            bytes(&plain),
            "wrap_width {bound} on a scene {w} px wide"
        );
    }
}

/// D323: over the bound, the card's finding line is cut to the room the bound leaves, with `…`;
/// the scene keeps to the bound.
#[test]
fn sides_width_cuts_a_finding_line_to_the_room_under_the_bound() {
    let (c, g, findings) = wide_card();
    let plain = scene(&c, &g, "b", &findings);
    let was = middle(&plain, "b").clone();
    let bound = plain.width as u32 - 100;
    let s = scene_within(&c, &g, "b", &findings, Some(bound));
    let mid = middle(&s, "b");
    assert!(
        s.width <= f64::from(bound),
        "scene {} px over the bound {bound}",
        s.width
    );
    assert!(mid.w < was.w, "the card narrows: {} from {}", mid.w, was.w);
    // The room the bound leaves: the card 100 px narrower, less its padding.
    fills(
        mid.lines.last().unwrap(),
        was.lines.last().unwrap(),
        was.w - 100.0 - 2.0 * PAD,
    );
    assert_eq!(
        mid.lines[..mid.lines.len() - 1],
        was.lines[..was.lines.len() - 1],
        "the card's fields and counts are not cut"
    );
}

/// D323: the card never narrows below its width without findings; the scene stays wider than
/// a bound its columns alone pass.
#[test]
fn sides_width_at_the_floor_the_card_keeps_its_width_without_findings() {
    let (c, g, findings) = wide_card();
    let plain = scene(&c, &g, "b", &findings);
    let bare = middle(&scene(&c, &g, "b", &[]), "b").w;
    assert!(
        bare > 112.0,
        "the card without findings is wider than the least box"
    );
    let was = middle(&plain, "b").w;
    let s = scene_within(&c, &g, "b", &findings, Some(200));
    let mid = middle(&s, "b");
    assert_eq!(mid.w, bare, "the card at its width without findings");
    assert_eq!(s.width, plain.width - was + bare, "the columns alone");
    // The finding line takes the room of the card without findings, not less.
    fills(
        mid.lines.last().unwrap(),
        middle(&plain, "b").lines.last().unwrap(),
        bare - 2.0 * PAD,
    );
}

/// D323: the cut changes no line count, height, hover text, section, box or edge.
#[test]
fn sides_width_keeps_line_count_height_hover_boxes_and_edges() {
    let (c, g, findings) = wide_card();
    let plain = scene(&c, &g, "b", &findings);
    for bound in [plain.width as u32 - 40, plain.width as u32 - 100, 200] {
        let s = scene_within(&c, &g, "b", &findings, Some(bound));
        let (mid, was) = (middle(&s, "b"), middle(&plain, "b"));
        assert_eq!(mid.lines.len(), was.lines.len(), "{bound}: line count");
        assert_eq!(mid.h, was.h, "{bound}: card height");
        assert_eq!(s.height, plain.height, "{bound}: scene height");
        assert_eq!(mid.title, was.title, "{bound}: hover text");
        assert!(
            mid.title
                .contains("far beyond the outer shoal and past the northern reef"),
            "the hover text holds the whole finding: {}",
            mid.title
        );
        let boxes = |s: &Scene| -> Vec<(String, Option<String>, f64)> {
            s.boxes
                .iter()
                .map(|b| (b.id.clone(), b.parent.clone(), b.h))
                .collect()
        };
        assert_eq!(
            boxes(&s),
            boxes(&plain),
            "{bound}: boxes, sections, heights"
        );
        let edges = |s: &Scene| -> Vec<(String, String, String, String)> {
            s.edges
                .iter()
                .map(|e| (e.id.clone(), e.from.clone(), e.to.clone(), e.label.clone()))
                .collect()
        };
        assert_eq!(edges(&s), edges(&plain), "{bound}: edges");
        assert_eq!(s.marks.len(), plain.marks.len(), "{bound}: marks");
    }
}

/// D378: the cut card's floor counts its finding marks. A part with seven findings numbered past
/// 999 and no callers, so the card stands at the left margin: at every bound, down to 1, each of
/// its marks (D255, from the top right corner) starts on the card, past its left inset, and
/// none starts left of x 0; the card is never wider than without the bound.
#[test]
fn sides_width_floor_holds_the_marks_of_many_findings_with_no_callers() {
    let c = class("{ by: kind }");
    let doc = document(
        &[("b", beacon(Some("lamp"))), ("c1", beacon(Some("buoy")))],
        &[link("b", "c1", Some("warn"), None)],
    );
    let g = graph_of(&c, &doc);
    let mut findings: Vec<Finding> = (0..999).map(|_| finding("part:c1", &[])).collect();
    findings.extend((0..7).map(|k| Finding {
        message: format!("lamp {k} is dark past the second bend of the outer channel"),
        ..finding("part:b", &[])
    }));
    let plain = scene(&c, &g, "b", &findings);
    let was = middle(&plain, "b").clone();
    assert!(
        plain.boxes.iter().all(|b| b.x >= was.x),
        "no callers: the card is the leftmost box"
    );
    let bare = middle(&scene(&c, &g, "b", &[]), "b").w;
    let marks = |s: &Scene| -> Vec<(usize, f64, f64)> {
        s.marks
            .iter()
            .filter(|m| m.subject == "part:b")
            .map(|m| (m.finding, m.x - m.w / 2.0, m.x + m.w / 2.0))
            .collect()
    };
    assert_eq!(marks(&plain).len(), 7);
    let first = marks(&plain).iter().map(|m| m.1).fold(f64::MAX, f64::min);
    let need = was.x + was.w - first + PAD;
    assert!(
        need > bare,
        "the marks need more than the card without findings"
    );
    let mut bounds: Vec<u32> = (1..plain.width as u32).step_by(37).collect();
    bounds.push(plain.width as u32 - 1);
    for bound in bounds {
        let s = scene_within(&c, &g, "b", &findings, Some(bound));
        let card = middle(&s, "b");
        assert!(card.w <= was.w, "{bound}: the card is not widened");
        assert!(
            card.w >= need.floor(),
            "{bound}: card {} px under the {need} px its marks need",
            card.w
        );
        for (n, from, to) in marks(&s) {
            assert!(
                from >= card.x + PAD - 0.1 && from >= 0.0 && to <= card.x + card.w,
                "{bound}: mark {n} at {from}..{to} on a card at {}..{}",
                card.x,
                card.x + card.w
            );
        }
    }
}
