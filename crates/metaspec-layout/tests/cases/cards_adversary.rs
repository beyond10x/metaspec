//! Adversary cases of the layout `cards` (story:region-overview, D232): the boundaries the cases
//! of `cards.rs` do not reach. A group of exactly 6 and of 7 members; a region inside a region
//! and a cycle of `in` under `collapse: all`; the sequences of a card through a step that names
//! no link, a part of a nested region and two regions; a summary that is a number, several
//! lines, a list or blank; findings inside counted once each; a region of an entry block; a
//! reach through a link the view's `carries` hides. Invented words only: blocks `plot`, `stall`,
//! `gatehouse`, `kiosk` (field `make`); links `haul`, `ring`; the region field `note`.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Scene, SceneBox};
use metaspec_layout::{Style, layout, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn class(view: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, sequences: {{ at: trips, name: label, steps: route }}, views: [{view}] }}\n"
    );
    manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0)
}

fn finding(subject: &str) -> Finding {
    Finding {
        rule: String::from("q"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("m"),
        not_run: false,
        outcome: None,
        fields: BTreeMap::new(),
    }
}

fn scene(view: &str, doc: &Value, findings: &[Finding]) -> Scene {
    let c = class(view);
    let g: Graph = graph::read(&c, "d/x.yaml", doc);
    let views = views_of(&c, &g);
    let v = views.iter().find(|v| v.id == "v").expect("the view v");
    layout(&g, v, &Style::default(), findings)
}

fn card<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    s.boxes
        .iter()
        .find(|b| b.id == id)
        .unwrap_or_else(|| panic!("no card {id}: {:?}", ids(s)))
}

fn ids(s: &Scene) -> Vec<String> {
    let mut out: Vec<String> = s.boxes.iter().map(|b| b.id.clone()).collect();
    out.sort();
    out
}

/// The title of the band whose rows hold the card `id`.
fn band_of(s: &Scene, id: &str) -> String {
    let b = card(s, id);
    s.rows
        .iter()
        .find(|r| b.y >= r.y && b.y < r.y + r.h)
        .map(|r| r.title.clone())
        .unwrap_or_default()
}

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn overview_adv_group_card_names_six_members_and_counts_from_the_seventh() {
    let view = "{ id: v, title: V, layout: cards, collapse: { blocks: [plot], groups: [{ block: kiosk, by: make }] } }";
    let mut parts = serde_json::Map::new();
    for k in 1..=6 {
        parts.insert(format!("a{k}"), json!({"block": "kiosk", "make": "a"}));
    }
    for k in 1..=7 {
        parts.insert(format!("b{k}"), json!({"block": "kiosk", "make": "b"}));
    }
    let s = scene(view, &json!({"n": "x", "parts": parts, "links": []}), &[]);
    let six = card(&s, "kiosk=a");
    assert!(
        six.lines
            .ends_with(&owned(&["a1", "a2", "a3", "a4", "a5", "a6"])),
        "{:?}",
        six.lines
    );
    assert!(
        !six.lines.iter().any(|l| l.contains("more")),
        "{:?}",
        six.lines
    );
    let seven = card(&s, "kiosk=b");
    assert!(
        seven
            .lines
            .ends_with(&owned(&["b1", "b2", "b3", "b4", "b5", "b6", "+1 more"])),
        "{:?}",
        seven.lines
    );
    assert_eq!(seven.collapsed.as_ref().unwrap().members.len(), 7);
}

#[test]
fn overview_adv_nested_region_is_inside_the_outer_card_and_a_cycle_makes_no_region() {
    let view = "{ id: v, title: V, layout: cards, collapse: all }";
    let doc = json!({
        "n": "x",
        "parts": {
            "o": {"block": "plot"},
            "p": {"block": "plot", "in": "o"},
            "s1": {"block": "stall", "in": "p"},
            "s2": {"block": "stall", "in": "o"},
            "a": {"block": "stall", "in": "b"},
            "b": {"block": "stall", "in": "a"},
            "c": {"block": "stall", "in": "a"},
            "x": {"block": "stall"},
        },
        "links": [],
    });
    let s = scene(view, &doc, &[]);
    assert_eq!(ids(&s), ["a", "b", "c", "o", "x"]);
    let o = card(&s, "o")
        .collapsed
        .as_ref()
        .expect("o is a region card");
    assert_eq!(o.parts, 3);
    assert_eq!(o.view, "v/o");
    for id in ["a", "b", "c", "x"] {
        assert!(card(&s, id).collapsed.is_none(), "{id} is a part card");
        assert_eq!(band_of(&s, id), "other parts", "{id}");
    }
}

#[test]
fn overview_adv_sequences_through_nested_members_unresolved_steps_and_two_regions() {
    let view = "{ id: v, title: V, layout: cards, collapse: all }";
    let doc = json!({
        "n": "x",
        "parts": {
            "o": {"block": "plot"},
            "p": {"block": "plot", "in": "o"},
            "s1": {"block": "stall", "in": "p"},
            "q": {"block": "plot"},
            "s3": {"block": "stall", "in": "q"},
            "x": {"block": "stall"},
        },
        "links": [
            {"from": "s1", "to": "s3", "carries": "ring"},
        ],
        "trips": [
            {"label": "deep", "route": ["zz->s1"]},
            {"label": "both", "route": ["s1->s3:ring"]},
            {"label": "none", "route": ["x", "x->zz"]},
        ],
    });
    let s = scene(view, &doc, &[]);
    let names = |id: &str| card(&s, id).collapsed.as_ref().unwrap().sequences.clone();
    assert_eq!(names("o"), ["deep", "both"]);
    assert_eq!(names("q"), ["both"]);
}

