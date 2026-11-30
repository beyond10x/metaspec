//! The layout `cards` (story:region-overview, D232, D233): one card per region (the outermost
//! `in` holders that `collapse` collapses), per group and per other shown part, no edge and no
//! badge; a region card holds the region lines, the text of the `summary` field and the names of
//! the sequences whose steps touch the region or a part inside it; a group card its members (the
//! first 6, then `+<k> more`). Bands from the top: entries, regions reached from an entry, other
//! regions, groups, the rest, each wrapped by `wrap`. A card opens the drill view of its region
//! or group. Invented words only: blocks `plot` (a region), `stall`, `gatehouse`, `visitor`,
//! `kiosk` (field `make`), `mainland`; links `haul`, `ring`, `post`; the region field `note`.

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Band, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const VIEW: &str = "{ id: v, title: Overview, layout: cards, collapse: { blocks: [plot], groups: [{ block: kiosk, by: make }] }, cards: { summary: note, entries: [gatehouse, visitor] } }";

/// A class whose only view is `view`, with sequences `trips` of entries `{label, route}`.
fn class(view: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, sequences: {{ at: trips, name: label, steps: route }}, views: [{view}] }}\n"
    );
    manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0)
}

/// The gatehouse `g` and the visitor `v1` (entries); regions `p1` (3 stalls, `note: north
/// row`), `p2` (2 stalls) and `p3` (1 stall); 4 kiosks, 2 of make `a` and 2 of make `b`; the
/// mainland `m1`. `g` hauls to a stall of `p1`, a stall of `p1` rings a stall of `p2`, two
/// stalls of `p1` ring each other; kiosks and a stall of `p2` post to `m1`. Nothing links to
/// `p3`.
fn document() -> Value {
    json!({
        "n": "market",
        "parts": {
            "g": {"block": "gatehouse"},
            "v1": {"block": "visitor"},
            "p1": {"block": "plot", "note": "north row"},
            "s1": {"block": "stall", "in": "p1"},
            "s2": {"block": "stall", "in": "p1"},
            "s3": {"block": "stall", "in": "p1"},
            "p2": {"block": "plot", "note": "south row"},
            "s4": {"block": "stall", "in": "p2"},
            "s5": {"block": "stall", "in": "p2"},
            "p3": {"block": "plot"},
            "s6": {"block": "stall", "in": "p3"},
            "l1": {"block": "kiosk", "make": "a"},
            "l2": {"block": "kiosk", "make": "a"},
            "l3": {"block": "kiosk", "make": "b"},
            "l4": {"block": "kiosk", "make": "b"},
            "m1": {"block": "mainland"},
        },
        "links": [
            {"from": "g", "to": "s1", "carries": "haul"},
            {"from": "s1", "to": "s2", "carries": "ring"},
            {"from": "s2", "to": "s4", "carries": "ring"},
            {"from": "l1", "to": "m1", "carries": "post"},
            {"from": "l3", "to": "m1", "carries": "post"},
            {"from": "s5", "to": "m1", "carries": "post"},
        ],
        "trips": [
            {"label": "t1", "route": ["g->s1", "s1->s2"]},
            {"label": "t2", "route": ["s2->s4"]},
            {"label": "t3", "route": ["l1->m1"]},
        ],
    })
}

