//! The gate test of a KPI value (`metaspec_core::search::score::gate_failed` and `feasible`): a
//! candidate fails the gate of a gated KPI when its value is worse, in the direction of the KPI,
//! than the baseline's (the original document is the floor), or when the baseline answered the
//! KPI and the candidate does not; a KPI without a direction never fails. A feasible candidate's
//! check ran, found it valid, and it fails no gate.
//!
//! The hand-written scores of `fixtures/expected/search/gate/` are judged against its
//! `baseline.json`. The searches run on the marked document of each fixture pack
//! (`fixtures/expected/space/<pack>.json`), with a copy of the fixture manifest whose check is
//! `sh fixtures/search/stub-check-gate.sh <pack>` read by a neutral adapter, trusted in a state
//! directory of the test's own. No word of a pack is written here.

use super::common::{load_changed, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::CheckAdapter;
use metaspec_core::search::result::{self, SearchResult};
use metaspec_core::search::run::{self, Options};
use metaspec_core::search::score::{self, Direction, Score, Verdict};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// A hand-written score of `fixtures/expected/search/gate/`, valid against `metaspec-score/1`.
fn gate_score(name: &str) -> Score {
    let path = repo().join(format!("fixtures/expected/search/gate/{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    let value: Value = serde_json::from_str(&text).expect("a score is JSON");
    let errors = schema_errors("metaspec-score-1.schema.json", &value);
    assert!(errors.is_empty(), "{name}: {errors:?}");
    serde_json::from_value(value).expect("a score")
}

/// The score with what the search writes beside its verdicts: `gate_failed` and `feasible`.
fn judged(baseline: &Score, mut candidate: Score) -> Score {
    score::gate(baseline, &mut candidate);
    candidate
}

/// The score as JSON, valid against `metaspec-score/1`.
fn written(name: &str, s: &Score) -> Value {
    let value = serde_json::to_value(s).expect("a score is JSON");
    let errors = schema_errors("metaspec-score-1.schema.json", &value);
    assert!(errors.is_empty(), "{name}: {errors:?}: {value}");
    value
}

#[test]
fn search_gate_a_candidate_worse_than_the_baseline_on_a_gated_kpi_or_without_it_fails() {
    let baseline = gate_score("baseline");
    assert!(
        score::gate_failed(&baseline, &baseline).is_empty(),
        "the original is its own floor"
    );
    let cases: [(&str, &[&str], bool); 4] = [
        ("worse", &["g"], false),
        ("missing", &["g"], false),
        ("equal", &[], true),
        ("better", &[], true),
    ];
    for (name, failed, feasible) in cases {
        let candidate = gate_score(name);
        let want: Vec<String> = failed.iter().map(|s| s.to_string()).collect();
        assert_eq!(
            score::gate_failed(&baseline, &candidate),
            want,
            "{name}: gate_failed"
        );
        let s = judged(&baseline, candidate);
        assert_eq!(
            s.gate_failed,
            (!want.is_empty()).then_some(want.clone()),
            "{name}: the score carries gate_failed, omitted when empty"
        );
        assert_eq!(
            s.feasible,
            Some(feasible),
            "{name}: the score carries feasible"
        );
        assert_eq!(score::feasible(&s), feasible, "{name}: feasible");
        let value = written(name, &s);
        assert_eq!(value["feasible"], json!(feasible), "{name}: {value}");
        if want.is_empty() {
            assert!(value.get("gate_failed").is_none(), "{name}: {value}");
        } else {
            assert_eq!(value["gate_failed"], json!(want), "{name}: {value}");
        }
    }
    let better = judged(&baseline, gate_score("better"));
    assert_eq!(
        score::verdicts(&baseline, &better).get("h"),
        Some(&Verdict::Worse),
        "better: a KPI that is not gated is worse and fails no gate"
    );
}

#[test]
fn search_gate_a_kpi_without_a_direction_never_fails_and_a_score_that_did_not_run_is_not_feasible()
{
    let unordered = |mut s: Score| {
        for k in s.kpis.iter_mut().flatten() {
            k.direction = Direction::Unordered;
        }
        s
    };
    let baseline = unordered(gate_score("baseline"));
    for name in ["worse", "missing"] {
        let s = judged(&baseline, unordered(gate_score(name)));
        assert_eq!(
            s.gate_failed, None,
            "{name}: nothing is worse without a direction"
        );
        assert_eq!(s.feasible, Some(true), "{name}");
    }

    let baseline = gate_score("baseline");
    let mut invalid = gate_score("equal");
    invalid.valid = Some(false);
    let s = judged(&baseline, invalid);
    assert_eq!(
        (s.gate_failed.clone(), s.feasible),
        (None, Some(false)),
        "not valid"
    );
    written("not valid", &s);

    let mut timed_out = gate_score("equal");
    timed_out.state = CheckState::TimedOut;
    timed_out.message = Some(String::from("zz_the simulation was killed"));
    timed_out.kpis = None;
    let s = judged(&baseline, timed_out);
    assert_eq!(
        (s.gate_failed.clone(), s.feasible),
        (None, Some(false)),
        "a score that did not run has no gate_failed and is not feasible"
    );
    assert!(!score::feasible(&s));
    written("timed out", &s);
}

/// The marked document of a fixture pack, as `fixtures/expected/space/<name>.json` names it.
fn marked(name: &str) -> String {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    let space: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    space["document"].as_str().unwrap().to_string()
}

/// A fixture pack whose check is `sh fixtures/search/stub-check-gate.sh <name>`, read by a
/// neutral adapter: the answer's `valid`, its `kpis` and no finding (its empty `findings` list
/// is ignored, so no `unread_member` finding names it).
fn with_gate_stub(name: &str, dir: &Path) -> Pack {
    let stub = repo().join("fixtures/search/stub-check-gate.sh");
    let check: CheckAdapter = serde_json::from_value(json!({
        "args": [stub.to_string_lossy(), name],
        "error": "/error",
        "valid": { "at": "/valid" },
        "kpis": "/kpis",
        "ignore": ["findings"],
    }))
    .expect("a check adapter");
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    pack.expect("the pack loads")
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-gate-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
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
        "{} differs from the search (METASPEC_BLESS=1 rewrites it):\n{text}",
        path.display()
    );
}

/// A result and each of its scores are valid against their schemas.
fn valid_against_schemas(at: &str, value: &Value) {
    let errors = schema_errors("metaspec-result-1.schema.json", value);
    assert!(errors.is_empty(), "{at}: {errors:?}");
    let scores = std::iter::once(&value["baseline"]["score"]).chain(
        value["variants"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| &v["score"]),
    );
    for s in scores {
        let errors = schema_errors("metaspec-score-1.schema.json", s);
        assert!(errors.is_empty(), "{at}: {errors:?}");
    }
}

/// The one KPI value of a score.
fn one_value(at: &str, s: &Score) -> (String, Value) {
    let kpis = s.kpis.as_ref().unwrap_or_else(|| panic!("{at}: kpis"));
    assert_eq!(kpis.len(), 1, "{at}: one KPI: {kpis:?}");
    (kpis[0].id.clone(), Value::Number(kpis[0].value.clone()))
}

#[test]
fn search_gate_a_search_writes_gate_failed_and_feasible_on_each_variant() {
    for (name, dir) in packs() {
        let document = marked(&name);
        let pack = with_gate_stub(&name, &dir);
        let state = trusted(&pack, &name);
        let options = Options {
            seed: 7,
            ..Options::default()
        };
        let search = || -> (SearchResult, String) {
            let found = run::enumerate(&pack, &document, Some(&state), &options)
                .unwrap_or_else(|why| panic!("{name}: the search runs: {why}"));
            let text = result::write(&found).unwrap_or_else(|i| panic!("{name}: {i:?}"));
            (found, text)
        };
        let (found, text) = search();
        let (_, again) = search();
        assert_eq!(text, again, "{name}: the same bytes on a second run");
        valid_against_schemas(&name, &serde_json::from_str(&text).unwrap());

        let baseline = &found.baseline.score;
        let (kpi, value) = one_value(&name, baseline);
        assert_eq!(value, json!(2), "{name}: the original's value");
        let row = &baseline.kpis.as_ref().unwrap()[0];
        assert!(
            row.gate,
            "{name}: the stub answers the gated KPI of the pack"
        );
        assert_eq!(row.direction, Direction::Lower, "{name}");
        assert_eq!(
            (baseline.gate_failed.clone(), baseline.feasible),
            (None, None),
            "{name}: the baseline's score has neither"
        );
        assert_eq!(
            (found.stop.reason.as_str(), found.runs, found.variants.len()),
            ("exhausted", 3, 2),
            "{name}"
        );

        let v1 = &found.variants[0].score;
        assert_eq!(one_value(&name, v1), (kpi.clone(), json!(1)), "{name}: v1");
        assert_eq!(
            v1.verdicts.as_ref().unwrap()[&kpi],
            Verdict::Better,
            "{name}"
        );
        assert_eq!(
            (v1.gate_failed.clone(), v1.feasible),
            (None, Some(true)),
            "{name}: v1"
        );

        let v2 = &found.variants[1].score;
        assert_eq!(one_value(&name, v2), (kpi.clone(), json!(3)), "{name}: v2");
        assert_eq!(
            v2.verdicts.as_ref().unwrap()[&kpi],
            Verdict::Worse,
            "{name}"
        );
        assert_eq!(
            (v2.gate_failed.clone(), v2.feasible),
            (Some(vec![kpi.clone()]), Some(false)),
            "{name}: v2"
        );

        golden(
            &repo().join(format!("fixtures/expected/search/gate/{name}-search.json")),
            &text,
        );
    }
}

#[test]
fn search_gate_the_recorded_results_carry_feasible_and_gate_failed_and_validate() {
    let (mut failed, mut infeasible) = (0, 0);
    for (name, _) in packs() {
        let path = repo().join(format!("fixtures/expected/search/{name}.json"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        valid_against_schemas(&name, &serde_json::from_str(&text).unwrap());
        let found = result::read(&text).unwrap_or_else(|i| panic!("{name}: {i:?}"));
        let baseline = &found.baseline.score;
        assert_eq!(
            (baseline.gate_failed.clone(), baseline.feasible),
            (None, None)
        );
        for v in &found.variants {
            let at = format!("{name} {}", v.id);
            let feasible = v.score.feasible.unwrap_or_else(|| panic!("{at}: feasible"));
            assert_eq!(feasible, score::feasible(&v.score), "{at}");
            let want = if v.score.state == CheckState::Ran {
                score::gate_failed(baseline, &v.score)
            } else {
                Vec::new()
            };
            assert_eq!(
                v.score.gate_failed.clone().unwrap_or_default(),
                want,
                "{at}: gate_failed on every variant that fails a gate"
            );
            failed += usize::from(!want.is_empty());
            infeasible += usize::from(!feasible);
        }
    }
    assert!(failed > 0, "a recorded variant fails a gate");
    assert!(infeasible > 0, "a recorded variant is not feasible");
}
