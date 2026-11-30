//! Adversarial cases for the candidate space (`metaspec_core::search::space`) and the forms of
//! `vary` read by `metaspec_core::graph::range`. Every document is written by the test; the
//! class is built in the test, so no pack loads and no tool starts. Every field name and word is
//! invented (`zz_*`).

use super::common::{schema_errors, scratch};
use metaspec_core::graph;
use metaspec_core::manifest::DocumentClass;
use metaspec_core::search::result::Edit;
use metaspec_core::search::space::Space;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn class() -> DocumentClass {
    serde_json::from_value(json!({
        "class": "zz_class",
        "title": "zz",
        "paths": ["d/*.yaml"],
        "shape": "parts-links/1",
        "name": "n",
    }))
    .expect("a parts-links/1 class")
}

fn space_of(doc: &Value) -> Space {
    Space::read(
        &class(),
        "d/zz_doc.yaml",
        doc,
        &[String::from("block")],
        &BTreeMap::new(),
    )
}

fn yaml(text: &str) -> Value {
    serde_yaml_ng::from_str(text).expect("the test's document is YAML")
}

/// The range of `vary` with `value` as the original value.
fn range_of(value: Value, vary: Value) -> Vec<Value> {
    graph::range(&value, &vary).unwrap_or_else(|e| panic!("{vary} is read: {e}"))
}

/// The story: "The range of a mapping is `min`, `min + step`, ... up to `max`" and "the original
/// value is always in the range". A text range whose `step` has decimals and whose `min` has
/// none writes `min` as `1.0s`, so the original `1s` is no entry, is appended, and the range
/// holds the same duration twice.
#[test]
fn search_space_adv_text_range_starts_at_min_as_written() {
    let r = range_of(
        json!("1s"),
        json!({ "min": "1s", "max": "2s", "step": "0.5s" }),
    );
    assert_eq!(r.len(), 3, "1s, 1.5s, 2s once each: {r:?}");
    assert_eq!(
        r[0],
        json!("1s"),
        "the range starts at min as written: {r:?}"
    );
}

/// A step of 0.000001 is printed by serde_json as `1e-6`; the decimals are counted from that
/// text, so every value is rounded to 0.
#[test]
fn search_space_adv_range_with_a_tiny_step_keeps_its_values() {
    let doc = yaml(
        "n: x\nparts:\n  a: { zz_f: { value: 0.000002, vary: { min: 0.000001, max: 0.000003, step: 0.000001 } } }\nlinks: []\n",
    );
    let s = space_of(&doc);
    assert_eq!(s.places.len(), 1, "{:?}", s.ignored);
    let got: Vec<f64> = s.places[0]
        .range
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    assert_eq!(got, vec![0.000001, 0.000002, 0.000003], "{got:?}");
}

/// The step count is floored with an absolute 1e-9 slack, which is too small for a large `min`:
/// `max` is not reached.
#[test]
fn search_space_adv_range_with_a_large_min_reaches_max() {
    let r = range_of(
        json!(100000000.0),
        json!({ "min": 100000000.0, "max": 100000000.3, "step": 0.1 }),
    );
    assert_eq!(r.len(), 4, "{r:?}");
    assert_eq!(r.last(), Some(&json!(100000000.3)), "{r:?}");
}

/// Integers above 2^53 go through f64: the range gives values outside `[min, max]` and twice.
#[test]
fn search_space_adv_range_of_integers_beyond_2_pow_53() {
    let r = range_of(
        json!(9007199254740993u64),
        json!({ "min": 9007199254740993u64, "max": 9007199254740995u64 }),
    );
    assert_eq!(
        r,
        vec![
            json!(9007199254740993u64),
            json!(9007199254740994u64),
            json!(9007199254740995u64)
        ]
    );
}

/// A text range crossing zero writes `-0.0zz` for the value 0.
#[test]
fn search_space_adv_text_range_has_no_negative_zero() {
    let r = range_of(
        json!("0.0zz"),
        json!({ "min": "-0.9zz", "max": "0.9zz", "step": "0.3zz" }),
    );
    assert!(!r.contains(&json!("-0.0zz")), "{r:?}");
    assert!(r.contains(&json!("0.0zz")), "{r:?}");
}

/// The story: the range form gives "at most 100000 values", and "the original value is always
/// in the range". With the original outside the mapping, the range has 100001 values.
/// D99: such a range is refused, naming the limit; with the original inside it, it is read.
#[test]
fn search_space_adv_range_form_has_at_most_100000_values() {
    let mapping = json!({ "min": 1, "max": 100000 });
    let refused = graph::range(&json!(0), &mapping).expect_err("100001 values are refused");
    assert!(refused.contains("100000"), "names the limit: {refused}");
    let read = graph::range(&json!(1), &mapping).expect("100000 values are read");
    assert_eq!(read.len(), graph::MAX_RANGE);
    assert_eq!(read.len(), 100000);
}

