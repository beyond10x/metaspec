//! Block groups: a view with `collapse: { groups: [...] }` draws the parts of a block that sit in
//! no region as one box per block, or per value of one part field, with the number of its parts;
//! the links of its parts roll up as for a collapsed region, and the view `<view>/<box id>`
//! draws its parts. On hand-written graphs of invented words.

use super::common::{drawn, repo};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout, RowsBy};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout, svg, views_of};
use serde_json::json;
use std::collections::BTreeSet;

/// D68: a view id is an HTML id, a fragment, an `aria-labelledby` token and an SVG prefix by its
/// key: injective, without whitespace, and an id of `[A-Za-z0-9_/-]` keeps its bytes.
#[test]
fn group_view_key_is_injective_and_keeps_plain_ids() {
    assert_eq!(svg::view_key("v/x-y_z/edges"), "v/x-y_z/edges");
    assert_eq!(svg::view_key("v/b=eu west"), "v/b~3deu~20west");
    assert_eq!(svg::view_key("v/b=a.b"), "v/b~3da~2eb");
    assert_ne!(svg::view_key("v/b=a.b"), svg::view_key("v/b=a/b"));
    assert_eq!(svg::view_key("v/b~3d"), "v/b~7e3d");
    assert_eq!(svg::view_key("v/\u{fc}"), "v/~c3~bc");
    assert_eq!(svg::view_prefix("v/edges"), "v-v.edges");
    assert_eq!(svg::view_prefix("v/b=a.b"), "v-v.b~3da~2eb");
}

/// A class of an invented pack with `contain: { in: in, per: per }` and the views `views`.
fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in, per: per }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(class: &DocumentClass, parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(class, "d/x.yaml", &doc)
}

/// The class of `views` once per layout, `LAYOUT` replaced.
fn layouts(views: &str) -> Vec<(Layout, DocumentClass)> {
    [Layout::Rows, Layout::Nested]
        .into_iter()
        .map(|l| (l, class(&views.replace("LAYOUT", l.as_str()))))
        .collect()
}

fn view_of<'a>(views: &'a [ViewSpec], id: &str) -> &'a ViewSpec {
    views
        .iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("no view {id} in {:?}", ids(views)))
}

fn ids(views: &[ViewSpec]) -> Vec<&str> {
    views.iter().map(|v| v.id.as_str()).collect()
}

fn one<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    let found: Vec<&SceneBox> = s.boxes.iter().filter(|b| b.id == id && !b.ghost).collect();
    assert_eq!(found.len(), 1, "{}: one box {id}", s.view.id);
    found[0]
}

fn box_ids(s: &Scene) -> BTreeSet<&str> {
    s.boxes
        .iter()
        .filter(|b| !b.ghost)
        .map(|b| b.id.as_str())
        .collect()
}

/// The ids of the boxes of groups and their part counts.
fn group_boxes(s: &Scene) -> Vec<(&str, usize)> {
    s.boxes
        .iter()
        .filter_map(|b| {
            let c = b.collapsed.as_ref()?;
            (!c.members.is_empty()).then_some((b.id.as_str(), c.parts))
        })
        .collect()
}

fn scene(g: &Graph, c: &DocumentClass, view: &str, findings: &[Finding]) -> Scene {
    let views = views_of(c, g);
    layout(g, view_of(&views, view), &Style::default(), findings)
}

fn finding(subject: &str) -> Finding {
    Finding {
        rule: String::from("q"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("m"),
        not_run: false,
        outcome: None,
        fields: Default::default(),
    }
}

#[test]
fn group_parts_outside_a_region_make_one_box() {
    let views = "{ id: v, title: V, layout: LAYOUT, hubs: { parts: [w3] }, collapse: { groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "q": { "block": "kilo" },
                "w1": { "block": "lima", "in": "q" },
                "w2": { "block": "lima", "in": "q" },
                "w3": { "block": "lima" },
                "w4": { "block": "lima" },
                "w5": { "block": "lima" },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(group_boxes(&s), vec![("lima", 2)], "{l:?}");
        let b = one(&s, "lima");
        assert_eq!(b.block.as_deref(), Some("lima"), "{l:?}");
        assert_eq!(
            b.collapsed.as_ref().unwrap().members,
            vec!["w4", "w5"],
            "{l:?}"
        );
        assert_eq!(
            box_ids(&s),
            ["q", "w1", "w2", "w3", "lima"].into(),
            "{l:?}: the parts in a region and the hub keep their boxes"
        );
        assert!(one(&s, "w3").hub, "{l:?}: w3 is a hub");
        assert!(!b.hub, "{l:?}");
    }
}

