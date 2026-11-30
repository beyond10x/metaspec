//! alive, discrimination and redundancy (`story:kpi-quality-values`): the value of a KPI on a
//! document is the entry of the check's `counts` whose key equals the KPI id, read from the
//! check of every document of every `parts-links/1` class, run once per run of the question
//! (`quality/check_pass.rs`); and broken examples, the documents of a class with
//! `expect: invalid`, counted as `counts.broken_documents` of `metaspec pack check`.
//!
//! The goldens are `fixtures/expected/<pack>/quality/<measure>.json`; `METASPEC_BLESS=1`
//! rewrites them. No word of a pack is written here: the KPI ids are read from the loaded pack,
//! the answers a test writes use them and invented keys.

use super::super::common::{
    copy_dir, expected, load_changed, load_pack, packs, repo, schema_errors, scratch,
};
use metaspec_core::Pack;
use metaspec_core::manifest::{Expect, Shape};
use metaspec_core::quality::catalogue;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::{Measurement, Outcome, QualityReport, Question, Reading};
use metaspec_core::tool;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const MEASURES: [&str; 3] = ["alive", "discrimination", "redundancy"];

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

/// The report of the KPI question with the tool trusted, or not, in a state directory.
fn report_with(pack: &Pack, state: Option<&Path>) -> QualityReport {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    let input = Input::new(pack, state, Duration::from_secs(20));
    registry::run(Question::KpiCatalogue, &catalogue, &input)
        .unwrap_or_else(|issues| panic!("the KPI question runs: {issues:?}"))
}

/// A state directory of this test in which the pack's tool is trusted.
fn trusted(name: &str, pack: &Pack) -> std::path::PathBuf {
    let state = scratch(&format!("values-state-{name}"));
    tool::trust(
        &state,
        &pack.root,
        pack.manifest.tool.as_ref().expect("a tool"),
    )
    .unwrap();
    state
}

fn measurement<'a>(report: &'a QualityReport, id: &str) -> &'a Measurement {
    report
        .measurements
        .iter()
        .find(|m| m.measure == id)
        .unwrap_or_else(|| panic!("the report holds {id}"))
}

fn value_of(m: &Measurement) -> f64 {
    match &m.reading {
        Reading::Value { value } => value.as_f64().unwrap(),
        Reading::Gap { gap } => panic!("{}: a gap: {gap}", m.measure),
    }
}

fn gap_of(m: &Measurement) -> &str {
    match &m.reading {
        Reading::Gap { gap } => gap,
        Reading::Value { value } => panic!("{}: a value: {value}", m.measure),
    }
}

fn behind_of(m: &Measurement) -> Vec<String> {
    m.behind
        .iter()
        .map(|b| {
            assert_eq!(b.kind, "kpi", "{}", m.measure);
            b.name.clone()
        })
        .collect()
}

/// The KPI ids of the pack's catalogue, in its order.
fn kpi_ids(pack: &Pack) -> Vec<String> {
    pack.kpis
        .iter()
        .map(|row| row["id"].as_str().expect("an id").to_string())
        .collect()
}

/// The pack's parts-links documents, by path.
fn drawn(pack: &Pack) -> Vec<String> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .flat_map(|(_, documents)| documents.iter().map(|d| d.path.clone()))
        .collect()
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

// --- the goldens ---

#[test]
fn golden_values_of_both_fixture_packs_with_the_tool_trusted() {
    let mut kinds = BTreeSet::new();
    for (name, dir) in packs() {
        let pack = pack_of(&dir);
        let state = trusted(&name, &pack);
        let report = report_with(&pack, Some(&state));
        for id in MEASURES {
            let m = measurement(&report, id);
            kinds.insert(matches!(m.reading, Reading::Value { .. }));
            let text = serde_json::to_string_pretty(m).unwrap() + "\n";
            golden(
                &repo().join(format!("fixtures/expected/{name}/quality/{id}.json")),
                &text,
            );
        }
    }
    assert_eq!(
        kinds.len(),
        2,
        "one fixture pack reads values, the other gaps"
    );
}
/// The first fixture pack whose check adapter reads `counts` and `kpis` (`true`) or reads
/// neither (`false`).
fn fixture_where(counts: bool) -> (String, PathBuf) {
    packs()
        .into_iter()
        .find(|(_, dir)| {
            pack_of(dir)
                .manifest
                .tool
                .as_ref()
                .and_then(|t| t.verbs.check.as_ref())
                .is_some_and(|c| {
                    if counts {
                        c.counts.is_some() && c.kpis.is_some()
                    } else {
                        c.counts.is_none() && c.kpis.is_none()
                    }
                })
        })
        .unwrap_or_else(|| panic!("a fixture pack whose check reads counts: {counts}"))
}