/// `Candidate::edits`: "One `set_field` per place whose value differs from the original", and
/// point 0 is the only point at the original combination. A list that repeats the original
/// value (as written, or as the same number) gives a point that is the original again and an
/// edit that changes nothing.
#[test]
fn search_space_adv_repeated_original_gives_no_noop_candidate() {
    let doc = yaml(
        "n: x\nparts:\n  a: { zz_f: { value: 4, vary: [4, 8, 4] }, zz_g: { value: 2, vary: [2, 2.0, 3] } }\nlinks: []\n",
    );
    let s = space_of(&doc);
    assert_eq!(s.places.len(), 2);
    let original = s.point(0).expect("point 0");
    for n in 1..s.size() {
        let point = s.point(n).expect("a point");
        let same = point.iter().zip(&original).all(|(a, b)| graph::same(a, b));
        assert!(!same, "point {n} {point:?} is the original {original:?}");
        let c = s.candidate(n).expect("a candidate");
        for e in &c.edits.edits {
            let Edit::SetField { path, value, .. } = e else {
                panic!("{e:?}")
            };
            let at = s.places.iter().find(|p| &p.path == path).unwrap();
            assert!(
                !graph::same(value, &at.value),
                "point {n}: set_field {path} to its original value {value}"
            );
        }
    }
}

/// The schema's text form says `step` is above 0, and the number form pins it with
/// `exclusiveMinimum`; the text form accepts `0s`, which the reader refuses.
#[test]
fn search_space_adv_schema_refuses_a_text_step_of_zero() {
    let graph_with = |vary: Value| {
        json!({
            "format": "metaspec-graph/1", "document": "d/x.yaml", "class": "zz", "name": "x",
            "parts": [], "links": [], "groups": [], "border": [],
            "markers": [{ "path": "zz_f", "value": "1s", "vary": vary }]
        })
    };
    let vary = json!({ "min": "1s", "max": "3s", "step": "0s" });
    assert!(
        graph::range(&json!("1s"), &vary).is_err(),
        "the reader refuses it"
    );
    let errors = schema_errors("metaspec-graph-1.schema.json", &graph_with(vary.clone()));
    assert!(!errors.is_empty(), "the schema accepts {vary}");
}

/// A marked link end (`carries`) is neither a place nor ignored: the author's mark is lost
/// without a word.
#[test]
fn search_space_adv_marked_link_end_is_listed() {
    let doc = yaml(
        "n: x\nparts: { a: {}, b: {} }\nlinks:\n  - { from: a, to: b, carries: { value: zz_c, vary: [zz_c, zz_d] } }\n",
    );
    let s = space_of(&doc);
    assert_eq!(
        s.places.len() + s.ignored.len(),
        1,
        "places {:?}, ignored {:?}",
        s.places,
        s.ignored
    );
}

/// Places are told apart by subject and path, and a key with `.` writes the same path as a
/// nested key: two places, one `set_field` path.
#[test]
fn search_space_adv_places_have_distinct_paths() {
    let doc = yaml(
        "n: x\nparts:\n  a: { \"zz_k.zz_j\": { value: 1, vary: [1, 2] }, zz_k: { zz_j: { value: 3, vary: [3, 4] } } }\nlinks: []\n",
    );
    let s = space_of(&doc);
    let mut keys: Vec<(String, String)> = s
        .places
        .iter()
        .map(|p| (p.subject.clone(), p.path.clone()))
        .collect();
    let n = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), n, "{:?}", s.places);
}

// ---- Cases that found nothing: kept as guards. ----

/// Boundaries of the range form: 0.1 steps reach max, 0.1 + 0.2 is written 0.3, negative
/// ranges, min == max, a step larger than max - min, a unit on min only.
#[test]
fn search_space_adv_range_boundaries() {
    assert_eq!(
        range_of(json!(0.1), json!({ "min": 0.1, "max": 0.3, "step": 0.1 })),
        vec![json!(0.1), json!(0.2), json!(0.3)]
    );
    assert_eq!(
        range_of(json!(0.0), json!({ "min": 0.0, "max": 1.0, "step": 0.1 })).len(),
        11
    );
    assert_eq!(
        range_of(json!(0.3), json!({ "min": 0.1, "max": 0.7, "step": 0.2 })),
        vec![json!(0.1), json!(0.3), json!(0.5), json!(0.7)]
    );
    assert_eq!(
        range_of(json!(-2), json!({ "min": -5, "max": -1, "step": 2 })),
        vec![json!(-5), json!(-3), json!(-2), json!(-1)]
    );
    assert_eq!(
        range_of(json!("-1s"), json!({ "min": "-3s", "max": "-1s" })),
        vec![json!("-3s"), json!("-2s"), json!("-1s")]
    );
    assert_eq!(
        range_of(json!(7), json!({ "min": 7, "max": 7 })),
        vec![json!(7)]
    );
    assert_eq!(
        range_of(json!(1), json!({ "min": 1, "max": 3, "step": 10 })),
        vec![json!(1)]
    );
    for vary in [
        json!({ "min": "2s", "max": "8" }),
        json!({ "min": "2s", "max": 8 }),
        json!({ "min": 2, "max": "8s" }),
        json!({ "min": "2s", "max": "8s", "step": 1 }),
        json!({ "min": "2", "max": "8s" }),
        json!({ "min": "2 s", "max": "8 s" }),
    ] {
        assert!(graph::range(&json!(2), &vary).is_err(), "{vary} is refused");
    }
}

