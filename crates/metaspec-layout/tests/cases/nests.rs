//! A part that nests a document by its digest (`nests: { field }` of the class): the room the
//! nested drawing takes is reserved in the outer scene at build time, and the part's box carries
//! the inner boxes and edges in `nested`. On the two invented packs under `fixtures/nests/`, each
//! extending one fixture pack, and on hand-built graphs with stub digests for a cycle, the depth
//! cap and a digest no document has. No test names a word of a pack: the part that nests is the
//! one with `nests`, the nested document the one whose digest it names.

use super::common::{compiled, golden, repo, schema_errors};
use metaspec_core::adapter::NEST_UNKNOWN;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{DocumentClass, Layout, Shape};
use metaspec_core::pack::{BaseArgs, Pack, load_extending, read_manifest};
use metaspec_core::search::result::digest;
use metaspec_layout::nests::{MAX_DEPTH, Nestable, Nests, layout_nesting};
use metaspec_layout::scene::{Rect, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout, svg, views_of};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Every pack under `fixtures/nests/`: its name, the loaded pack and its manifest file.
fn packs() -> Vec<(String, Pack, PathBuf)> {
    let root = repo().join("fixtures/nests");
    let mut manifests: Vec<PathBuf> = std::fs::read_dir(root.join("manifests"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    manifests.sort();
    assert!(manifests.len() >= 2, "{manifests:?}");
    manifests
        .into_iter()
        .map(|path| {
            let manifest = read_manifest(&path).unwrap();
            let base = manifest
                .extends
                .clone()
                .expect("each extends a fixture pack");
            let base_manifest = repo().join(format!("fixtures/manifests/{base}.yaml"));
            let base_dir = repo().join(format!("fixtures/packs/{base}"));
            let name = manifest.pack.clone();
            let args = BaseArgs {
                manifest: Some(&base_manifest),
                dir: Some(&base_dir),
            };
            let (report, pack) = load_extending(&root.join(&name), manifest, args, &compiled);
            let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
            (name, pack, path)
        })
        .collect()
}

/// One document of a pack: its class and graph.
struct Doc {
    class: DocumentClass,
    graph: Graph,
    digest: String,
}

fn docs(pack: &Pack) -> Vec<Doc> {
    let blocks = pack.manifest.blocks();
    let mut out = Vec::new();
    for (class, documents) in pack.manifest.documents.iter().zip(&pack.documents) {
        if class.shape != Shape::PartsLinks {
            continue;
        }
        for d in documents {
            let graph = graph::read_with_aliases(
                class,
                &d.path,
                d.value.as_ref().unwrap(),
                &blocks.fields(),
                &blocks.aliases,
            );
            out.push(Doc {
                class: class.clone(),
                graph,
                digest: d.digest.clone().expect("a digest of each read document"),
            });
        }
    }
    out
}

/// The part of `g` that nests a document, and the digest it names.
fn nesting(g: &Graph) -> Option<(String, String)> {
    g.parts
        .iter()
        .find_map(|p| Some((p.id.clone(), p.nests.clone()?)))
}

fn one<'a>(s: &'a Scene, id: &str) -> &'a SceneBox {
    let found: Vec<_> = s.boxes.iter().filter(|b| b.id == id && !b.ghost).collect();
    assert_eq!(found.len(), 1, "{id}");
    found[0]
}

/// Every inner box of `b`, at any depth.
fn inner_boxes(b: &SceneBox, out: &mut Vec<SceneBox>) {
    if let Some(n) = &b.nested {
        for c in &n.boxes {
            out.push(c.clone());
            inner_boxes(c, out);
        }
    }
}

fn meets(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn rect(b: &SceneBox) -> Rect {
    Rect {
        x: b.x,
        y: b.y,
        w: b.w,
        h: b.h,
    }
}

/// The scenes of the document that nests another (each view of layout nested or rows), with
/// its graph, the part that nests and the nested document.
struct Outer<'a> {
    pack: &'a str,
    doc: &'a Doc,
    part: String,
    inner: &'a Doc,
    scenes: Vec<(ViewSpec, Scene)>,
}

fn outers<'a>(all: &'a [(String, Pack, PathBuf, Vec<Doc>, Nests)]) -> Vec<Outer<'a>> {
    let mut out = Vec::new();
    for (name, pack, _, docs, nests) in all {
        let style = Style::of_pack(pack);
        for doc in docs {
            let Some((part, d)) = nesting(&doc.graph) else {
                continue;
            };
            let Some(inner) = docs.iter().find(|x| x.digest == d) else {
                continue;
            };
            let scenes = views_of(&doc.class, &doc.graph)
                .into_iter()
                .filter(|v| matches!(v.layout, Layout::Nested | Layout::Rows))
                .map(|v| {
                    let s = layout_nesting(&doc.graph, &v, &style, &[], nests, Some(&doc.digest));
                    (v, s)
                })
                .collect();
            out.push(Outer {
                pack: name,
                doc,
                part,
                inner,
                scenes,
            });
        }
    }
    out
}