#[test]
fn group_split_by_field_makes_one_box_per_value() {
    let views =
        "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima, by: draught }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "v1": { "block": "lima", "draught": "2m" },
                "v2": { "block": "lima", "draught": "2m" },
                "v3": { "block": "lima", "draught": "3m" },
                "v4": { "block": "lima", "draught": "3m" },
                "v5": { "block": "lima" },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=2m", 2), ("lima=3m", 2)],
            "{l:?}"
        );
        assert_eq!(box_ids(&s), ["lima=2m", "lima=3m", "v5"].into());
        assert!(one(&s, "v5").collapsed.is_none(), "{l:?}: a plain part");
        let by = one(&s, "lima=2m").collapsed.as_ref().unwrap().by.clone();
        let by = by.expect("the field and value");
        assert_eq!((by.field.as_str(), by.value.as_str()), ("draught", "2m"));

        // Two parts without a value, then a third with an empty text and a fourth with a list.
        let mut parts = json!({
            "v1": { "block": "lima", "draught": "2m" },
            "v2": { "block": "lima", "draught": "2m" },
            "v3": { "block": "lima", "draught": "3m" },
            "v4": { "block": "lima", "draught": "3m" },
            "v5": { "block": "lima" },
            "v6": { "block": "lima" },
        });
        let g = graph_of(&c, parts.clone(), json!([]));
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=2m", 2), ("lima=3m", 2), ("lima=", 2)],
            "{l:?}"
        );
        let none = one(&s, "lima=");
        assert!(
            none.title.starts_with("lima (no draught)"),
            "{l:?}: {}",
            none.title
        );
        let by = none.collapsed.as_ref().unwrap().by.clone().unwrap();
        assert_eq!((by.field.as_str(), by.value.as_str()), ("draught", ""));
        parts["v7"] = json!({ "block": "lima", "draught": "" });
        parts["v8"] = json!({ "block": "lima", "draught": ["2m"] });
        parts["v9"] = json!({ "block": "lima", "draught": { "at": "2m" } });
        let g = graph_of(&c, parts, json!([]));
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=2m", 3), ("lima=3m", 2), ("lima=", 4)],
            "{l:?}: an empty text and a mapping are no value; a list of one item is its item (D351)"
        );
    }
}

/// D350, D351, D354, D358, D359: `by` is a path; a list of scalars is the set of its items, its
/// box id their texts joined with `,` and its value and title joined with `, `; a part without
/// the path, or with an empty list at it, is in `<block>=`, titled `<block> (no <path>)`; the
/// scene's `by.field` is the path text.
#[test]
fn group_by_path_makes_one_box_per_list_of_scalars() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima, by: rigs.fitted }] } }, { id: w, title: W, layout: LAYOUT, collapse: { groups: [{ block: lima, by: rigs.fitted.0 }] } }, { id: x, title: X, layout: LAYOUT, collapse: { groups: [{ block: lima, by: rigs.mast }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "k1": { "block": "lima", "rigs": { "fitted": ["sloop"], "mast": "one" } },
                "k2": { "block": "lima", "rigs": { "fitted": ["sloop"], "mast": "one" } },
                "k3": { "block": "lima", "rigs": { "fitted": ["ketch"] } },
                "k4": { "block": "lima", "rigs": { "fitted": ["sloop", "ketch"] } },
                "k5": { "block": "lima", "rigs": { "fitted": ["sloop", "ketch"] } },
                "k6": { "block": "lima" },
                "k7": { "block": "lima", "rigs": { "refused": ["yawl"] } },
                "k8": { "block": "lima", "rigs": { "fitted": [] } },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=sloop", 2), ("lima=ketch,sloop", 2), ("lima=", 3)],
            "{l:?}"
        );
        assert!(
            one(&s, "k3").collapsed.is_none(),
            "{l:?}: one ketch stays a plain part"
        );
        assert_eq!(
            one(&s, "lima=sloop").collapsed.as_ref().unwrap().members,
            vec!["k1", "k2"],
            "{l:?}"
        );
        let none = one(&s, "lima=");
        assert!(
            none.title.starts_with("lima (no rigs.fitted)"),
            "{l:?}: {}",
            none.title
        );
        let both = one(&s, "lima=ketch,sloop");
        assert!(
            both.title.starts_with("lima=ketch, sloop\n"),
            "{l:?}: {}",
            both.title
        );
        let by = both
            .collapsed
            .as_ref()
            .unwrap()
            .by
            .clone()
            .expect("the field and value");
        assert_eq!(
            (by.field.as_str(), by.value.as_str()),
            ("rigs.fitted", "ketch, sloop"),
            "{l:?}"
        );

        let s = scene(&g, &c, "w", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=sloop", 4), ("lima=", 3)],
            "{l:?}: the first item alone"
        );
        assert!(one(&s, "k3").collapsed.is_none(), "{l:?}");

        let s = scene(&g, &c, "x", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=one", 2), ("lima=", 6)],
            "{l:?}: a scalar below a key"
        );
    }
}

