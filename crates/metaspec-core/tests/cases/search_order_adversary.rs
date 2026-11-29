//! Adversarial cases of the order of candidates (`search::order`, answer A of
//! `decision-blocker:kpi-order`) and of the `front` and `best` a recorded result carries.
//!
//! The answer of the blocker is the contract: "a candidate is better when every KPI with a
//! direction is at least as good and one is better". A KPI with a direction that the dominating
//! candidate does not answer is not shown to be at least as good, the same reasoning the gate test
//! applies to a missing gated value. The scores are written by hand with invented KPI ids; the
//! recorded results of `fixtures/expected/search/` are read by the pack names of the fixture
//! directory. No word of a pack is written here.

use super::common::{packs, repo};
use metaspec_core::search::order::{self, BASELINE};
use metaspec_core::search::result::{self, Patch, SearchResult, Step, Variant};
use metaspec_core::search::score::{self, Direction, KpiScore, Score};
use metaspec_core::tool::CheckState;
use serde_json::{Number, Value, json};

/// A KPI value; `zz_gate` alone is gated.
fn kpi(id: &str, value: i64, direction: Direction) -> KpiScore {
    KpiScore {
        id: id.to_string(),
        value: Number::from(value),
        direction,
        gate: id == "zz_gate",
        source: None,
        per_part: None,
    }
}

/// A valid score that ran, with the KPI values given.
fn ran(kpis: Vec<KpiScore>) -> Score {
    Score {
        format: score::FORMAT.to_string(),
        pack: String::from("zz_pack"),
        document: String::from("zz_document.yaml"),
        state: CheckState::Ran,
        message: None,
        valid: Some(true),
        gated: Some(0),
        findings: None,
        kpis: Some(kpis),
        figures: None,
        distance: None,
        verdicts: None,
        gate_failed: None,
        feasible: None,
    }
}

