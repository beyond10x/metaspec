//! Adversarial cases of the rule that ties `beam_width` to `strategy` `beam` in
//! `metaspec-result/1`: every shape that might pass the schema's `if`/`then`/`else` (a null or
//! non-string `strategy`, a `beam_width` of 0, null, a string or written with a fraction) is
//! refused with an issue at `/beam_width`, and `write` refuses either pairing built in Rust. The
//! cases read `fixtures/result/valid-search.json` only. No tool starts.

use super::common::{repo, schema_errors};
use metaspec_core::search::result::{self, SearchResult, Strategy};
use serde_json::Value;
use std::collections::BTreeSet;

fn valid() -> String {
    std::fs::read_to_string(repo().join("fixtures/result/valid-search.json")).unwrap()
}

/// The recorded search with each `(member, raw JSON)` added; the raw JSON is spliced into the
/// text, so a number keeps the way it is written (`2.0` stays a float).
fn spliced(members: &[(&str, &str)]) -> Value {
    let text = valid();
    let at = text.find('{').unwrap() + 1;
    let added: String = members
        .iter()
        .map(|(k, v)| format!("\"{k}\": {v}, "))
        .collect();
    let text = format!("{}{}{}", &text[..at], added, &text[at..]);
    serde_json::from_str(&text).unwrap()
}

fn subjects(issues: &[metaspec_core::Issue]) -> BTreeSet<&str> {
    issues.iter().map(|i| i.subject.as_str()).collect()
}

/// The members added to the recorded search, and the subjects of the issues expected.
type Case<'a> = (&'a [(&'a str, &'a str)], &'a [&'a str]);

#[test]
fn search_result_beam_width_every_bypass_of_the_pairing_is_refused_at_beam_width() {
    let cases: &[Case] = &[
        (
            &[("strategy", "null"), ("beam_width", "2")],
            &["/strategy", "/beam_width"],
        ),
        (
            &[("strategy", "7"), ("beam_width", "2")],
            &["/strategy", "/beam_width"],
        ),
        (
            &[("strategy", "\"Beam\""), ("beam_width", "2")],
            &["/strategy", "/beam_width"],
        ),
        (
            &[("strategy", "\"beam\""), ("beam_width", "0")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"beam\""), ("beam_width", "null")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"beam\""), ("beam_width", "\"2\"")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"beam\""), ("beam_width", "2.0")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"beam\""), ("beam_width", "2.5")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"beam\""), ("beam_width", "1e0")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"hill_climb\""), ("beam_width", "2.0")],
            &["/beam_width"],
        ),
        (
            &[("strategy", "\"enumerate\""), ("beam_width", "null")],
            &["/beam_width"],
        ),
        (&[("beam_width", "null")], &["/beam_width"]),
        (&[("beam_width", "0")], &["/beam_width"]),
    ];
    for (members, expected) in cases {
        let value = spliced(members);
        let issues = result::validate(&value).expect_err(&format!("{members:?}"));
        let expected: BTreeSet<&str> = expected.iter().copied().collect();
        assert_eq!(subjects(&issues), expected, "{members:?}: {issues:#?}");
        for i in &issues {
            assert_eq!(i.code, "result_invalid", "{members:?}: {i:?}");
            assert!(
                i.message.starts_with(&format!("at {}: ", i.subject)),
                "{members:?}: {}",
                i.message
            );
        }
        let raw = serde_json::to_string(&value).unwrap();
        assert!(result::read(&raw).is_err(), "{members:?} is read");
    }
}

#[test]
fn search_result_beam_width_the_test_schema_reader_agrees_with_validate() {
    // The schema as read by the tests' own reader refuses the same pairings, so a consumer that
    // checks the schema alone (the acceptance script's ajv) refuses them too.
    for members in [
        &[("strategy", "\"beam\"")][..],
        &[("strategy", "\"hill_climb\""), ("beam_width", "2")][..],
        &[("strategy", "\"enumerate\""), ("beam_width", "2")][..],
        &[("beam_width", "2")][..],
    ] {
        let errors = schema_errors("metaspec-result-1.schema.json", &spliced(members));
        assert!(!errors.is_empty(), "{members:?} passes the schema");
    }
    for members in [
        &[("strategy", "\"beam\""), ("beam_width", "1")][..],
        &[("strategy", "\"hill_climb\"")][..],
        &[("strategy", "\"enumerate\"")][..],
        &[][..],
    ] {
        let errors = schema_errors("metaspec-result-1.schema.json", &spliced(members));
        assert_eq!(errors, Vec::<String>::new(), "{members:?}");
    }
}

#[test]
fn search_result_beam_width_write_refuses_either_pairing_built_in_rust() {
    let read: SearchResult = result::read(&valid()).unwrap();
    for (strategy, width, ok) in [
        (Some(Strategy::Beam), None, false),
        (Some(Strategy::HillClimb), Some(2), false),
        (Some(Strategy::Enumerate), Some(2), false),
        (None, Some(2), false),
        (Some(Strategy::Beam), Some(u64::MAX), true),
        (Some(Strategy::HillClimb), None, true),
        (Some(Strategy::Enumerate), None, true),
        (None, None, true),
    ] {
        let mut r = read.clone();
        r.strategy = strategy;
        r.beam_width = width;
        let written = result::write(&r);
        if ok {
            let text = written.unwrap_or_else(|i| panic!("{strategy:?} {width:?}: {i:#?}"));
            assert_eq!(result::read(&text).unwrap(), r, "{strategy:?} {width:?}");
        } else {
            let issues = written.expect_err(&format!("{strategy:?} {width:?}"));
            assert_eq!(
                subjects(&issues),
                BTreeSet::from(["/beam_width"]),
                "{strategy:?} {width:?}: {issues:#?}"
            );
        }
    }
}
