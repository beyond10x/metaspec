//! Adversarial cases of `story:kpi-quality-values`: a value of 0 is a value, flat KPIs make no
//! pair, a check that answers on no document is a gap and never a share, and a KPI value the
//! check answers by KPI id is a value of that KPI. No word of a pack is written here: the KPI ids
//! and pointers are read from the loaded fixture pack.

use super::super::common::{copy_dir, load_changed, load_pack, packs, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::Shape;
use metaspec_core::quality::catalogue;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::{Measurement, QualityReport, Question, Reading};
use metaspec_core::tool;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

fn report_with(pack: &Pack, state: Option<&Path>) -> QualityReport {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    let input = Input::new(pack, state, Duration::from_secs(20));
    registry::run(Question::KpiCatalogue, &catalogue, &input)
        .unwrap_or_else(|issues| panic!("the KPI question runs: {issues:?}"))
}

fn trusted(name: &str, pack: &Pack) -> PathBuf {
    let state = scratch(&format!("values-adv-state-{name}"));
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

fn reading(m: &Measurement) -> String {
    match &m.reading {
        Reading::Value { value } => format!("value {value}"),
        Reading::Gap { gap } => format!("gap {gap}"),
    }
}

fn behind(m: &Measurement) -> Vec<String> {
    m.behind.iter().map(|b| b.name.clone()).collect()
}

fn kpi_ids(pack: &Pack) -> Vec<String> {
    pack.kpis
        .iter()
        .map(|row| row["id"].as_str().expect("an id").to_string())
        .collect()
}

fn drawn(pack: &Pack) -> Vec<String> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .flat_map(|(_, documents)| documents.iter().map(|d| d.path.clone()))
        .collect()
}

fn stem_of(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

/// The first fixture pack whose check adapter reads `counts`.
fn with_counts() -> PathBuf {
    packs()
        .into_iter()
        .map(|(_, dir)| dir)
        .find(|dir| {
            pack_of(dir)
                .manifest
                .tool
                .as_ref()
                .and_then(|t| t.verbs.check.as_ref())
                .is_some_and(|c| c.counts.is_some())
        })
        .expect("a fixture pack whose check reads counts")
}

/// The pack's own tool run by hand on one document, with the check adapter's arguments.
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

/// A copy of the fixture pack with counts whose tool answers `counts` for the first three
/// drawn documents (the same map on each) and answers every other document without counts.
fn copy_answering(name: &str, counts_of: impl Fn(&[String]) -> Value) -> Pack {
    let source = with_counts();
    let original = pack_of(&source);
    let ids = kpi_ids(&original);
    let spec = original.manifest.tool.as_ref().unwrap();
    let adapter = spec.verbs.check.as_ref().unwrap();
    let counts = adapter.counts.as_deref().unwrap();
    let root = scratch(&format!("values-adv-{name}"));
    let dir = root.join(source.file_name().unwrap());
    copy_dir(&source, &dir);
    let recorded = dir.join(&spec.run[0]).parent().unwrap().join("answers");
    std::fs::remove_dir_all(&recorded).unwrap();
    std::fs::create_dir_all(&recorded).unwrap();
    let paths = drawn(&original);
    assert!(paths.len() >= 3, "three documents at least");
    for document in &paths[..3] {
        let mut answer = answer_by_hand(&dir, &original, document);
        let result = if adapter.at.is_empty() {
            &mut answer
        } else {
            answer.pointer_mut(&adapter.at).unwrap()
        };
        set_pointer(result, counts, counts_of(&ids));
        std::fs::write(
            recorded.join(format!("{}.json", stem_of(document))),
            serde_json::to_string_pretty(&answer).unwrap(),
        )
        .unwrap();
    }
    let (report, pack) = load_changed(&dir, |_| {});
    pack.unwrap_or_else(|| panic!("the copy loads: {:?}", report.errors))
}

/// The story: alive counts "KPIs with a value on at least one document"; a count of 0 is a
/// value (the acceptance reads the keys of the tool's counts, whatever their value).
#[test]
fn a_kpi_counted_zero_on_every_document_that_has_it_is_alive() {
    let pack = copy_answering("zero", |ids| {
        let a = &ids[0];
        json!({ a: 0 })
    });
    let ids = kpi_ids(&pack);
    let report = report_with(&pack, Some(&trusted("zero", &pack)));
    let alive = measurement(&report, "alive");
    assert_eq!(
        reading(alive),
        format!("value {}", 1.0 / ids.len() as f64),
        "alive: {:?}",
        behind(alive)
    );
    assert!(!behind(alive).contains(&ids[0]), "{:?}", behind(alive));
    let discrimination = measurement(&report, "discrimination");
    assert_eq!(reading(discrimination), "value 0.0");
    assert_eq!(behind(discrimination), vec![ids[0].clone()]);
}

/// The story: redundancy is "the number of pairs of KPIs that are not flat and agree on every
/// document". Two flat KPIs that agree everywhere are no pair.
#[test]
fn two_flat_kpis_equal_on_every_document_are_no_pair() {
    let pack = copy_answering("flat-pair", |ids| {
        let (a, b) = (&ids[0], &ids[1]);
        json!({ a: 5, b: 5 })
    });
    let ids = kpi_ids(&pack);
    let report = report_with(&pack, Some(&trusted("flat-pair", &pack)));
    let discrimination = measurement(&report, "discrimination");
    assert_eq!(reading(discrimination), "value 0.0");
    assert_eq!(behind(discrimination), vec![ids[0].clone(), ids[1].clone()]);
    let redundancy = measurement(&report, "redundancy");
    assert_eq!(reading(redundancy), "value 0");
    assert!(behind(redundancy).is_empty(), "{:?}", behind(redundancy));
}

/// The story: "what a pack cannot supply is a gap reading naming the missing input, never a
/// silent zero". A tool that cannot be started answers on no document (a pack whose tool is
/// not built yet, run as its manifest names it): the three readings are gaps of L3.
#[test]
fn a_check_that_answers_on_no_document_makes_the_three_readings_gaps() {
    let source = with_counts();
    let (report, pack) = load_changed(&source, |m| {
        let tool = m.tool.as_mut().unwrap();
        tool.run = vec![String::from("./no-such-directory/no-such-program")];
    });
    let pack = pack.unwrap_or_else(|| panic!("loads: {:?}", report.errors));
    let state = trusted("no-answer", &pack);
    let report = report_with(&pack, Some(&state));
    for id in ["alive", "discrimination", "redundancy"] {
        let m = measurement(&report, id);
        let text = reading(m);
        assert!(
            text.starts_with("gap ") && text.contains("no document answered"),
            "{id}: {text}"
        );
        let listed = report
            .gaps
            .iter()
            .find(|g| g.feature == id)
            .unwrap_or_else(|| panic!("{id} is listed among the gaps"));
        assert_eq!(listed.needs.as_deref(), Some("L3"), "{id}");
    }
}

/// The epic: alive is the "share of KPIs the pack's tool reports a value for on at least one
/// document". The check adapter reads the tool's KPI values by KPI id (`kpis`), and a document
/// page shows them; a KPI the tool answers a value for there is not behind alive.
#[test]
fn a_kpi_the_check_answers_a_value_for_by_kpi_id_is_not_behind_alive() {
    let dir = with_counts();
    let pack = pack_of(&dir);
    let ids = kpi_ids(&pack);
    let adapter = pack
        .manifest
        .tool
        .as_ref()
        .unwrap()
        .verbs
        .check
        .as_ref()
        .unwrap();
    let at = adapter.kpis.as_deref().expect("the adapter reads kpis");
    let mut answered: Vec<String> = Vec::new();
    for document in drawn(&pack) {
        let answer = answer_by_hand(&dir, &pack, &document);
        let result = answer.pointer(&adapter.at).unwrap_or(&answer);
        if let Some(map) = result.pointer(at).and_then(Value::as_object) {
            for (id, value) in map {
                if value.is_number() && ids.contains(id) && !answered.contains(id) {
                    answered.push(id.clone());
                }
            }
        }
    }
    assert!(!answered.is_empty(), "the tool answers a KPI value by id");
    let report = report_with(&pack, Some(&trusted("kpis-pointer", &pack)));
    let dead = behind(measurement(&report, "alive"));
    let wrongly: Vec<&String> = answered.iter().filter(|id| dead.contains(id)).collect();
    assert!(
        wrongly.is_empty(),
        "the tool answers a value for {wrongly:?} at the adapter's kpis ({at}), and alive lists them behind: {dead:?}"
    );
}