fn loaded() -> Vec<(String, Pack, PathBuf, Vec<Doc>, Nests)> {
    packs()
        .into_iter()
        .map(|(name, pack, manifest)| {
            let docs = docs(&pack);
            let nests = Nests::of_pack(&pack);
            (name, pack, manifest, docs, nests)
        })
        .collect()
}

#[test]
fn each_pack_has_a_document_whose_part_nests_another_by_the_digest_of_its_bytes() {
    let all = loaded();
    for (name, pack, _, docs, _) in &all {
        let class = pack
            .manifest
            .documents
            .iter()
            .find(|c| c.nests.is_some())
            .unwrap_or_else(|| panic!("{name}: a class with nests"));
        let field = &class.nests.as_ref().unwrap().field;
        let outer = docs
            .iter()
            .find(|d| nesting(&d.graph).is_some_and(|(_, d)| docs.iter().any(|x| x.digest == d)))
            .unwrap_or_else(|| panic!("{name}: a document that nests another"));
        let (part, want) = nesting(&outer.graph).unwrap();
        // The digest is the SHA-256 of the nested file's bytes as read (P2).
        let inner = docs.iter().find(|x| x.digest == want).unwrap();
        let bytes = std::fs::read(pack.root.join(&inner.graph.document)).unwrap();
        assert_eq!(digest(&bytes), want, "{name}: {}", inner.graph.document);
        // The part's field holds it as written, and the graph carries it as `nests`.
        let p = outer.graph.part(&part).unwrap();
        assert_eq!(p.fields.get(field), Some(&Value::from(want.clone())));
        let value = serde_json::to_value(&outer.graph).unwrap();
        let written = value["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == part.as_str())
            .unwrap();
        assert_eq!(written["nests"], Value::from(want), "{name}");
        assert_eq!(
            schema_errors("metaspec-graph-1.schema.json", &value),
            Vec::<String>::new()
        );
    }
}

#[test]
fn the_manifests_with_nests_follow_the_pack_schema() {
    // The manifest is read against `metaspec-pack/1` (`read_manifest` validates it); the same
    // manifest with another key in `nests`, or with `nests` but no `field`, is refused.
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("nests-manifests");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, pack, manifest, _, _) in loaded() {
        let class = pack.manifest.documents.iter().find(|c| c.nests.is_some());
        let field = &class
            .unwrap_or_else(|| panic!("{name}"))
            .nests
            .as_ref()
            .unwrap()
            .field;
        let text = std::fs::read_to_string(&manifest).unwrap();
        let written = format!("nests: {{ field: {field} }}");
        assert!(text.contains(&written), "{name}");
        read_manifest(&manifest).unwrap();
        for bad in [
            format!("nests: {{ field: {field}, by: x }}"),
            String::from("nests: {}"),
        ] {
            let path = dir.join(format!("{name}.yaml"));
            std::fs::write(&path, text.replace(&written, &bad)).unwrap();
            let issues = read_manifest(&path).expect_err(&bad);
            assert!(
                issues.iter().any(|i| i.code == "manifest_invalid"),
                "{name} {bad}: {issues:?}"
            );
        }
    }
}

#[test]
fn a_document_without_nests_has_no_nests_in_its_graph() {
    for (_, _, _, docs, _) in loaded() {
        for d in docs.iter().filter(|d| nesting(&d.graph).is_none()) {
            let value = serde_json::to_value(&d.graph).unwrap();
            for p in value["parts"].as_array().unwrap() {
                assert!(p.get("nests").is_none(), "{}", d.graph.document);
            }
        }
    }
}

