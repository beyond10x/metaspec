//! How much a pack offers to optimize (`story:spec-quality-tunability`): `tunability.dimensions`,
//! `tunability.documents`, `tunability.space` and `tunability.ignored`, read with the search's
//! own `Space::read` over the documents of the classes of shape `parts-links/1`, but those of a
//! class of broken examples (`expect: invalid`, D620).
//!
//! The wants are read from the documents themselves, apart from metaspec: a mark is a mapping of
//! exactly `value` and `vary`, and its points are the distinct values of a `vary` list with
//! `value`. No tool and no `ess` runs. The goldens are
//! `fixtures/expected/<pack>/quality/tunability.<measure>.json`, measured on each fixture pack as
//! it is; `METASPEC_BLESS=1` rewrites them. No word of a pack is written here: names come from
//! the loaded pack.

use super::super::common::{copy_dir, load_changed, load_pack, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::{Expect, Shape};
use metaspec_core::quality::catalogue;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::{self, Outcome, Question};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

const DIMENSIONS: &str = "tunability.dimensions";
const DOCUMENTS: &str = "tunability.documents";
const SPACE: &str = "tunability.space";
const IGNORED: &str = "tunability.ignored";

/// The measures this story builds, in the order of metaspec's catalogue.
const BUILT_HERE: [&str; 4] = [DIMENSIONS, DOCUMENTS, SPACE, IGNORED];

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
    (module.measure)(id, &Input::new(pack, None, Duration::from_secs(5)))
}

fn value(id: &str, pack: &Pack) -> (f64, Vec<(String, String)>) {
    match measure(id, pack) {
        Outcome::Value { value, behind } => (
            value.as_f64().unwrap(),
            behind.into_iter().map(|b| (b.kind, b.name)).collect(),
        ),
        Outcome::Gap { gap, needs } => panic!("{id} is the gap {gap} ({needs:?})"),
    }
}

/// Whether a value is a mapping of exactly `value` and `vary`, as the acceptance's `yq` reads it.
fn is_mark(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 2 && m.contains_key("value") && m.contains_key("vary"))
}

/// Every mark in a value, in document order.
fn marks(v: &Value) -> Vec<&Value> {
    let mut out = Vec::new();
    if is_mark(v) {
        out.push(v);
    }
    match v {
        Value::Object(m) => m.values().for_each(|c| out.extend(marks(c))),
        Value::Array(items) => items.iter().for_each(|c| out.extend(marks(c))),
        _ => {}
    }
    out
}

/// The points of a mark whose `vary` is a list: its distinct values, `value` among them.
fn points(mark: &Value) -> u64 {
    let mut seen: Vec<String> = mark["vary"]
        .as_array()
        .expect("a fixture's vary is a list")
        .iter()
        .map(Value::to_string)
        .collect();
    seen.push(mark["value"].to_string());
    seen.sort();
    seen.dedup();
    seen.len() as u64
}

/// The `parts-links/1` documents of a pack whose value is a mapping, but those of a class of
/// broken examples (`expect: invalid`, D620): path and value.
fn documents(pack: &Pack) -> Vec<(String, Value)> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| {
            class.shape == Shape::PartsLinks && class.expect != Some(Expect::Invalid)
        })
        .flat_map(|(_, docs)| docs)
        .filter_map(|d| match &d.value {
            Some(v @ Value::Object(_)) => Some((d.path.clone(), v.clone())),
            _ => None,
        })
        .collect()
}

/// The first document with a mark, and the part holding it with the mark's key.
fn marked_document(pack: &Pack) -> (String, Value, String, String) {
    let (path, doc) = documents(pack)
        .into_iter()
        .find(|(_, d)| !marks(d).is_empty())
        .expect("a fixture pack has a document with a mark");
    let (part, key) = doc["parts"]
        .as_object()
        .unwrap()
        .iter()
        .find_map(|(name, fields)| {
            let key = fields.as_object()?.iter().find(|(_, v)| is_mark(v))?.0;
            Some((name.clone(), key.clone()))
        })
        .expect("the mark is a field of a part");
    (path, doc, part, key)
}

fn write_yaml(path: &Path, value: &Value) {
    std::fs::write(path, serde_yaml_ng::to_string(value).unwrap()).unwrap();
}