/// The answer of the pack's own tool for one document, run by hand in the pack directory with
/// the arguments of the check adapter.
fn answer_by_hand(dir: &Path, pack: &Pack, document: &str) -> Value {
    let spec = pack.manifest.tool.as_ref().unwrap();
    let adapter = spec.verbs.check.as_ref().unwrap();
    let program = if spec.run[0].contains('/') {
        dir.join(&spec.run[0])
    } else {
        PathBuf::from(&spec.run[0])
    };
    let out = Command::new(program)
        .args(&spec.run[1..])
        .args(&adapter.args)
        .arg(document)
        .current_dir(dir)
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap()
}

/// The pack's parts-links documents the measures read: those of no class marked
/// `expect: invalid` (D416), by path.
fn measured(pack: &Pack) -> Vec<String> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.shape == Shape::PartsLinks && class.expect.is_none())
        .flat_map(|(_, documents)| documents.iter().map(|d| d.path.clone()))
        .collect()
}

/// A value as the measures compare it: equal numbers are one value, `0` and `0.0` too.
fn key(value: f64) -> u64 {
    (value + 0.0).to_bits()
}

/// The value of each KPI on each document the measures read, as the pack's own tool prints it
/// (D415): its answer read at the adapter's `at`, the KPI's entry at the adapter's `kpis` or,
/// where that has none, at its `counts`.
fn by_hand(dir: &Path, pack: &Pack) -> Vec<BTreeMap<String, f64>> {
    let adapter = pack
        .manifest
        .tool
        .as_ref()
        .unwrap()
        .verbs
        .check
        .as_ref()
        .unwrap();
    let pointers: Vec<&str> = [adapter.counts.as_deref(), adapter.kpis.as_deref()]
        .into_iter()
        .flatten()
        .collect();
    assert!(!pointers.is_empty(), "the adapter reads counts or kpis");
    measured(pack)
        .iter()
        .map(|document| {
            let answer = answer_by_hand(dir, pack, document);
            let result = answer.pointer(&adapter.at).unwrap_or(&answer);
            let mut values = BTreeMap::new();
            // `kpis` last: its entry is the value where both name the KPI.
            for at in &pointers {
                for (k, v) in result
                    .pointer(at)
                    .and_then(Value::as_object)
                    .into_iter()
                    .flatten()
                {
                    values.insert(k.clone(), v.as_f64().unwrap());
                }
            }
            values
        })
        .collect()
}

#[test]
fn on_a_fixture_pack_with_values_alive_and_discrimination_follow_the_values_the_tool_prints() {
    let (name, dir) = fixture_where(true);
    let pack = pack_of(&dir);
    let ids = kpi_ids(&pack);
    let documents = by_hand(&dir, &pack);
    let alive: Vec<String> = ids
        .iter()
        .filter(|id| documents.iter().any(|d| d.contains_key(*id)))
        .cloned()
        .collect();
    assert!(!alive.is_empty(), "{name}: at least one KPI has a value");
    let flat: Vec<String> = alive
        .iter()
        .filter(|id| {
            let values: BTreeSet<u64> = documents
                .iter()
                .filter_map(|d| d.get(*id))
                .map(|v| key(*v))
                .collect();
            values.len() < 2
        })
        .cloned()
        .collect();
    let report = report_with(&pack, Some(&trusted(&format!("hand-{name}"), &pack)));
    let m = measurement(&report, "alive");
    assert_eq!(value_of(m), alive.len() as f64 / ids.len() as f64, "{name}");
    let dead: Vec<String> = ids
        .iter()
        .filter(|id| !alive.contains(id))
        .cloned()
        .collect();
    assert_eq!(
        behind_of(m),
        dead,
        "{name}: behind alive, the KPIs without a value"
    );
    let m = measurement(&report, "discrimination");
    assert_eq!(
        value_of(m),
        (alive.len() - flat.len()) as f64 / alive.len() as f64,
        "{name}"
    );
    assert_eq!(
        behind_of(m),
        flat,
        "{name}: behind discrimination, the flat KPIs"
    );
}

