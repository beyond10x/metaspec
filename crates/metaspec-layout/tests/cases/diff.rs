//! Two variants of a document (story:graph-variant-diff, D490 to D499): the scenes of both
//! documents, laid out as without a diff and then marked. A box, an edge or a badge of what
//! differs carries `change`; nothing moves, and dropping every `change` gives the unmarked
//! scene byte for byte. Hand-built graphs of invented `zz_` words with stub digests.

use super::common::schema_errors;
use metaspec_core::diff::{Change, Entry, Variant};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_layout::diff::{self, Side};
use metaspec_layout::nests::{Nestable, Nests, layout_nesting};
use metaspec_layout::scene::{Badge, Edge, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A class of an invented pack: parts sit `in` another by `zz_in`, nest a document by
/// `zz_holds`, and are drawn in the views `nested` and `rows`.
fn class() -> DocumentClass {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: zz_in }, nests: { field: zz_holds }, views: [{ id: n, title: N, layout: nested }, { id: r, title: R, layout: rows }] }\n";
    manifest::parse(text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents[0]
        .clone()
}

/// A class whose one view collapses every region.
fn collapsing() -> DocumentClass {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: zz_in }, views: [{ id: v, title: V, layout: nested, collapse: all }] }\n";
    manifest::parse(text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents[0]
        .clone()
}

fn stub(n: u8) -> String {
    format!("sha256:{}", format!("{n:02x}").repeat(32))
}

fn read_in(class: &DocumentClass, path: &str, parts: Value, links: Value) -> Graph {
    graph::read(
        class,
        path,
        &json!({ "n": path, "parts": parts, "links": links }),
    )
}

fn read(path: &str, parts: Value, links: Value) -> Graph {
    read_in(&class(), path, parts, links)
}

fn outer(path: &str, holds: &str) -> Graph {
    read(
        path,
        json!({ "zz_outer": { "block": "zz_x", "zz_holds": holds }, "zz_side": { "block": "zz_y" } }),
        json!([{ "from": "zz_side", "to": "zz_outer", "carries": "zz_op" }]),
    )
}

fn inner(path: &str, size: i64) -> Graph {
    read(
        path,
        json!({ "zz_p": { "block": "zz_x", "zz_size": size }, "zz_q": { "block": "zz_y" } }),
        json!([{ "from": "zz_q", "to": "zz_p", "carries": "zz_op" }]),
    )
}