/// Compares `text` with a committed file byte for byte, or writes it when `METASPEC_BLESS=1`.
fn golden(path: &Path, text: &str) {
    if std::env::var("METASPEC_BLESS").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        return;
    }
    let want = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e} (METASPEC_BLESS=1 writes it)", path.display()));
    assert!(
        want == text,
        "{} differs from the measurement (METASPEC_BLESS=1 rewrites it):\n{text}",
        path.display()
    );
}

fn sorted(mut v: Vec<(String, String)>) -> Vec<(String, String)> {
    v.sort();
    v
}

fn named(kind: &str, names: Vec<String>) -> Vec<(String, String)> {
    sorted(names.into_iter().map(|n| (kind.to_string(), n)).collect())
}

// --- the layout ---

#[test]
fn tunability_builds_its_four_measures_in_its_own_file_and_its_rows_are_measured() {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    for id in BUILT_HERE {
        let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
        assert!((module.built)(id), "{id} is built");
        assert_eq!(module.file, "spec/tunability.rs", "{id}");
        let row = catalogue
            .get(id)
            .unwrap_or_else(|| panic!("{id} has a row"));
        assert_eq!(row.status, "measured", "{id}");
        assert_eq!(row.measure, "specification", "{id}");
        assert_eq!(row.gate, None, "{id}: no threshold is invented");
    }
}

// --- both fixture packs as they are ---

#[test]
fn tunability_equals_the_marks_of_the_documents_and_its_golden_on_both_fixture_packs() {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    // The modules of every measured row: a hand-picked list fails the registry check as soon as
    // another story lands a measured row.
    let only: Vec<(&'static str, &'static registry::Module)> = registry::REGISTRY
        .iter()
        .copied()
        .filter(|(id, _)| {
            catalogue
                .get(id)
                .is_some_and(|row| row.status == "measured")
        })
        .collect();
    for id in BUILT_HERE {
        assert!(only.iter().any(|(i, _)| *i == id), "{id} is measured");
    }
    for (name, dir) in packs() {
        let pack = pack_of(&dir);
        let docs = documents(&pack);
        let with: Vec<&(String, Value)> =
            docs.iter().filter(|(_, d)| !marks(d).is_empty()).collect();
        let dims: usize = docs.iter().map(|(_, d)| marks(d).len()).sum();
        let space: u64 = with
            .iter()
            .map(|(_, d)| marks(d).into_iter().map(points).product::<u64>())
            .sum();
        assert!(dims > 0, "{name}: the fixture marks a place");
        assert_eq!(value(DIMENSIONS, &pack).0, dims as f64, "{name}");
        assert_eq!(value(IGNORED, &pack).0, 0.0, "{name}");
        assert_eq!(value(SPACE, &pack).0, space as f64, "{name}");
        let (share, behind) = value(DOCUMENTS, &pack);
        assert_eq!(share, with.len() as f64 / docs.len() as f64, "{name}");
        assert_eq!(
            sorted(behind),
            named(
                "document",
                docs.iter()
                    .filter(|(_, d)| marks(d).is_empty())
                    .map(|(p, _)| p.clone())
                    .collect()
            ),
            "{name}: the documents without a place"
        );
        assert_eq!(
            sorted(value(SPACE, &pack).1),
            named(
                "document",
                with.iter()
                    .map(|(p, d)| format!(
                        "{p} {}",
                        marks(d).into_iter().map(points).product::<u64>()
                    ))
                    .collect()
            ),
            "{name}"
        );

        let input = Input::new(&pack, None, Duration::from_secs(5));
        let report = registry::run_with(Question::Specification, &catalogue, &only, &input)
            .unwrap_or_else(|issues| panic!("{name}: {issues:?}"));
        assert_eq!(
            report::validate(&serde_json::to_value(&report).unwrap()),
            Ok(()),
            "{name}"
        );
        for id in BUILT_HERE {
            let m = report
                .measurements
                .iter()
                .find(|m| m.measure == id)
                .unwrap();
            assert!(
                m.behind.iter().all(|b| !b.name.trim().is_empty()),
                "{name}: {id}"
            );
            let text = serde_json::to_string_pretty(m).unwrap() + "\n";
            golden(
                &repo().join(format!("fixtures/expected/{name}/quality/{id}.json")),
                &text,
            );
        }
    }
}

