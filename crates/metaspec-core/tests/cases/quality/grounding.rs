//! grounding and coverage.lifecycles (`story:kpi-quality-grounding`): the events the KPIs of a
//! pack read (the `reads` column) against the events and the entity lifecycles of its compiled
//! blocks (`ess specify compile --format json`, the model pack loading keeps).
//!
//! The goldens are `fixtures/expected/<pack>/quality/<measure>.json`, one measurement each;
//! `METASPEC_BLESS=1` rewrites them. No word of a pack is written here: the cases write invented
//! ids, invented events, and a compiled model of their own.

use super::super::common::{load_pack, packs, repo};
use metaspec_core::Pack;
use metaspec_core::quality::catalogue;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::{self, Outcome, Question, Reading};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

const GROUNDING: &str = "grounding";
const LIFECYCLES: &str = "coverage.lifecycles";

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

fn first_pack() -> Pack {
    pack_of(&packs()[0].1)
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let input = Input::new(pack, None, Duration::from_secs(5));
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is in the registry"));
    (module.measure)(id, &input)
}

fn kpi_report(pack: &Pack) -> report::QualityReport {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    let input = Input::new(pack, None, Duration::from_secs(5));
    registry::run(Question::KpiCatalogue, &catalogue, &input)
        .unwrap_or_else(|issues| panic!("the KPI question runs: {issues:?}"))
}

fn value_of(outcome: &Outcome) -> f64 {
    match outcome {
        Outcome::Value { value, .. } => value.as_f64().unwrap(),
        other => panic!("a value: {other:?}"),
    }
}

fn behind_of(outcome: &Outcome) -> Vec<(String, String)> {
    match outcome {
        Outcome::Value { behind, .. } => behind
            .iter()
            .map(|b| (b.kind.clone(), b.name.clone()))
            .collect(),
        other => panic!("a value: {other:?}"),
    }
}

fn gap_of(outcome: &Outcome) -> (String, Option<String>) {
    match outcome {
        Outcome::Gap { gap, needs } => (gap.clone(), needs.clone()),
        other => panic!("a gap: {other:?}"),
    }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(k, n)| (k.to_string(), n.to_string()))
        .collect()
}

/// A compiled model of the test's own, in the shape of `ess specify compile --format json`:
/// five entities, four with a lifecycle, and the outcomes that create, update, move, affect,
/// delete and preserve them.
fn model() -> Value {
    let lifecycle =
        json!({"initial": "On", "states": ["On", "Off"], "terminal": ["Off"], "transitions": []});
    json!({
        "events": {
            "t.a.Made": {}, "t.a.Moved": {}, "t.b.Changed": {}, "t.c.Swept": {},
            "t.d.Gone": {}, "t.d.Kept": {}, "t.e.Made": {}
        },
        "entities": {
            "t.a.A": {"name": "t.a.A", "lifecycle": lifecycle},
            "t.b.B": {"name": "t.b.B", "lifecycle": lifecycle},
            "t.c.C": {"name": "t.c.C", "lifecycle": lifecycle},
            "t.d.D": {"name": "t.d.D", "lifecycle": lifecycle},
            "t.e.E": {"name": "t.e.E"}
        },
        "commands": {
            "t.a.MakeA": {"outcomes": [
                {"name": "made", "subject": {"entity": "t.a.A", "effect": "creates"}, "emits": ["t.a.Made"]},
                {"name": "refused", "emits": [], "error": "t.a.Refused"}
            ]},
            "t.a.MoveA": {"outcomes": [
                {"name": "moved", "subject": {"entity": "t.a.A", "effect": "moves"}, "emits": ["t.a.Moved"]}
            ]},
            "t.b.ChangeB": {"outcomes": [
                {"name": "changed", "subject": {"entity": "t.b.B", "effect": "updates"}, "emits": ["t.b.Changed"]}
            ]},
            "t.e.MakeE": {"outcomes": [
                {"name": "made", "subject": {"entity": "t.e.E", "effect": "creates"}, "emits": ["t.e.Made"]}
            ]},
            "t.e.SweepE": {"outcomes": [
                {"name": "swept", "subject": {"entity": "t.e.E", "effect": "updates"},
                 "affects": [{"entity": "t.c.C", "filter": "x == input.x", "sets": []}],
                 "emits": ["t.c.Swept"]}
            ]},
            "t.d.DropD": {"outcomes": [
                {"name": "gone", "subject": {"entity": "t.d.D", "effect": "deletes"}, "emits": ["t.d.Gone"]},
                {"name": "kept", "subject": {"entity": "t.d.D", "effect": "preserves"}, "emits": ["t.d.Kept"]}
            ]}
        }
    })
}

