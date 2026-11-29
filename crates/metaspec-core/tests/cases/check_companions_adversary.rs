//! Adversarial cases of `story:cloudspec-check-companions`: a search over a document whose tool
//! reads a companion file beside it (as `check --batch --binding-beside` reads
//! `<name>.binding.yaml` beside an architecture).
//!
//! The tool is a stub written by the test into its scratch directory: given `<dir>/<name>.yaml`
//! it reads `<dir>/<name>.companion` when that file exists and then refuses the document with the
//! gated rule `companion_rule`; without it, the document is valid and `companion_rule` is named
//! as not run. No word of a pack is written here.

use super::common::{copy_dir, load_changed, packs, scratch};
use metaspec_core::manifest::CheckAdapter;
use metaspec_core::search::run::{Options, enumerate};
use metaspec_core::tool;
use serde_json::{Value, json};

const STUB: &str = r#"#!/bin/sh
for doc do :; done
companion=${doc%.yaml}.companion
if [ -f "$companion" ]; then
  printf '{"ok": false, "problems": [{"rule": "companion_rule", "hard": true, "text": "refused with its companion"}], "skipped": []}\n'
  exit 1
fi
printf '{"ok": true, "problems": [], "skipped": ["companion_rule"]}\n'
exit 0
"#;

/// A search scores each candidate as the tool would score the document it varies: a document the
/// tool refuses because of the companion beside it is not made feasible by moving a marked value
/// that the companion's rule does not read. Today the candidates are written under
/// `<state>/search/` without the companion, so the rule the baseline failed is "not run" on each
/// of them and every candidate comes out valid and feasible.
#[test]
fn check_companions_adversary_a_search_reads_the_companion_of_the_document_for_each_candidate() {
    let (name, dir) = packs()
        .into_iter()
        .find(|(n, _)| {
            super::common::repo()
                .join(format!("fixtures/expected/space/{n}.json"))
                .is_file()
        })
        .expect("a fixture pack with a search space");
    let space: Value = serde_json::from_str(
        &std::fs::read_to_string(
            super::common::repo().join(format!("fixtures/expected/space/{name}.json")),
        )
        .unwrap(),
    )
    .unwrap();
    let document = space["document"].as_str().unwrap().to_string();
    let work = scratch("check-companions-adversary-search");
    let copy = work.join(&name);
    copy_dir(&dir, &copy);
    let stub = work.join("stub-companion.sh");
    std::fs::write(&stub, STUB).unwrap();
    let companion = copy.join(format!(
        "{}.companion",
        document.strip_suffix(".yaml").expect("a .yaml document")
    ));
    std::fs::write(&companion, "companion of the document\n").unwrap();

    let check: CheckAdapter = serde_json::from_value(json!({
        "args": [stub.to_string_lossy()],
        "exit": [0, 1],
        "error": "/error",
        "valid": { "at": "/ok" },
        "findings": [{
            "at": "/problems",
            "rule": "{/rule}",
            "gate": { "at": "/hard" },
            "message": "{/text}",
            "subject": "document"
        }],
        "not_run": { "at": "/skipped" }
    }))
    .expect("a check adapter");
    let (report, pack) = load_changed(&copy, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
        tool.verbs.simulate = None;
    });
    assert!(report.valid, "{:?}", report.errors);
    let pack = pack.expect("the copy loads");
    let state = work.join("state");
    std::fs::create_dir_all(&state).unwrap();
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();

    let found = enumerate(&pack, &document, Some(&state), &Options::default())
        .unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(
        found.baseline.score.valid,
        Some(false),
        "the baseline is checked with its companion: {:?}",
        found.baseline.score
    );
    assert!(!found.variants.is_empty(), "a candidate");
    let seen: Vec<(String, Option<bool>, Option<bool>, Vec<String>)> = found
        .variants
        .iter()
        .map(|v| {
            let s = &v.score;
            let not_run = s
                .findings
                .iter()
                .flat_map(|f| &f.findings)
                .filter(|f| !f.gate)
                .map(|f| f.rule.clone())
                .collect();
            (v.id.clone(), s.valid, s.feasible, not_run)
        })
        .collect();
    assert!(
        seen.iter()
            .all(|(_, valid, feasible, not_run)| *valid == Some(false)
                && *feasible == Some(false)
                && not_run.is_empty()),
        "every candidate is checked with the companion of {document}, as its baseline is: \
         (id, valid, feasible, rules not run) {seen:?}"
    );
}
