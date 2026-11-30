//! Adversary cases on `story:finding-outcome` (D610 to D619).
//!
//! D611: the value at an outcome's `at` is looked up in `map` "as text, or a number or boolean
//! written out". A manifest is YAML, where a key written `3` or `true` is a number or a boolean,
//! not a text. And a finding list that always gates and always has an outcome can never be read
//! (D611: such an entry fails the check), so the manifest says something no answer can satisfy.
//! No word of a pack is written here: rules, members and texts are `zz_`.

use metaspec_core::adapter::{self, Exit, Mapped};
use metaspec_core::manifest::parse;
use metaspec_core::tool::Outcome;
use serde_json::json;

fn manifest_text(check: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ntool:\n  run: [t]\n  verbs:\n    check:\n{}",
        check
            .lines()
            .map(|l| format!("      {l}\n"))
            .collect::<String>()
    )
}

#[test]
fn finding_outcome_adversary_a_map_key_written_as_a_yaml_number_or_boolean_reads_that_value() {
    // An exit-code-like state and a flag, keys written as YAML writes them, unquoted.
    let check = "findings:\n  - at: /items\n    rule: \"{/r}\"\n    gate: false\n    message: m\n    subject: document\n    outcome: { at: /state, map: { 3: unknown, true: excepted } }\n";
    let manifest = parse(&manifest_text(check))
        .unwrap_or_else(|e| panic!("a map keyed by 3 and true is refused: {e:?}"));
    let a = manifest.tool.unwrap().verbs.check.unwrap();
    let answer = json!({"items": [{"r": "zz_a", "state": 3}, {"r": "zz_b", "state": true}]});
    let exit = Exit {
        code: Some(0),
        stdout: answer.to_string().into_bytes(),
        stderr: String::new(),
    };
    let Mapped::Findings(f) = adapter::check(&a, &exit, None) else {
        panic!("no findings")
    };
    let got: Vec<Option<Outcome>> = f.findings.iter().map(|f| f.outcome).collect();
    assert_eq!(got, vec![Some(Outcome::Unknown), Some(Outcome::Excepted)]);
}

#[test]
fn finding_outcome_adversary_a_list_that_always_gates_and_always_has_an_outcome_is_refused() {
    // Every entry of this list is a gated finding with an outcome, which D611 makes an answer the
    // adapter cannot read: no answer with an entry in the list can be read.
    for outcome in ["unknown", "excepted"] {
        let check = format!(
            "findings:\n  - {{ at: /i, rule: r, gate: true, message: m, subject: document, outcome: {outcome} }}\n"
        );
        assert!(
            parse(&manifest_text(&check)).is_err(),
            "gate: true with outcome: {outcome} on one list is accepted"
        );
    }
}