// --- the test's own copy of each fixture pack ---

#[test]
fn tunability_counts_the_places_a_search_varies_and_the_marks_it_passes_over_with_the_reason() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-marks-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let (path, mut doc, part, key) = marked_document(&pack_of(&copy));
        let first = points(&doc["parts"][&part][&key]);
        let other = doc["parts"]
            .as_object()
            .unwrap()
            .keys()
            .find(|k| **k != part)
            .expect("a second part")
            .clone();
        // A mark with a malformed vary, on a part.
        doc["parts"][&other]["probe"] = json!({ "value": 1, "vary": "one" });
        let link = &mut doc["links"][0];
        let from = link["from"].as_str().unwrap().to_string();
        let carries = link["carries"].as_str().unwrap().to_string();
        let to = link["to"].clone();
        // A mark in a link's `to`, one in a field of the link, and the same path again.
        link["to"] = json!({ "value": to, "vary": [to] });
        link["weight"] = json!({ "x": { "value": 1, "vary": [1, 2] } });
        link["weight.x"] = json!({ "value": 1, "vary": [1, 2, 3] });
        assert_eq!(marks(&doc).len(), 5, "{name}: the copy marks five places");
        write_yaml(&copy.join(&path), &doc);

        let pack = pack_of(&copy);
        let link = format!("link:{from}->?:{carries}");
        let (dims, behind) = value(DIMENSIONS, &pack);
        assert_eq!(dims, 2.0, "{name}");
        assert_eq!(
            sorted(behind),
            named(
                "place",
                vec![
                    format!("{path}#part:{part}:{key} {first} values"),
                    format!("{path}#{link}:weight.x 2 values"),
                ]
            ),
            "{name}"
        );
        let (ignored, behind) = value(IGNORED, &pack);
        assert_eq!(ignored, 3.0, "{name}");
        assert_eq!(
            sorted(behind),
            named(
                "place",
                vec![
                    format!(
                        "{path}#part:{other}:probe vary is a text, neither a list nor {{min, max, step}}"
                    ),
                    format!(
                        "{path}#{link}:to a link's to is not searched: the link's id is made of it"
                    ),
                    format!("{path}#{link}:weight.x path already taken"),
                ]
            ),
            "{name}"
        );
        assert_eq!(
            dims + ignored,
            5.0,
            "{name}: every mark is a place or passed over"
        );
        let (space, behind) = value(SPACE, &pack);
        assert_eq!(
            space,
            (first * 2) as f64,
            "{name}: the product of the ranges"
        );
        assert_eq!(
            behind,
            [(String::from("document"), format!("{path} {}", first * 2))]
        );
    }
}

#[test]
fn tunability_of_documents_without_a_mark_is_a_true_zero() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-none-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let (path, mut doc, part, key) = marked_document(&pack_of(&copy));
        let original = doc["parts"][&part][&key]["value"].clone();
        doc["parts"][&part][&key] = original;
        write_yaml(&copy.join(&path), &doc);
        let pack = pack_of(&copy);
        assert!(
            documents(&pack).iter().all(|(_, d)| marks(d).is_empty()),
            "{name}"
        );
        for id in BUILT_HERE {
            assert_eq!(value(id, &pack).0, 0.0, "{name}: {id}");
        }
        let all = documents(&pack).len();
        assert_eq!(
            value(DOCUMENTS, &pack).1.len(),
            all,
            "{name}: every document named"
        );
        assert_eq!(value(DIMENSIONS, &pack).1, Vec::new(), "{name}");
    }
}

// --- gaps, never a silent zero ---

#[test]
fn tunability_without_the_check_verb_is_four_gaps_that_need_l3() {
    for (name, dir) in packs() {
        let (_, pack) = load_changed(&dir, |m| {
            if let Some(tool) = m.tool.as_mut() {
                tool.verbs.check = None;
                tool.verbs.simulate = None;
                tool.verbs.compare = None;
            }
        });
        let pack = pack.unwrap_or_else(|| panic!("{name} loads without check"));
        for id in BUILT_HERE {
            match measure(id, &pack) {
                Outcome::Gap { gap, needs } => {
                    assert_eq!(needs.as_deref(), Some("L3"), "{name}: {id}");
                    assert!(gap.contains("tool.verbs.check"), "{name}: {id}: {gap}");
                }
                other => panic!("{name}: {id} without check is {other:?}"),
            }
        }
        let (_, pack) = load_changed(&dir, |m| m.tool = None);
        let pack = pack.unwrap_or_else(|| panic!("{name} loads without a tool"));
        for id in BUILT_HERE {
            assert!(
                matches!(measure(id, &pack), Outcome::Gap { needs: Some(ref l), .. } if l == "L3"),
                "{name}: {id} without a tool"
            );
        }
    }
}

