//! Adversarial cases against `metaspec-result/1`, `metaspec-patch/1` and
//! `metaspec_core::search::result`. Each case starts from the recorded search
//! `fixtures/result/valid-search.json`, changes one thing in memory, and asserts what the story
//! says of it. No tool starts, nothing is written.

use super::common::repo;
use metaspec_core::search::result;
use metaspec_core::search::score::Verdict;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn recorded() -> Value {
    let path = repo().join("fixtures/result/valid-search.json");
    let text = std::fs::read_to_string(&path).expect("the recorded search");
    serde_json::from_str(&text).expect("the recorded search is JSON")
}

fn subjects(issues: &[metaspec_core::Issue]) -> BTreeSet<String> {
    issues.iter().map(|i| i.subject.clone()).collect()
}

/// The JSON Schema `integer` admits a number with a zero fraction (`3.0`, `1e20`, `-0.0`), so
/// `validate` passes it; the typed reader decodes the member as an unsigned integer. The two must
/// agree: either the reader reads what `validate` passed, or the refusal names the member.
#[test]
fn search_result_adv_validate_and_read_agree_on_integral_floats() {
    let members = [
        "/budget",
        "/deadline_seconds",
        "/runs",
        "/seed",
        "/stop/evaluated",
        "/trace/0/eval",
        "/baseline/score/gated",
    ];
    let mut disagreements = Vec::new();
    for member in members {
        for odd in [json!(3.0), json!(1e20), json!(-0.0)] {
            let mut value = recorded();
            *value.pointer_mut(member).unwrap() = odd.clone();
            let validated = result::validate(&value);
            let read = result::read(&serde_json::to_string(&value).unwrap());
            match (&validated, &read) {
                (Ok(()), Err(issues)) => disagreements.push(format!(
                    "{member} = {odd}: validate passes, read refuses with {:?}",
                    subjects(issues)
                )),
                (Err(issues), _) if subjects(issues) != BTreeSet::from([member.to_string()]) => {
                    disagreements.push(format!(
                        "{member} = {odd}: refused with {:?}",
                        subjects(issues)
                    ))
                }
                _ => {}
            }
        }
    }
    let mut value = recorded();
    value["baseline"]["score"]["findings"]["counts"] = json!({ "zz_rule_a": 1.0 });
    if let (Ok(()), Err(issues)) = (
        result::validate(&value),
        result::read(&serde_json::to_string(&value).unwrap()),
    ) {
        disagreements.push(format!(
            "/baseline/score/findings/counts/zz_rule_a = 1.0: validate passes, read refuses with {:?}",
            subjects(&issues)
        ));
    }
    assert_eq!(disagreements, Vec::<String>::new());
}

/// The verdicts are computed once by `search::score::compare`, "one per KPI id of either score"
/// (the score schema's own words); a result whose recorded verdict is not compare's is not one
/// metaspec writes, and neither the reader nor the writer may pass it on to a page that computes
/// nothing.
#[test]
fn search_result_adv_a_verdict_that_disagrees_with_compare_is_refused() {
    let mut wrong_word = recorded();
    wrong_word["variants"][0]["score"]["verdicts"]["zz_cost"] = json!("worse");
    let mut missing_id = recorded();
    missing_id["variants"][0]["score"]["verdicts"] = json!({});
    let mut failures = Vec::new();
    for (case, value) in [("wrong word", &wrong_word), ("no verdicts", &missing_id)] {
        let text = serde_json::to_string(value).unwrap();
        match result::read(&text) {
            Ok(read) => {
                failures.push(format!("{case}: read passes"));
                if result::write(&read).is_ok() {
                    failures.push(format!("{case}: write passes"));
                }
            }
            Err(issues) => {
                if !subjects(&issues)
                    .iter()
                    .all(|s| s.starts_with("/variants/0/score/verdicts"))
                {
                    failures.push(format!("{case}: refused with {:?}", subjects(&issues)));
                }
            }
        }
    }
    let mut built = result::read(&serde_json::to_string(&recorded()).unwrap()).unwrap();
    built.variants[0]
        .score
        .verdicts
        .as_mut()
        .unwrap()
        .insert(String::from("zz_cost"), Verdict::Worse);
    if result::write(&built).is_ok() {
        failures.push(String::from(
            "a built result with a wrong verdict: write passes",
        ));
    }
    assert_eq!(failures, Vec::<String>::new());
}