/// The variants `v1` up of the scores, each judged as a search judges it.
fn variants(base: &Score, scores: Vec<Score>) -> Vec<Variant> {
    scores
        .into_iter()
        .enumerate()
        .map(|(n, s)| {
            let edits = Patch {
                format: result::PATCH_FORMAT.to_string(),
                edits: Vec::new(),
            };
            let mut v = Variant::new(&format!("v{}", n + 1), edits, base, s);
            score::gate(base, &mut v.score);
            v
        })
        .collect()
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

/// The baseline answers `zz_x` and `zz_y`, both higher-is-better and not gated.
fn two_kpi_baseline() -> Score {
    ran(vec![
        kpi("zz_x", 1, Direction::Higher),
        kpi("zz_y", 5, Direction::Higher),
    ])
}

#[test]
fn search_order_adv_a_candidate_missing_a_kpi_with_a_direction_does_not_dominate() {
    let base = two_kpi_baseline();
    // Better on zz_x; zz_y, which the baseline answered with a direction, is not answered.
    let candidate = ran(vec![kpi("zz_x", 2, Direction::Higher)]);
    assert!(
        !order::dominates(&candidate, &base),
        "the blocker's answer: every KPI with a direction at least as good; zz_y is not shown \
         to be at least as good, so the candidate does not dominate the baseline"
    );
}

#[test]
fn search_order_adv_a_variant_missing_a_kpi_is_not_best_and_keeps_the_baseline_in_the_front() {
    let base = two_kpi_baseline();
    let vs = variants(&base, vec![ran(vec![kpi("zz_x", 2, Direction::Higher)])]);
    assert_eq!(vs[0].score.feasible, Some(true), "zz_y is not gated");
    let ranking = order::rank(&base, &vs);
    assert_eq!(
        (ranking.front, ranking.best),
        (ids(&[BASELINE, "v1"]), None),
        "no candidate dominates the baseline under the blocker's answer"
    );
}

#[test]
fn search_order_adv_the_baseline_stays_in_the_front_when_the_lone_member_is_worse_than_it() {
    let base = two_kpi_baseline();
    let vs = variants(
        &base,
        vec![
            // Better on zz_x, zz_y not answered.
            ran(vec![kpi("zz_x", 2, Direction::Higher)]),
            // Better on zz_x, worse than the baseline on zz_y.
            ran(vec![
                kpi("zz_x", 3, Direction::Higher),
                kpi("zz_y", 1, Direction::Higher),
            ]),
        ],
    );
    assert_eq!(
        vs[1].score.verdicts.as_ref().unwrap()["zz_y"],
        score::Verdict::Worse
    );
    let ranking = order::rank(&base, &vs);
    assert!(
        ranking.front.iter().any(|m| m == BASELINE),
        "v2 is worse than the baseline on zz_y and v1 does not answer zz_y: nothing dominates \
         the baseline, yet the front is {:?}",
        ranking.front
    );
}

/// The recorded result of the first fixture pack, read as a value of the result type.
fn shell() -> SearchResult {
    let (name, _) = packs().into_iter().next().unwrap();
    let path = repo().join(format!("fixtures/expected/search/{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    result::read(&text).unwrap_or_else(|i| panic!("{name}: {i:?}"))
}

#[test]
fn search_order_adv_validate_refuses_a_front_holding_a_variant_that_fails_a_gate_it_omits() {
    let mut found = shell();
    let mut base = found.baseline.score.clone();
    base.kpis = Some(vec![
        kpi("zz_gate", 0, Direction::Lower),
        kpi("zz_up", 5, Direction::Higher),
    ]);
    // Worse on the gated zz_gate (fails the gate), better on zz_up: incomparable with the
    // baseline. Neither gate_failed nor feasible is recorded, which the schema allows.
    let mut candidate = base.clone();
    candidate.kpis = Some(vec![
        kpi("zz_gate", 1, Direction::Lower),
        kpi("zz_up", 9, Direction::Higher),
    ]);
    assert_eq!(
        score::gate_failed(&base, &candidate),
        ids(&["zz_gate"]),
        "the candidate fails the gate"
    );
    let edits = found.variants[0].edits.clone();
    let v = Variant::new("v1", edits, &base, candidate);
    assert!(v.score.gate_failed.is_none() && v.score.feasible.is_none());
    found.baseline.score = base;
    found.variants = vec![v];
    found.trace = vec![Step {
        eval: 1,
        variant: String::from("v1"),
    }];
    found.stop.evaluated = 1;
    found.best = None;
    found.front = Some(ids(&[BASELINE, "v1"]));
    let value = serde_json::to_value(&found).expect("JSON");
    assert!(
        result::validate(&value).is_err(),
        "a front that holds a variant failing a gate is a lie the order refuses \
         (an infeasible candidate is in no front)"
    );
}

/// The recorded gate-test result of the first fixture pack (`front [v1]`, `best v1`).
fn gate_recorded() -> Value {
    let (name, _) = packs().into_iter().next().unwrap();
    let path = repo().join(format!("fixtures/expected/search/gate/{name}-search.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    let value: Value = serde_json::from_str(&text).expect("JSON");
    assert!(result::validate(&value).is_ok(), "{name}: as recorded");
    value
}

#[test]
fn search_order_adv_validate_refuses_each_lie_of_front_and_best() {
    let recorded = gate_recorded();
    assert_eq!(recorded["front"], json!(["v1"]));
    assert_eq!(recorded["best"], json!("v1"));
    let lies: Vec<(&str, Value, Value)> = vec![
        ("a missing member", json!([]), json!("v1")),
        ("an extra member", json!(["v1", "v2"]), json!("v1")),
        ("the baseline added", json!([BASELINE, "v1"]), json!("v1")),
        ("a best outside the front", json!(["v1"]), json!("v2")),
        ("an unknown id", json!(["v1", "v9"]), json!("v1")),
    ];
    for (what, front, best) in lies {
        let mut lie = recorded.clone();
        lie["front"] = front;
        lie["best"] = best;
        assert!(result::validate(&lie).is_err(), "{what} is refused");
    }
    let mut no_best = recorded.clone();
    no_best.as_object_mut().unwrap().remove("best");
    assert!(
        result::validate(&no_best).is_err(),
        "a missing best is refused"
    );
    let mut no_front = recorded.clone();
    no_front.as_object_mut().unwrap().remove("front");
    assert!(
        result::validate(&no_front).is_err(),
        "a best without the front is refused"
    );
}
