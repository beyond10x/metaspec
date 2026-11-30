//! Adversary pass 1 on story:graph-variant-diff (D490 to D499): the marks of the scenes on the
//! boxes, edges and badges that stand for several parts or links (D496), and on nested drawings
//! whose ids meet ids of another level. Hand-built graphs of invented `zz_` words, stub digests.

use metaspec_core::diff::{Change, Entry, Variant};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_layout::diff::{self, Side};
use metaspec_layout::nests::{Nestable, Nests, layout_nesting};
use metaspec_layout::scene::{Badge, Edge, Scene, SceneBox};
use metaspec_layout::{Style, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn class_with(rest: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: zz_in }}, {rest} }}\n"
    );
    manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents[0]
        .clone()
}

fn stub(n: u8) -> String {
    format!("sha256:{}", format!("{n:02x}").repeat(32))
}

fn read(class: &DocumentClass, path: &str, parts: Value, links: Value) -> Graph {
    graph::read(
        class,
        path,
        &json!({ "n": path, "parts": parts, "links": links }),
    )
}

fn compare(base: &Graph, other: &Graph, nests: &Nests) -> Vec<Entry> {
    diff::compare(
        Variant {
            graph: base,
            digest: Some(&stub(90)),
        },
        Variant {
            graph: other,
            digest: Some(&stub(91)),
        },
        nests,
    )
}

/// Every mark of a scene at any depth, `box|edge|badge <path>` and the change.
fn marks(s: &Scene) -> Vec<(String, Change)> {
    fn walk(
        prefix: &str,
        boxes: &[SceneBox],
        edges: &[Edge],
        badges: &[Badge],
        out: &mut Vec<(String, Change)>,
    ) {
        for b in boxes {
            let path = format!("{prefix}{}", b.id);
            if let Some(c) = b.change {
                out.push((format!("box {path}"), c));
            }
            if let Some(n) = &b.nested {
                walk(&format!("{path}/"), &n.boxes, &n.edges, &n.badges, out);
            }
        }
        for e in edges {
            if let Some(c) = e.change {
                out.push((format!("edge {prefix}{}", e.id), c));
            }
        }
        for h in badges {
            if let Some(c) = h.change {
                out.push((format!("badge {prefix}{}", h.id), c));
            }
        }
    }
    let mut out = Vec::new();
    walk("", &s.boxes, &s.edges, &s.badges, &mut out);
    out
}

/// The scene of the view `view` of `g`, laid out with `nests` and marked for `side`.
fn scene(
    class: &DocumentClass,
    g: &Graph,
    view: &str,
    entries: &[Entry],
    side: Side,
    nests: &Nests,
) -> Scene {
    let v = views_of(class, g)
        .into_iter()
        .find(|v| v.id == view)
        .unwrap_or_else(|| panic!("no view {view}"));
    let mut s = layout_nesting(g, &v, &Style::default(), &[], nests, Some(&stub(90)));
    diff::mark(&mut s, g, entries, side, nests);
    s
}

fn s(v: &str) -> String {
    v.to_string()
}

/// A view that draws the parts of block zz_g as one group box, in each layout.
fn grouping(layout: &str) -> DocumentClass {
    class_with(&format!(
        "views: [{{ id: v, title: V, layout: {layout}, collapse: {{ groups: [{{ block: zz_g }}] }} }}]"
    ))
}

fn grouped(sizes: [i64; 3]) -> Value {
    json!({
        "zz_k": { "block": "zz_k" },
        "zz_g1": { "block": "zz_g", "zz_size": sizes[0] },
        "zz_g2": { "block": "zz_g", "zz_size": sizes[1] },
        "zz_g3": { "block": "zz_g", "zz_size": sizes[2] }
    })
}

fn grouped_links(rates: [i64; 2]) -> Value {
    json!([
        { "from": "zz_k", "to": "zz_g1", "carries": "zz_op", "zz_rate": rates[0] },
        { "from": "zz_k", "to": "zz_g2", "carries": "zz_op", "zz_rate": rates[1] }
    ])
}

/// The group box of a scene and the edge to it.
fn group_box(s: &Scene) -> &SceneBox {
    s.boxes
        .iter()
        .find(|b| b.collapsed.as_ref().is_some_and(|c| !c.members.is_empty()))
        .unwrap_or_else(|| {
            panic!(
                "no group box: {:?}",
                s.boxes.iter().map(|b| &b.id).collect::<Vec<_>>()
            )
        })
}