/// "Variant ids are `v1`, `v2`, ... in evaluation order" and the variants are listed in
/// evaluation order: the n-th variant is `v<n>`. Two variants with one id, or a gap, are not.
#[test]
fn search_result_adv_variant_ids_are_v1_v2_in_order_and_unique() {
    let mut failures = Vec::new();
    for (case, ids) in [
        ("a repeated id", ["v1", "v1", "v3"]),
        ("a gap", ["v1", "v2", "v5"]),
        ("reversed", ["v3", "v2", "v1"]),
    ] {
        let mut value = recorded();
        for (n, id) in ids.iter().enumerate() {
            value["variants"][n]["id"] = json!(id);
            value["trace"][n]["variant"] = json!(id);
        }
        if result::validate(&value).is_ok() {
            failures.push(format!("{case} {ids:?}: validate passes"));
        }
    }
    assert_eq!(failures, Vec::<String>::new());
}

/// A refusal names the member by JSON pointer: a key with `/` or `~` is escaped (RFC 6901),
/// for a member the schema refuses and for an unexpected property alike.
#[test]
fn search_result_adv_a_refused_member_is_named_by_an_escaped_pointer() {
    let mut value = recorded();
    value["variants"][0]["score"]["verdicts"]["zz/a~b"] = json!("zz_word");
    let issues = result::validate(&value).expect_err("a verdict word that is no verdict");
    assert_eq!(
        subjects(&issues),
        BTreeSet::from([String::from("/variants/0/score/verdicts/zz~1a~0b")]),
        "{issues:#?}"
    );
    let mut value = recorded();
    value["zz/x~y"] = json!(1);
    let issues = result::validate(&value).expect_err("an unexpected member");
    assert_eq!(
        subjects(&issues),
        BTreeSet::from([String::from("/zz~1x~0y")]),
        "{issues:#?}"
    );
}

/// An unknown member is refused at every level of a result, named by its own pointer and by
/// nothing else.
#[test]
fn search_result_adv_an_unknown_member_is_refused_at_every_level() {
    let mut places = vec![
        String::new(),
        String::from("/baseline"),
        String::from("/baseline/score"),
        String::from("/baseline/score/findings"),
        String::from("/baseline/score/findings/findings/0"),
        String::from("/baseline/score/kpis/0"),
        String::from("/variants/0"),
        String::from("/variants/0/edits"),
        String::from("/variants/0/score"),
        String::from("/variants/1/score"),
        String::from("/trace/0"),
        String::from("/stop"),
    ];
    for n in 0..10 {
        places.push(format!("/variants/2/edits/edits/{n}"));
    }
    let mut failures = Vec::new();
    for place in places {
        let mut value = recorded();
        value
            .pointer_mut(&place)
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("{place}"))
            .insert(String::from("zz_extra"), json!(1));
        let expected = BTreeSet::from([format!("{place}/zz_extra")]);
        match result::validate(&value) {
            Ok(()) => failures.push(format!("{place}: passes")),
            Err(issues) if subjects(&issues) != expected => {
                failures.push(format!("{place}: refused with {:?}", subjects(&issues)))
            }
            Err(_) => {}
        }
    }
    assert_eq!(failures, Vec::<String>::new());
}

/// Odd numbers survive the reader and the writer: what the writer emits, its reader reads back
/// to the same result, and writing that again gives the same bytes.
#[test]
fn search_result_adv_odd_numbers_round_trip_through_the_writer_and_reader() {
    let odd = [
        json!(1e300),
        json!(-1e300),
        json!(-0.0),
        json!(0.1),
        json!(5e-324),
        json!(u64::MAX),
        json!(i64::MIN),
    ];
    for number in odd {
        let mut value = recorded();
        value["variants"][0]["score"]["kpis"][2]["value"] = number.clone();
        value["variants"][0]["score"]["findings"]["kpis"]["zz_tag"] = number.clone();
        value["variants"][2]["edits"]["edits"][0]["fields"]["size"] = number.clone();
        value["seed"] = json!(u64::MAX);
        value["budget"] = json!(u64::MAX);
        let first = result::read(&serde_json::to_string(&value).unwrap())
            .unwrap_or_else(|e| panic!("{number}: {e:#?}"));
        let written = result::write(&first).unwrap_or_else(|e| panic!("{number}: {e:#?}"));
        let again = result::read(&written).unwrap_or_else(|e| panic!("{number}: {e:#?}"));
        assert_eq!(again, first, "{number}");
        assert_eq!(result::write(&again).unwrap(), written, "{number}");
        let back: Value = serde_json::from_str(&written).unwrap();
        assert_eq!(
            back["variants"][0]["score"]["kpis"][2]["value"].as_f64(),
            number.as_f64(),
            "{number}"
        );
    }
}