fn nests_of(docs: &[(String, Graph)]) -> Nests {
    let mut documents = BTreeMap::new();
    for (d, g) in docs {
        let view = metaspec_layout::nests::view_of(&class(), g);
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

fn views(class: &DocumentClass, g: &Graph) -> Vec<ViewSpec> {
    views_of(class, g)
}

/// Every mark of a scene, at any depth: `box <path>`, `edge <path>` or `badge <path>` with the
/// ids of the parts nesting it before its own, joined with `/`, and the change.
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

fn compare(base: (&Graph, &str), other: (&Graph, &str), nests: &Nests) -> Vec<Entry> {
    diff::compare(
        Variant {
            graph: base.0,
            digest: Some(base.1),
        },
        Variant {
            graph: other.0,
            digest: Some(other.1),
        },
        nests,
    )
}

/// The scenes of `g` in each view, laid out with its nesting and marked for `side`.
fn marked(
    class: &DocumentClass,
    g: &Graph,
    own: &str,
    entries: &[Entry],
    side: Side,
    nests: &Nests,
) -> Vec<(Scene, Scene)> {
    views(class, g)
        .iter()
        .map(|v| {
            let plain = layout_nesting(g, v, &Style::default(), &[], nests, Some(own));
            let mut with = plain.clone();
            diff::mark(&mut with, g, entries, side, nests);
            (plain, with)
        })
        .collect()
}

struct Pair {
    a: Graph,
    b: Graph,
    nests: Nests,
}

fn one_nested() -> Pair {
    let (d1, d2) = (stub(1), stub(2));
    let nests = nests_of(&[
        (d1.clone(), inner("d/inner-a.yaml", 1)),
        (d2.clone(), inner("d/inner-b.yaml", 2)),
    ]);
    Pair {
        a: outer("d/a.yaml", &d1),
        b: outer("d/b.yaml", &d2),
        nests,
    }
}

#[test]
fn vdiff_one_nested_marks_the_inner_box_changed_and_its_nesting_box_inside_on_both_scenes() {
    let p = one_nested();
    let entries = compare((&p.a, &stub(90)), (&p.b, &stub(91)), &p.nests);
    for (side, g, own) in [(Side::Base, &p.a, stub(90)), (Side::Other, &p.b, stub(91))] {
        let scenes = marked(&class(), g, &own, &entries, side, &p.nests);
        assert_eq!(scenes.len(), 2);
        for (_, s) in &scenes {
            assert_eq!(
                marks(s),
                vec![
                    (String::from("box zz_outer"), Change::Inside),
                    (String::from("box zz_outer/zz_p"), Change::Changed),
                ],
                "{side:?} {}",
                s.view.id
            );
        }
    }
}

#[test]
fn vdiff_added_removed_show_added_on_the_other_scene_and_removed_on_the_base_scene() {
    let base = read(
        "d/base.yaml",
        json!({ "zz_a": { "block": "zz_x" }, "zz_b": { "block": "zz_y" } }),
        json!([{ "from": "zz_b", "to": "zz_a", "carries": "zz_op" }]),
    );
    let other = read(
        "d/other.yaml",
        json!({ "zz_a": { "block": "zz_x" }, "zz_c": { "block": "zz_y" } }),
        json!([{ "from": "zz_c", "to": "zz_a", "carries": "zz_op" }]),
    );
    let none = Nests::default();
    let entries = compare((&base, &stub(90)), (&other, &stub(91)), &none);
    for (_, s) in marked(&class(), &base, &stub(90), &entries, Side::Base, &none) {
        assert_eq!(
            marks(&s),
            vec![
                (String::from("box zz_b"), Change::Removed),
                (String::from("edge zz_b->zz_a:zz_op"), Change::Removed),
            ],
            "{}",
            s.view.id
        );
    }
    for (_, s) in marked(&class(), &other, &stub(91), &entries, Side::Other, &none) {
        assert_eq!(
            marks(&s),
            vec![
                (String::from("box zz_c"), Change::Added),
                (String::from("edge zz_c->zz_a:zz_op"), Change::Added),
            ],
            "{}",
            s.view.id
        );
    }
}

#[test]
fn vdiff_layout_stable_dropping_every_change_gives_the_unmarked_scene_byte_for_byte() {
    let p = one_nested();
    let entries = compare((&p.a, &stub(90)), (&p.b, &stub(91)), &p.nests);
    let mut layouts = Vec::new();
    for (side, g, own) in [(Side::Base, &p.a, stub(90)), (Side::Other, &p.b, stub(91))] {
        for (plain, with) in marked(&class(), g, &own, &entries, side, &p.nests) {
            layouts.push(plain.view.layout.clone());
            assert_ne!(plain, with, "{}: the marked scene has marks", plain.view.id);
            let plain_text = serde_json::to_string_pretty(&plain).unwrap();
            // Through the scene's own type.
            let mut dropped = with.clone();
            diff::unmark(&mut dropped);
            assert_eq!(serde_json::to_string_pretty(&dropped).unwrap(), plain_text);
            // Through the JSON: every key `change` removed, at any depth.
            let mut value = serde_json::to_value(&with).unwrap();
            fn drop_change(v: &mut Value) -> usize {
                match v {
                    Value::Object(m) => {
                        let n = usize::from(m.shift_remove("change").is_some());
                        n + m.values_mut().map(drop_change).sum::<usize>()
                    }
                    Value::Array(a) => a.iter_mut().map(drop_change).sum(),
                    _ => 0,
                }
            }
            assert_eq!(drop_change(&mut value), 2, "{}", plain.view.id);
            assert_eq!(serde_json::to_string_pretty(&value).unwrap(), plain_text);
        }
    }
    layouts.sort();
    layouts.dedup();
    assert_eq!(layouts, ["nested", "rows"]);
}

#[test]
fn vdiff_schema_a_marked_scene_follows_the_scene_schema() {
    let p = one_nested();
    let entries = compare((&p.a, &stub(90)), (&p.b, &stub(91)), &p.nests);
    for (plain, with) in marked(&class(), &p.a, &stub(90), &entries, Side::Base, &p.nests) {
        for s in [&plain, &with] {
            assert_eq!(
                schema_errors(
                    "metaspec-scene-1.schema.json",
                    &serde_json::to_value(s).unwrap()
                ),
                Vec::<String>::new()
            );
        }
        let mut bad = serde_json::to_value(&with).unwrap();
        bad["boxes"][0]["change"] = json!("zz_moved");
        assert!(!schema_errors("metaspec-scene-1.schema.json", &bad).is_empty());
    }
}

#[test]
fn vdiff_a_collapsed_region_is_inside_when_a_part_in_it_changed() {
    let parts = |size: i64| {
        json!({
            "zz_r": { "block": "zz_x" },
            "zz_m": { "block": "zz_y", "zz_in": "zz_r", "zz_size": size },
            "zz_n": { "block": "zz_y", "zz_in": "zz_r" },
            "zz_out": { "block": "zz_x" }
        })
    };
    let links = json!([{ "from": "zz_out", "to": "zz_m", "carries": "zz_op" }]);
    let a = read_in(&collapsing(), "d/a.yaml", parts(1), links.clone());
    let b = read_in(&collapsing(), "d/b.yaml", parts(2), links);
    let none = Nests::default();
    let entries = compare((&a, &stub(90)), (&b, &stub(91)), &none);
    let scenes = marked(&collapsing(), &a, &stub(90), &entries, Side::Base, &none);
    let (_, s) = &scenes[0];
    let region = s.boxes.iter().find(|b| b.id == "zz_r").unwrap();
    assert!(region.collapsed.is_some(), "the region is collapsed");
    assert_eq!(marks(s), vec![(String::from("box zz_r"), Change::Inside)]);
    // The view of the region draws the part itself as changed.
    let inner = scenes
        .iter()
        .map(|(_, s)| s)
        .find(|s| s.view.id == "v/zz_r")
        .expect("the view of the region");
    assert!(
        marks(inner).contains(&(String::from("box zz_m"), Change::Changed)),
        "{:?}",
        marks(inner)
    );
}