#[test]
fn tunability_without_a_parts_links_class_is_four_gaps_that_need_l2() {
    for (name, dir) in packs() {
        let (_, pack) = load_changed(&dir, |m| {
            m.documents.retain(|c| c.shape != Shape::PartsLinks);
        });
        let pack = pack.unwrap_or_else(|| panic!("{name} loads without its parts-links classes"));
        for id in BUILT_HERE {
            match measure(id, &pack) {
                Outcome::Gap { gap, needs } => {
                    assert_eq!(needs.as_deref(), Some("L2"), "{name}: {id}");
                    assert!(gap.contains("parts-links/1"), "{name}: {id}: {gap}");
                }
                other => panic!("{name}: {id} without a parts-links class is {other:?}"),
            }
        }
    }
}

// --- D620: the documents of a class of broken examples take no part ---

#[test]
fn tunability_leaves_out_the_documents_of_a_class_of_broken_examples() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("tunability-broken-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let base = pack_of(&copy);
        let before: Vec<(f64, Vec<(String, String)>)> =
            BUILT_HERE.iter().map(|id| value(id, &base)).collect();
        let (path, doc, _, _) = marked_document(&base);
        let class = base
            .manifest
            .documents
            .iter()
            .zip(&base.documents)
            .find(|(_, docs)| docs.iter().any(|d| d.path == path))
            .map(|(class, _)| class.clone())
            .expect("the marked document has a class");
        // The marked document again, in a class of its own: its places are a search's.
        std::fs::create_dir_all(copy.join("zz_broken")).unwrap();
        write_yaml(&copy.join("zz_broken/zz_a.yaml"), &doc);
        let with = |expect: Option<Expect>| {
            let mut class = class.clone();
            class.class = "zz_broken".into();
            class.paths = vec!["zz_broken/*.yaml".into()];
            class.exclude.clear();
            class.formats.clear();
            class.expect = expect;
            let (report, pack) = load_changed(&copy, move |m| m.documents.push(class));
            let pack = pack.unwrap_or_else(|| panic!("{name} loads: {:?}", report.errors));
            assert_eq!(
                pack.documents.last().map(Vec::len),
                Some(1),
                "{name}: the class reads its document"
            );
            pack
        };
        let broken = with(Some(Expect::Invalid));
        for (id, want) in BUILT_HERE.iter().zip(&before) {
            assert_eq!(&value(id, &broken), want, "{name}: {id}");
        }
        // The same class without `expect`: its document counts, so the case can tell.
        let counted = with(None);
        assert!(
            value(DIMENSIONS, &counted).0 > before[0].0,
            "{name}: the document's places count when its class expects nothing"
        );
    }
}

#[test]
fn tunability_whose_parts_links_classes_are_all_broken_examples_is_four_gaps_that_need_l2() {
    for (name, dir) in packs() {
        let (report, pack) = load_changed(&dir, |m| {
            m.documents
                .iter_mut()
                .filter(|c| c.shape == Shape::PartsLinks)
                .for_each(|c| c.expect = Some(Expect::Invalid));
        });
        let pack = pack.unwrap_or_else(|| panic!("{name} loads: {:?}", report.errors));
        for id in BUILT_HERE {
            match measure(id, &pack) {
                Outcome::Gap { gap, needs } => {
                    assert_eq!(needs.as_deref(), Some("L2"), "{name}: {id}");
                    assert!(gap.contains("parts-links/1"), "{name}: {id}: {gap}");
                    assert!(gap.contains("broken examples"), "{name}: {id}: {gap}");
                }
                other => panic!("{name}: {id} over broken examples only is {other:?}"),
            }
        }
    }
}