// --- the measures on answers written here ---

/// A copy of the fixture pack whose check reads counts, its tool answering `answers(ids)`
/// (document stem, counts) for those documents: the tool's own answer for the document with
/// the counts set at the adapter's `counts`, written as the recorded answer the tool prints.
/// Every other document is answered as the tool answers a document without a recorded answer.
/// Every run of the tool is appended to `runs.log` beside the copy.
fn copy_with_answers(
    name: &str,
    answers: impl Fn(&[String]) -> Vec<(String, Value)>,
) -> (PathBuf, Pack) {
    copy_with_values(name, |ids| {
        answers(ids)
            .into_iter()
            .map(|(stem, tally)| (stem, tally, Value::Null))
            .collect()
    })
}

/// [`copy_with_answers`] with KPI values too: `answers(ids)` gives (document stem, counts, KPI
/// values), the values set at the adapter's `kpis` unless they are null.
fn copy_with_values(
    name: &str,
    answers: impl Fn(&[String]) -> Vec<(String, Value, Value)>,
) -> (PathBuf, Pack) {
    let (_, source) = fixture_where(true);
    let original = pack_of(&source);
    let ids = kpi_ids(&original);
    let spec = original.manifest.tool.as_ref().unwrap();
    let adapter = spec.verbs.check.as_ref().unwrap();
    let counts = adapter.counts.as_deref().unwrap();
    let kpis = adapter.kpis.as_deref().unwrap();
    let root = scratch(&format!("values-{name}"));
    let dir = root.join(source.file_name().unwrap());
    copy_dir(&source, &dir);
    // The tool's recorded answers are the files beside it (its own header says so).
    let program = dir.join(&spec.run[0]);
    let recorded = program.parent().unwrap().join("answers");
    std::fs::remove_dir_all(&recorded).unwrap();
    std::fs::create_dir_all(&recorded).unwrap();
    let paths = drawn(&original);
    for (stem, tally, values) in answers(&ids) {
        let document = paths
            .iter()
            .find(|p| stem_of(p) == stem)
            .unwrap_or_else(|| panic!("a document {stem}"));
        let mut answer = answer_by_hand(&dir, &original, document);
        let result = if adapter.at.is_empty() {
            &mut answer
        } else {
            answer.pointer_mut(&adapter.at).unwrap()
        };
        set_pointer(result, counts, tally);
        if !values.is_null() {
            set_pointer(result, kpis, values);
        }
        std::fs::write(
            recorded.join(format!("{stem}.json")),
            serde_json::to_string_pretty(&answer).unwrap(),
        )
        .unwrap();
    }
    let script = std::fs::read_to_string(&program).unwrap();
    let logged = script.replacen(
        "\n",
        &format!("\necho run >> '{}'\n", root.join("runs.log").display()),
        1,
    );
    std::fs::write(&program, logged).unwrap();
    let (report, pack) = load_changed(&dir, |_| {});
    let pack = pack.unwrap_or_else(|| panic!("the copy loads: {:?}", report.errors));
    (root, pack)
}

/// Sets the value at a JSON pointer, making objects on the way.
fn set_pointer(value: &mut Value, pointer: &str, to: Value) {
    let segments: Vec<&str> = pointer.trim_start_matches('/').split('/').collect();
    let mut at = value;
    for segment in &segments[..segments.len() - 1] {
        if at.get(*segment).is_none() {
            at[*segment] = json!({});
        }
        at = &mut at[*segment];
    }
    at[*segments.last().unwrap()] = to;
}