/// D350: a part field whose key holds a `.` is read by that key before the path.
#[test]
fn group_by_exact_dotted_key_wins_over_the_path() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima, by: rig.kind }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "k1": { "block": "lima", "rig.kind": "sloop", "rig": { "kind": "ketch" } },
                "k2": { "block": "lima", "rig.kind": "sloop", "rig": { "kind": "ketch" } },
                "k3": { "block": "lima", "rig": { "kind": "ketch" } },
                "k4": { "block": "lima", "rig": { "kind": "ketch" } },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=sloop", 2), ("lima=ketch", 2)],
            "{l:?}"
        );
    }
}

/// D358: a list of scalars is a set, its items deduplicated and sorted by their text, and one
/// item is the item. D359: a group is its item list, not its joined text: the box id escapes `\`
/// and `,` in each item and joins them with `,`, the value and the title join them with `, `.
/// Two lists whose joined text is equal are two boxes; a scalar keeps its text as its id, and an
/// id a box earlier in order took takes a number.
#[test]
fn group_by_list_is_a_set_named_by_its_items() {
    let views =
        "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima, by: rigs }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "k1": { "block": "lima", "rigs": ["sloop", "ketch"] },
                "k2": { "block": "lima", "rigs": ["ketch", "sloop"] },
                "k3": { "block": "lima", "rigs": ["ketch", "sloop", "sloop"] },
                "k4": { "block": "lima", "rigs": ["ketch", "ketch"] },
                "k5": { "block": "lima", "rigs": "ketch" },
                "k6": { "block": "lima", "rigs": ["ketch, sloop"] },
                "k7": { "block": "lima", "rigs": "ketch, sloop" },
                "k8": { "block": "lima", "rigs": ["brig, cog", "yawl"] },
                "k9": { "block": "lima", "rigs": ["yawl", "brig, cog"] },
                "k10": { "block": "lima", "rigs": ["brig", "cog, yawl"] },
                "k11": { "block": "lima", "rigs": ["cog, yawl", "brig"] },
                "k12": { "block": "lima", "rigs": ["junk\\", "brig"] },
                "k13": { "block": "lima", "rigs": ["brig", "junk\\"] },
                "k14": { "block": "lima", "rigs": "ketch,sloop" },
                "k15": { "block": "lima", "rigs": "ketch,sloop" },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![
                ("lima=ketch,sloop", 3),
                ("lima=ketch", 2),
                ("lima=ketch, sloop", 2),
                ("lima=brig\\, cog,yawl", 2),
                ("lima=brig,cog\\, yawl", 2),
                ("lima=brig,junk\\\\", 2),
                ("lima=ketch,sloop#2", 2),
            ],
            "{l:?}"
        );
        let value = |id: &str| {
            let b = one(&s, id);
            let by = b.collapsed.as_ref().unwrap().by.clone().unwrap();
            (b.title.lines().next().unwrap().to_string(), by.value)
        };
        let two = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            value("lima=ketch,sloop"),
            two("lima=ketch, sloop", "ketch, sloop"),
            "{l:?}"
        );
        assert_eq!(value("lima=ketch"), two("lima=ketch", "ketch"), "{l:?}");
        assert_eq!(
            value("lima=ketch, sloop"),
            two("lima=ketch, sloop", "ketch, sloop"),
            "{l:?}"
        );
        assert_eq!(
            value("lima=brig\\, cog,yawl"),
            two("lima=brig, cog, yawl", "brig, cog, yawl"),
            "{l:?}"
        );
        assert_eq!(
            value("lima=brig,cog\\, yawl"),
            two("lima=brig, cog, yawl", "brig, cog, yawl"),
            "{l:?}"
        );
        assert_eq!(
            value("lima=brig,junk\\\\"),
            two("lima=brig, junk\\", "brig, junk\\"),
            "{l:?}"
        );
        assert_eq!(
            value("lima=ketch,sloop#2"),
            two("lima=ketch,sloop#2", "ketch,sloop"),
            "{l:?}"
        );
        let views = views_of(&c, &g);
        assert_eq!(
            view_of(&views, "v/lima=ketch,sloop").title,
            "V: group lima=ketch, sloop",
            "{l:?}"
        );
    }
}