#[test]
fn the_box_of_the_part_holds_the_inner_drawing_in_the_room_it_reserves() {
    let all = loaded();
    let outers = outers(&all);
    assert!(outers.len() >= 2, "one outer document per pack");
    let mut packs: Vec<&str> = outers.iter().map(|o| o.pack).collect();
    packs.dedup();
    assert!(packs.len() >= 2, "{packs:?}");
    let mut banded = 0;
    for o in &outers {
        assert!(!o.scenes.is_empty(), "{}", o.doc.graph.document);
        let style = Style::of_pack(&all.iter().find(|a| a.0 == o.pack).unwrap().1);
        // The inner drawing is the first view of the nested document's class that is nested
        // or rows (P6), laid out as it would be alone.
        let inner_view = views_of(&o.inner.class, &o.inner.graph)
            .into_iter()
            .find(|v| matches!(v.layout, Layout::Nested | Layout::Rows))
            .unwrap();
        let alone = layout(&o.inner.graph, &inner_view, &style, &[]);
        for (view, s) in &o.scenes {
            let at = format!("{} {} {}", o.pack, o.doc.graph.document, view.id);
            let p = one(s, &o.part);
            let n = p.nested.as_ref().unwrap_or_else(|| panic!("{at}: nested"));
            assert_eq!(n.document, o.inner.graph.document, "{at}");
            assert_eq!(n.view, inner_view.id, "{at}");
            assert_eq!(n.layout, inner_view.layout.as_str(), "{at}");
            // The reserved room is at least the size of the inner drawing alone (row 3).
            assert!(n.w >= alone.width && n.h >= alone.height, "{at}: {n:?}");
            let ids = |bs: &[SceneBox]| bs.iter().map(|b| b.id.clone()).collect::<Vec<_>>();
            assert_eq!(ids(&n.boxes), ids(&alone.boxes), "{at}");
            assert_eq!(n.edges.len(), alone.edges.len(), "{at}");
            // A drawing of layout rows keeps the bands of the view alone, moved into the room
            // (D469 d); the room's top is where the drawing alone has its 0.
            assert_eq!(n.rows.len(), alone.rows.len(), "{at}");
            banded += n.rows.len();
            for (r, a) in n.rows.iter().zip(&alone.rows) {
                assert_eq!((&r.title, r.h), (&a.title, a.h), "{at}");
                assert!((r.y - a.y - n.y).abs() < 0.11, "{at}: band {}", r.title);
            }
            // The room lies inside the part's box, below its text.
            assert!(
                p.x <= n.x && n.x + n.w <= p.x + p.w && p.y < n.y && n.y + n.h <= p.y + p.h,
                "{at}: room {n:?} in box {:?}",
                rect(p)
            );
            // Every inner box lies inside the border of the part (row 4), and inside the room.
            let mut inner = Vec::new();
            inner_boxes(p, &mut inner);
            assert!(!inner.is_empty(), "{at}");
            for b in &inner {
                assert!(
                    p.x <= b.x && b.x + b.w <= p.x + p.w && p.y <= b.y && b.y + b.h <= p.y + p.h,
                    "{at}: {} {:?} outside {:?}",
                    b.id,
                    rect(b),
                    rect(p)
                );
                assert!(
                    n.x <= b.x && b.x + b.w <= n.x + n.w && n.y <= b.y && b.y + b.h <= n.y + n.h,
                    "{at}: {} outside the room",
                    b.id
                );
            }
            // Each inner box is the box of the drawing alone, moved by one offset.
            let (dx, dy) = (
                n.boxes[0].x - alone.boxes[0].x,
                n.boxes[0].y - alone.boxes[0].y,
            );
            for (b, a) in n.boxes.iter().zip(&alone.boxes) {
                assert!(
                    (b.x - a.x - dx).abs() < 0.11 && (b.y - a.y - dy).abs() < 0.11,
                    "{at}: {}",
                    b.id
                );
                assert_eq!((b.w, b.h), (a.w, a.h), "{at}: {}", b.id);
            }
            let value = serde_json::to_value(s).unwrap();
            assert_eq!(
                schema_errors("metaspec-scene-1.schema.json", &value),
                Vec::<String>::new(),
                "{at}"
            );
        }
    }
    assert!(banded > 0, "a drawing of layout rows with its bands");
}

