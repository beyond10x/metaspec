//! The order of candidates (`metaspec_core::search::order`, answer A of
//! `decision-blocker:kpi-order`): dominance over the verdicts of `score::compare`, the whole
//! order `better` (a feasible score beats an infeasible one; infeasible ones by state, gated
//! findings, failed gates), the front of a list and the `front` and `best` of a result.
//!
//! The scores are written by hand: one baseline and variants beside it, with invented KPI ids.
//! The recorded results `fixtures/expected/search/<pack>.json` are read with their front. No word
//! of a pack is written here.

use super::common::{packs, repo, schema_errors};
use metaspec_core::search::order::{self, BASELINE};
use metaspec_core::search::result::{self, Patch, Variant};
use metaspec_core::search::score::{self, Direction, KpiScore, Score};
use metaspec_core::tool::CheckState;
use serde_json::{Number, Value};

/// A KPI value with a direction; `zz_gate` alone is gated.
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

/// A valid score that ran, with `zz_up` (higher is better) and `zz_down` (lower is better), and
/// the gated `zz_gate` (lower is better) at `gate`.
fn ran(up: i64, down: i64, gate: i64) -> Score {
    Score {
        format: score::FORMAT.to_string(),
        pack: String::from("zz_pack"),
        document: String::from("zz_document.yaml"),
        state: CheckState::Ran,
        message: None,
        valid: Some(true),
        gated: Some(0),
        findings: None,
        kpis: Some(vec![
            kpi("zz_down", down, Direction::Lower),
            kpi("zz_gate", gate, Direction::Lower),
            kpi("zz_up", up, Direction::Higher),
        ]),
        figures: None,
        distance: None,
        verdicts: None,
        gate_failed: None,
        feasible: None,
    }
}

/// The baseline of every case: `zz_up` 5, `zz_down` 5, `zz_gate` 0.
fn baseline() -> Score {
    ran(5, 5, 0)
}

/// A score whose check found the document invalid with `gated` gated findings.
fn invalid(gated: usize) -> Score {
    Score {
        valid: Some(false),
        gated: Some(gated),
        ..baseline()
    }
}

/// A score whose check did not answer in time.
fn timed_out() -> Score {
    Score {
        state: CheckState::TimedOut,
        message: Some(String::from("zz timed out")),
        valid: None,
        gated: None,
        kpis: None,
        ..baseline()
    }
}

/// A variant judged as a search judges it: verdicts, `gate_failed` and `feasible` against the
/// baseline.
fn variant(n: usize, base: &Score, s: Score) -> Variant {
    let edits = Patch {
        format: result::PATCH_FORMAT.to_string(),
        edits: Vec::new(),
    };
    let mut v = Variant::new(&format!("v{n}"), edits, base, s);
    score::gate(base, &mut v.score);
    v
}

/// The variants `v1` up of the scores, each judged against `base`.
fn variants(base: &Score, scores: Vec<Score>) -> Vec<Variant> {
    scores
        .into_iter()
        .enumerate()
        .map(|(n, s)| variant(n + 1, base, s))
        .collect()
}

/// The ids of a list.
fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn search_order_front_keeps_the_incomparable_and_drops_the_dominated_and_the_infeasible() {
    let base = baseline();
    let vs = variants(
        &base,
        vec![
            // Better on zz_up, worse on zz_down.
            ran(6, 6, 0),
            // Worse on zz_up, better on zz_down.
            ran(4, 4, 0),
            // Dominated: as good on zz_up as the baseline, worse on zz_down.
            ran(5, 7, 0),
            // Better on both, but worse on the gated KPI: a failed gate, infeasible.
            ran(9, 1, 1),
        ],
    );
    assert_eq!(vs[3].score.gate_failed, Some(ids(&["zz_gate"])));
    assert_eq!(vs[3].score.feasible, Some(false));
    let ranking = order::rank(&base, &vs);
    assert_eq!(
        ranking.front,
        ids(&[BASELINE, "v1", "v2"]),
        "no variant dominates the baseline, the pair is incomparable, v3 is dominated, v4 infeasible"
    );
    assert_eq!(ranking.best, None, "a front of three members has no best");
}

#[test]
fn search_order_a_variant_that_dominates_the_baseline_leaves_it_out_and_is_best() {
    let base = baseline();
    let vs = variants(&base, vec![ran(4, 6, 0), ran(6, 4, 0)]);
    assert!(order::dominates(&vs[1].score, &base));
    assert!(!order::dominates(&base, &vs[1].score));
    let ranking = order::rank(&base, &vs);
    assert_eq!(ranking.front, ids(&["v2"]));
    assert_eq!(ranking.best, Some(String::from("v2")));
}

