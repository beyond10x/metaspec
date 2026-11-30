//! A finding carries an outcome beyond pass and fail (`story:finding-outcome`, D610 to D619).
//!
//! A tool may answer that a rule could not decide (unknown) or that a break is accepted
//! (excepted). The finding's optional `outcome` holds that: `metaspec-findings/1` takes it beside
//! `not_run`, never with `gate: true`; the check adapter maps it per entry of a finding list, as a
//! constant or read at a pointer in the entry, and on `not_run`, as a constant or read at a
//! pointer in the result. No word of a pack is written here: rules, members and texts are `zz_`.

use super::common::schema_errors;
use metaspec_core::adapter::{self, Exit, Mapped};
use metaspec_core::manifest::{CheckAdapter, parse};
use metaspec_core::tool::{self, Findings, Outcome};
use serde_json::{Value, json};

fn manifest_text(check: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ntool:\n  run: [t]\n  verbs:\n    check:\n{}",
        check
            .lines()
            .map(|l| format!("      {l}\n"))
            .collect::<String>()
    )
}

fn adapter_of(check: &str) -> CheckAdapter {
    parse(&manifest_text(check))
        .unwrap_or_else(|e| panic!("{e:?}"))
        .tool
        .unwrap()
        .verbs
        .check
        .unwrap()
}

fn manifest_value(check: &str) -> Value {
    let yaml: serde_yaml_ng::Value = serde_yaml_ng::from_str(&manifest_text(check)).unwrap();
    serde_json::to_value(yaml).unwrap()
}

fn exit(code: i32, answer: Value) -> Exit {
    Exit {
        code: Some(code),
        stdout: answer.to_string().into_bytes(),
        stderr: String::new(),
    }
}

fn findings(mapped: Mapped) -> Findings {
    match mapped {
        Mapped::Findings(f) => f,
        other => panic!("{other:?}"),
    }
}

fn answer_with(finding: Value) -> Value {
    json!({ "format": "metaspec-findings/1", "valid": true, "findings": [finding] })
}

const BASE: &str =
    "{\"rule\": \"zz_r\", \"gate\": false, \"subject\": \"document\", \"message\": \"m\"}";

fn base() -> Value {
    serde_json::from_str(BASE).unwrap()
}

#[test]
fn finding_outcome_unknown_and_excepted_validate_and_never_with_a_gate() {
    for outcome in ["unknown", "excepted"] {
        let mut f = base();
        f["outcome"] = json!(outcome);
        let value = answer_with(f.clone());
        assert_eq!(
            schema_errors("metaspec-findings-1.schema.json", &value),
            Vec::<String>::new(),
            "{outcome}"
        );
        let read = tool::findings(&value).unwrap_or_else(|e| panic!("{outcome}: {e}"));
        let want = if outcome == "unknown" {
            Outcome::Unknown
        } else {
            Outcome::Excepted
        };
        assert_eq!(read.findings[0].outcome, Some(want));
        assert_eq!(serde_json::to_value(&read).unwrap(), value, "written back");

        // With not_run it is the same.
        f["not_run"] = json!(true);
        assert_eq!(
            schema_errors("metaspec-findings-1.schema.json", &answer_with(f.clone())),
            Vec::<String>::new()
        );

        // An outcome with gate: true is no metaspec-findings/1.
        f["gate"] = json!(true);
        let value = answer_with(f);
        assert!(
            !schema_errors("metaspec-findings-1.schema.json", &value).is_empty(),
            "{outcome} with gate: true"
        );
        assert!(tool::findings(&value).is_err(), "{outcome} with gate: true");
    }
    // A gated finding without an outcome stays valid.
    let mut gated = base();
    gated["gate"] = json!(true);
    assert_eq!(
        schema_errors("metaspec-findings-1.schema.json", &answer_with(gated)),
        Vec::<String>::new()
    );
    for wrong in [
        json!("pass"),
        json!(""),
        json!(null),
        json!(true),
        json!(["unknown"]),
    ] {
        let mut f = base();
        f["outcome"] = wrong.clone();
        assert!(
            tool::findings(&answer_with(f)).is_err(),
            "outcome {wrong} is no outcome"
        );
    }
}

#[test]
fn finding_outcome_absent_writes_no_key() {
    let value = answer_with(base());
    let read = tool::findings(&value).unwrap();
    assert_eq!(read.findings[0].outcome, None);
    let written = serde_json::to_value(&read).unwrap();
    assert!(written["findings"][0].get("outcome").is_none(), "{written}");
    assert_eq!(written, value);
}