/// The first fixture pack with the test's model and the rows given.
fn with(model: Value, rows: Vec<Value>) -> Pack {
    let mut pack = first_pack();
    pack.model = model;
    pack.kpis = rows;
    pack
}

fn row(id: &str, reads: Value) -> Value {
    json!({"id": id, "reads": reads})
}

// --- the layout ---

#[test]
fn both_measures_are_built_in_the_file_of_this_story() {
    for id in [GROUNDING, LIFECYCLES] {
        let module = registry::entry(id).unwrap();
        assert!((module.built)(id), "{id} is built");
        assert_eq!(module.file, "kpis/grounding.rs", "{id}");
    }
}

// --- grounding ---

#[test]
fn grounding_is_the_share_of_the_kpis_that_read_events_whose_events_are_all_declared() {
    let pack = with(
        model(),
        vec![
            row("k_one", json!(["t.a.Made"])),
            row("k_two", json!(["t.a.Made", "t.b.Changed"])),
            row("k_empty", json!([])),
            row("k_none", Value::Null),
            row("k_stray", json!(["t.a.Made", "t.x.Unknown"])),
            row("k_strays", json!(["t.y.Other", "t.x.Unknown"])),
            row("k_one_word", json!("t.d.Gone")),
        ],
    );
    let outcome = measure(GROUNDING, &pack);
    assert_eq!(value_of(&outcome), 3.0 / 5.0, "{outcome:?}");
    assert_eq!(
        behind_of(&outcome),
        pairs(&[
            ("kpi", "k_stray"),
            ("kpi", "k_strays"),
            ("event", "t.x.Unknown"),
            ("event", "t.y.Other"),
        ])
    );
}

#[test]
fn grounding_is_one_when_every_read_event_is_declared() {
    let pack = with(
        model(),
        vec![
            row("k1", json!(["t.a.Made", "t.d.Kept"])),
            row("k2", json!([])),
        ],
    );
    let outcome = measure(GROUNDING, &pack);
    assert_eq!(value_of(&outcome), 1.0);
    assert_eq!(behind_of(&outcome), Vec::new());
}

#[test]
fn grounding_with_no_kpi_that_reads_an_event_is_a_gap_and_never_zero() {
    let pack = with(model(), vec![row("k1", json!([])), row("k2", json!([]))]);
    let (gap, needs) = gap_of(&measure(GROUNDING, &pack));
    assert!(gap.contains("reads"), "{gap}");
    assert_eq!(needs.as_deref(), Some("L1"));
}

// --- coverage.lifecycles ---

#[test]
fn coverage_lifecycles_counts_a_lifecycle_whose_created_updated_moved_or_affected_events_a_kpi_reads()
 {
    // Each event of a lifecycle read on its own covers exactly that lifecycle.
    for (event, covered) in [
        ("t.a.Made", "t.a.A"),
        ("t.a.Moved", "t.a.A"),
        ("t.b.Changed", "t.b.B"),
        ("t.c.Swept", "t.c.C"),
    ] {
        let pack = with(model(), vec![row("k", json!([event]))]);
        let outcome = measure(LIFECYCLES, &pack);
        assert_eq!(value_of(&outcome), 1.0 / 4.0, "{event}: {outcome:?}");
        let behind: Vec<(String, String)> = ["t.a.A", "t.b.B", "t.c.C", "t.d.D"]
            .iter()
            .filter(|l| **l != covered)
            .map(|l| (String::from("lifecycle"), l.to_string()))
            .collect();
        assert_eq!(behind_of(&outcome), behind, "{event}");
    }
}

#[test]
fn coverage_lifecycles_leaves_out_deleted_and_preserved_events_and_entities_without_a_lifecycle() {
    let pack = with(
        model(),
        vec![
            row("k1", json!(["t.d.Gone", "t.d.Kept"])),
            row("k2", json!(["t.e.Made", "t.x.Unknown"])),
        ],
    );
    let outcome = measure(LIFECYCLES, &pack);
    assert_eq!(value_of(&outcome), 0.0);
    assert_eq!(
        behind_of(&outcome),
        pairs(&[
            ("lifecycle", "t.a.A"),
            ("lifecycle", "t.b.B"),
            ("lifecycle", "t.c.C"),
            ("lifecycle", "t.d.D"),
        ])
    );

    // Every lifecycle event read: every lifecycle covered.
    let pack = with(
        model(),
        vec![
            row("k1", json!(["t.a.Made", "t.b.Changed"])),
            row("k2", json!(["t.c.Swept"])),
            row("k3", json!(["t.d.Gone", "t.d.Kept"])),
        ],
    );
    assert_eq!(value_of(&measure(LIFECYCLES, &pack)), 3.0 / 4.0);
}

