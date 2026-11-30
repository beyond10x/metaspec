//! Adversary cases of `story:spec-quality-tunability`, measured on the test's own copy of each
//! fixture pack. The wants are written from the story: every mapping of exactly `value` and
//! `vary` of a document is a place or a mark passed over (`dimensions + ignored` equals that
//! count), a document whose value is no mapping takes no part (P4), classes that hold no
//! document make the share a gap that needs L2 (design P5), and the sum of the spaces saturates
//! at u64::MAX (P2). No word of a pack is written here: names come from the loaded pack.

use super::super::common::{copy_dir, load_pack, packs, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::{Expect, Shape};
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Outcome;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const DIMENSIONS: &str = "tunability.dimensions";
const DOCUMENTS: &str = "tunability.documents";
const SPACE: &str = "tunability.space";
const IGNORED: &str = "tunability.ignored";

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
    (module.measure)(id, &Input::new(pack, None, Duration::from_secs(5)))
}

fn value(id: &str, pack: &Pack) -> (Value, Vec<String>) {
    match measure(id, pack) {
        Outcome::Value { value, behind } => (
            Value::Number(value),
            behind.into_iter().map(|b| b.name).collect(),
        ),
        Outcome::Gap { gap, needs } => panic!("{id} is the gap {gap} ({needs:?})"),
    }
}

fn is_mark(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 2 && m.contains_key("value") && m.contains_key("vary"))
}

/// Every mapping of exactly `value` and `vary` in a value, as the story's `yq '.. | select(...)'`
/// reads them: nested ones included.
fn marks(v: &Value) -> usize {
    let own = usize::from(is_mark(v));
    own + match v {
        Value::Object(m) => m.values().map(marks).sum(),
        Value::Array(items) => items.iter().map(marks).sum(),
        _ => 0,
    }
}

/// The parts-links documents of a pack, but those of a class of broken examples (`expect:
/// invalid`, D620): path and value.
fn documents(pack: &Pack) -> Vec<(String, Option<Value>)> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| {
            class.shape == Shape::PartsLinks && class.expect != Some(Expect::Invalid)
        })
        .flat_map(|(_, docs)| docs)
        .map(|d| (d.path.clone(), d.value.clone()))
        .collect()
}

/// The first document with a mark, and the part holding the mark.
fn marked(pack: &Pack) -> (String, Value, String) {
    let (path, doc) = documents(pack)
        .into_iter()
        .filter_map(|(p, v)| Some((p, v?)))
        .find(|(_, d)| marks(d) > 0)
        .expect("a fixture pack has a document with a mark");
    let part = doc["parts"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, fields)| fields.as_object().is_some_and(|f| f.values().any(is_mark)))
        .map(|(name, _)| name.clone())
        .expect("the mark is a field of a part");
    (path, doc, part)
}

fn write_yaml(path: &Path, value: &Value) {
    std::fs::write(path, serde_yaml_ng::to_string(value).unwrap()).unwrap();
}

fn sibling(path: &str, name: &str) -> String {
    match path.rsplit_once('/') {
        Some((dir, _)) => format!("{dir}/{name}"),
        None => name.to_string(),
    }
}

// --- acceptance: dimensions + ignored equals the count of marks ---

#[test]
fn tunability_adversary_a_mark_inside_a_mark_is_a_place_or_passed_over_with_a_reason() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-adv-nested-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let (path, mut doc, part) = marked(&pack_of(&copy));
        // A mark whose vary is in neither form, holding a mark as its value: a search passes
        // over both; the outer one is named, the inner one is in no count.
        doc["parts"][&part]["probe"] =
            json!({ "value": { "value": 1, "vary": [1, 2] }, "vary": "one" });
        let want = marks(&doc);
        write_yaml(&copy.join(&path), &doc);
        let pack = pack_of(&copy);
        let total: usize = documents(&pack)
            .iter()
            .filter_map(|(_, v)| v.as_ref())
            .filter(|v| v.is_object())
            .map(marks)
            .sum();
        assert_eq!(total, want, "{name}: only the marked document has marks");
        let (dims, _) = value(DIMENSIONS, &pack);
        let (ignored, behind) = value(IGNORED, &pack);
        let got = dims.as_u64().unwrap() + ignored.as_u64().unwrap();
        assert_eq!(
            got, want as u64,
            "{name}: every mark is a place or passed over with its reason (the story's \
             `dimensions + ignored` = the yq count); ignored names {behind:?}"
        );
    }
}

// --- P4: a document whose value is no mapping takes no part ---

#[test]
fn tunability_adversary_a_document_that_is_no_mapping_is_not_in_the_share() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-adv-list-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let before = pack_of(&copy);
        let (with, all) = {
            let docs: Vec<Value> = documents(&before)
                .into_iter()
                .filter_map(|(_, v)| v)
                .filter(Value::is_object)
                .collect();
            (docs.iter().filter(|d| marks(d) > 0).count(), docs.len())
        };
        let (path, _, _) = marked(&before);
        let list = sibling(&path, "zz-a-list.yaml");
        std::fs::write(copy.join(&list), "- one\n- two\n").unwrap();
        let pack = pack_of(&copy);
        assert!(
            documents(&pack)
                .iter()
                .any(|(p, v)| *p == list && v.as_ref().is_some_and(Value::is_array)),
            "{name}: the list is a document of a parts-links class"
        );
        let (share, behind) = value(DOCUMENTS, &pack);
        assert_eq!(share.as_f64().unwrap(), with as f64 / all as f64, "{name}");
        assert!(!behind.contains(&list), "{name}: {behind:?}");
    }
}

// --- design P5: classes that hold no document ---