/// D351, D358: a number is its text, as a scalar and as an item of a list; a list of numbers is
/// sorted by that text, so `10` comes before `9`.
#[test]
fn group_by_number_names_the_box_by_its_text() {
    let views =
        "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima, by: draught }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "n1": { "block": "lima", "draught": 2 },
                "n2": { "block": "lima", "draught": 2 },
                "n3": { "block": "lima", "draught": [2, 2] },
                "n4": { "block": "lima", "draught": [10, 9] },
                "n5": { "block": "lima", "draught": [9, 10, 9] },
                "n6": { "block": "lima", "draught": 1.5 },
                "n7": { "block": "lima", "draught": 1.5 },
                "n8": { "block": "lima", "draught": [9, "9"] },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("lima=2", 3), ("lima=10,9", 2), ("lima=1.5", 2)],
            "{l:?}"
        );
        let by = one(&s, "lima=10,9").collapsed.as_ref().unwrap().by.clone();
        assert_eq!(by.unwrap().value, "10, 9", "{l:?}");
        assert!(
            one(&s, "n8").collapsed.is_none(),
            "{l:?}: 9 and \"9\" are one item, a group of one part"
        );
    }
}

#[test]
fn group_box_lists_its_members_and_its_count() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "zulu": { "block": "lima" },
                "tug1": { "block": "mike" },
                "alpha": { "block": "lima" },
                "mike": { "block": "lima" },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        let b = one(&s, "lima");
        let c = b.collapsed.as_ref().unwrap();
        assert_eq!(
            c.members,
            vec!["zulu", "alpha", "mike"],
            "{l:?}: document order"
        );
        assert_eq!(c.parts, 3);
        assert_eq!(c.view, "v/lima");
        assert!(c.findings.is_empty());
        assert_eq!(b.label, "lima", "{l:?}");
        assert!(
            b.lines.contains(&String::from("3 parts")),
            "{l:?}: {:?}",
            b.lines
        );
        assert!(
            b.title.contains("\nzulu\nalpha\nmike\n"),
            "{l:?}: one id per line: {}",
            b.title
        );
        assert!(b.title.contains("v/lima"), "{l:?}: {}", b.title);
        let drawn = svg::svg(&s, "v");
        assert!(drawn.contains("<a href=\"#view-v/lima\">"), "{l:?}");
        assert!(
            drawn.contains("1 group"),
            "{l:?}: the description names the group"
        );
        assert!(!drawn.contains("collapsed regions"), "{l:?}: no region");
    }
}

#[test]
fn group_of_one_part_stays_a_plain_part() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: mike }, { block: lima, by: draught }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "q": { "block": "kilo" },
                "t1": { "block": "mike" },
                "t2": { "block": "mike", "in": "q" },
                "v1": { "block": "lima", "draught": "2m" },
                "v2": { "block": "lima", "draught": "3m" },
            }),
            json!([{ "from": "t1", "to": "v1", "carries": "y" }]),
        );
        let views = views_of(&c, &g);
        assert_eq!(ids(&views), vec!["v"], "{l:?}: no view of a group");
        let s = layout(&g, &views[0], &Style::default(), &[]);
        assert!(s.boxes.iter().all(|b| b.collapsed.is_none()), "{l:?}");
        let plain = ViewSpec {
            collapse: None,
            ..views[0].clone()
        };
        assert_eq!(
            s,
            layout(&g, &plain, &Style::default(), &[]),
            "{l:?}: the scene of a view without groups"
        );
    }
}