#[test]
fn overview_adv_summary_of_a_number_several_lines_a_list_and_blank() {
    let view = "{ id: v, title: V, layout: cards, collapse: all, cards: { summary: note } }";
    let doc = json!({
        "n": "x",
        "parts": {
            "p1": {"block": "plot", "note": 3},
            "s1": {"block": "stall", "in": "p1"},
            "p2": {"block": "plot", "note": "north\nrow"},
            "s2": {"block": "stall", "in": "p2"},
            "p3": {"block": "plot", "note": ["a", "b"]},
            "s3": {"block": "stall", "in": "p3"},
            "p4": {"block": "plot", "note": "   "},
            "s4": {"block": "stall", "in": "p4"},
        },
        "links": [],
    });
    let s = scene(view, &doc, &[]);
    let summary = |id: &str| card(&s, id).collapsed.as_ref().unwrap().summary.clone();
    assert_eq!(summary("p1").as_deref(), Some("3"));
    assert!(card(&s, "p1").lines.iter().any(|l| l == "3"));
    assert!(
        card(&s, "p2").lines.iter().any(|l| l == "north row"),
        "{:?}",
        card(&s, "p2").lines
    );
    assert!(card(&s, "p2").lines.iter().all(|l| !l.contains('\n')));
    assert_eq!(summary("p3"), None);
    assert_eq!(summary("p4"), None);
}

#[test]
fn overview_adv_findings_inside_count_a_link_and_its_two_ends_once_each() {
    let view = "{ id: v, title: V, layout: cards, collapse: all }";
    let doc = json!({
        "n": "x",
        "parts": {
            "p1": {"block": "plot"},
            "s1": {"block": "stall", "in": "p1"},
            "s2": {"block": "stall", "in": "p1"},
            "x": {"block": "stall"},
        },
        "links": [
            {"from": "s1", "to": "s2", "carries": "ring"},
            {"from": "x", "to": "s1", "carries": "haul"},
        ],
    });
    let findings = [
        finding("link:s1->s2:ring"),
        finding("part:s1"),
        finding("part:s2"),
        finding("part:s1"),
        finding("link:x->s1:haul"),
    ];
    let s = scene(view, &doc, &findings);
    let p1 = card(&s, "p1");
    assert_eq!(p1.collapsed.as_ref().unwrap().findings, [1, 2, 3, 4]);
    assert!(
        p1.lines.iter().any(|l| l == "4 findings inside"),
        "{:?}",
        p1.lines
    );
    assert!(s.edges.is_empty() && s.badges.is_empty());
}

#[test]
fn overview_adv_a_region_of_an_entry_block_is_one_card() {
    let view =
        "{ id: v, title: V, layout: cards, collapse: all, cards: { entries: [plot, gatehouse] } }";
    let doc = json!({
        "n": "x",
        "parts": {
            "g": {"block": "gatehouse"},
            "p1": {"block": "plot"},
            "s1": {"block": "stall", "in": "p1"},
            "p2": {"block": "plot"},
            "s2": {"block": "stall", "in": "p2"},
        },
        "links": [
            {"from": "g", "to": "s2", "carries": "haul"},
        ],
    });
    let s = scene(view, &doc, &[]);
    assert_eq!(ids(&s), ["g", "p1", "p2"]);
    assert_eq!(band_of(&s, "g"), "entries");
    assert_eq!(band_of(&s, "p2"), "reached from an entry");
}

#[test]
fn overview_adv_hub_block_in_groups_makes_a_group_card() {
    let view = "{ id: v, title: V, layout: cards, hubs: { blocks: [kiosk] }, collapse: { blocks: [plot], groups: [{ block: kiosk, by: make }] } }";
    let doc = json!({
        "n": "x",
        "parts": {
            "l1": {"block": "kiosk", "make": "a"},
            "l2": {"block": "kiosk", "make": "a"},
        },
        "links": [],
    });
    let s = scene(view, &doc, &[]);
    assert_eq!(ids(&s), ["kiosk=a"]);
    assert_eq!(band_of(&s, "kiosk=a"), "groups");
}

#[test]
fn overview_adv_a_link_the_view_does_not_carry_reaches_no_region() {
    let view = "{ id: v, title: V, layout: cards, carries: [ring], collapse: all, cards: { entries: [gatehouse] } }";
    let doc = json!({
        "n": "x",
        "parts": {
            "g": {"block": "gatehouse"},
            "p1": {"block": "plot"},
            "s1": {"block": "stall", "in": "p1"},
            "s2": {"block": "stall", "in": "p1"},
        },
        "links": [
            {"from": "g", "to": "s1", "carries": "haul"},
            {"from": "s1", "to": "s2", "carries": "ring"},
        ],
    });
    let s = scene(view, &doc, &[]);
    assert_eq!(band_of(&s, "g"), "entries");
    assert_eq!(band_of(&s, "p1"), "other regions");
}