fn stem_of(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

/// The stems of the first three documents the check reads, of the fixture pack with counts.
fn three_stems() -> (String, String, String) {
    let (_, dir) = fixture_where(true);
    let all: Vec<String> = drawn(&pack_of(&dir)).iter().map(|p| stem_of(p)).collect();
    assert!(all.len() >= 3, "three documents at least");
    (all[0].clone(), all[1].clone(), all[2].clone())
}

#[test]
fn the_three_measures_read_the_counts_keyed_by_kpi_id_and_the_check_runs_once_per_document() {
    let (first, second, third) = three_stems();
    let (root, pack) = copy_with_answers("written", |ids| {
        assert!(ids.len() >= 4, "four KPIs at least");
        let (a, b, c) = (&ids[0], &ids[1], &ids[2]);
        // a and b agree on every document and differ between documents; c is flat; the fourth
        // KPI has no value; an invented key that is no KPI id is not read.
        vec![
            (first.clone(), json!({ a: 1, b: 1, c: 5, "no_kpi_here": 9 })),
            (second.clone(), json!({ a: 2, b: 2, c: 5 })),
            (third.clone(), json!({ a: 0, b: 0 })),
        ]
    });
    let ids = kpi_ids(&pack);
    let state = trusted("written", &pack);
    let report = report_with(&pack, Some(&state));
    let runs = std::fs::read_to_string(root.join("runs.log")).unwrap_or_default();
    assert_eq!(
        runs.lines().count(),
        drawn(&pack).len(),
        "one run of the tool per document for the three measures together"
    );

    let alive = measurement(&report, "alive");
    assert_eq!(value_of(alive), 3.0 / ids.len() as f64);
    assert_eq!(behind_of(alive), ids[3..].to_vec());

    let discrimination = measurement(&report, "discrimination");
    assert_eq!(value_of(discrimination), 2.0 / 3.0);
    assert_eq!(behind_of(discrimination), vec![ids[2].clone()]);

    let redundancy = measurement(&report, "redundancy");
    assert_eq!(value_of(redundancy), 1.0);
    assert_eq!(behind_of(redundancy), vec![ids[0].clone(), ids[1].clone()]);
    assert_eq!(
        schema_errors(
            "metaspec-quality-1.schema.json",
            &serde_json::to_value(&report).unwrap()
        ),
        Vec::<String>::new()
    );
}

#[test]
fn a_pair_that_differs_on_one_document_or_has_a_value_where_the_other_has_none_is_no_pair() {
    let (first, second, third) = three_stems();
    let (_, pack) = copy_with_answers("no-pair", |ids| {
        let (a, b, c, d) = (&ids[0], &ids[1], &ids[2], &ids[3]);
        // a and b differ on the third document; c and d agree where both have a value, and d
        // has none on the third.
        vec![
            (first.clone(), json!({ a: 1, b: 1, c: 3, d: 3 })),
            (second.clone(), json!({ a: 2, b: 2, c: 4, d: 4 })),
            (third.clone(), json!({ a: 0, b: 7, c: 0 })),
        ]
    });
    let report = report_with(&pack, Some(&trusted("no-pair", &pack)));
    assert_eq!(value_of(measurement(&report, "alive")), 1.0);
    assert_eq!(value_of(measurement(&report, "discrimination")), 1.0);
    let redundancy = measurement(&report, "redundancy");
    assert_eq!(value_of(redundancy), 0.0);
    assert!(behind_of(redundancy).is_empty());
}

#[test]
fn no_kpi_with_a_value_makes_discrimination_a_gap_and_redundancy_zero() {
    let (_, pack) = copy_with_answers("none-alive", |_| Vec::new());
    let report = report_with(&pack, Some(&trusted("none-alive", &pack)));
    let alive = measurement(&report, "alive");
    assert_eq!(value_of(alive), 0.0);
    assert_eq!(behind_of(alive), kpi_ids(&pack));
    let gap = gap_of(measurement(&report, "discrimination"));
    assert!(gap.contains("no KPI has a value"), "{gap}");
    assert_eq!(value_of(measurement(&report, "redundancy")), 0.0);
}

/// D415: a KPI has a value on a document when the tool reports one for it at the adapter's
/// `kpis` or in its `counts`; where both name it, the entry at `kpis` is the value. A value of
/// 0 is a value. alive, discrimination and redundancy read the same values.
#[test]
fn a_value_at_the_adapters_kpis_or_in_its_counts_gives_a_kpi_its_value_for_the_three_measures() {
    let (first, second, third) = three_stems();
    let (_, pack) = copy_with_values("both-pointers", |ids| {
        assert!(ids.len() >= 4, "four KPIs at least");
        let (a, b, c, d) = (&ids[0], &ids[1], &ids[2], &ids[3]);
        // a: a KPI value on the first document, a count on the second, different. b: a KPI
        // value of 0 on one document only. c: a KPI value 2.5 beside a count 7 on the first, a
        // count 7 on the second, so it reads 2.5 and 7. d: a's values, each through the other
        // pointer, so a and d are a pair.
        vec![
            (
                first.clone(),
                json!({ c: 7, d: 1 }),
                json!({ a: 1, b: 0, c: 2.5 }),
            ),
            (second.clone(), json!({ a: 3, c: 7 }), json!({ d: 3 })),
            (third.clone(), json!({}), json!({})),
        ]
    });
    let ids = kpi_ids(&pack);
    let report = report_with(&pack, Some(&trusted("both-pointers", &pack)));
    let alive = measurement(&report, "alive");
    assert_eq!(
        value_of(alive),
        4.0 / ids.len() as f64,
        "{:?}",
        behind_of(alive)
    );
    assert_eq!(behind_of(alive), ids[4..].to_vec());
    let discrimination = measurement(&report, "discrimination");
    assert_eq!(value_of(discrimination), 3.0 / 4.0);
    assert_eq!(behind_of(discrimination), vec![ids[1].clone()]);
    let redundancy = measurement(&report, "redundancy");
    assert_eq!(value_of(redundancy), 1.0);
    assert_eq!(behind_of(redundancy), vec![ids[0].clone(), ids[3].clone()]);
}

/// The stem of the first document of a class marked `expect: invalid` of the fixture pack with
/// counts.
fn broken_stem() -> String {
    let (name, dir) = fixture_where(true);
    let pack = pack_of(&dir);
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| {
            class.shape == Shape::PartsLinks && class.expect == Some(Expect::Invalid)
        })
        .flat_map(|(_, documents)| documents.iter().map(|d| stem_of(&d.path)))
        .next()
        .unwrap_or_else(|| panic!("{name}: a document of a class marked expect: invalid"))
}