/// Two vessels `v1` and `v2` outside a region, a far part `f`, two links from them to `f` with
/// one name, one with another name, and one between them.
fn rolled(c: &DocumentClass) -> Graph {
    graph_of(
        c,
        json!({
            "v1": { "block": "lima" },
            "v2": { "block": "lima" },
            "f": { "block": "oscar" },
        }),
        json!([
            { "from": "v1", "to": "f", "carries": "x" },
            { "from": "v2", "to": "f", "carries": "x" },
            { "from": "v1", "to": "f", "carries": "y" },
            { "from": "v1", "to": "v2", "carries": "y" },
        ]),
    )
}

#[test]
fn group_links_roll_up_by_far_end_and_name() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = rolled(&c);
        let s = scene(&g, &c, "v", &[]);
        let got: BTreeSet<(&str, Option<usize>)> =
            s.edges.iter().map(|e| (e.id.as_str(), e.count)).collect();
        assert_eq!(
            got,
            [("lima->f:x", Some(2)), ("lima->f:y", Some(1)),].into(),
            "{l:?}"
        );
        let two = s.edges.iter().find(|e| e.count == Some(2)).unwrap();
        assert_eq!(two.links, vec!["v1->f:x", "v2->f:x"]);
        assert!(two.label.ends_with("×2"), "{l:?}: {}", two.label);
        let inner = scene(&g, &c, "v/lima", &[]);
        let edges: Vec<&str> = inner.edges.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(edges, vec!["v1->v2:y"], "{l:?}: the link between members");
    }
}

#[test]
fn group_rolled_link_to_a_hub_is_a_badge_with_its_count() {
    let views = "{ id: v, title: V, layout: LAYOUT, hubs: { parts: [dock] }, collapse: { groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "v1": { "block": "lima" },
                "v2": { "block": "lima" },
                "dock": { "block": "kilo" },
            }),
            json!([
                { "from": "v1", "to": "dock", "carries": "z" },
                { "from": "v2", "to": "dock", "carries": "z" },
            ]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert!(s.edges.iter().all(|e| e.to != "dock"), "{l:?}");
        assert_eq!(s.badges.len(), 1, "{l:?}");
        let b = &s.badges[0];
        assert_eq!(b.from, "lima");
        assert_eq!(b.count, Some(2));
        assert_eq!(b.links, vec!["v1->dock:z", "v2->dock:z"]);
        assert!(b.label.ends_with("×2"), "{l:?}: {}", b.label);
    }
}

#[test]
fn group_box_is_a_hub_by_in_degree_after_the_roll_up() {
    let views = "{ id: v, title: V, layout: LAYOUT, hubs: { in_degree: 2 }, collapse: { groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "v1": { "block": "lima" },
                "v2": { "block": "lima" },
                "v3": { "block": "lima" },
                "v4": { "block": "lima" },
                "t1": { "block": "mike" },
                "t2": { "block": "mike" },
                "t3": { "block": "mike" },
                "t4": { "block": "mike" },
            }),
            json!([
                { "from": "t1", "to": "v1", "carries": "y" },
                { "from": "t2", "to": "v1", "carries": "y" },
                { "from": "t3", "to": "v2", "carries": "y" },
                { "from": "t4", "to": "v3", "carries": "y" },
            ]),
        );
        let s = scene(&g, &c, "v", &[]);
        let hubs: Vec<&str> = s
            .boxes
            .iter()
            .filter(|b| b.hub)
            .map(|b| b.id.as_str())
            .collect();
        assert_eq!(hubs, vec!["lima"], "{l:?}");
        assert_eq!(group_boxes(&s), vec![("lima", 4)], "{l:?}");
        for v in ["v1", "v2", "v3", "v4"] {
            assert!(!box_ids(&s).contains(v), "{l:?}: {v} is in the box");
        }
        let callers: Vec<&str> = s.badges.iter().map(|b| b.from.as_str()).collect();
        assert_eq!(callers, vec!["t1", "t2", "t3", "t4"], "{l:?}");
        assert!(s.edges.is_empty(), "{l:?}");
    }
}