#[test]
fn no_other_box_moves_or_covers_the_room_and_the_static_drawing_is_the_collapsed_one() {
    let all = loaded();
    for o in outers(&all) {
        let style = Style::of_pack(&all.iter().find(|a| a.0 == o.pack).unwrap().1);
        for (view, s) in &o.scenes {
            let at = format!("{} {} {}", o.pack, o.doc.graph.document, view.id);
            let p = one(s, &o.part);
            let n = p.nested.as_ref().unwrap();
            let room = Rect {
                x: n.x,
                y: n.y,
                w: n.w,
                h: n.h,
            };
            // The boxes the part sits in, and the boxes inside it, hold the room or are held.
            let mut around = Vec::new();
            let mut cur = p.parent.clone();
            while let Some(id) = cur {
                cur = one(s, &id).parent.clone();
                around.push(id);
            }
            for b in &s.boxes {
                if b.id == o.part || around.contains(&b.id) || b.parent.as_deref() == Some(&o.part)
                {
                    continue;
                }
                assert!(!meets(&rect(b), &room), "{at}: {} covers the room", b.id);
            }
            // Against the same view laid out with nesting turned off (no `nests` read): the room
            // grows only the part and the boxes it sits in (D461), so every other box keeps its
            // size, its parent and its place in the drawing order, and no two of them change
            // their order left to right or top to bottom; a box that moves to another row or
            // past another box, or that changes its size, is caught. Positions shift by the
            // room, so they are not compared one to one.
            let plain = layout(&o.doc.graph, view, &style, &[]);
            let ids = |bs: &[SceneBox]| {
                bs.iter()
                    .map(|b| (b.id.clone(), b.parent.clone(), b.ghost))
                    .collect::<Vec<_>>()
            };
            assert_eq!(ids(&s.boxes), ids(&plain.boxes), "{at}");
            let grown = |b: &SceneBox| {
                b.id == o.part || around.contains(&b.id) || b.parent.as_deref() == Some(&o.part)
            };
            let pairs: Vec<(&SceneBox, &SceneBox)> = s
                .boxes
                .iter()
                .zip(&plain.boxes)
                .filter(|(a, _)| !grown(a) || a.parent.as_deref() == Some(&o.part))
                .collect();
            for (a, b) in &pairs {
                if !grown(a) {
                    assert_eq!((a.w, a.h), (b.w, b.h), "{at}: {} changed its size", a.id);
                }
            }
            for (a, pa) in &pairs {
                for (c, pc) in &pairs {
                    if pa.x < pc.x {
                        assert!(a.x < c.x, "{at}: {} moved past {} sideways", a.id, c.id);
                    }
                    if pa.y < pc.y {
                        assert!(a.y < c.y, "{at}: {} moved past {} up or down", a.id, c.id);
                    }
                }
            }
            assert!(pairs.len() >= 2, "{at}: boxes to compare");
            // One scene for both states (row 5), and the static drawing is the collapsed one
            // (P9): it draws no part of `nested`.
            let mut collapsed = s.clone();
            for b in &mut collapsed.boxes {
                b.nested = None;
            }
            assert_eq!(svg::svg(s, "g"), svg::svg(&collapsed, "g"), "{at}");
        }
    }
}

#[test]
fn the_outer_scenes_are_the_committed_ones() {
    let all = loaded();
    for o in outers(&all) {
        for (view, s) in &o.scenes {
            let stem = o
                .doc
                .graph
                .document
                .rsplit('/')
                .next()
                .unwrap()
                .trim_end_matches(".yaml");
            let text = serde_json::to_string_pretty(s).unwrap() + "\n";
            golden(
                &format!("nests/{}/{stem}.{}.json", o.pack, view.id.replace('/', ".")),
                &text,
            );
        }
    }
}

#[test]
fn a_digest_no_document_has_draws_a_plain_box_and_one_finding_that_does_not_gate() {
    let all = loaded();
    let mut seen = 0;
    for (name, pack, _, docs, nests) in &all {
        let style = Style::of_pack(pack);
        for doc in docs {
            let Some((part, d)) = nesting(&doc.graph) else {
                continue;
            };
            if docs.iter().any(|x| x.digest == d) {
                assert!(nests.findings(&doc.graph).is_empty());
                continue;
            }
            seen += 1;
            let found = nests.findings(&doc.graph);
            assert_eq!(found.len(), 1, "{name} {}", doc.graph.document);
            assert_eq!(found[0].rule, NEST_UNKNOWN);
            assert!(!found[0].gate);
            assert_eq!(found[0].subject, format!("part:{part}"));
            assert!(found[0].message.contains(&d));
            for v in views_of(&doc.class, &doc.graph)
                .into_iter()
                .filter(|v| matches!(v.layout, Layout::Nested | Layout::Rows))
            {
                let with = layout_nesting(&doc.graph, &v, &style, &found, nests, Some(&doc.digest));
                let plain = layout(&doc.graph, &v, &style, &found);
                assert!(one(&with, &part).nested.is_none());
                assert_eq!(with, plain, "{name} {} {}", doc.graph.document, v.id);
                // The finding is marked on the part's box.
                assert!(one(&with, &part).findings.contains(&1));
            }
        }
    }
    assert!(seen >= 2, "a stray document per pack");
}

// Hand-built graphs with stub digests: invented words, no pack.

fn class() -> DocumentClass {
    serde_json::from_value(json!({
        "class": "c",
        "title": "C",
        "paths": ["*.yaml"],
        "shape": "parts-links/1",
        "name": "name",
        "nests": { "field": "holds" },
        "views": [{ "id": "v", "title": "V", "layout": "nested" }]
    }))
    .unwrap()
}