const LIST: &str = "valid: { at: /ok }\nfindings:\n  - at: /items\n    rule: \"{/r}\"\n    gate: { at: /hard }\n    message: \"{/m}\"\n    subject: document\n    outcome: { at: /state, map: { zz_open: unknown, zz_waived: excepted, \"3\": unknown, \"true\": excepted } }\n";

#[test]
fn finding_outcome_a_finding_list_reads_the_outcome_of_each_entry() {
    let a = adapter_of(LIST);
    let answer = json!({
        "ok": true,
        "items": [
            {"r": "zz_a", "hard": false, "m": "a", "state": "zz_open"},
            {"r": "zz_b", "hard": false, "m": "b", "state": "zz_waived"},
            {"r": "zz_c", "hard": false, "m": "c", "state": "zz_other"},
            {"r": "zz_d", "hard": true, "m": "d"},
            {"r": "zz_e", "hard": false, "m": "e", "state": 3},
            {"r": "zz_f", "hard": false, "m": "f", "state": true},
            {"r": "zz_g", "hard": false, "m": "g", "state": {"x": 1}}
        ]
    });
    let f = findings(adapter::check(&a, &exit(0, answer), None));
    let got: Vec<(&str, Option<Outcome>)> = f
        .findings
        .iter()
        .map(|f| (f.rule.as_str(), f.outcome))
        .collect();
    assert_eq!(
        got,
        vec![
            ("zz_a", Some(Outcome::Unknown)),
            ("zz_b", Some(Outcome::Excepted)),
            ("zz_c", None),
            ("zz_d", None),
            ("zz_e", Some(Outcome::Unknown)),
            ("zz_f", Some(Outcome::Excepted)),
            ("zz_g", None),
        ],
        "a text, number or boolean the map names; any other value, or none, no outcome"
    );
    assert!(f.findings.iter().all(|f| !f.not_run));
    assert!(f.valid, "the tool's valid");
    let json = serde_json::to_value(&f).unwrap();
    assert_eq!(
        schema_errors("metaspec-findings-1.schema.json", &json),
        Vec::<String>::new()
    );
    assert_eq!(json["findings"][0]["outcome"], json!("unknown"));
    assert!(json["findings"][2].get("outcome").is_none());

    // An entry the map gives an outcome that its gate gates is an answer the adapter cannot read.
    let gated =
        json!({"ok": false, "items": [{"r": "zz_a", "hard": true, "m": "a", "state": "zz_open"}]});
    match adapter::check(&a, &exit(0, gated), None) {
        Mapped::Failed(why) => assert!(why.contains("entry 0"), "{why}"),
        other => panic!("{other:?}"),
    }

    // A constant outcome gives every entry of the list that outcome.
    let constant = adapter_of(
        "findings:\n  - { at: /items, rule: \"{/r}\", gate: false, message: m, subject: document, outcome: excepted }\n",
    );
    let f = findings(adapter::check(
        &constant,
        &exit(0, json!({"items": [{"r": "zz_a"}, {"r": "zz_b"}]})),
        None,
    ));
    assert!(
        f.findings
            .iter()
            .all(|f| f.outcome == Some(Outcome::Excepted))
    );
    assert!(f.valid, "without valid: no finding gates");
}

#[test]
fn finding_outcome_not_run_takes_an_outcome_constant_or_read_from_the_result() {
    let constant = adapter_of("not_run: { at: /skipped, outcome: unknown }\n");
    let f = findings(adapter::check(
        &constant,
        &exit(0, json!({"skipped": ["zz_a", "zz_b"]})),
        None,
    ));
    let got: Vec<(bool, bool, Option<Outcome>)> = f
        .findings
        .iter()
        .map(|f| (f.gate, f.not_run, f.outcome))
        .collect();
    assert_eq!(got, vec![(false, true, Some(Outcome::Unknown)); 2]);
    assert!(f.valid);

    let read = adapter_of(
        "not_run: { at: /skipped, outcome: { at: /zz_verdict, map: { ZZ_UNDECIDED: unknown } } }\n",
    );
    let outcome_of = |answer: Value| -> Vec<Option<Outcome>> {
        findings(adapter::check(&read, &exit(0, answer), None))
            .findings
            .iter()
            .filter(|f| f.not_run)
            .map(|f| f.outcome)
            .collect()
    };
    assert_eq!(
        outcome_of(json!({"zz_verdict": "ZZ_UNDECIDED", "skipped": ["zz_a"]})),
        vec![Some(Outcome::Unknown)]
    );
    assert_eq!(
        outcome_of(json!({"zz_verdict": "ZZ_BROKEN", "skipped": ["zz_a"]})),
        vec![None],
        "a value the map does not name: a rule not run without an outcome"
    );
    assert_eq!(outcome_of(json!({"skipped": ["zz_a"]})), vec![None]);
}

