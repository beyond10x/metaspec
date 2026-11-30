//! Adversary cases of story:badge-width (D313): a badge cut to its caller's box still carries the
//! marks of its link's findings, and its marks and drawn label stay on the pill and in the box.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Hubs, Layout, RowsBy};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::Scene;
use metaspec_layout::{PAD, Style, ViewSpec, layout, mark_width, svg, text};
use serde_json::json;
use std::collections::BTreeMap;

fn graph_of(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per } }\n";
    let m = manifest::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&m.documents[0], "d/x.yaml", &doc)
}

fn view(layout_: Layout) -> ViewSpec {
    ViewSpec {
        id: String::from("v"),
        title: String::from("V"),
        layout: layout_,
        rows: RowsBy::Layer,
        blocks: Vec::new(),
        carries: Vec::new(),
        r#where: Default::default(),
        hubs: Some(Hubs {
            parts: vec![String::from("hub")],
            ..Default::default()
        }),
        collapse: None,
        region: None,
        group: None,
        apart: None,
        of: None,
        wrap: None,
        wrap_width: None,
        order: Vec::new(),
        route: metaspec_core::manifest::Route::Layered,
        targets: None,
        cells: None,
        implicit: false,
        bind: None,
        cards: None,
    }
}

fn findings_on(link: &str, n: usize) -> Vec<Finding> {
    (0..n)
        .map(|i| Finding {
            rule: format!("rule-{i}"),
            gate: true,
            subject: format!("link:{link}"),
            message: String::from("m"),
            not_run: false,
            outcome: None,
            fields: BTreeMap::new(),
        })
        .collect()
}

/// The text of the `<text>` of the badge of link `id` in an SVG.
fn badge_text(drawn: &str, id: &str) -> String {
    let key = format!("data-id=\"{}\"", id.replace('>', "&gt;"));
    let at = drawn.find(&key).unwrap_or_else(|| panic!("no badge {id}"));
    let g = &drawn[at..at + drawn[at..].find("</g>").unwrap()];
    let t = g.find("<text").unwrap();
    let from = t + g[t..].find('>').unwrap() + 1;
    g[from..from + g[from..].find("</").unwrap()].to_string()
}

/// Every badge's marks lie on its pill and inside its caller's box, and its drawn label lies on
/// the pill right of its marks (`svg` centres it in `at.w - marks`).
fn assert_badges_hold_their_marks(s: &Scene, what: &str) {
    assert!(!s.badges.is_empty(), "{what}: a badge drawn");
    let drawn = svg::svg(s, "v");
    for b in &s.badges {
        let r = &b.at;
        let caller = s.boxes.iter().find(|x| x.id == b.from).unwrap();
        assert!(
            !b.findings.is_empty(),
            "{what} {}: the badge carries findings",
            b.id
        );
        for m in s.marks.iter().filter(|m| b.findings.contains(&m.finding)) {
            assert!(
                m.x + m.w / 2.0 <= r.x + r.w + 0.05,
                "{what} {}: the mark of finding {} ends at {} beyond its pill {r:?}",
                b.id,
                m.finding,
                m.x + m.w / 2.0
            );
            assert!(
                m.x + m.w / 2.0 <= caller.x + caller.w + 0.05,
                "{what} {}: the mark of finding {} ends at {} beyond its caller's box (x {} w {})",
                b.id,
                m.finding,
                m.x + m.w / 2.0,
                caller.x,
                caller.w
            );
        }
        let marks: f64 = b.findings.iter().map(|&n| mark_width(n) + 3.0).sum();
        let label = badge_text(&drawn, &b.id);
        let w = text::width(&label, 11.0, false);
        assert!(
            w <= r.w - marks + 0.05,
            "{what} {}: the label {label:?} ({w} px) does not fit the {} px the pill of {} px leaves right of its marks",
            b.id,
            r.w - marks,
            r.w
        );
    }
}

/// A part with five findings on its link to a hub, in a box of the narrowest width: the badge is
/// cut to the box's room (92 px) and its five marks (about 113 px) leave the pill and the box.
#[test]
fn hub_badge_cut_to_its_box_keeps_the_marks_of_five_findings_inside_the_box() {
    let g = graph_of(
        json!({
            "a": { "block": "lima" },
            "hub": { "block": "kilo" },
        }),
        json!([{ "from": "a", "to": "hub", "carries": "x" }]),
    );
    let f = findings_on("a->hub:x", 5);
    for l in [Layout::Nested, Layout::Rows] {
        let s = layout(&g, &view(l), &Style::default(), &f);
        let a = s.boxes.iter().find(|b| b.id == "a").unwrap();
        // D325: the box keeps its width without hubs (112) unless the cut badge's least width
        // (its five marks, 14 px and `…`) with the box's padding is wider; then it grows to that.
        let least = (metaspec_layout::badge_min(&[1, 2, 3, 4, 5]) + 2.0 * PAD).max(112.0);
        assert!(
            (a.w - least).abs() < 0.05,
            "{l:?}: the box grows only to hold the marks, the padding and `…` (D325), to {least}, got {}",
            a.w
        );
        assert!(
            (s.badges[0].at.w - (a.w - 2.0 * PAD)).abs() < 0.05,
            "{l:?}: the badge is cut to the room"
        );
        assert_badges_hold_their_marks(&s, &format!("{l:?}"));
    }
}

/// A part drawn inside its `per` host by the layout `rows` (room 72 px) with three findings on its
/// link to a hub: the marks take about 68 px, and the label `…` is drawn over the last mark and
/// past the pill's right end.
#[test]
fn hub_badge_of_a_part_inside_its_host_draws_its_cut_label_beside_three_marks() {
    let g = graph_of(
        json!({
            "host": { "block": "lima" },
            "inner": { "block": "lima", "per": "host" },
            "hub": { "block": "kilo" },
        }),
        json!([{ "from": "inner", "to": "hub", "carries": "x" }]),
    );
    let f = findings_on("inner->hub:x", 3);
    let s = layout(&g, &view(Layout::Rows), &Style::default(), &f);
    let inner = s.boxes.iter().find(|b| b.id == "inner").unwrap();
    assert_eq!(
        inner.parent.as_deref(),
        Some("host"),
        "drawn inside its host"
    );
    assert_badges_hold_their_marks(&s, "rows inside a host");
}