#[test]
fn tunability_adversary_classes_without_documents_make_the_share_a_gap_that_needs_l2() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-adv-empty-{name}")).join(&name);
        copy_dir(&dir, &copy);
        for (path, _) in documents(&pack_of(&copy)) {
            std::fs::remove_file(copy.join(&path)).unwrap();
        }
        let pack = pack_of(&copy);
        assert!(documents(&pack).is_empty(), "{name}");
        match measure(DOCUMENTS, &pack) {
            Outcome::Gap { gap, needs } => {
                assert_eq!(needs.as_deref(), Some("L2"), "{name}: {gap}");
                assert!(gap.contains("parts-links/1"), "{name}: {gap}");
            }
            other => panic!("{name}: a share over no document is {other:?}"),
        }
        for id in [DIMENSIONS, SPACE, IGNORED] {
            assert_eq!(value(id, &pack).0, json!(0), "{name}: {id}");
        }
    }
}

// --- D433: a document whose space saturates is passed over, as the search refuses it ---

/// The points behind `tunability.space` for `path`, 0 when it names none.
fn points_of(behind: &[String], path: &str) -> u64 {
    behind
        .iter()
        .find_map(|b| b.strip_prefix(&format!("{path} "))?.parse().ok())
        .unwrap_or(0)
}

#[test]
fn tunability_adversary_two_saturated_documents_are_passed_over_not_summed() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-adv-wide-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let before = pack_of(&copy);
        let (path, mut doc, part) = marked(&before);
        let (space, behind) = value(SPACE, &before);
        let others = space.as_u64().unwrap() - points_of(&behind, &path);
        let (_, behind) = value(DIMENSIONS, &before);
        let own = behind
            .iter()
            .filter(|b| b.starts_with(&format!("{path}#")))
            .count();
        // Seven places of 1000 values each: 10^21 points, past u64::MAX.
        for i in 0..7 {
            let vary: Vec<u64> = (0..1000).collect();
            doc["parts"][&part][format!("wide{i}")] = json!({ "value": 0, "vary": vary });
        }
        write_yaml(&copy.join(&path), &doc);
        let second = sibling(&path, "zz-wide.yaml");
        write_yaml(&copy.join(&second), &doc);
        let pack = pack_of(&copy);
        let (space, behind) = value(SPACE, &pack);
        assert_eq!(space.as_u64(), Some(others), "{name}: {behind:?}");
        for d in [&path, &second] {
            assert!(
                !behind.iter().any(|b| b.starts_with(&format!("{d} "))),
                "{name}: {behind:?}"
            );
        }
        let (_, behind) = value(DIMENSIONS, &pack);
        for d in [&path, &second] {
            assert!(
                !behind.iter().any(|b| b.starts_with(&format!("{d}#"))),
                "{name}: {behind:?}"
            );
        }
        let (_, behind) = value(DOCUMENTS, &pack);
        for d in [&path, &second] {
            assert!(
                behind.contains(d),
                "{name}: {d} has no searchable place: {behind:?}"
            );
        }
        let (_, behind) = value(IGNORED, &pack);
        for d in [&path, &second] {
            let too_large: Vec<&String> = behind
                .iter()
                .filter(|b| {
                    b.starts_with(&format!("{d}#")) && b.ends_with(" space too large to search")
                })
                .collect();
            assert_eq!(too_large.len(), own + 7, "{name} {d}: {behind:?}");
            for i in 0..7 {
                let want = format!("{d}#part:{part}:wide{i} space too large to search");
                assert!(behind.contains(&want), "{name}: {want} in {behind:?}");
            }
        }
        let (dims, _) = value(DIMENSIONS, &pack);
        let (ignored, _) = value(IGNORED, &pack);
        let total: usize = documents(&pack)
            .iter()
            .filter_map(|(_, v)| v.as_ref())
            .filter(|v| v.is_object())
            .map(marks)
            .sum();
        assert_eq!(
            dims.as_u64().unwrap() + ignored.as_u64().unwrap(),
            total as u64,
            "{name}: dimensions + ignored = every mark"
        );
    }
}

// --- P2: the sum of the spaces saturates at u64::MAX ---

#[test]
fn tunability_adversary_the_sum_of_two_searchable_spaces_saturates_at_u64_max() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-adv-sum-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let before = pack_of(&copy);
        let (path, mut doc, part) = marked(&before);
        let (_, behind) = value(SPACE, &before);
        let own = points_of(&behind, &path);
        assert!(own > 0, "{name}: {behind:?}");
        // Places of two values each up to own * 2^k in [2^63, 2^64): an even number below
        // u64::MAX, so each document is searchable and two of them pass u64::MAX.
        let k = 63 - own.ilog2();
        for i in 0..k {
            doc["parts"][&part][format!("zz_bit{i}")] = json!({ "value": 0, "vary": [0, 1] });
        }
        let points = own << k;
        assert!((1 << 63..u64::MAX).contains(&points), "{name}: {points}");
        write_yaml(&copy.join(&path), &doc);
        let second = sibling(&path, "zz-half.yaml");
        write_yaml(&copy.join(&second), &doc);
        let pack = pack_of(&copy);
        let (space, behind) = value(SPACE, &pack);
        assert_eq!(space.as_u64(), Some(u64::MAX), "{name}: {behind:?}");
        assert_eq!(points_of(&behind, &path), points, "{name}: {behind:?}");
        assert_eq!(points_of(&behind, &second), points, "{name}: {behind:?}");
        let (_, behind) = value(IGNORED, &pack);
        assert!(
            !behind
                .iter()
                .any(|b| b.ends_with(" space too large to search")),
            "{name}: {behind:?}"
        );
    }
}