/// Mixed lists keep their order and append the original; a marker in a part's list field and a
/// marker nested in a marker's value; keys with `/` and `~` in the pointer.
#[test]
fn search_space_adv_list_field_nested_marker_and_escaped_keys() {
    let doc = yaml(
        "n: x\n\
         \"zz_e/f~g\": { value: 1, vary: [1, zz_t, 2] }\n\
         parts:\n  \
           \"zz_a/b\": { \"zz_c~d\": { value: 1, vary: [1, 2] }, zz_l: [0, { value: 5, vary: [5, 6] }] }\n  \
           zz_n: { zz_o: { value: { zz_p: { value: 1, vary: [1, 2] } }, vary: [{ zz_p: { value: 1, vary: [1, 2] } }, { zz_q: 1 }] } }\n\
         links: []\n",
    );
    let s = space_of(&doc);
    let got: Vec<(&str, &str)> = s
        .places
        .iter()
        .map(|p| (p.subject.as_str(), p.path.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("part:zz_a/b", "zz_c~d"),
            ("part:zz_a/b", "zz_l.1"),
            ("part:zz_n", "zz_o"),
            ("document", "zz_e/f~g"),
        ]
    );
    let last = s.candidate(s.size() - 1).expect("the last point");
    let d = &last.document;
    assert_eq!(d["parts"]["zz_a/b"]["zz_c~d"]["value"], json!(2));
    assert_eq!(d["parts"]["zz_a/b"]["zz_l"][1]["value"], json!(6));
    assert_eq!(d["parts"]["zz_n"]["zz_o"]["value"], json!({ "zz_q": 1 }));
    assert_eq!(d["zz_e/f~g"]["value"], json!(2));
    assert_eq!(last.edits.edits.len(), 4);
}

/// A file name with `..` writes nothing outside `<state>/search/`, and the guard removes the
/// directory when the holder panics.
#[test]
fn search_space_adv_written_candidate_stays_in_the_state_directory() {
    let doc = yaml("n: x\nparts:\n  a: { zz_f: { value: 1, vary: [1, 2] } }\nlinks: []\n");
    let s = space_of(&doc);
    let c = s.candidate(1).expect("point 1");
    let state = scratch("search-space-adv-state");
    for bad in ["..", "zz_dir/..", "/", ""] {
        assert!(c.write(&state, bad).is_err(), "{bad:?} names no file");
    }
    let w = c.write(&state, "../../zz_doc.yaml").expect("written");
    assert!(w.path().starts_with(state.join("search")), "{:?}", w.path());
    assert_eq!(w.path().file_name().unwrap(), "zz_doc.yaml");
    drop(w);
    let dir = std::panic::catch_unwind(|| {
        let w = c.write(&state, "zz_doc.yaml").expect("written");
        let dir = w.path().parent().unwrap().to_path_buf();
        std::panic::panic_any(dir);
    })
    .expect_err("the holder panicked");
    let dir = dir.downcast::<std::path::PathBuf>().expect("the directory");
    assert!(!dir.exists(), "{dir:?} is removed on panic");
    let left: Vec<_> = std::fs::read_dir(state.join("search")).unwrap().collect();
    assert!(left.is_empty(), "{left:?}");
}

/// Every mapping of exactly `value` and `vary` in a value, the value itself and nested ones
/// included, as `yq '.. | select(tag == "!!map" and length == 2 and has("value") and
/// has("vary"))'` counts them.
fn marks_in(v: &Value) -> usize {
    let own = usize::from(
        v.as_object()
            .is_some_and(|m| m.len() == 2 && m.contains_key("value") && m.contains_key("vary")),
    );
    own + match v {
        Value::Object(m) => m.values().map(marks_in).sum(),
        Value::Array(items) => items.iter().map(marks_in).sum(),
        _ => 0,
    }
}