/// D405: a lifecycle of one state and no transition (`transitions` empty or absent, as the
/// compiled blocks write it) is no lifecycle to cover: out of the share on both sides, and
/// named nowhere behind it. One state with a transition stays a lifecycle.
#[test]
fn coverage_lifecycles_leaves_out_a_lifecycle_of_one_state_and_no_transition() {
    let one = json!({"states": ["On"], "initial": "On", "terminal": ["On"]});
    let one_empty = json!({"states": ["On"], "initial": "On", "terminal": [], "transitions": []});
    let looped = json!({"states": ["On"], "initial": "On", "terminal": [],
        "transitions": [{"name": "again", "from": ["On"], "to": "On"}]});
    let mut m = model();
    for (entity, lifecycle, event) in [
        ("t.f.F", &one, "t.f.Made"),
        ("t.g.G", &one_empty, "t.g.Made"),
        ("t.h.H", &one, "t.h.Made"),
        ("t.i.I", &looped, "t.i.Made"),
    ] {
        m["entities"][entity] = json!({"name": entity, "lifecycle": lifecycle});
        m["events"][event] = json!({});
        m["commands"][format!("{entity}.Make")] = json!({"outcomes": [
            {"name": "made", "subject": {"entity": entity, "effect": "creates"}, "emits": [event]}
        ]});
    }
    // t.f.F and t.g.G are read and left out; t.h.H is unread and left out; t.i.I counts.
    let pack = with(
        m,
        vec![row("k", json!(["t.a.Made", "t.f.Made", "t.g.Made"]))],
    );
    let outcome = measure(LIFECYCLES, &pack);
    assert_eq!(value_of(&outcome), 1.0 / 5.0, "{outcome:?}");
    assert_eq!(
        behind_of(&outcome),
        pairs(&[
            ("lifecycle", "t.b.B"),
            ("lifecycle", "t.c.C"),
            ("lifecycle", "t.d.D"),
            ("lifecycle", "t.i.I"),
        ])
    );

    // Only lifecycles of one state and no transition: no lifecycle to cover, a gap.
    let mut m = model();
    m["entities"] = json!({
        "t.f.F": {"name": "t.f.F", "lifecycle": one},
        "t.g.G": {"name": "t.g.G", "lifecycle": one_empty},
        "t.e.E": {"name": "t.e.E"}
    });
    let pack = with(m, vec![row("k", json!(["t.a.Made"]))]);
    let (gap, needs) = gap_of(&measure(LIFECYCLES, &pack));
    assert!(gap.contains("lifecycle"), "{gap}");
    assert_eq!(needs.as_deref(), Some("L0"));
}

#[test]
fn coverage_lifecycles_with_no_lifecycle_in_the_compiled_blocks_is_a_gap() {
    let mut empty = model();
    empty["entities"] = json!({"t.e.E": {"name": "t.e.E"}});
    let pack = with(empty, vec![row("k", json!(["t.e.Made"]))]);
    let (gap, needs) = gap_of(&measure(LIFECYCLES, &pack));
    assert!(gap.contains("lifecycle"), "{gap}");
    assert_eq!(needs.as_deref(), Some("L0"));
}

// --- what a pack cannot supply ---

#[test]
fn a_catalogue_with_no_reads_column_on_any_row_is_a_gap_naming_the_column_for_both() {
    let pack = with(
        model(),
        vec![json!({"id": "k1", "block": "b"}), json!({"id": "k2"})],
    );
    for id in [GROUNDING, LIFECYCLES] {
        let (gap, needs) = gap_of(&measure(id, &pack));
        assert!(gap.contains("`reads`"), "{id}: {gap}");
        assert_eq!(needs.as_deref(), Some("L1"), "{id}");
    }
}