fn graph_of(c: &DocumentClass, doc: &Value) -> Graph {
    graph::read(c, "d/x.yaml", doc)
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

/// Each band's title and the ids of its boxes, top to bottom.
fn bands(s: &Scene) -> Vec<(String, Vec<String>)> {
    s.rows
        .iter()
        .map(|band| {
            (
                band.title.clone(),
                boxes_in(s, band).iter().map(|b| b.id.clone()).collect(),
            )
        })
        .collect()
}

fn card<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    s.boxes
        .iter()
        .find(|b| b.id == id)
        .unwrap_or_else(|| panic!("no card {id}"))
}

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn overview_card_holds_members_summary_and_findings() {
    // A finding on a stall of p1 and one on the link between two of its stalls: inside p1.
    let findings = [
        finding("part:s3"),
        finding("link:s1->s2:ring"),
        finding("part:m1"),
    ];
    let s = scene(VIEW, &document(), &findings);
    assert_eq!(s.view.layout, "cards");
    let p1 = card(&s, "p1");
    let c = p1.collapsed.as_ref().expect("a region card");
    assert_eq!(c.parts, 3);
    assert_eq!(c.findings, [1, 2]);
    assert_eq!(c.view, "v/p1");
    assert_eq!(c.summary.as_deref(), Some("north row"));
    for line in ["3 parts inside", "2 findings inside", "north row"] {
        assert!(
            p1.lines.iter().any(|l| l == line),
            "{line} in {:?}",
            p1.lines
        );
    }
    // A region without the summary field has no summary line; p3 has no finding inside.
    let p3 = card(&s, "p3");
    assert_eq!(p3.collapsed.as_ref().unwrap().summary, None);
    assert!(
        !p3.lines.iter().any(|l| l.contains("finding")),
        "{:?}",
        p3.lines
    );
    // No edge, no badge; a finding about a part with a card of its own marks that card.
    assert!(s.edges.is_empty(), "{:?}", s.edges);
    assert!(s.badges.is_empty());
    assert_eq!(card(&s, "m1").findings, [3]);
    assert_eq!(s.marks.iter().map(|m| m.finding).collect::<Vec<_>>(), [3]);
    // One card per region, group and other part; nothing inside a region is a card.
    let mut ids: Vec<&str> = s.boxes.iter().map(|b| b.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        ["g", "kiosk=a", "kiosk=b", "m1", "p1", "p2", "p3", "v1"]
    );
}

#[test]
fn overview_bands_derive_from_reach() {
    let s = scene(VIEW, &document(), &[]);
    assert_eq!(
        bands(&s),
        [
            (String::from("entries"), owned(&["g", "v1"])),
            (String::from("reached from an entry"), owned(&["p1"])),
            (String::from("other regions"), owned(&["p2", "p3"])),
            (String::from("groups"), owned(&["kiosk=a", "kiosk=b"])),
            (String::from("other parts"), owned(&["m1"])),
        ]
    );
    // Bands do not overlap and run top to bottom.
    for pair in s.rows.windows(2) {
        assert!(pair[0].y + pair[0].h <= pair[1].y, "{pair:?}");
    }
    // Without entries every region is in the band of other regions; the gatehouse and the
    // visitor are other parts.
    let plain = VIEW.replace(", entries: [gatehouse, visitor]", "");
    let s = scene(&plain, &document(), &[]);
    assert_eq!(
        bands(&s),
        [
            (String::from("other regions"), owned(&["p1", "p2", "p3"])),
            (String::from("groups"), owned(&["kiosk=a", "kiosk=b"])),
            (String::from("other parts"), owned(&["g", "v1", "m1"])),
        ]
    );
}

#[test]
fn overview_bands_wrap() {
    let wrapped = VIEW.replace("layout: cards,", "layout: cards, wrap: 2,");
    let mut doc = document();
    doc["parts"]["p4"] = json!({"block": "plot"});
    doc["parts"]["s7"] = json!({"block": "stall", "in": "p4"});
    let s = scene(&wrapped, &doc, &[]);
    let titles: Vec<(String, Vec<String>)> = bands(&s);
    assert_eq!(
        titles[2..4],
        [
            (String::from("other regions (1/2)"), owned(&["p2", "p3"])),
            (String::from("other regions (2/2)"), owned(&["p4"])),
        ]
    );
    assert!(bands(&s).iter().all(|(_, ids)| ids.len() <= 2));
}

