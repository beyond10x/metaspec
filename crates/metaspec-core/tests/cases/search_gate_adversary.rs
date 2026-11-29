//! Adversarial cases of the gate test (`search::score::gate_failed`, `feasible`) as a recorded
//! result carries it: `search::result::read` (what `metaspec docs build --result` reads, and a
//! page then shows without computing anything) recomputes the verdicts of every variant against
//! the baseline, and the same reader is asked here to refuse a recorded `gate_failed` or
//! `feasible` that the scores in the same result contradict. The results are the recorded ones of
//! `fixtures/expected/search/` with one member changed. No word of a pack is written here.

use super::common::{packs, repo, schema_errors};
use metaspec_core::search::result;
use serde_json::{Value, json};

/// A recorded result of `fixtures/expected/search/`, as JSON; read as it is, it is accepted.
fn recorded(path: &str) -> Value {
    let text = std::fs::read_to_string(repo().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(
        result::read(&text).is_ok(),
        "{path}: the recorded result reads"
    );
    serde_json::from_str(&text).expect("a result is JSON")
}

/// Whether `result::read` refuses the result.
fn refused(value: &Value) -> bool {
    let text = serde_json::to_string_pretty(value).expect("JSON");
    result::read(&text).is_err()
}

#[test]
fn search_gate_adv_read_refuses_feasible_true_on_a_variant_worse_on_a_gated_kpi() {
    let mut changed = 0;
    for (name, _) in packs() {
        let path = format!("fixtures/expected/search/gate/{name}-search.json");
        let mut value = recorded(&path);
        let variants = value["variants"].as_array_mut().unwrap();
        for v in variants.iter_mut() {
            let score = v["score"].as_object_mut().unwrap();
            if score.remove("gate_failed").is_some() {
                score.insert(String::from("feasible"), json!(true));
                changed += 1;
            }
        }
        assert!(
            refused(&value),
            "{path}: a variant whose verdict on a gated KPI is worse than the baseline's, \
             recorded with no gate_failed and feasible true, is read as it is: {}",
            value["variants"]
        );
    }
    assert!(changed > 0, "a recorded variant fails a gate");
}

#[test]
fn search_gate_adv_read_refuses_feasible_true_on_an_invalid_variant() {
    let mut changed = 0;
    for (name, _) in packs() {
        let path = format!("fixtures/expected/search/{name}.json");
        let mut value = recorded(&path);
        let mut here = 0;
        for v in value["variants"].as_array_mut().unwrap().iter_mut() {
            let score = v["score"].as_object_mut().unwrap();
            if score.get("state") == Some(&json!("ran"))
                && score.get("valid") == Some(&json!(false))
            {
                score.remove("gate_failed");
                score.insert(String::from("feasible"), json!(true));
                here += 1;
            }
        }
        if here == 0 {
            continue;
        }
        changed += here;
        assert!(
            refused(&value),
            "{path}: a variant whose check found it not valid, recorded with feasible true, is \
             read as it is"
        );
    }
    assert!(changed > 0, "a recorded variant is not valid");
}

#[test]
fn search_gate_adv_read_refuses_gate_failed_on_a_variant_better_on_every_kpi() {
    for (name, _) in packs() {
        let path = format!("fixtures/expected/search/gate/{name}-search.json");
        let mut value = recorded(&path);
        let v1 = value["variants"][0]["score"].as_object_mut().unwrap();
        assert!(v1.get("gate_failed").is_none(), "{path}: v1 fails no gate");
        let ids: Vec<Value> = v1["kpis"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k["id"].clone())
            .collect();
        assert!(!ids.is_empty(), "{path}: v1 has a KPI");
        v1.insert(String::from("gate_failed"), Value::Array(ids));
        v1.insert(String::from("feasible"), json!(false));
        assert!(
            refused(&value),
            "{path}: a variant better than the baseline on its gated KPI, recorded as failing \
             that gate and not feasible, is read as it is"
        );
    }
}

#[test]
fn search_gate_adv_read_refuses_a_baseline_with_gate_failed_or_feasible() {
    for (name, _) in packs() {
        let path = format!("fixtures/expected/search/gate/{name}-search.json");
        let base = recorded(&path);
        let id = base["baseline"]["score"]["kpis"][0]["id"].clone();
        let mut with_feasible = base.clone();
        with_feasible["baseline"]["score"]["feasible"] = json!(true);
        let mut with_failed = base.clone();
        with_failed["baseline"]["score"]["gate_failed"] = json!([id]);
        with_failed["baseline"]["score"]["feasible"] = json!(false);
        assert!(
            refused(&with_feasible),
            "{path}: the baseline's score has no feasible (story, schema), yet one is read"
        );
        assert!(
            refused(&with_failed),
            "{path}: the baseline's score has no gate_failed (story, schema), yet one is read"
        );
    }
}

/// A score of the test's own whose check ran and answered one gated KPI.
fn zz_score(valid: bool) -> Value {
    json!({
        "format": "metaspec-score/1",
        "pack": "zz_pack",
        "document": "zz_doc.yaml",
        "state": "ran",
        "valid": valid,
        "gated": 0,
        "findings": { "format": "metaspec-findings/1", "valid": valid, "findings": [] },
        "kpis": [ { "id": "zz_g", "value": 1, "direction": "lower", "gate": true } ],
        "verdicts": { "zz_g": "worse" }
    })
}

#[test]
fn search_gate_adv_score_schema_refuses_feasible_true_with_gate_failed_or_not_valid() {
    let mut failed = zz_score(true);
    failed["gate_failed"] = json!(["zz_g"]);
    failed["feasible"] = json!(true);
    let mut invalid = zz_score(false);
    invalid["feasible"] = json!(true);
    let mut sound = zz_score(true);
    sound["gate_failed"] = json!(["zz_g"]);
    sound["feasible"] = json!(false);
    assert!(
        schema_errors("metaspec-score-1.schema.json", &sound).is_empty(),
        "the consistent score is valid"
    );
    assert!(
        !schema_errors("metaspec-score-1.schema.json", &failed).is_empty(),
        "feasible true beside a gate_failed is valid against metaspec-score/1"
    );
    assert!(
        !schema_errors("metaspec-score-1.schema.json", &invalid).is_empty(),
        "feasible true beside valid false is valid against metaspec-score/1"
    );
}