/// D416: the documents of a class marked `expect: invalid` do not enter alive, discrimination
/// or redundancy: a value on a broken example alone keeps a KPI behind alive, and a broken
/// example's other value does not make a flat KPI discriminate.
#[test]
fn a_document_of_a_class_marked_expect_invalid_gives_no_kpi_a_value() {
    let (first, second, _) = three_stems();
    let broken = broken_stem();
    let (_, pack) = copy_with_values("broken-out", |ids| {
        let (a, b, c) = (&ids[0], &ids[1], &ids[2]);
        // a has a value on the broken example only; b is 4 on two documents and 9 on the
        // broken example; c is b's values on the broken example and elsewhere, so b and c would
        // be a pair only if the broken example entered.
        vec![
            (first.clone(), json!({ b: 4, c: 4 }), Value::Null),
            (second.clone(), json!({ b: 4, c: 4 }), Value::Null),
            (broken.clone(), json!({ a: 1, b: 9, c: 9 }), Value::Null),
        ]
    });
    let ids = kpi_ids(&pack);
    let report = report_with(&pack, Some(&trusted("broken-out", &pack)));
    let alive = measurement(&report, "alive");
    assert_eq!(value_of(alive), 2.0 / ids.len() as f64);
    assert!(behind_of(alive).contains(&ids[0]), "{:?}", behind_of(alive));
    let discrimination = measurement(&report, "discrimination");
    assert_eq!(value_of(discrimination), 0.0);
    assert_eq!(
        behind_of(discrimination),
        vec![ids[1].clone(), ids[2].clone()]
    );
    let redundancy = measurement(&report, "redundancy");
    assert_eq!(value_of(redundancy), 0.0);
}

// --- the gaps ---

fn assert_gaps(report: &QualityReport, words: &[&str], what: &str) {
    for id in MEASURES {
        let m = measurement(report, id);
        let gap = gap_of(m);
        for word in words {
            assert!(gap.contains(word), "{what}: {id}: {gap}");
        }
        let listed = report
            .gaps
            .iter()
            .find(|g| g.feature == id)
            .unwrap_or_else(|| panic!("{what}: {id} is listed among the gaps"));
        assert_eq!(listed.needs.as_deref(), Some("L3"), "{what}: {id}");
    }
}

