//! Adversary cases of the link from a container to a part directly inside it in `nested`
//! (D315): the gap under the head is reserved in a dry run, and the final placement must find
//! the label's room in it whatever else the scene holds: a label of another link placed before
//! it, a label wider than the container, containers nested in containers, many members, badges
//! of links to a hub on the container, and both directions of the link.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Hubs, Layout, RowsBy};
use metaspec_layout::scene::{Rect, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout};
use serde_json::json;
use std::collections::BTreeMap;

fn graph_with(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per } }\n";
    let m = manifest::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&m.documents[0], "d/x.yaml", &doc)
}

fn nested(hubs: Option<Hubs>) -> ViewSpec {
    ViewSpec {
        id: String::from("v"),
        title: String::from("V"),
        layout: Layout::Nested,
        rows: RowsBy::Layer,
        blocks: Vec::new(),
        carries: Vec::new(),
        r#where: Default::default(),
        hubs,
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

fn meets(r: &Rect, x: f64, y: f64, w: f64, h: f64) -> bool {
    r.x < x + w && x < r.x + r.w && r.y < y + h && y < r.y + r.h
}

fn within(r: &Rect, b: &SceneBox) -> bool {
    r.x >= b.x && r.x + r.w <= b.x + b.w && r.y >= b.y && r.y + r.h <= b.y + b.h
}

/// The head of each container: from its top to its highest part, drawn with `links` (every
/// link but those to a direct member, so badges stay in the head).
fn heads(
    parts: &serde_json::Value,
    links: serde_json::Value,
    view: &ViewSpec,
) -> BTreeMap<String, f64> {
    let s = layout(
        &graph_with(parts.clone(), links),
        view,
        &Style::default(),
        &[],
    );
    let mut out = BTreeMap::new();
    for c in s.boxes.iter().filter(|b| b.container) {
        let top = s
            .boxes
            .iter()
            .filter(|b| b.parent.as_deref() == Some(c.id.as_str()))
            .map(|b| b.y)
            .fold(f64::INFINITY, f64::min);
        out.insert(c.id.clone(), top - c.y);
    }
    out
}

/// What is wrong with each link from a container to a part directly inside it (D315): its
/// stub does not reach from the member into the container's head, or is shorter than its label
/// is high; its label is not inside the container, covers the container's head, covers a box
/// the container is not inside, a badge, or another label.
fn faults(s: &Scene, head: &BTreeMap<String, f64>) -> (usize, Vec<String>) {
    let of = |id: &str| s.boxes.iter().find(|b| b.id == id && !b.ghost);
    let mut n = 0;
    let mut out = Vec::new();
    for e in &s.edges {
        let (Some(a), Some(b)) = (of(&e.from), of(&e.to)) else {
            continue;
        };
        let (outer, inner) = if b.parent.as_deref() == Some(a.id.as_str()) {
            (a, b)
        } else if a.parent.as_deref() == Some(b.id.as_str()) {
            (b, a)
        } else {
            continue;
        };
        n += 1;
        let r = &e.label_at;
        let ys: Vec<f64> = e.points.iter().map(|p| p[1]).collect();
        let (top, low) = (
            ys.iter().copied().fold(f64::INFINITY, f64::min),
            ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        );
        if low - top < r.h {
            out.push(format!(
                "{}: stub {} shorter than its label {}",
                e.id,
                low - top,
                r.h
            ));
        }
        if top >= outer.y + head[&outer.id] || low != inner.y {
            out.push(format!(
                "{}: stub {top}..{low} does not span {}'s gap to {}",
                e.id, outer.id, inner.id
            ));
        }
        if !within(r, outer) {
            out.push(format!(
                "{}: label {r:?} not inside {} {:?}",
                e.id,
                outer.id,
                (outer.x, outer.y, outer.w, outer.h)
            ));
        }
        if r.y < outer.y + head[&outer.id] {
            out.push(format!(
                "{}: label {r:?} covers the head of {}",
                e.id, outer.id
            ));
        }
        let mut holders = vec![outer.id.clone()];
        let mut cur = outer.parent.clone();
        while let Some(p) = cur {
            holders.push(p.clone());
            cur = of(&p).and_then(|b| b.parent.clone());
        }
        for b in &s.boxes {
            if !holders.contains(&b.id) && meets(r, b.x, b.y, b.w, b.h) {
                out.push(format!("{}: label {r:?} covers the box {}", e.id, b.id));
            }
        }
        for g in &s.badges {
            if meets(r, g.at.x, g.at.y, g.at.w, g.at.h) {
                out.push(format!("{}: label covers the badge {}", e.id, g.id));
            }
        }
        for o in &s.edges {
            let q = &o.label_at;
            if o.id != e.id && meets(r, q.x, q.y, q.w, q.h) {
                out.push(format!("{}: label covers the label of {}", e.id, o.id));
            }
        }
    }
    (n, out)
}

fn check(parts: serde_json::Value, links: serde_json::Value, hubs: Option<Hubs>, want: usize) {
    let view = nested(hubs);
    let s = layout(
        &graph_with(parts.clone(), links.clone()),
        &view,
        &Style::default(),
        &[],
    );
    let parent = |id: &str| {
        s.boxes
            .iter()
            .find(|b| b.id == id)
            .and_then(|b| b.parent.clone())
    };
    let others: Vec<serde_json::Value> = links
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| {
            let (a, b) = (l["from"].as_str().unwrap(), l["to"].as_str().unwrap());
            parent(a).as_deref() != Some(b) && parent(b).as_deref() != Some(a)
        })
        .cloned()
        .collect();
    let head = heads(&parts, json!(others), &view);
    let (n, f) = faults(&s, &head);
    assert_eq!(
        n,
        want,
        "{:?}",
        s.edges.iter().map(|e| &e.id).collect::<Vec<_>>()
    );
    assert_eq!(
        f,
        Vec::<String>::new(),
        "{}",
        serde_json::to_string(&s.edges).unwrap()
    );
}

#[test]
fn member_links_adversary_a_sibling_label_placed_first_leaves_the_member_label_its_gap() {
    // The link between two parts of the container comes first in the document; its label's
    // first free place is the row above the parts, which is now the container's gap. The dry
    // run that sized the gap saw only the member labels.
    check(
        json!({
            "hold": { "block": "alpha" },
            "left": { "block": "bravo", "in": "hold" },
            "right": { "block": "bravo", "in": "hold" },
        }),
        json!([
            { "from": "left", "to": "right", "carries": "sibling_contract_name/1" },
            { "from": "hold", "to": "left", "carries": "member_contract_name/1" },
        ]),
        None,
        1,
    );
}

#[test]
fn member_links_adversary_a_label_wider_than_its_container_still_lies_inside_it() {
    // One small part, a long contract: the label does not fit the container's width. D332
    // (coordinator decision, 2026-11-29) changed what this case expects: such a label takes no
    // gap row, so the container and its part are drawn as without the link, and the label is
    // placed as before.
    let parts = json!({
        "hold": { "block": "alpha" },
        "a": { "block": "bravo", "in": "hold" },
    });
    let links = json!([
        { "from": "hold", "to": "a", "carries": "a_contract_with_a_name_far_wider_than_its_holder/1" },
    ]);
    let view = nested(None);
    let s = layout(
        &graph_with(parts.clone(), links),
        &view,
        &Style::default(),
        &[],
    );
    let bare = layout(&graph_with(parts, json!([])), &view, &Style::default(), &[]);
    let geometry = |s: &Scene| -> Vec<(String, f64, f64, f64, f64)> {
        s.boxes
            .iter()
            .map(|b| (b.id.clone(), b.x, b.y, b.w, b.h))
            .collect()
    };
    assert_eq!(
        geometry(&s),
        geometry(&bare),
        "a gap row for a label that fits no row"
    );
    assert_eq!(s.edges.len(), 1);
}

#[test]
fn member_links_adversary_nested_containers_with_member_links_at_both_levels() {
    check(
        json!({
            "outer": { "block": "alpha" },
            "mid": { "block": "alpha", "in": "outer" },
            "side": { "block": "bravo", "in": "outer" },
            "x": { "block": "bravo", "in": "mid" },
            "y": { "block": "bravo", "in": "mid" },
        }),
        json!([
            { "from": "outer", "to": "mid", "carries": "outer_to_mid_contract/1" },
            { "from": "mid", "to": "x", "carries": "mid_to_x_contract_name/1" },
            { "from": "y", "to": "mid", "carries": "y_to_mid_contract_name/1" },
            { "from": "outer", "to": "side", "carries": "outer_to_side/1" },
        ]),
        None,
        4,
    );
}

#[test]
fn member_links_adversary_four_members_with_long_labels() {
    check(
        json!({
            "hold": { "block": "alpha" },
            "a": { "block": "bravo", "in": "hold" },
            "b": { "block": "bravo", "in": "hold" },
            "c": { "block": "bravo", "in": "hold" },
            "d": { "block": "bravo", "in": "hold" },
        }),
        json!([
            { "from": "hold", "to": "a", "carries": "first_long_contract_name/1" },
            { "from": "hold", "to": "b", "carries": "second_long_contract_name/1" },
            { "from": "c", "to": "hold", "carries": "third_long_contract_name/1" },
            { "from": "hold", "to": "d", "carries": "fourth_long_contract_name/1" },
        ]),
        None,
        4,
    );
}

fn hub_view() -> Option<Hubs> {
    Some(Hubs {
        in_degree: None,
        parts: vec![String::from("hub")],
        blocks: Vec::new(),
    })
}

#[test]
fn member_links_adversary_badges_on_the_container_and_a_member_link() {
    // A badge no longer widens its box (D313): the container is as wide as its one part, and
    // the member label is short enough to fit it, so the gap sits under the badge rows.
    check(
        json!({
            "hold": { "block": "alpha" },
            "left": { "block": "bravo", "in": "hold" },
            "hub": { "block": "bravo" },
        }),
        json!([
            { "from": "hold", "to": "hub", "carries": "hub_contract_one/1" },
            { "from": "left", "to": "hub", "carries": "hub_contract_two/1" },
            { "from": "hold", "to": "left", "carries": "member_contract/1" },
        ]),
        hub_view(),
        1,
    );
}

#[test]
fn member_links_adversary_badges_on_the_container_and_a_member_label_wider_than_it() {
    // The badges of the container are cut to its width (D313), so they make no room for a
    // member label wider than the container: it takes no gap row (D332), and the container and
    // its part are drawn as without the link.
    let parts = json!({
        "hold": { "block": "alpha" },
        "left": { "block": "bravo", "in": "hold" },
        "hub": { "block": "bravo" },
    });
    let badges = json!([
        { "from": "hold", "to": "hub", "carries": "hub_contract_one/1" },
        { "from": "left", "to": "hub", "carries": "hub_contract_two/1" },
    ]);
    let mut links = badges.as_array().unwrap().clone();
    links.push(json!({ "from": "hold", "to": "left", "carries": "member_contract_name/1" }));
    let view = nested(hub_view());
    let s = layout(
        &graph_with(parts.clone(), json!(links)),
        &view,
        &Style::default(),
        &[],
    );
    let bare = layout(&graph_with(parts, badges), &view, &Style::default(), &[]);
    let geometry = |s: &Scene| -> Vec<(String, f64, f64, f64, f64)> {
        s.boxes
            .iter()
            .map(|b| (b.id.clone(), b.x, b.y, b.w, b.h))
            .collect()
    };
    let hold = s.boxes.iter().find(|b| b.id == "hold").unwrap();
    let e = s.edges.iter().find(|e| e.from == "hold").unwrap();
    assert!(e.label_at.w > hold.w, "{} fits {}", e.label_at.w, hold.w);
    assert_eq!(
        geometry(&s),
        geometry(&bare),
        "a gap row for a label that fits no row"
    );
    assert_eq!(s.badges.len(), 2);
    assert_eq!(s.edges.len(), 1);
}

#[test]
fn member_links_adversary_a_link_from_outside_placed_first_leaves_the_member_label_its_gap() {
    check(
        json!({
            "hold": { "block": "alpha" },
            "left": { "block": "bravo", "in": "hold" },
            "right": { "block": "bravo", "in": "hold" },
            "away": { "block": "bravo" },
        }),
        json!([
            { "from": "away", "to": "left", "carries": "from_outside_contract/1" },
            { "from": "right", "to": "hold", "carries": "member_contract_name/1" },
        ]),
        None,
        1,
    );
}

#[test]
fn member_links_adversary_the_member_label_sits_beside_its_stub_after_sibling_labels() {
    // The shape of a consumer's page: a container of three parts, two links between its parts
    // listed before the container's link to its first part (a ref is read after the links).
    // D315: the member label sits beside its stub in the gap, not across the stub.
    let parts = json!({
        "hold": { "block": "alpha" },
        "first": { "block": "bravo", "in": "hold" },
        "second": { "block": "bravo", "in": "hold" },
        "third": { "block": "bravo", "in": "hold" },
    });
    let links = json!([
        { "from": "first", "to": "third", "carries": "third_pool/1" },
        { "from": "first", "to": "second", "carries": "second_endpoint/1" },
        { "from": "hold", "to": "first", "carries": "member_endpoint/1" },
    ]);
    let s = layout(
        &graph_with(parts, links),
        &nested(None),
        &Style::default(),
        &[],
    );
    let e = s.edges.iter().find(|e| e.from == "hold").unwrap();
    let (sx, r) = (e.points[0][0], &e.label_at);
    let (y0, y1) = (
        e.points[0][1].min(e.points[1][1]),
        e.points[0][1].max(e.points[1][1]),
    );
    assert!(
        !(r.x < sx && sx < r.x + r.w && r.y < y1 && y0 < r.y + r.h),
        "label {r:?} lies across its own stub at x={sx}: {}",
        serde_json::to_string(&s.edges).unwrap()
    );
}

#[test]
fn member_links_adversary_a_grandparent_label_covers_no_box_text_and_no_label() {
    // D316 leaves the link to a grandchild as it was; it must not be made worse by the gap of
    // the grandparent's link to its direct member: its label covers no box text (a part without
    // parts, the head of a container drawn without links) and no other label.
    let parts = json!({
        "outer": { "block": "alpha" },
        "mid": { "block": "alpha", "in": "outer" },
        "x": { "block": "bravo", "in": "mid" },
    });
    let links = json!([
        { "from": "outer", "to": "mid", "carries": "outer_to_mid_contract/1" },
        { "from": "outer", "to": "x", "carries": "outer_to_grandchild/1" },
    ]);
    let head = heads(&parts, json!([]), &nested(None));
    let s = layout(
        &graph_with(parts, links),
        &nested(None),
        &Style::default(),
        &[],
    );
    let e = s.edges.iter().find(|e| e.to == "x").unwrap();
    let r = &e.label_at;
    let mut f = Vec::new();
    for b in &s.boxes {
        let h = if b.container { head[&b.id] } else { b.h };
        if meets(r, b.x, b.y, b.w, h) {
            f.push(format!("covers the text of {}", b.id));
        }
    }
    for o in s.edges.iter().filter(|o| o.id != e.id) {
        let q = &o.label_at;
        if meets(r, q.x, q.y, q.w, q.h) {
            f.push(format!("covers the label of {}", o.id));
        }
    }
    assert_eq!(
        f,
        Vec::<String>::new(),
        "{}",
        serde_json::to_string(&s).unwrap()
    );
}