#[test]
fn search_order_a_lone_feasible_variant_beside_an_infeasible_baseline_is_best() {
    let base = invalid(1);
    assert!(!score::feasible(&base), "an invalid baseline is infeasible");
    let vs = variants(&base, vec![ran(5, 5, 0), timed_out()]);
    assert_eq!(vs[0].score.feasible, Some(true));
    assert!(
        !order::dominates(&vs[0].score, &base),
        "equal values: no dominance"
    );
    let ranking = order::rank(&base, &vs);
    assert_eq!(
        ranking.front,
        ids(&["v1"]),
        "an infeasible baseline is in no front"
    );
    assert_eq!(ranking.best, Some(String::from("v1")));
}

#[test]
fn search_order_no_best_for_a_front_of_two_variants_or_of_the_baseline_alone() {
    let base = baseline();
    // Each dominates the baseline; they are incomparable with each other.
    let vs = variants(&base, vec![ran(7, 5, 0), ran(5, 3, 0)]);
    let ranking = order::rank(&base, &vs);
    assert_eq!(ranking.front, ids(&["v1", "v2"]));
    assert_eq!(ranking.best, None);

    let vs = variants(&base, vec![ran(4, 6, 0), ran(5, 6, 0)]);
    let ranking = order::rank(&base, &vs);
    assert_eq!(ranking.front, ids(&[BASELINE]));
    assert_eq!(ranking.best, None);
}

#[test]
fn search_order_equal_values_are_both_in_the_front() {
    let base = baseline();
    let vs = variants(&base, vec![ran(6, 6, 0), ran(6, 6, 0)]);
    let ranking = order::rank(&base, &vs);
    assert_eq!(ranking.front, ids(&[BASELINE, "v1", "v2"]));
    assert_eq!(ranking.best, None);
}

#[test]
fn search_order_front_of_a_list_without_a_baseline() {
    let base = baseline();
    let vs = variants(
        &base,
        vec![ran(5, 7, 0), ran(6, 6, 0), ran(9, 1, 1), ran(4, 4, 0)],
    );
    let scores: Vec<&Score> = vs.iter().map(|v| &v.score).collect();
    assert_eq!(
        order::front(&scores),
        vec![1, 3],
        "the first is dominated by the second, the third is infeasible"
    );
    assert_eq!(order::front(&[]), Vec::<usize>::new());
}

#[test]
fn search_order_better_puts_a_feasible_score_above_an_infeasible_one() {
    let base = baseline();
    let feasible = variant(1, &base, ran(4, 6, 0)).score;
    let failed_gate = variant(2, &base, ran(9, 1, 1)).score;
    assert!(score::feasible(&feasible) && !score::feasible(&failed_gate));
    assert!(order::better(&feasible, &failed_gate));
    assert!(!order::better(&failed_gate, &feasible));
    assert!(order::better(&feasible, &invalid(0)));
    assert!(order::better(&feasible, &timed_out()));
}

#[test]
fn search_order_better_among_infeasible_scores_ran_then_gated_then_failed_gates() {
    let base = baseline();
    let with = |gated: usize, gate: i64| {
        let mut s = invalid(gated);
        s.kpis = ran(5, 5, gate).kpis;
        score::gate(&base, &mut s);
        s
    };
    // Ran beats did not run, whatever it found.
    assert!(order::better(&with(3, 1), &timed_out()));
    assert!(!order::better(&timed_out(), &with(3, 1)));
    // Fewer gated findings beat more, before the failed gates.
    assert!(order::better(&with(1, 1), &with(2, 0)));
    assert!(!order::better(&with(2, 0), &with(1, 1)));
    // With as many gated findings, fewer failed gates beat more.
    assert_eq!(with(1, 1).gate_failed, Some(ids(&["zz_gate"])));
    assert!(order::better(&with(1, 0), &with(1, 1)));
    assert!(!order::better(&with(1, 1), &with(1, 0)));
    // Anything else is no order.
    assert!(!order::better(&with(1, 1), &with(1, 1)));
    assert!(!order::better(&timed_out(), &timed_out()));
}

#[test]
fn search_order_two_feasible_incomparable_scores_have_no_order() {
    let base = baseline();
    let a = variant(1, &base, ran(6, 6, 0)).score;
    let b = variant(2, &base, ran(4, 4, 0)).score;
    assert!(!order::better(&a, &b) && !order::better(&b, &a));
    assert!(!order::dominates(&a, &b) && !order::dominates(&b, &a));
    let c = variant(3, &base, ran(7, 5, 0)).score;
    assert!(order::better(&c, &a) && !order::better(&a, &c));
}

#[test]
fn search_order_a_kpi_without_a_direction_or_that_the_other_lacks_is_left_out() {
    let mut a = ran(6, 5, 0);
    let mut b = ran(5, 5, 0);
    a.kpis
        .as_mut()
        .unwrap()
        .push(kpi("zz_none", 9, Direction::Unordered));
    b.kpis
        .as_mut()
        .unwrap()
        .push(kpi("zz_none", 1, Direction::Unordered));
    a.kpis
        .as_mut()
        .unwrap()
        .push(kpi("zz_only", 9, Direction::Higher));
    assert!(
        order::dominates(&a, &b),
        "better on zz_up; zz_none has no direction and b does not answer zz_only"
    );
    assert!(
        !order::dominates(&b, &a),
        "worse on zz_up, and a missing zz_only is not at least as good"
    );
}