#[test]
fn group_finding_is_counted_on_the_box_and_drawn_in_its_view() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = rolled(&c);
        let findings = [
            finding("part:v1"),
            finding("link:v1->v2:y"),
            finding("link:v1->f:x"),
            finding("part:f"),
        ];
        let s = scene(&g, &c, "v", &findings);
        let b = one(&s, "lima");
        assert!(b.findings.is_empty(), "{l:?}: the box is no part");
        assert_eq!(
            b.collapsed.as_ref().map(|c| c.findings.clone()),
            Some(vec![1, 2]),
            "{l:?}"
        );
        assert!(
            b.lines.contains(&String::from("2 findings inside")),
            "{l:?}: {:?}",
            b.lines
        );
        let marks: Vec<usize> = s.marks.iter().map(|m| m.finding).collect();
        assert_eq!(marks, vec![3, 4], "{l:?}");
        let inner = scene(&g, &c, "v/lima", &findings);
        let marks: Vec<usize> = inner.marks.iter().map(|m| m.finding).collect();
        assert_eq!(marks, vec![1, 2], "{l:?}: drawn in the group's view");
    }
}

#[test]
fn group_drill_down_view_holds_the_members_only() {
    let c = class(
        "{ id: v, title: V, layout: rows, rows: family, hubs: { parts: [h] }, collapse: { blocks: [kilo], groups: [{ block: lima }] } }",
    );
    let g = graph_of(
        &c,
        json!({
            "q": { "block": "kilo" },
            "b1": { "block": "oscar", "in": "q" },
            "h": { "block": "lima" },
            "v1": { "block": "lima" },
            "v2": { "block": "lima" },
            "v3": { "block": "lima" },
            "t1": { "block": "mike" },
        }),
        json!([
            { "from": "v1", "to": "h", "carries": "z" },
            { "from": "v1", "to": "v2", "carries": "y" },
            { "from": "t1", "to": "v3", "carries": "y" },
        ]),
    );
    let views = views_of(&c, &g);
    assert_eq!(ids(&views), vec!["v", "v/edges", "v/q", "v/lima"]);
    let drill = view_of(&views, "v/lima");
    assert_eq!(
        drill.group,
        Some(vec![
            String::from("v1"),
            String::from("v2"),
            String::from("v3")
        ])
    );
    assert_eq!(drill.of.as_deref(), Some("v"));
    assert_eq!(drill.rows, RowsBy::Family, "the inherited rows");
    assert!(drill.collapse.is_none() && drill.hubs.is_none() && drill.region.is_none());
    let inner = layout(&g, drill, &Style::default(), &[]);
    assert_eq!(box_ids(&inner), ["v1", "v2", "v3"].into());
    let edges: Vec<&str> = inner.edges.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(edges, vec!["v1->v2:y"]);
    assert!(inner.boxes.iter().all(|b| b.collapsed.is_none()));
    // The view of every link an edge draws the same group, which names the same view.
    for id in ["v", "v/edges"] {
        let s = layout(&g, view_of(&views, id), &Style::default(), &[]);
        let b = one(&s, "lima");
        let c = b.collapsed.as_ref().unwrap();
        assert_eq!(c.members, vec!["v1", "v2", "v3"], "{id}");
        assert_eq!(c.view, "v/lima", "{id}");
        assert!(box_ids(&s).contains("h"), "{id}: the hub stays apart");
    }
}

#[test]
fn group_with_regions_collapses_both() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { blocks: [kilo], groups: [{ block: lima }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "q1": { "block": "kilo" },
                "b1": { "block": "oscar", "in": "q1" },
                "b2": { "block": "oscar", "in": "q1" },
                "v1": { "block": "lima" },
                "v2": { "block": "lima" },
                "v3": { "block": "lima" },
            }),
            json!([
                { "from": "v1", "to": "b1", "carries": "x" },
                { "from": "v2", "to": "b2", "carries": "x" },
            ]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(box_ids(&s), ["q1", "lima"].into(), "{l:?}");
        assert_eq!(one(&s, "q1").collapsed.as_ref().map(|c| c.parts), Some(2));
        assert!(one(&s, "q1").collapsed.as_ref().unwrap().members.is_empty());
        assert_eq!(group_boxes(&s), vec![("lima", 3)], "{l:?}");
        let edges: Vec<(&str, Option<usize>)> =
            s.edges.iter().map(|e| (e.id.as_str(), e.count)).collect();
        assert_eq!(edges, vec![("lima->q1:x", Some(2))], "{l:?}");
        let drawn = svg::svg(&s, "v");
        assert!(drawn.contains("1 collapsed regions"), "{l:?}");
        assert!(drawn.contains("1 group"), "{l:?}");
        let views = views_of(&c, &g);
        assert_eq!(ids(&views), vec!["v", "v/q1", "v/lima"], "{l:?}");
    }
}