/// D496: a group's box takes the change all its members share, else `inside`; an edge that
/// stands for several links takes the change they all share, else `inside`.
#[test]
fn vdiff_adv_a_group_box_and_a_rolled_edge_take_the_shared_change_else_inside() {
    for layout in ["nested", "rows"] {
        let c = grouping(layout);
        let none = Nests::default();
        let base = read(&c, "d/a.yaml", grouped([1, 1, 1]), grouped_links([1, 1]));
        // One member of three changed, one link of two changed: inside, on both sides.
        let other = read(&c, "d/b.yaml", grouped([2, 1, 1]), grouped_links([2, 1]));
        let entries = compare(&base, &other, &none);
        for (side, g) in [(Side::Base, &base), (Side::Other, &other)] {
            let sc = scene(&c, g, "v", &entries, side, &none);
            let gb = group_box(&sc);
            assert_eq!(
                gb.collapsed.as_ref().unwrap().members,
                [s("zz_g1"), s("zz_g2"), s("zz_g3")],
                "{layout}"
            );
            assert_eq!(
                gb.change,
                Some(Change::Inside),
                "{layout} {side:?}: mixed members"
            );
            let rolled: Vec<&Edge> = sc.edges.iter().filter(|e| e.links.len() == 2).collect();
            assert_eq!(rolled.len(), 1, "{layout}: one edge for both links");
            assert_eq!(
                rolled[0].change,
                Some(Change::Inside),
                "{layout} {side:?}: mixed links"
            );
        }
        // Every member and both links changed: changed.
        let all = read(&c, "d/c.yaml", grouped([2, 2, 2]), grouped_links([2, 2]));
        let entries = compare(&base, &all, &none);
        let sc = scene(&c, &all, "v", &entries, Side::Other, &none);
        assert_eq!(
            group_box(&sc).change,
            Some(Change::Changed),
            "{layout}: all members"
        );
        let rolled: Vec<&Edge> = sc.edges.iter().filter(|e| e.links.len() == 2).collect();
        assert_eq!(
            rolled[0].change,
            Some(Change::Changed),
            "{layout}: both links"
        );
        // Nothing of the group differs: no mark at all.
        let same = read(&c, "d/d.yaml", grouped([1, 1, 1]), grouped_links([1, 1]));
        let entries = compare(&base, &same, &none);
        assert_eq!(entries, Vec::<Entry>::new());
        let sc = scene(&c, &same, "v", &entries, Side::Other, &none);
        assert_eq!(marks(&sc), Vec::new(), "{layout}");
    }
}

/// D496: a collapsed region's box is `inside` when a link between two of its parts differs, and
/// no part does.
#[test]
fn vdiff_adv_a_collapsed_region_is_inside_when_only_a_link_between_its_parts_changed() {
    let c = class_with("views: [{ id: v, title: V, layout: nested, collapse: all }]");
    let parts = json!({
        "zz_r": { "block": "zz_x" },
        "zz_m": { "block": "zz_y", "zz_in": "zz_r" },
        "zz_n": { "block": "zz_y", "zz_in": "zz_r" },
        "zz_out": { "block": "zz_x" }
    });
    let links = |rate: i64| {
        json!([
            { "from": "zz_m", "to": "zz_n", "carries": "zz_op", "zz_rate": rate },
            { "from": "zz_out", "to": "zz_r", "carries": "zz_op" }
        ])
    };
    let a = read(&c, "d/a.yaml", parts.clone(), links(1));
    let b = read(&c, "d/b.yaml", parts, links(2));
    let none = Nests::default();
    let entries = compare(&a, &b, &none);
    assert_eq!(entries.len(), 1, "{entries:?}");
    let sc = scene(&c, &a, "v", &entries, Side::Base, &none);
    assert!(
        sc.boxes
            .iter()
            .any(|b| b.id == "zz_r" && b.collapsed.is_some())
    );
    assert_eq!(marks(&sc), vec![(s("box zz_r"), Change::Inside)]);
}