#[test]
fn search_order_the_recorded_results_carry_the_front_the_order_gives() {
    // Checked by hand against the recorded scores. In `<pack>.json` v1 is incomparable with the
    // baseline (or both answer no KPI) and v2 is infeasible; in `gate/<pack>-search.json` v1 is
    // better than the baseline on the one gated KPI and v2 fails its gate.
    let cases: [(&str, &[&str], Option<&str>); 2] = [
        ("{name}.json", &[BASELINE, "v1"], None),
        ("gate/{name}-search.json", &["v1"], Some("v1")),
    ];
    for (name, _) in packs() {
        for (file, front, best) in cases {
            let file = file.replace("{name}", &name);
            let path = repo().join("fixtures/expected/search").join(&file);
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
            let value: Value = serde_json::from_str(&text).expect("a result is JSON");
            let errors = schema_errors("metaspec-result-1.schema.json", &value);
            assert!(errors.is_empty(), "{file}: {errors:?}");
            let found = result::read(&text).unwrap_or_else(|i| panic!("{file}: {i:?}"));
            assert_eq!(found.front, Some(ids(front)), "{file}");
            assert_eq!(found.best.as_deref(), best, "{file}");
            let scores: Vec<&Score> = std::iter::once(&found.baseline.score)
                .chain(found.variants.iter().map(|v| &v.score))
                .collect();
            let members: Vec<String> = order::front(&scores)
                .into_iter()
                .map(|n| match n {
                    0 => BASELINE.to_string(),
                    n => found.variants[n - 1].id.clone(),
                })
                .collect();
            assert_eq!(members, ids(front), "{file}: order::front agrees");
        }
    }
}

#[test]
fn search_order_a_result_whose_front_or_best_differs_from_the_order_is_refused() {
    let (name, _) = packs().into_iter().next().unwrap();
    let path = repo().join(format!("fixtures/expected/search/{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap();
    let mut value: Value = serde_json::from_str(&text).unwrap();
    assert!(result::validate(&value).is_ok(), "{name}: as recorded");

    let mut wrong_front = value.clone();
    wrong_front["front"] = serde_json::json!([]);
    let issues = result::validate(&wrong_front).expect_err("a wrong front is refused");
    assert_eq!(issues[0].subject, "/front", "{issues:?}");

    let first = value["variants"][0]["id"].clone();
    value["best"] = first;
    let issues = result::validate(&value).expect_err("a best the order does not give is refused");
    assert_eq!(issues[0].subject, "/best", "{issues:?}");

    let mut unknown = serde_json::from_str::<Value>(&text).unwrap();
    unknown["front"] = serde_json::json!(["v99"]);
    let issues = result::validate(&unknown).expect_err("a front of no variant is refused");
    assert_eq!(issues[0].subject, "/front", "{issues:?}");
}

#[test]
fn search_order_the_result_schema_admits_front_best_strategy_and_beam_width() {
    let (name, _) = packs().into_iter().next().unwrap();
    let path = repo().join(format!("fixtures/expected/search/{name}.json"));
    let mut value: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    value["strategy"] = Value::from("beam");
    value["beam_width"] = Value::from(2);
    let errors = schema_errors("metaspec-result-1.schema.json", &value);
    assert!(errors.is_empty(), "{errors:?}");
    for (member, bad) in [
        ("strategy", Value::from("zz_other")),
        ("beam_width", Value::from(0)),
        ("best", Value::from(BASELINE)),
        ("front", serde_json::json!(["zz"])),
        ("front", serde_json::json!(["v1", "v1"])),
    ] {
        let mut wrong = value.clone();
        wrong[member] = bad.clone();
        let errors = schema_errors("metaspec-result-1.schema.json", &wrong);
        assert!(!errors.is_empty(), "{member} = {bad} is refused");
    }
}

#[test]
fn search_order_the_hand_written_results_of_the_result_page_are_read() {
    // `fixtures/expected/search/best/`, the test data of the page's front and best variant: a
    // beam whose front is one variant that is best, beside one that is not feasible; and a front
    // of the baseline and one variant incomparable with it, no best. `result::read` recomputes
    // the verdicts, the gate test, the front and the best, so each file agrees with the order.
    let cases: [(&str, &[&str], Option<&str>); 2] = [
        (
            "fixtures/expected/search/best/beam-best.json",
            &["v1"],
            Some("v1"),
        ),
        (
            "fixtures/expected/search/best/baseline-front.json",
            &[BASELINE, "v1"],
            None,
        ),
    ];
    for (file, front, best) in cases {
        let path = repo().join(file);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
        let found = result::read(&text).unwrap_or_else(|i| panic!("{file}: {i:?}"));
        assert_eq!(found.front, Some(ids(front)), "{file}");
        assert_eq!(found.best.as_deref(), best, "{file}");
    }
}