#[test]
fn overview_outside_parts_sit_in_their_own_bands() {
    let mut doc = document();
    for k in 5..=12 {
        doc["parts"][format!("l{k}")] = json!({"block": "kiosk", "make": "c"});
    }
    let s = scene(VIEW, &doc, &[]);
    let a = card(&s, "kiosk=a");
    let c = a.collapsed.as_ref().expect("a group card");
    assert_eq!(c.members, ["l1", "l2"]);
    assert!(a.lines.contains(&String::from("2 parts")), "{:?}", a.lines);
    assert!(
        a.lines.ends_with(&owned(&["l1", "l2"])),
        "the member names as lines: {:?}",
        a.lines
    );
    assert_eq!(c.view, "v/kiosk=a");
    // Eight members: the first six by name, then the count of the rest.
    let many = card(&s, "kiosk=c");
    assert!(
        many.lines
            .ends_with(&owned(&["l5", "l6", "l7", "l8", "l9", "l10", "+2 more"])),
        "{:?}",
        many.lines
    );
    assert_eq!(many.collapsed.as_ref().unwrap().members.len(), 8);
    let groups = bands(&s)
        .into_iter()
        .find(|(t, _)| t == "groups")
        .expect("a band of groups");
    assert_eq!(groups.1, owned(&["kiosk=a", "kiosk=b", "kiosk=c"]));
    assert_eq!(
        bands(&s).last().map(|(t, ids)| (t.as_str(), ids.clone())),
        Some(("other parts", owned(&["m1"])))
    );
}

#[test]
fn overview_sequences_name_the_sequences_through_the_region() {
    let s = scene(VIEW, &document(), &[]);
    let names = |id: &str| card(&s, id).collapsed.as_ref().unwrap().sequences.clone();
    // t1 steps into p1 and inside it; t2 leaves p1 for p2; t3 touches no region.
    assert_eq!(names("p1"), ["t1", "t2"]);
    assert_eq!(names("p2"), ["t2"]);
    assert!(names("p3").is_empty());
    assert!(
        card(&s, "p1")
            .lines
            .iter()
            .any(|l| l.contains("t1") && l.contains("t2")),
        "{:?}",
        card(&s, "p1").lines
    );
    // A document without sequences names none.
    let mut doc = document();
    doc.as_object_mut().unwrap().remove("trips");
    let s = scene(VIEW, &doc, &[]);
    assert!(
        s.boxes
            .iter()
            .filter_map(|b| b.collapsed.as_ref())
            .all(|c| c.sequences.is_empty())
    );
}

#[test]
fn overview_cards_draw_no_edges_and_open_drill_views() {
    // Even with hubs declared a cards scene draws no edge and no badge.
    let hubbed = VIEW.replace("layout: cards,", "layout: cards, hubs: { in_degree: 1 },");
    let c = class(&hubbed);
    let g = graph_of(&c, &document());
    let views = views_of(&c, &g);
    let ids: Vec<&str> = views.iter().map(|v| v.id.as_str()).collect();
    assert!(!ids.contains(&"v/edges"), "{ids:?}");
    let s = layout(&g, view_of(&views, "v"), &Style::default(), &[]);
    assert!(s.edges.is_empty() && s.badges.is_empty());
    assert!(s.boxes.iter().all(|b| !b.hub));
    // Each card of a region or group opens a drill view drawn in rows with its parts and links.
    for b in s.boxes.iter().filter(|b| b.collapsed.is_some()) {
        let drill = view_of(&views, &b.collapsed.as_ref().unwrap().view);
        assert_eq!(drill.layout, Layout::Rows, "{}", drill.id);
        assert!(drill.cards.is_none());
        let d = layout(&g, drill, &Style::default(), &[]);
        assert!(!d.boxes.is_empty(), "{}", drill.id);
    }
    let p1 = layout(&g, view_of(&views, "v/p1"), &Style::default(), &[]);
    assert_eq!(p1.edges.len(), 1, "the link between two stalls of p1");
    // The links between cards are drawn in no view of the cards: the implicit view follows.
    assert!(views.iter().any(|v| v.implicit), "{ids:?}");
}

#[test]
fn overview_cards_take_no_selection_but_the_views() {
    // `blocks` selects the parts the cards stand for, as in any other view.
    let only = VIEW.replace(
        "layout: cards,",
        "layout: cards, blocks: [plot, stall, mainland],",
    );
    let s = scene(&only, &document(), &[]);
    let mut ids: Vec<&str> = s.boxes.iter().map(|b| b.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["m1", "p1", "p2", "p3"]);
}
