//! The candidate space of a document (`metaspec_core::search::space`): the marked places in
//! document order with their ranges, in both forms of `vary` (a list, or `{min, max, step}`),
//! the places it passes over as `ignored`, the size, the points in odometer order and the
//! candidate of a point as a document and a `metaspec-patch/1` of `set_field` edits.
//!
//! The places of the marked document of each fixture pack are compared with
//! `fixtures/expected/space/<pack>.json`; every other case reads a document the test writes,
//! with a class of each fixture pack. Every field name and word is invented (`zz_*`). No tool
//! starts.

use super::common::{load_pack, load_with_block_field, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{DocumentClass, Shape};
use metaspec_core::search::result::Edit;
use metaspec_core::search::space::Space;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const FIELD_A: &str = "zz_field_a";
const FIELD_B: &str = "zz_field_b";
const WORD_A: &str = "zz_word_a";
const WORD_B: &str = "zz_word_b";

/// The first `parts-links/1` class of a pack.
fn class_of(pack: &Pack) -> &DocumentClass {
    pack.manifest
        .documents
        .iter()
        .find(|c| c.shape == Shape::PartsLinks)
        .expect("a parts-links/1 class")
}

/// For each fixture pack, with its own manifest or with `blocks.field` set to `field`: the
/// document `text` (YAML) at `d/zz_doc.yaml`, its graph and its space.
fn spaces(field: Option<Value>, text: &str) -> Vec<(String, Value, Graph, Space)> {
    let doc: Value = serde_yaml_ng::from_str(text).expect("the test's document is YAML");
    let mut out = Vec::new();
    for (name, dir) in packs() {
        let (report, pack) = match &field {
            Some(f) => load_with_block_field(&dir, f.clone(), &[]),
            None => load_pack(&dir),
        };
        assert!(report.valid, "{name}: {:?}", report.errors);
        let pack = pack.expect("loads");
        let class = class_of(&pack);
        let blocks = pack.manifest.blocks();
        let fields = blocks.fields();
        let g = graph::read_with_aliases(class, "d/zz_doc.yaml", &doc, &fields, &blocks.aliases);
        let s = Space::read(class, "d/zz_doc.yaml", &doc, &fields, &blocks.aliases);
        assert_eq!(
            schema_errors(
                "metaspec-graph-1.schema.json",
                &serde_json::to_value(&g).unwrap()
            ),
            Vec::<String>::new(),
            "{name}: the graph follows the schema"
        );
        out.push((name, doc.clone(), g, s));
    }
    out
}

/// A document with one part `a` whose fields are `fields` (YAML flow text, without braces).
fn one_part(fields: &str) -> String {
    format!("n: x\nparts:\n  a: {{ {fields} }}\nlinks: []\n")
}

/// The ranges of a space's places.
fn ranges(s: &Space) -> Vec<Vec<Value>> {
    s.places.iter().map(|p| p.range.clone()).collect()
}

#[test]
fn search_space_fixture_packs_match_the_golden() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let path = repo().join(format!("fixtures/expected/space/{name}.json"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want: Value = serde_json::from_str(&text).expect("the golden is JSON");
        let blocks = pack.manifest.blocks();
        let mut marked = Vec::new();
        for (class, documents) in pack.manifest.documents.iter().zip(&pack.documents) {
            if class.shape != Shape::PartsLinks {
                continue;
            }
            for document in documents {
                let value = document.value.clone().expect("YAML");
                let s = Space::read(
                    class,
                    &document.path,
                    &value,
                    &blocks.fields(),
                    &blocks.aliases,
                );
                if s.places.is_empty() && s.ignored.is_empty() {
                    assert_eq!(s.size(), 1, "{name} {}: an empty space", document.path);
                    continue;
                }
                let got = json!({
                    "document": document.path,
                    "places": s.places,
                    "ignored": s.ignored,
                    "size": s.size(),
                });
                marked.push(got);
            }
        }
        assert_eq!(marked, vec![want], "{name}: the marked document's space");
    }
}

#[test]
fn search_space_list_form_keeps_its_order_and_adds_the_value() {
    let text = one_part(
        "zz_n: { value: 5, vary: [1, 3, 9] }, \
         zz_t: { value: zz_c, vary: [zz_b, zz_a] }, \
         zz_in: { value: 3, vary: [9, 3, 1] }, \
         zz_mixed: { value: 4, vary: [1, zz_x] }, \
         zz_any: { value: 1, vary: [[1], { zz_k: 2 }, null, true] }",
    );
    for (name, _, g, s) in spaces(None, &text) {
        assert_eq!(
            ranges(&s),
            vec![
                vec![json!(1), json!(3), json!(5), json!(9)],
                vec![json!("zz_b"), json!("zz_a"), json!("zz_c")],
                vec![json!(9), json!(3), json!(1)],
                vec![json!(1), json!("zz_x"), json!(4)],
                vec![
                    json!([1]),
                    json!({"zz_k": 2}),
                    Value::Null,
                    json!(true),
                    json!(1)
                ],
            ],
            "{name}"
        );
        assert_eq!(g.part("a").unwrap().markers.len(), 5, "{name}");
        assert!(s.ignored.is_empty(), "{name}: {:?}", s.ignored);
    }
}

#[test]
fn search_space_range_form_of_numbers() {
    let text = one_part(
        "zz_even: { value: 8, vary: { min: 2, max: 24, step: 2 } }, \
         zz_odd: { value: 5, vary: { min: 2, max: 8, step: 2 } }, \
         zz_half: { value: 1, vary: { min: 0.5, max: 2, step: 0.5 } }, \
         zz_short: { value: 1, vary: { min: 1, max: 10, step: 4 } }, \
         zz_one: { value: 3, vary: { min: 3, max: 3, step: 1 } }, \
         zz_neg: { value: 0, vary: { min: -2, max: 2, step: 2 } }",
    );
    let evens: Vec<Value> = (1..=12).map(|i| json!(2 * i)).collect();
    for (name, _, _, s) in spaces(None, &text) {
        assert_eq!(
            ranges(&s),
            vec![
                evens.clone(),
                vec![json!(2), json!(4), json!(5), json!(6), json!(8)],
                vec![json!(0.5), json!(1.0), json!(1.5), json!(2)],
                vec![json!(1), json!(5), json!(9)],
                vec![json!(3)],
                vec![json!(-2), json!(0), json!(2)],
            ],
            "{name}"
        );
        assert!(s.ignored.is_empty(), "{name}: {:?}", s.ignored);
    }
}

#[test]
fn search_space_range_form_of_texts_with_a_unit() {
    let text = one_part(
        "zz_s: { value: 3s, vary: { min: 1s, max: 4s, step: 1s } }, \
         zz_off: { value: 10s, vary: { min: 1s, max: 3s, step: 1s } }, \
         zz_bare: { value: \"4\", vary: { min: \"2\", max: \"6\", step: \"2\" } }, \
         zz_dec: { value: 1.0zz, vary: { min: 0.5zz, max: 1.5zz, step: 0.5zz } }",
    );
    for (name, _, _, s) in spaces(None, &text) {
        assert_eq!(
            ranges(&s),
            vec![
                vec![json!("1s"), json!("2s"), json!("3s"), json!("4s")],
                vec![json!("1s"), json!("2s"), json!("3s"), json!("10s")],
                vec![json!("2"), json!("4"), json!("6")],
                vec![json!("0.5zz"), json!("1.0zz"), json!("1.5zz")],
            ],
            "{name}"
        );
        assert!(s.ignored.is_empty(), "{name}: {:?}", s.ignored);
    }
}

/// D96: a range without `step` counts by 1 in the unit of `min`, for a number and for a text.
#[test]
fn search_space_range_without_step_counts_by_one() {
    let text = one_part(
        "zz_n: { value: 4, vary: { min: 2, max: 8 } }, \
         zz_s: { value: 3s, vary: { min: 2s, max: 5s } }, \
         zz_d: { value: 1.5zz, vary: { min: 0.5zz, max: 2.5zz } }, \
         zz_off: { value: 9, vary: { min: 2, max: 4 } }",
    );
    for (name, _, g, s) in spaces(None, &text) {
        assert_eq!(
            ranges(&s),
            vec![
                (2..=8).map(|n| json!(n)).collect::<Vec<_>>(),
                vec![json!("2s"), json!("3s"), json!("4s"), json!("5s")],
                vec![json!("0.5zz"), json!("1.5zz"), json!("2.5zz")],
                vec![json!(2), json!(3), json!(4), json!(9)],
            ],
            "{name}"
        );
        assert!(s.ignored.is_empty(), "{name}: {:?}", s.ignored);
        assert_eq!(g.part("a").unwrap().markers.len(), 4, "{name}");
    }
}

/// Each malformed `vary`: no marker in the graph, the mapping kept as the field it is, and an
/// ignored place with its path and a reason.
#[test]
fn search_space_malformed_vary_is_ignored_with_its_reason() {
    let cases = [
        ("zz_empty", "[]"),
        ("zz_scalar", "3"),
        ("zz_text", "zz_x"),
        ("zz_no_max", "{ min: 1, step: 1 }"),
        ("zz_extra", "{ min: 1, max: 3, step: 1, zz_k: 1 }"),
        ("zz_zero", "{ min: 1, max: 3, step: 0 }"),
        ("zz_negstep", "{ min: 1, max: 3, step: -1 }"),
        ("zz_down", "{ min: 3, max: 1, step: 1 }"),
        ("zz_units", "{ min: 1s, max: 4zz, step: 1s }"),
        ("zz_mix", "{ min: 1, max: \"4\", step: 1 }"),
        ("zz_compound", "{ min: 1h30zz, max: 3h30zz, step: 1h }"),
        ("zz_slash", "{ min: 1zz/s, max: 3zz/s, step: 1zz/s }"),
        ("zz_word", "{ min: zz_a, max: zz_b, step: zz_c }"),
        ("zz_huge", "{ min: 0, max: 100000, step: 1 }"),
        ("zz_bool", "{ min: true, max: true, step: true }"),
    ];
    let fields: Vec<String> = cases
        .iter()
        .map(|(k, vary)| format!("{k}: {{ value: 1, vary: {vary} }}"))
        .collect();
    let text = one_part(&fields.join(", "));
    for (name, doc, g, s) in spaces(None, &text) {
        assert!(s.places.is_empty(), "{name}: {:?}", s.places);
        assert_eq!(s.size(), 1, "{name}");
        let a = g.part("a").unwrap();
        assert!(a.markers.is_empty(), "{name}: {:?}", a.markers);
        let paths: Vec<&str> = s.ignored.iter().map(|i| i.path.as_str()).collect();
        let want: Vec<&str> = cases.iter().map(|(k, _)| *k).collect();
        assert_eq!(paths, want, "{name}");
        for i in &s.ignored {
            assert_eq!(i.subject, "part:a", "{name}");
            assert!(!i.reason.trim().is_empty(), "{name}: {}", i.path);
            assert_eq!(a.fields[&i.path], doc["parts"]["a"][&i.path], "{name}");
            assert!(!graph::is_marker(&a.fields[&i.path]), "{name}: {}", i.path);
        }
    }
}

/// The largest range a mapping may give is 100000 values.
#[test]
fn search_space_range_of_100000_values_is_read() {
    let text = one_part("zz_big: { value: 1, vary: { min: 1, max: 100000, step: 1 } }");
    for (name, _, _, s) in spaces(None, &text) {
        assert!(s.ignored.is_empty(), "{name}: {:?}", s.ignored);
        assert_eq!(s.size(), 100000, "{name}");
    }
}

#[test]
fn search_space_places_in_document_order_with_their_subjects() {
    let text = "n: x\n\
        zz_top: { value: 1, vary: [1, 2] }\n\
        zz_nest: { zz_list: [0, { value: zz_a, vary: [zz_a, zz_b] }] }\n\
        parts:\n  \
          b: { zz_f: { value: 2, vary: [2, 3] } }\n  \
          a: { zz_g: { zz_h: { value: 4, vary: { min: 4, max: 6, step: 1 } } } }\n\
        links:\n  \
          - { from: a, to: b, carries: zz_c, zz_w: { value: 1, vary: [1, 5] } }\n  \
          - { from: a, to: b, carries: zz_c, zz_w: { value: 2, vary: [9] } }\n\
        border: { value: [a], vary: [[a], [b]] }\n";
    for (name, _, _, s) in spaces(None, text) {
        let got: Vec<(String, String)> = s
            .places
            .iter()
            .map(|p| (p.subject.clone(), p.path.clone()))
            .collect();
        let want: Vec<(String, String)> = [
            ("part:b", "zz_f"),
            ("part:a", "zz_g.zz_h"),
            ("link:a->b:zz_c", "zz_w"),
            ("link:a->b:zz_c#2", "zz_w"),
            ("document", "zz_top"),
            ("document", "zz_nest.zz_list.1"),
            ("document", "border"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
        assert_eq!(got, want, "{name}");
        assert_eq!(s.size(), 2 * 2 * 3 * 2 * 2 * 2 * 2, "{name}");
        // The last point sets every place to its last value, nested places and list positions
        // included.
        let c = s.candidate(s.size() - 1).expect("the last point");
        assert_eq!(c.edits.edits.len(), 7, "{name}");
        let d = &c.document;
        assert_eq!(d["parts"]["b"]["zz_f"]["value"], json!(3), "{name}");
        assert_eq!(d["parts"]["a"]["zz_g"]["zz_h"]["value"], json!(6), "{name}");
        assert_eq!(d["links"][0]["zz_w"]["value"], json!(5), "{name}");
        assert_eq!(d["links"][1]["zz_w"]["value"], json!(9), "{name}");
        assert_eq!(d["zz_top"]["value"], json!(2), "{name}");
        assert_eq!(d["zz_nest"]["zz_list"][1]["value"], json!("zz_b"), "{name}");
        assert_eq!(d["border"]["value"], json!(["b"]), "{name}");
        assert_eq!(d["border"]["vary"], json!([["a"], ["b"]]), "{name}");
    }
}

/// An ignored place outside the parts: in a link and in the document's own keys.
#[test]
fn search_space_ignored_place_in_a_link_and_in_the_document() {
    let text = "n: x\n\
        zz_top: { value: 1, vary: [] }\n\
        parts: { a: {}, b: {} }\n\
        links:\n  \
          - { from: a, to: b, carries: zz_c, zz_w: { value: 1, vary: { min: 2 } } }\n";
    for (name, _, g, s) in spaces(None, text) {
        let got: Vec<(String, String)> = s
            .ignored
            .iter()
            .map(|i| (i.subject.clone(), i.path.clone()))
            .collect();
        assert_eq!(
            got,
            vec![
                (String::from("link:a->b:zz_c"), String::from("zz_w")),
                (String::from("document"), String::from("zz_top")),
            ],
            "{name}"
        );
        assert!(g.markers.is_empty() && g.links[0].markers.is_empty());
    }
}

#[test]
fn search_space_marked_block_is_a_place_and_gives_the_block() {
    let text = one_part(&format!(
        "block: {{ value: {WORD_A}, vary: [{WORD_A}, {WORD_B}] }}, zz_f: 1"
    ));
    for (name, _, g, s) in spaces(None, &text) {
        let a = g.part("a").unwrap();
        assert_eq!(a.block.as_deref(), Some(WORD_A), "{name}");
        assert!(!a.fields.contains_key("block"), "{name}: {:?}", a.fields);
        assert_eq!(
            a.markers,
            vec![graph::Marker {
                path: String::from("block"),
                value: json!(WORD_A),
                vary: json!([WORD_A, WORD_B]),
            }],
            "{name}"
        );
        assert_eq!(s.places.len(), 1, "{name}");
        assert_eq!(s.places[0].subject, "part:a", "{name}");
        assert_eq!(s.places[0].path, "block", "{name}");
        assert_eq!(s.places[0].range, vec![json!(WORD_A), json!(WORD_B)]);
    }
}

#[test]
fn search_space_marked_word_in_a_listed_field() {
    let text = one_part(&format!(
        "{FIELD_B}: {{ value: {WORD_A}, vary: [{WORD_A}, {WORD_B}] }}"
    ));
    for (name, _, g, s) in spaces(Some(json!([FIELD_A, FIELD_B])), &text) {
        let a = g.part("a").unwrap();
        assert_eq!(a.block.as_deref(), Some(WORD_A), "{name}");
        let paths: Vec<&str> = a.markers.iter().map(|m| m.path.as_str()).collect();
        assert_eq!(paths, vec![FIELD_B], "{name}");
        let places: Vec<&str> = s.places.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(places, vec![FIELD_B], "{name}");
    }
}

/// D76: a marked word in a listed field counts as that field's word, in listed order.
#[test]
fn search_space_marked_first_field_wins_over_plain_second() {
    let text = one_part(&format!(
        "block: {{ value: {WORD_A}, vary: [{WORD_A}, {WORD_B}] }}, kind: {WORD_B}"
    ));
    for (name, _, g, s) in spaces(Some(json!(["block", "kind"])), &text) {
        let a = g.part("a").unwrap();
        assert_eq!(a.block.as_deref(), Some(WORD_A), "{name}");
        assert_eq!(a.kind.as_deref(), Some(WORD_B), "{name}");
        let paths: Vec<&str> = a.markers.iter().map(|m| m.path.as_str()).collect();
        assert_eq!(paths, vec!["block"], "{name}");
        assert_eq!(s.places.len(), 1, "{name}");
    }
}

/// D73 and D78 stay: a `{value, vary}` mapping whose `vary` is no form is passed over to the
/// next listed field and listed as ignored; a marker whose value is an empty text gives no word.
#[test]
fn search_space_malformed_or_empty_marked_word_is_passed_over() {
    let text = format!(
        "n: x\nparts:\n  \
           a: {{ block: {{ value: {WORD_A}, vary: 3 }}, kind: {WORD_B} }}\n  \
           b: {{ block: {{ value: \"\", vary: [\"\", {WORD_A}] }}, kind: {WORD_B} }}\n\
         links: []\n"
    );
    for (name, _, g, s) in spaces(Some(json!(["block", "kind"])), &text) {
        assert_eq!(
            g.part("a").unwrap().block.as_deref(),
            Some(WORD_B),
            "{name}"
        );
        assert!(g.part("a").unwrap().markers.is_empty(), "{name}");
        assert_eq!(
            g.part("b").unwrap().block.as_deref(),
            Some(WORD_B),
            "{name}"
        );
        let ignored: Vec<(&str, &str)> = s
            .ignored
            .iter()
            .map(|i| (i.subject.as_str(), i.path.as_str()))
            .collect();
        assert_eq!(ignored, vec![("part:a", "block")], "{name}");
        let places: Vec<(&str, &str)> = s
            .places
            .iter()
            .map(|p| (p.subject.as_str(), p.path.as_str()))
            .collect();
        assert_eq!(places, vec![("part:b", "block")], "{name}");
    }
}

#[test]
fn search_space_points_in_odometer_order_without_the_original() {
    let text =
        one_part("zz_n: { value: 2, vary: [1, 2, 3] }, zz_t: { value: zz_y, vary: [zz_x, zz_y] }");
    for (name, _, _, s) in spaces(None, &text) {
        assert_eq!(s.size(), 6, "{name}");
        let points: Vec<Vec<Value>> = (0..6).map(|n| s.point(n).expect("a point")).collect();
        let p = |n: i64, t: &str| vec![json!(n), json!(t)];
        assert_eq!(
            points,
            vec![
                p(2, "zz_y"),
                p(1, "zz_x"),
                p(1, "zz_y"),
                p(2, "zz_x"),
                p(3, "zz_x"),
                p(3, "zz_y"),
            ],
            "{name}"
        );
        assert_eq!(s.point(6), None, "{name}");
    }
}

#[test]
fn search_space_points_are_a_plain_odometer_when_every_original_is_first() {
    let text =
        one_part("zz_n: { value: 1, vary: [1, 2, 3] }, zz_t: { value: zz_x, vary: [zz_x, zz_y] }");
    for (name, _, _, s) in spaces(None, &text) {
        let mut n = 0;
        for a in [1, 2, 3] {
            for t in ["zz_x", "zz_y"] {
                assert_eq!(s.point(n), Some(vec![json!(a), json!(t)]), "{name} {n}");
                n += 1;
            }
        }
        assert_eq!(s.point(n), None, "{name}");
    }
}

#[test]
fn search_space_size_saturates() {
    let place = |k: &str| format!("{k}: {{ value: 1, vary: {{ min: 1, max: 100000, step: 1 }} }}");
    let fields: Vec<String> = ["zz_a", "zz_b", "zz_c", "zz_d", "zz_e"]
        .iter()
        .map(|k| place(k))
        .collect();
    for (name, _, _, s) in spaces(None, &one_part(&fields.join(", "))) {
        assert_eq!(s.size(), u64::MAX, "{name}");
        assert_eq!(s.point(0), Some(vec![json!(1); 5]), "{name}");
        assert_eq!(
            s.point(1),
            Some(vec![json!(1), json!(1), json!(1), json!(1), json!(2)]),
            "{name}"
        );
    }
}

#[test]
fn search_space_empty_space_has_one_point() {
    for (name, doc, _, s) in spaces(None, &one_part("zz_f: 1")) {
        assert_eq!(s.size(), 1, "{name}");
        assert_eq!(s.point(0), Some(Vec::new()), "{name}");
        assert_eq!(s.point(1), None, "{name}");
        let c = s.candidate(0).expect("point 0");
        assert_eq!(c.document, doc, "{name}");
        assert!(c.edits.edits.is_empty(), "{name}");
    }
}

#[test]
fn search_space_candidate_sets_the_values_keeps_vary_and_lists_set_field_edits() {
    let text = "n: x\n\
        zz_top: { value: 1, vary: [1, 2] }\n\
        parts:\n  \
          a: { block: { value: zz_word_a, vary: [zz_word_a, zz_word_b] }, zz_f: { value: 2, vary: { min: 1, max: 3, step: 1 } } }\n\
        links:\n  \
          - { from: a, to: a, carries: zz_c, zz_w: { value: 5, vary: [5, 6] } }\n";
    for (name, doc, _, s) in spaces(None, text) {
        assert_eq!(s.size(), 2 * 3 * 2 * 2, "{name}");
        let c0 = s.candidate(0).expect("point 0");
        assert_eq!(c0.document, doc, "{name}: point 0 is the original");
        assert!(c0.edits.edits.is_empty(), "{name}");
        let last = s.size() - 1;
        let point = s.point(last).expect("the last point");
        assert_eq!(
            point,
            vec![json!("zz_word_b"), json!(3), json!(6), json!(2)],
            "{name}"
        );
        let c = s.candidate(last).expect("the last point");
        assert_eq!(c.edits.format, "metaspec-patch/1", "{name}");
        let set = |subject: &str, path: &str, value: Value| Edit::SetField {
            subject: subject.to_string(),
            path: path.to_string(),
            value,
        };
        assert_eq!(
            c.edits.edits,
            vec![
                set("part:a", "block", json!("zz_word_b")),
                set("part:a", "zz_f", json!(3)),
                set("link:a->a:zz_c", "zz_w", json!(6)),
                set("document", "zz_top", json!(2)),
            ],
            "{name}"
        );
        assert_eq!(
            schema_errors(
                "metaspec-patch-1.schema.json",
                &serde_json::to_value(&c.edits).unwrap()
            ),
            Vec::<String>::new(),
            "{name}"
        );
        let mut want = doc.clone();
        want["parts"]["a"]["block"]["value"] = json!("zz_word_b");
        want["parts"]["a"]["zz_f"]["value"] = json!(3);
        want["links"][0]["zz_w"]["value"] = json!(6);
        want["zz_top"]["value"] = json!(2);
        assert_eq!(c.document, want, "{name}");
        // Only the changed places are edits.
        let one = s.candidate(1).expect("point 1");
        assert_eq!(one.edits.edits.len(), 1, "{name}: {:?}", one.edits.edits);
        assert!(s.candidate(s.size()).is_none(), "{name}");
    }
}

#[test]
fn search_space_candidate_is_written_under_the_state_directory_and_removed() {
    let text = "n: x\n# zz_comment\nparts:\n  a: { zz_f: { value: 2, vary: [1, 2] } }\nlinks: []\n";
    for (name, _, _, s) in spaces(None, text) {
        let state = scratch(&format!("search-space-state-{name}"));
        let c = s.candidate(1).expect("point 1");
        let written = c
            .write(&state, "zz_dir/zz_doc.yaml")
            .expect("the candidate is written");
        let path = written.path().to_path_buf();
        assert_eq!(path.file_name().unwrap(), "zz_doc.yaml", "{name}");
        assert!(path.starts_with(state.join("search")), "{name}: {path:?}");
        let text = std::fs::read_to_string(&path).expect("the written candidate");
        assert!(!text.contains("zz_comment"), "{name}: {text}");
        let back: Value = serde_yaml_ng::from_str(&text).expect("YAML");
        assert_eq!(back, c.document, "{name}");
        let dir = path.parent().unwrap().to_path_buf();
        drop(written);
        assert!(!path.exists(), "{name}: the candidate is removed");
        assert!(!dir.exists(), "{name}: its directory is removed");
    }
}

/// `$defs/marker.vary` is one of the two forms.
#[test]
fn search_space_graph_schema_pins_both_forms_of_vary() {
    let graph_with = |vary: Value| {
        json!({
            "format": "metaspec-graph/1", "document": "d/x.yaml", "class": "zz", "name": "x",
            "parts": [], "links": [], "groups": [], "border": [],
            "markers": [{ "path": "zz_f", "value": 1, "vary": vary }]
        })
    };
    let accepted = [
        json!([1]),
        json!(["zz_x", 2, null, [1], {"zz_k": 1}]),
        json!({ "min": 2, "max": 24, "step": 2 }),
        json!({ "min": 0.5, "max": 2, "step": 0.5 }),
        json!({ "min": -2, "max": 2, "step": 1 }),
        json!({ "min": "1s", "max": "4s", "step": "1s" }),
        json!({ "min": "2", "max": "6", "step": "2" }),
        json!({ "min": 1, "max": 3 }),
        json!({ "min": "2s", "max": "5s" }),
    ];
    for vary in accepted {
        let errors = schema_errors("metaspec-graph-1.schema.json", &graph_with(vary.clone()));
        assert_eq!(errors, Vec::<String>::new(), "{vary}");
    }
    let refused = [
        json!([]),
        json!(3),
        json!("zz_x"),
        json!(null),
        json!({ "min": 1, "step": 1 }),
        json!({ "max": 3 }),
        json!({ "min": 1, "max": 3, "step": 1, "zz_k": 1 }),
        json!({ "min": 1, "max": 3, "step": 0 }),
        json!({ "min": 1, "max": 3, "step": -1 }),
        json!({ "min": 1, "max": "3", "step": 1 }),
        json!({ "min": "zz_a", "max": "zz_b", "step": "zz_c" }),
        json!({ "min": "1zz/s", "max": "3zz/s", "step": "1zz/s" }),
        json!({ "min": true, "max": true, "step": true }),
    ];
    for vary in refused {
        let errors = schema_errors("metaspec-graph-1.schema.json", &graph_with(vary.clone()));
        assert!(!errors.is_empty(), "{vary} is refused");
    }
}

/// The graph of every fixture document is unchanged by the reader's new forms: its markers
/// each have a pinned form, so the space of a fixture document lists none as ignored.
#[test]
fn search_space_fixture_markers_have_a_pinned_form() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let blocks = pack.manifest.blocks();
        let mut seen = BTreeMap::new();
        for (class, documents) in pack.manifest.documents.iter().zip(&pack.documents) {
            if class.shape != Shape::PartsLinks {
                continue;
            }
            for document in documents {
                let value = document.value.clone().expect("YAML");
                let s = Space::read(
                    class,
                    &document.path,
                    &value,
                    &blocks.fields(),
                    &blocks.aliases,
                );
                assert!(s.ignored.is_empty(), "{name} {}", document.path);
                seen.insert(document.path.clone(), s.places.len());
            }
        }
        assert!(seen.values().sum::<usize>() >= 1, "{name}: a marked place");
    }
}
