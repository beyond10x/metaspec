//! Cases added by the adversarial pass on `story:kpi-quality-grounding`. No word of a pack is
//! written here: the cases write invented ids, invented events and a compiled model of their
//! own.

use super::super::common::{load_pack, packs};
use metaspec_core::Pack;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Outcome;
use serde_json::{Value, json};
use std::time::Duration;

fn first_pack() -> Pack {
    let (_, dir) = &packs()[0];
    let (loaded, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), loaded.errors))
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let input = Input::new(pack, None, Duration::from_secs(5));
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is in the registry"));
    (module.measure)(id, &input)
}

/// Two lifecycles, each with one event of its own.
fn model() -> Value {
    let lifecycle =
        json!({"initial": "On", "states": ["On", "Off"], "terminal": ["Off"], "transitions": []});
    json!({
        "events": {"t.a.Made": {}, "t.b.Made": {}},
        "entities": {
            "t.a.A": {"name": "t.a.A", "lifecycle": lifecycle},
            "t.b.B": {"name": "t.b.B", "lifecycle": lifecycle}
        },
        "commands": {
            "t.a.MakeA": {"outcomes": [
                {"name": "made", "subject": {"entity": "t.a.A", "effect": "creates"}, "emits": ["t.a.Made"]}
            ]},
            "t.b.MakeB": {"outcomes": [
                {"name": "made", "subject": {"entity": "t.b.B", "effect": "creates"}, "emits": ["t.b.Made"]}
            ]}
        }
    })
}

fn with(rows: Vec<Value>) -> Pack {
    let mut pack = first_pack();
    pack.model = model();
    pack.kpis = rows;
    pack
}

/// D400: "A catalogue with no `reads` on any row ... is a gap of both measures (`needs: L1`)
/// naming the column", and the story's constraint: "never a silent zero". A YAML row written
/// `reads:` with nothing after it is `reads: null`, which orgspec's own `scripts/check-kpis.sh`
/// reads as a missing `reads` (`select(... .reads == null)`: "summary, how or reads missing").
/// A catalogue whose every row is so names no event a KPI reads: both measures must be the gap
/// naming the column. coverage.lifecycles answers the value 0 instead.
#[test]
fn adversary_a_catalogue_whose_every_reads_is_null_is_the_reads_gap_for_both() {
    let pack = with(vec![
        json!({"id": "k1", "reads": null}),
        json!({"id": "k2", "reads": null}),
    ]);
    for id in ["grounding", "coverage.lifecycles"] {
        match measure(id, &pack) {
            Outcome::Gap { gap, needs } => {
                assert!(gap.contains("`reads`"), "{id}: {gap}");
                assert_eq!(needs.as_deref(), Some("L1"), "{id}");
            }
            other => panic!("{id}: a gap naming `reads`, not a value: {other:?}"),
        }
    }
}

/// D402: behind grounding, "the KPIs that read an undeclared event, in the order of the
/// catalogues ..., then each such event once, in the order first read". The unit's own case
/// writes KPIs and events whose order of the catalogue is also their sorted order, so a sort of
/// either list passes it. Here the order first read is the reverse of the sorted order.
#[test]
fn adversary_behind_grounding_keeps_the_order_of_the_catalogue_and_of_first_reading() {
    let pack = with(vec![
        json!({"id": "z_late", "reads": ["t.z.Unknown"]}),
        json!({"id": "m_ok", "reads": ["t.a.Made"]}),
        json!({"id": "a_early", "reads": ["t.y.Unknown", "t.b.Unknown"]}),
    ]);
    let outcome = measure("grounding", &pack);
    let behind: Vec<(String, String)> = match &outcome {
        Outcome::Value { behind, .. } => behind
            .iter()
            .map(|b| (b.kind.clone(), b.name.clone()))
            .collect(),
        other => panic!("a value: {other:?}"),
    };
    let want: Vec<(String, String)> = [
        ("kpi", "z_late"),
        ("kpi", "a_early"),
        ("event", "t.z.Unknown"),
        ("event", "t.y.Unknown"),
        ("event", "t.b.Unknown"),
    ]
    .iter()
    .map(|(k, n)| (k.to_string(), n.to_string()))
    .collect();
    assert_eq!(behind, want, "{outcome:?}");
}