#[test]
fn finding_outcome_the_pointer_of_not_run_outcome_is_read_and_the_entry_pointer_is_not_top_level() {
    let read = adapter_of(
        "not_run: { at: /skipped, outcome: { at: /zz_verdict, map: { ZZ_UNDECIDED: unknown } } }\n",
    );
    let answer = json!({"zz_verdict": "ZZ_UNDECIDED", "skipped": [], "zz_extra": 1});
    assert_eq!(
        adapter::unread_members(&read, &answer),
        vec![String::from("zz_extra")],
        "the member the outcome reads is read"
    );
    let plain = adapter_of("not_run: { at: /skipped }\n");
    assert_eq!(
        adapter::unread_members(&plain, &answer),
        vec![String::from("zz_verdict"), String::from("zz_extra")]
    );
    // A finding list's outcome points into its entry, so it reads no member of the result.
    let list = adapter_of(LIST);
    let answer = json!({"ok": true, "items": [], "state": "zz_open"});
    assert_eq!(
        adapter::unread_members(&list, &answer),
        vec![String::from("state")]
    );
}

#[test]
fn finding_outcome_the_pack_schema_takes_both_forms_and_refuses_others() {
    for check in [
        LIST,
        "findings:\n  - { at: /i, rule: r, gate: false, message: m, subject: document, outcome: unknown }\n",
        "not_run: { at: /s, outcome: excepted }\n",
        "not_run: { at: /s, outcome: { at: /v, map: { X: unknown } } }\n",
    ] {
        assert_eq!(
            schema_errors("metaspec-pack-1.schema.json", &manifest_value(check)),
            Vec::<String>::new(),
            "{check}"
        );
        adapter_of(check);
    }
    for check in [
        "not_run: { at: /s, outcome: pass }\n",
        "not_run: { at: /s, outcome: { at: /v, map: {} } }\n",
        "not_run: { at: /s, outcome: { at: /v } }\n",
        "not_run: { at: /s, outcome: { at: v, map: { X: unknown } } }\n",
        "not_run: { at: /s, outcome: { at: /v, map: { X: pass } } }\n",
        "not_run: { at: /s, outcome: { at: /v, map: { X: unknown }, zz: 1 } }\n",
        "findings:\n  - { at: /i, rule: r, gate: false, message: m, subject: document, outcome: [unknown] }\n",
    ] {
        assert!(
            !schema_errors("metaspec-pack-1.schema.json", &manifest_value(check)).is_empty(),
            "{check}"
        );
        assert!(parse(&manifest_text(check)).is_err(), "{check}");
    }
}

#[test]
fn finding_outcome_the_pack_schema_refuses_a_list_that_always_gates_with_a_constant_outcome() {
    // D637: every entry of such a list fails the check (D611), so the schema says it. A gate read
    // per entry, or an outcome read per entry, may still meet an entry it does not refuse.
    for check in [
        "findings:\n  - { at: /i, rule: r, gate: true, message: m, subject: document, outcome: unknown }\n",
        "findings:\n  - { at: /i, rule: r, gate: true, message: m, subject: document, outcome: excepted }\n",
    ] {
        assert!(
            !schema_errors("metaspec-pack-1.schema.json", &manifest_value(check)).is_empty(),
            "{check}"
        );
    }
    for check in [
        "findings:\n  - { at: /i, rule: r, gate: true, message: m, subject: document, outcome: { at: /s, map: { X: unknown } } }\n",
        "findings:\n  - { at: /i, rule: r, gate: { at: /h }, message: m, subject: document, outcome: unknown }\n",
        "findings:\n  - { at: /i, rule: r, gate: true, message: m, subject: document }\n",
    ] {
        assert_eq!(
            schema_errors("metaspec-pack-1.schema.json", &manifest_value(check)),
            Vec::<String>::new(),
            "{check}"
        );
        adapter_of(check);
    }
}

#[test]
fn finding_outcome_a_manifest_without_it_keeps_its_trust_digest() {
    // The trust digest is over the tool section as written back: an adapter without an outcome
    // writes none, so a manifest trusted before keeps its trust.
    let a = adapter_of(
        "not_run: { at: /s }\nfindings:\n  - { at: /i, rule: r, gate: false, message: m, subject: document }\n",
    );
    let written = serde_json::to_value(&a).unwrap();
    assert!(written["not_run"].get("outcome").is_none(), "{written}");
    assert!(written["findings"][0].get("outcome").is_none(), "{written}");
}