#[test]
fn a_check_adapter_without_counts_is_a_gap_naming_counts_for_each_measure() {
    let (name, dir) = fixture_where(false);
    let pack = pack_of(&dir);
    let report = report_with(&pack, Some(&trusted(&format!("no-counts-{name}"), &pack)));
    assert_gaps(&report, &["counts"], &name);
}

#[test]
fn a_manifest_without_a_check_adapter_is_a_gap_naming_it_for_each_measure() {
    for (name, dir) in packs() {
        let (_, pack) = load_changed(&dir, |m| m.tool = None);
        let pack = pack.expect("loads without a tool");
        let report = report_with(&pack, None);
        assert_gaps(&report, &["check adapter"], &name);
    }
}

#[test]
fn a_tool_the_user_has_not_trusted_is_a_gap_naming_metaspec_trust() {
    let (name, dir) = fixture_where(true);
    let pack = pack_of(&dir);
    let empty = scratch(&format!("values-untrusted-{name}"));
    for state in [None, Some(empty.as_path())] {
        let report = report_with(&pack, state);
        assert_gaps(&report, &["metaspec trust"], &name);
    }
}

// --- broken examples ---

#[test]
fn a_class_with_expect_invalid_counts_its_documents_as_broken_documents() {
    let mut any = false;
    for (name, dir) in packs() {
        let (report, pack) = load_pack(&dir);
        let pack = pack.unwrap();
        let counts = report.counts.as_ref().unwrap();
        let want: usize = pack
            .manifest
            .documents
            .iter()
            .zip(&pack.documents)
            .filter(|(class, _)| class.expect == Some(Expect::Invalid))
            .map(|(_, documents)| documents.len())
            .sum();
        assert_eq!(counts.broken_documents, want, "{name}");
        assert_eq!(
            expected(&name)["counts"]["broken_documents"],
            json!(want),
            "{name}"
        );
        any |= want > 0;
        let value = serde_json::to_value(&report).unwrap();
        assert_eq!(
            schema_errors("metaspec-pack-check-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
    }
    assert!(any, "a fixture pack has a broken example");
}

#[test]
fn expect_takes_the_word_invalid_only() {
    let base = std::fs::read_to_string(repo().join("fixtures/manifests/harbor.yaml")).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&base).unwrap();
    manifest["documents"][0]["expect"] = json!("invalid");
    assert_eq!(
        schema_errors("metaspec-pack-1.schema.json", &manifest),
        Vec::<String>::new()
    );
    let parsed: metaspec_core::Manifest =
        serde_json::from_value(manifest.clone()).expect("expect: invalid is read");
    assert_eq!(parsed.documents[0].expect, Some(Expect::Invalid));
    manifest["documents"][0]["expect"] = json!("valid");
    assert!(!schema_errors("metaspec-pack-1.schema.json", &manifest).is_empty());
    assert!(serde_json::from_value::<metaspec_core::Manifest>(manifest).is_err());
}

/// Every held manifest of `packs/` with a class of `expect: invalid` names it on a class of
/// its own, never with another class's paths.
#[test]
fn the_broken_class_of_a_held_manifest_has_paths_of_its_own() {
    for entry in std::fs::read_dir(repo().join("packs")).unwrap().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap();
        let manifest: metaspec_core::Manifest = serde_yaml_ng::from_str(&text).unwrap();
        let broken: Vec<_> = manifest
            .documents
            .iter()
            .filter(|c| c.expect == Some(Expect::Invalid))
            .collect();
        for class in &broken {
            for other in manifest.documents.iter().filter(|c| c.class != class.class) {
                for path in &class.paths {
                    assert!(
                        !other.paths.contains(path),
                        "{}: {} shares {path} with {}",
                        entry.path().display(),
                        class.class,
                        other.class
                    );
                }
            }
        }
    }
}

#[test]
fn an_outcome_of_the_values_module_is_never_not_built() {
    let (_, dir) = &packs()[0];
    let pack = pack_of(dir);
    let input = Input::new(&pack, None, Duration::from_secs(5));
    for id in MEASURES {
        let module = registry::entry(id).unwrap();
        assert!((module.built)(id), "{id} is built");
        assert_eq!(module.file, "kpis/values.rs");
        assert!(
            !matches!(
                (module.measure)(id, &input),
                Outcome::Gap { needs: None, .. }
            ),
            "{id}: a gap of the pack, never metaspec's own"
        );
    }
}
