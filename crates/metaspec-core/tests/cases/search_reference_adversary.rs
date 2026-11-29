//! Adversarial cases of a score's distance from a reference (`story:reference-distance`).
//!
//! Every run is on a copy of a fixture pack whose tool is `sh` and the stubs of
//! `fixtures/search/`, with a compare this file writes into its scratch directory: a POSIX sh
//! stub that answers one figure, `zz_shape`, whose difference is 1 when the file at `{simulated}`
//! holds a JSON list and 0 when it holds an object, and whose verdict is the first character of
//! that file. It exits 2 when the file at `{reference}` does not exist. No word of a pack is
//! written here.

use super::common::{copy_dir, load_changed, packs, repo, scratch};
use super::search_simulate::{adapter_of, marked, stub};
use metaspec_core::Pack;
use metaspec_core::manifest::{Batch, CompareAdapter};
use metaspec_core::search::run::{self, Options};
use metaspec_core::search::simulate;
use metaspec_core::tool::{self, CheckState};
use serde_json::json;
use std::path::{Path, PathBuf};

const SHAPE_STUB: &str = r#"#!/bin/sh
# The compare of an adversarial case: the shape of the simulation's answer it is given.
[ -f "$1" ] || { printf '{"fault": "no reference"}\n'; exit 2; }
[ -f "$2" ] || { printf '{"fault": "no answer"}\n'; exit 2; }
first=$(tr -d ' \t\r\n' < "$2" | cut -c1)
case "$first" in '[') gap=1 ;; *) gap=0 ;; esac
printf '{"whole": {"zz_shape": {"call": "%s", "gap": %s, "seen": 0, "zz_model": %s}}}\n' "$first" "$gap" "$gap"
"#;

/// A copy of a fixture pack with a reference file at `reference`, and the path of the shape stub.
fn copy_with(name: &str, dir: &Path, tag: &str, reference: &str) -> (PathBuf, String) {
    let base = scratch(&format!("search-reference-adversary-{tag}-{name}"));
    let copy = base.join(name);
    copy_dir(dir, &copy);
    let path = copy.join(reference);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "zz a reference\n").unwrap();
    let stub_path = base.join("zz-shape-compare.sh");
    std::fs::write(&stub_path, SHAPE_STUB).unwrap();
    (copy, stub_path.to_string_lossy().into_owned())
}

fn shape_compare(stub_path: &str) -> CompareAdapter {
    serde_json::from_value(json!({
        "args": [stub_path, "{reference}", "{simulated}"],
        "exit": [0],
        "groups": { "whole": { "at": "/whole" } },
        "verdict": "/call",
        "difference": "/gap",
        "measured": "/seen",
        "simulated": "/zz_model"
    }))
    .unwrap()
}

/// The pack in `dir` with the stubs of `fixtures/search/` for check and simulate (with
/// `batched`, the simulate stub's batch) and `compare`.
fn stubbed(name: &str, dir: &Path, compare: CompareAdapter, batched: bool) -> Pack {
    let check = stub(&format!("stub-check-{name}.sh"));
    let simulate_stub = stub(&format!("stub-simulate-{name}.sh"));
    let mut simulate = adapter_of(name);
    simulate.args.insert(0, simulate_stub.clone());
    if batched {
        let path = repo().join(format!("fixtures/search/batch-simulate-{name}.yaml"));
        let mut b: Batch =
            serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        b.args.insert(0, simulate_stub);
        simulate.batch = Some(b);
    }
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check.as_mut().unwrap().args.insert(0, check);
        tool.verbs.simulate = Some(simulate);
        tool.verbs.compare = Some(compare);
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    pack.expect("the pack loads")
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-reference-adversary-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// A declared batch gives the same result as one run per candidate (`story:search-batch-scoring`),
/// and `{simulated}` holds "the candidate's raw simulate answer" (D277): the compare of one
/// candidate is given the same answer whether its simulation ran alone or in a batch, so the
/// distances of each candidate are the same both ways, and the same as `score --simulate
/// --reference` gives the original.
#[test]
fn reference_adversary_a_batch_gives_the_compare_the_answer_one_run_gives() {
    const REFERENCE: &str = "zz-measured/sheet.txt";
    for (name, dir) in packs() {
        let mut distances = Vec::new();
        for batched in [false, true] {
            let tag = format!("batch-{batched}");
            let (copy, stub_path) = copy_with(&name, &dir, &tag, REFERENCE);
            let pack = stubbed(&name, &copy, shape_compare(&stub_path), batched);
            let state = trusted(&pack, &format!("{tag}-{name}"));
            let o = Options {
                simulate: true,
                reference: Some(REFERENCE.to_string()),
                ..Options::default()
            };
            let found = run::enumerate(&pack, &marked(&name), Some(&state), &o)
                .unwrap_or_else(|why| panic!("{name}: {why}"));
            let mut each = vec![("baseline".to_string(), found.baseline.score.distance)];
            each.extend(found.variants.into_iter().map(|v| (v.id, v.score.distance)));
            distances.push(each);
            if !batched {
                let alone = simulate::score_with(
                    &pack,
                    &marked(&name),
                    Some(REFERENCE),
                    Some(&state),
                    tool::DEADLINE,
                )
                .unwrap_or_else(|why| panic!("{name}: {why}"));
                assert_eq!(alone.state, CheckState::Ran, "{name}: {:?}", alone.message);
                assert_eq!(
                    alone.distance, distances[0][0].1,
                    "{name}: score and the search's baseline"
                );
            }
        }
        assert_eq!(
            distances[0].len(),
            distances[1].len(),
            "{name}: the same candidates"
        );
        for ((id, alone), (_, batched)) in distances[0].iter().zip(&distances[1]) {
            assert!(alone.is_some(), "{name} {id}: a distance");
            assert_eq!(
                alone, batched,
                "{name} {id}: the compare of a candidate simulated alone and in a batch"
            );
        }
    }
}

/// `{reference}` stands for the reference's path and `{simulated}` for the answer's file
/// (D277): a reference whose own name holds the text `{simulated}` reaches the tool as it is
/// named, and its compare answers.
#[test]
fn reference_adversary_a_placeholder_in_the_reference_path_is_not_replaced_again() {
    const REFERENCE: &str = "zz-measured/{simulated}.txt";
    for (name, dir) in packs() {
        let (copy, stub_path) = copy_with(&name, &dir, "placeholder", REFERENCE);
        let pack = stubbed(&name, &copy, shape_compare(&stub_path), false);
        let state = trusted(&pack, &format!("placeholder-{name}"));
        let s = simulate::score_with(
            &pack,
            &marked(&name),
            Some(REFERENCE),
            Some(&state),
            tool::DEADLINE,
        )
        .unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(s.state, CheckState::Ran, "{name}: {:?}", s.message);
        assert_eq!(s.distance.map(|d| d.len()), Some(1), "{name}");
    }
}