/// D404: a `reads` that is null, empty, of blank names only, or neither a list nor a name
/// counts as no `reads`; a catalogue where no row has one is the gap naming the column for
/// both, never a value.
#[test]
fn a_catalogue_whose_every_reads_is_null_or_empty_is_a_gap_naming_the_column_for_both() {
    for reads in [
        Value::Null,
        json!([]),
        json!([" ", ""]),
        json!(""),
        json!(3),
        json!({"name": "t.a.Made"}),
        json!([null, 3]),
    ] {
        let pack = with(model(), vec![row("k1", reads.clone()), json!({"id": "k2"})]);
        for id in [GROUNDING, LIFECYCLES] {
            let (gap, needs) = gap_of(&measure(id, &pack));
            assert!(gap.contains("`reads`"), "{id}, reads {reads}: {gap}");
            assert_eq!(needs.as_deref(), Some("L1"), "{id}, reads {reads}");
        }
    }
}

#[test]
fn a_pack_without_a_kpis_section_is_a_gap_naming_it_for_both() {
    let mut pack = with(model(), Vec::new());
    pack.manifest.kpis = None;
    for id in [GROUNDING, LIFECYCLES] {
        let (gap, needs) = gap_of(&measure(id, &pack));
        assert!(gap.contains("kpis"), "{id}: {gap}");
        assert_eq!(needs.as_deref(), Some("L1"), "{id}");
    }
}

/// A name behind a value is never blank: a KPI without an id is named `#<index>`, and a blank
/// event in `reads` names no event.
#[test]
fn a_blank_kpi_id_is_named_by_its_place_and_a_blank_event_is_no_event() {
    let pack = with(
        model(),
        vec![
            json!({"id": " ", "reads": ["t.x.Unknown"]}),
            json!({"reads": ["t.a.Made", " ", ""]}),
            json!({"id": "k", "reads": [" "]}),
        ],
    );
    let outcome = measure(GROUNDING, &pack);
    assert_eq!(value_of(&outcome), 1.0 / 2.0, "{outcome:?}");
    assert_eq!(
        behind_of(&outcome),
        pairs(&[("kpi", "#0"), ("event", "t.x.Unknown")])
    );
    let value = serde_json::to_value(kpi_report(&pack)).unwrap();
    assert_eq!(report::validate(&value), Ok(()));
}

// --- the fixture packs ---

/// The events the catalogue of a loaded pack reads, as written.
fn read_events(pack: &Pack) -> BTreeSet<String> {
    pack.kpis
        .iter()
        .flat_map(|row| match row.get("reads") {
            Some(Value::Array(list)) => list
                .iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect(),
            Some(Value::String(one)) => vec![one.clone()],
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn on_the_fixture_packs_both_are_values_and_an_undeclared_event_is_named_behind_grounding() {
    let mut undeclared = 0;
    for (name, dir) in packs() {
        let pack = pack_of(&dir);
        let declared: BTreeSet<&str> = pack.model["events"]
            .as_object()
            .expect("the compiled model lists its events")
            .keys()
            .map(String::as_str)
            .collect();
        let read = read_events(&pack);
        assert!(
            read.iter().any(|e| declared.contains(e.as_str())),
            "{name}: the fixture catalogue reads an event its blocks declare"
        );
        let outcome = measure(GROUNDING, &pack);
        let value = value_of(&outcome);
        let events: Vec<String> = behind_of(&outcome)
            .into_iter()
            .filter(|(kind, _)| kind == "event")
            .map(|(_, e)| e)
            .collect();
        for event in &events {
            assert!(read.contains(event), "{name}: {event} is read by a KPI");
            assert!(
                !declared.contains(event.as_str()),
                "{name}: {event} is declared"
            );
        }
        assert_eq!(events.is_empty(), value == 1.0, "{name}: {outcome:?}");
        undeclared += events.len();
        assert!(value_of(&measure(LIFECYCLES, &pack)) > 0.0, "{name}");
    }
    assert!(
        undeclared > 0,
        "a fixture catalogue reads an event no block declares"
    );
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

/// The measurement of one measure on every fixture pack, in the report of the KPI question,
/// against its golden.
fn golden_of(id: &str) {
    for (name, dir) in packs() {
        let report = kpi_report(&pack_of(&dir));
        let measurement = report
            .measurements
            .iter()
            .find(|m| m.measure == id)
            .unwrap_or_else(|| panic!("{name}: the report holds {id}"));
        assert!(
            matches!(measurement.reading, Reading::Value { .. }),
            "{name}: {id} is a value on a fixture pack: {measurement:?}"
        );
        let text = serde_json::to_string_pretty(measurement).unwrap() + "\n";
        golden(
            &repo().join(format!("fixtures/expected/{name}/quality/{id}.json")),
            &text,
        );
    }
}

#[test]
fn golden_grounding() {
    golden_of(GROUNDING);
}

#[test]
fn golden_coverage_lifecycles() {
    golden_of(LIFECYCLES);
}