fn stub(n: u8) -> String {
    format!("sha256:{}", format!("{n:02x}").repeat(32))
}

/// A graph of two parts, `a` nesting `holds` when given, and a link from `b` to `a`.
fn doc(path: &str, holds: Option<&str>) -> Graph {
    let mut a = json!({ "block": "x" });
    if let Some(h) = holds {
        a["holds"] = Value::from(h);
    }
    graph::read(
        &class(),
        path,
        &json!({
            "name": path,
            "parts": { "a": a, "b": { "block": "y" } },
            "links": [{ "from": "b", "to": "a", "carries": "z" }]
        }),
    )
}

fn nests_of(docs: &[(String, Graph)]) -> Nests {
    let mut documents = BTreeMap::new();
    for (d, g) in docs {
        let view = views_of(&class(), g).into_iter().next();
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

fn first_view(g: &Graph) -> ViewSpec {
    views_of(&class(), g).into_iter().next().unwrap()
}

/// How deep the drawing goes: 0 for a plain box `a`, 1 when `a` holds a drawing whose `a` is
/// plain, and so on.
fn depth(s: &Scene) -> usize {
    fn of(b: &SceneBox) -> usize {
        match &b.nested {
            None => 0,
            Some(n) => {
                1 + n
                    .boxes
                    .iter()
                    .filter(|c| c.id == "a")
                    .map(of)
                    .max()
                    .unwrap_or(0)
            }
        }
    }
    of(one(s, "a"))
}

#[test]
fn a_document_that_nests_itself_is_cut_where_it_closes() {
    let own = stub(1);
    let g = doc("self.yaml", Some(&own));
    let nests = nests_of(&[(own.clone(), g.clone())]);
    let s = layout_nesting(
        &g,
        &first_view(&g),
        &Style::default(),
        &[],
        &nests,
        Some(&own),
    );
    assert_eq!(depth(&s), 0);
    assert_eq!(s, layout(&g, &first_view(&g), &Style::default(), &[]));
    // Through another document: the outer draws the other, whose part is cut where it names
    // the outer again.
    let (x, y) = (stub(2), stub(3));
    let gx = doc("x.yaml", Some(&y));
    let gy = doc("y.yaml", Some(&x));
    let nests = nests_of(&[(x.clone(), gx.clone()), (y.clone(), gy)]);
    let s = layout_nesting(
        &gx,
        &first_view(&gx),
        &Style::default(),
        &[],
        &nests,
        Some(&x),
    );
    assert_eq!(depth(&s), 1);
    assert!(
        nests.findings(&gx).is_empty(),
        "a known digest is no finding"
    );
}

#[test]
fn the_depth_of_nesting_is_capped() {
    // A chain of documents, each nesting the next: the drawing holds MAX_DEPTH levels, and the
    // part past the cap is a plain box.
    let n = MAX_DEPTH + 3;
    let ids: Vec<String> = (0..n).map(|i| stub(10 + i as u8)).collect();
    let graphs: Vec<(String, Graph)> = (0..n)
        .map(|i| {
            let next = ids.get(i + 1).map(String::as_str);
            (ids[i].clone(), doc(&format!("d{i}.yaml"), next))
        })
        .collect();
    let nests = nests_of(&graphs);
    let g = &graphs[0].1;
    let s = layout_nesting(
        g,
        &first_view(g),
        &Style::default(),
        &[],
        &nests,
        Some(&ids[0]),
    );
    assert_eq!(depth(&s), MAX_DEPTH);
    assert_eq!(MAX_DEPTH, 3);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
}

#[test]
fn a_stub_digest_no_document_has_gives_one_finding_that_does_not_gate() {
    let zero = format!("sha256:{}", "0".repeat(64));
    let g = doc("outer.yaml", Some(&zero));
    let nests = nests_of(&[(stub(4), doc("other.yaml", None))]);
    let found = nests.findings(&g);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (
            found[0].rule.as_str(),
            found[0].gate,
            found[0].subject.as_str()
        ),
        (NEST_UNKNOWN, false, "part:a")
    );
    let s = layout_nesting(&g, &first_view(&g), &Style::default(), &found, &nests, None);
    assert!(one(&s, "a").nested.is_none());
    assert_eq!(s, layout(&g, &first_view(&g), &Style::default(), &found));
    // No class nests: no finding and no nesting, whatever the fields hold.
    assert!(
        Nests::default()
            .findings(&doc("plain.yaml", None))
            .is_empty()
    );
}