/// D432 and its class: every mapping of exactly `value` and `vary` of a document is a place or
/// passed over with a reason, wherever it is written: inside a mark's `value` or `vary`, inside
/// a link's end or a part's block field, as a part, a link, `parts`, `links` or the document
/// itself, and under a `parts` or `links` the graph does not read. The places are those a
/// search varies: no mark inside a mark is one, so the candidates do not change.
#[test]
fn search_space_adv_every_mark_is_a_place_or_passed_over() {
    let cases: [(&str, &str, &[&str]); 18] = [
        (
            "in a mark's value",
            "parts:\n  a: { zz_f: { value: { value: 1, vary: [1, 2] }, vary: [3] } }\n",
            &["part:a zz_f"],
        ),
        (
            "in a mark's vary",
            "parts:\n  a: { zz_f: { value: 1, vary: [1, { value: 2, vary: [2, 3] }] } }\n",
            &["part:a zz_f"],
        ),
        (
            "two deep in a mark",
            "parts:\n  a: { zz_f: { value: { zz_k: [{ value: { value: 1, vary: [1] }, vary: [1] }] }, vary: [zz_w] } }\n",
            &["part:a zz_f"],
        ),
        (
            "in a malformed mark",
            "parts:\n  a: { zz_f: { value: { value: 1, vary: [1, 2] }, vary: zz_one } }\n",
            &[],
        ),
        (
            "in a document key's mark",
            "zz_top: { value: 1, vary: [1, { value: 2, vary: [2] }] }\n",
            &["document zz_top"],
        ),
        (
            "in a link field's mark",
            "parts: { a: {}, b: {} }\nlinks:\n  - { from: a, to: b, zz_w: { value: { value: 1, vary: [1, 2] }, vary: [zz_x] } }\n",
            &["link:a->b:? zz_w"],
        ),
        (
            "inside a link's end",
            "parts: { a: {}, b: {} }\nlinks:\n  - { from: a, to: b, carries: { zz_k: { value: 1, vary: [1, 2] } } }\n",
            &[],
        ),
        (
            "in a mark at a link's end",
            "parts: { a: {}, b: {} }\nlinks:\n  - { from: a, to: b, carries: { value: { value: 1, vary: [1, 2] }, vary: [zz_c] } }\n",
            &[],
        ),
        (
            "inside a part's block field",
            "parts:\n  a: { block: { zz_k: { value: 1, vary: [1, 2] } } }\n",
            &[],
        ),
        (
            "in a mark at a part's block field",
            "parts:\n  a: { block: { value: zz_b, vary: [zz_b, { value: 1, vary: [1, 2] }] } }\n",
            &["part:a block"],
        ),
        (
            "a part that is a mark",
            "parts:\n  a: { value: 1, vary: [1, 2] }\n",
            &[],
        ),
        (
            "in a part that is a mark",
            "parts:\n  a: { value: { value: 1, vary: [1, 2] }, vary: [1] }\n",
            &["part:a value"],
        ),
        (
            "in a part that is a list",
            "parts:\n  a: [{ value: 1, vary: [1, 2] }]\n",
            &[],
        ),
        (
            "parts that are a list",
            "parts:\n  - { zz_f: { value: 1, vary: [1, 2] } }\n",
            &[],
        ),
        (
            "parts that are a mark",
            "parts: { value: { zz_p: {} }, vary: [1] }\n",
            &[],
        ),
        (
            "a link that is a mark",
            "parts: { a: {} }\nlinks:\n  - { value: 1, vary: [1, 2] }\n",
            &[],
        ),
        (
            "links that are a mapping",
            "parts: { a: {} }\nlinks: { zz_l: { value: 1, vary: [1, 2] } }\n",
            &[],
        ),
        (
            "a document that is a mark",
            "value: { zz_k: 1 }\nvary: [1, 2]\n",
            &[],
        ),
    ];
    for (case, text, places) in cases {
        let doc = yaml(text);
        let s = space_of(&doc);
        let got: Vec<String> = s
            .places
            .iter()
            .map(|p| format!("{} {}", p.subject, p.path))
            .collect();
        assert_eq!(got, places, "{case}: the places");
        assert_eq!(
            s.places.len() + s.ignored.len(),
            marks_in(&doc),
            "{case}: every mark is a place or passed over; ignored {:?}",
            s.ignored
        );
        for i in &s.ignored {
            assert!(!i.reason.trim().is_empty(), "{case}: {i:?}");
        }
    }
    let s = space_of(&yaml(cases[0].1));
    assert_eq!(s.ignored.len(), 1, "{:?}", s.ignored);
    assert_eq!(
        (s.ignored[0].subject.as_str(), s.ignored[0].path.as_str()),
        ("part:a", "zz_f.value"),
        "a nested mark is named below the mark that holds it"
    );
    assert!(
        s.ignored[0].reason.contains("inside a mark's value"),
        "{}",
        s.ignored[0].reason
    );
}