#[test]
fn group_view_without_groups_keeps_its_bytes() {
    let mut n = 0;
    for d in drawn().into_iter().filter(|d| d.pack == "harbor") {
        let stem = d
            .graph
            .document
            .rsplit('/')
            .next()
            .unwrap()
            .trim_end_matches(".yaml")
            .to_string();
        for view in &d.views {
            let declared = view.of.as_deref().unwrap_or(&view.id);
            if !["layout", "guidance", "quays"].contains(&declared) {
                continue;
            }
            let path = repo().join(format!(
                "fixtures/expected/harbor/scenes/plan/{stem}.{}.json",
                view.id.replace('/', ".")
            ));
            let Ok(want) = std::fs::read_to_string(&path) else {
                assert_eq!(stem, "marina", "{}: committed", path.display());
                continue;
            };
            let s = layout(&d.graph, view, &d.style, &d.findings);
            let text = serde_json::to_string_pretty(&s).unwrap() + "\n";
            assert!(want == text, "{stem} {}: the committed bytes", view.id);
            n += 1;
        }
    }
    assert!(n >= 15, "{n} scenes of views without groups");
}

#[test]
fn group_named_edges_stays_plain() {
    let views = "{ id: v, title: V, layout: LAYOUT, hubs: { parts: [h] }, collapse: { groups: [{ block: edges }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "e1": { "block": "edges" },
                "e2": { "block": "edges" },
                "e3": { "block": "edges" },
                "h": { "block": "kilo" },
            }),
            json!([{ "from": "e1", "to": "h", "carries": "z" }]),
        );
        let views = views_of(&c, &g);
        assert_eq!(ids(&views), vec!["v", "v/edges"], "{l:?}");
        assert!(views[1].group.is_none() && views[1].region.is_none());
        let s = layout(&g, &views[0], &Style::default(), &[]);
        assert!(s.boxes.iter().all(|b| b.collapsed.is_none()), "{l:?}");
        assert_eq!(box_ids(&s), ["e1", "e2", "e3", "h"].into(), "{l:?}");
        assert!(one(&s, "h").hub, "{l:?}");
        let callers: Vec<&str> = s.badges.iter().map(|b| b.from.as_str()).collect();
        assert_eq!(callers, vec!["e1"], "{l:?}");
        let edges = layout(&g, &views[1], &Style::default(), &[]);
        assert_eq!(box_ids(&edges), ["e1", "e2", "e3", "h"].into(), "{l:?}");
        assert!(edges.boxes.iter().all(|b| b.collapsed.is_none() && !b.hub));
        assert!(edges.badges.is_empty(), "{l:?}");
        let ids: Vec<&str> = edges.edges.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, vec!["e1->h:z"], "{l:?}");
    }
    let views =
        "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: edges, by: zone }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "e1": { "block": "edges", "zone": "a" },
                "e2": { "block": "edges", "zone": "a" },
                "e3": { "block": "edges", "zone": "b" },
                "e4": { "block": "edges", "zone": "b" },
            }),
            json!([]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(
            group_boxes(&s),
            vec![("edges=a", 2), ("edges=b", 2)],
            "{l:?}"
        );
    }
}

#[test]
fn group_id_of_a_part_or_a_ghost_takes_a_number() {
    let views = "{ id: v, title: V, layout: LAYOUT, collapse: { groups: [{ block: lima }, { block: mike }] } }";
    for (l, c) in layouts(views) {
        let g = graph_of(
            &c,
            json!({
                "lima": { "block": "kilo" },
                "v1": { "block": "lima" },
                "v2": { "block": "lima" },
                "t1": { "block": "mike" },
                "t2": { "block": "mike" },
            }),
            json!([{ "from": "lima", "to": "mike", "carries": "z" }]),
        );
        let s = scene(&g, &c, "v", &[]);
        assert_eq!(group_boxes(&s), vec![("lima#2", 2), ("mike#2", 2)], "{l:?}");
        let views = views_of(&c, &g);
        assert_eq!(ids(&views), vec!["v", "v/lima#2", "v/mike#2"], "{l:?}");
    }
}