/// A link to a hub is a badge on its caller: a changed link marks its badge.
#[test]
fn vdiff_adv_a_badge_takes_the_change_of_its_link() {
    let c = class_with("views: [{ id: v, title: V, layout: nested, hubs: { parts: [zz_h] } }]");
    let parts = json!({ "zz_a": { "block": "zz_x" }, "zz_h": { "block": "zz_y" } });
    let links = |rate: i64| json!([{ "from": "zz_a", "to": "zz_h", "carries": "zz_call", "zz_rate": rate }]);
    let a = read(&c, "d/a.yaml", parts.clone(), links(1));
    let b = read(&c, "d/b.yaml", parts, links(2));
    let none = Nests::default();
    let entries = compare(&a, &b, &none);
    let sc = scene(&c, &b, "v", &entries, Side::Other, &none);
    assert_eq!(sc.badges.len(), 1, "the link is a badge");
    assert_eq!(
        marks(&sc),
        vec![(s("badge zz_a->zz_h:zz_call"), Change::Changed)]
    );
}

fn nesting() -> DocumentClass {
    class_with("nests: { field: zz_holds }, views: [{ id: v, title: V, layout: nested }]")
}

fn nests_of(docs: &[(String, Graph)]) -> Nests {
    let mut documents = BTreeMap::new();
    for (d, g) in docs {
        let view = metaspec_layout::nests::view_of(&nesting(), g);
        documents.insert(
            d.clone(),
            Nestable {
                graph: g.clone(),
                view,
            },
        );
    }
    Nests { documents }
}

/// A part of the nested document with the id of a part of the outer one: only the nested box is
/// marked, the outer box of the same id is not.
#[test]
fn vdiff_adv_an_inner_part_with_an_outer_id_marks_only_the_nested_box() {
    let c = nesting();
    let inner = |size: i64| {
        read(
            &c,
            "d/inner.yaml",
            json!({ "zz_side": { "block": "zz_x", "zz_size": size }, "zz_q": { "block": "zz_y" } }),
            json!([{ "from": "zz_q", "to": "zz_side", "carries": "zz_op" }]),
        )
    };
    let outer = |holds: &str| {
        read(
            &c,
            "d/outer.yaml",
            json!({ "zz_outer": { "block": "zz_x", "zz_holds": holds }, "zz_side": { "block": "zz_y" } }),
            json!([{ "from": "zz_side", "to": "zz_outer", "carries": "zz_op" }]),
        )
    };
    let (d1, d2) = (stub(1), stub(2));
    let nests = nests_of(&[(d1.clone(), inner(1)), (d2.clone(), inner(2))]);
    let (a, b) = (outer(&d1), outer(&d2));
    let entries = compare(&a, &b, &nests);
    for (side, g) in [(Side::Base, &a), (Side::Other, &b)] {
        let sc = scene(&c, g, "v", &entries, side, &nests);
        assert_eq!(
            marks(&sc),
            vec![
                (s("box zz_outer"), Change::Inside),
                (s("box zz_outer/zz_side"), Change::Changed),
            ],
            "{side:?}"
        );
    }
}

/// Two parts nest documents with the same ids; only the first one's document differs. The second
/// part's drawing carries no mark.
#[test]
fn vdiff_adv_two_nesting_parts_mark_only_the_drawing_whose_document_differs() {
    let c = nesting();
    let inner = |path: &str, size: i64| {
        read(
            &c,
            path,
            json!({ "zz_p": { "block": "zz_x", "zz_size": size }, "zz_q": { "block": "zz_y" } }),
            json!([{ "from": "zz_q", "to": "zz_p", "carries": "zz_op" }]),
        )
    };
    let outer = |path: &str, one: &str, two: &str| {
        read(
            &c,
            path,
            json!({
                "zz_o1": { "block": "zz_x", "zz_holds": one },
                "zz_o2": { "block": "zz_x", "zz_holds": two }
            }),
            json!([]),
        )
    };
    let (d1, d2, d3) = (stub(1), stub(2), stub(3));
    let nests = nests_of(&[
        (d1.clone(), inner("d/i1.yaml", 1)),
        (d2.clone(), inner("d/i2.yaml", 2)),
        (d3.clone(), inner("d/i3.yaml", 7)),
    ]);
    let a = outer("d/a.yaml", &d1, &d3);
    let b = outer("d/b.yaml", &d2, &d3);
    let entries = compare(&a, &b, &nests);
    for (side, g) in [(Side::Base, &a), (Side::Other, &b)] {
        let sc = scene(&c, g, "v", &entries, side, &nests);
        assert!(
            sc.boxes.iter().all(|b| b.nested.is_some()),
            "both parts draw their document"
        );
        assert_eq!(
            marks(&sc),
            vec![
                (s("box zz_o1"), Change::Inside),
                (s("box zz_o1/zz_p"), Change::Changed),
            ],
            "{side:?}"
        );
    }
}
