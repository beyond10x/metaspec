//! A score's distance from a reference (`tool.verbs.compare`, `--reference`): after the
//! simulation of a document answered, the pack's compare runs on a file of that answer and the
//! reference, and the score holds the distance of each figure it answered.
//!
//! Every run is on a copy of a fixture pack under a scratch directory of its own, which holds the
//! reference: a sheet of the compare stub `fixtures/search/stub-compare-distance.sh`, written
//! from what the simulate stub answers for the marked document. The tool is the stubs of
//! `fixtures/search/` (`tool.run` is `sh`; check and simulate as in the simulate tests; compare
//! `fixtures/search/compare-distance.yaml` with the compare stub before its arguments). Every
//! want is read from the compare stub's own answer, run here apart from metaspec on the simulate
//! stub's own answer. No word of a pack is written here.

use super::common::{copy_dir, load_changed, packs, repo, schema_errors, scratch};
use super::search_simulate::{adapter_of, marked, stub};
use metaspec_core::Pack;
use metaspec_core::adapter::{self, Compared, Exit};
use metaspec_core::manifest::{self, Batch, CompareAdapter};
use metaspec_core::search::result::{self, SearchResult};
use metaspec_core::search::run::{self, Options, Run};
use metaspec_core::search::score::Score;
use metaspec_core::search::simulate;
use metaspec_core::tool::{self, CheckState};
use serde_json::{Number, Value, json};
use std::path::{Path, PathBuf};

/// The path of the reference inside a copy of a pack.
const SHEET: &str = "zz-measured/sheet.txt";

/// The compare adapter of the stub, `fixtures/search/compare-distance.yaml`, as written.
fn compare_text() -> Value {
    serde_yaml_ng::from_str(
        &std::fs::read_to_string(repo().join("fixtures/search/compare-distance.yaml")).unwrap(),
    )
    .unwrap()
}

/// The compare adapter with the stub (and `--fail-at <n>`) before its arguments.
fn compare_adapter(fail_at: Option<&str>) -> CompareAdapter {
    let mut a: CompareAdapter = serde_json::from_value(compare_text()).unwrap();
    let mut head = vec![stub("stub-compare-distance.sh")];
    if let Some(n) = fail_at {
        head.push(String::from("--fail-at"));
        head.push(n.to_string());
    }
    head.append(&mut a.args);
    a.args = head;
    a
}

/// The simulate batch of a stub, `fixtures/search/batch-simulate-<name>.yaml`.
fn batch_of(name: &str) -> Batch {
    let path = repo().join(format!("fixtures/search/batch-simulate-{name}.yaml"));
    serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The pack in `dir` with its tool the stubs; with `compare`, the compare adapter; with
/// `batched`, the simulate stub's batch.
fn stubbed(name: &str, dir: &Path, compare: Option<CompareAdapter>, batched: bool) -> Pack {
    let check = stub(&format!("stub-check-{name}.sh"));
    let simulate_stub = stub(&format!("stub-simulate-{name}.sh"));
    let mut simulate = adapter_of(name);
    simulate.args.insert(0, simulate_stub.clone());
    if batched {
        let mut b = batch_of(name);
        b.args.insert(0, simulate_stub);
        simulate.batch = Some(b);
    }
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check.as_mut().unwrap().args.insert(0, check);
        tool.verbs.simulate = Some(simulate);
        tool.verbs.compare = compare;
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    pack.expect("the pack loads")
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-reference-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// What the simulate stub answers for `file`, as it printed it.
fn simulate_answer(name: &str, root: &Path, file: &str) -> Vec<u8> {
    let a = adapter_of(name);
    let out = std::process::Command::new("sh")
        .arg(stub(&format!("stub-simulate-{name}.sh")))
        .args(&a.args)
        .arg(file)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{name}: {file}");
    out.stdout
}

/// The KPI values of the whole document and of the first part, read from the simulate stub's
/// answer through its adapter's pointers: (id, number) and (part, id, number).
fn whole_and_part(name: &str, answer: &[u8]) -> (Vec<(String, Number)>, (String, String, Number)) {
    let a = adapter_of(name);
    let value: Value = serde_json::from_slice(answer).unwrap();
    let result = value.pointer(&a.at).unwrap();
    let read = |entry: &Value, at: &str| match entry {
        Value::Number(n) => n.clone(),
        other => other.pointer(at).unwrap().as_number().unwrap().clone(),
    };
    let whole: Vec<(String, Number)> = result
        .pointer(&a.kpis.at)
        .unwrap()
        .as_object()
        .unwrap()
        .iter()
        .map(|(id, e)| (id.clone(), read(e, &a.kpis.value)))
        .collect();
    let parts = a.per_part.as_ref().expect("the stub answers per part");
    let (part, map) = result
        .pointer(&parts.at)
        .unwrap()
        .as_object()
        .unwrap()
        .iter()
        .next()
        .unwrap();
    let (id, e) = map.as_object().unwrap().iter().next().unwrap();
    (whole, (part.clone(), id.clone(), read(e, &parts.value)))
}

/// A copy of a fixture pack with the reference sheet, written from the simulate stub's answer for
/// the marked document: the first KPI measured 0.5 below it (near), the second 3 above it (far),
/// an id the simulation does not answer (unknown), and the first part's first KPI as simulated.
fn copy_with_sheet(name: &str, dir: &Path, tag: &str) -> PathBuf {
    let copy = scratch(&format!("search-reference-{tag}-{name}")).join(name);
    copy_dir(dir, &copy);
    let answer = simulate_answer(name, &copy, &marked(name));
    let (whole, (part, part_id, part_value)) = whole_and_part(name, &answer);
    assert!(
        whole.len() >= 2,
        "{name}: two KPI values of the whole document"
    );
    let f = |n: &Number| n.as_f64().unwrap();
    let sheet = format!(
        "whole - {} {} zz-unit-a\nwhole - {} {} zz-unit-b\nwhole - zz_not_answered 1 zz-unit-c\neach {part} {part_id} {part_value} zz-unit-d\n",
        whole[0].0,
        f(&whole[0].1) - 0.5,
        whole[1].0,
        f(&whole[1].1) + 3.0,
    );
    let path = copy.join(SHEET);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, sheet).unwrap();
    copy
}

/// The compare stub's own answer for a simulate answer and the sheet of `root`, and its exit.
fn own_compare(root: &Path, answer: &[u8], fail_at: Option<&str>) -> (Value, i32) {
    let dir = scratch(&format!(
        "search-reference-own-{}",
        root.parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
    ));
    let file = dir.join("answer.json");
    std::fs::write(&file, answer).unwrap();
    let mut cmd = std::process::Command::new("sh");
    cmd.arg(stub("stub-compare-distance.sh"));
    if let Some(n) = fail_at {
        cmd.args(["--fail-at", n]);
    }
    let out = cmd
        .args(["sheet", SHEET, "--model"])
        .arg(&file)
        .current_dir(root)
        .output()
        .unwrap();
    let code = out.status.code().unwrap();
    (
        serde_json::from_slice(&out.stdout).unwrap_or(Value::Null),
        code,
    )
}

/// The figures of the compare stub's answer, read through the pointers of its adapter as written
/// in `fixtures/search/compare-distance.yaml`: (group, subject, id, entry).
fn own_figures(own: &Value) -> Vec<(String, Option<String>, String, Value)> {
    let a = compare_text();
    let mut out = Vec::new();
    for (group, spec) in a["groups"].as_object().unwrap() {
        let Some(map) = own.pointer(spec["at"].as_str().unwrap()) else {
            continue;
        };
        if spec["per_subject"] == json!(true) {
            for (subject, ids) in map.as_object().unwrap() {
                for (id, e) in ids.as_object().unwrap() {
                    out.push((group.clone(), Some(subject.clone()), id.clone(), e.clone()));
                }
            }
        } else {
            for (id, e) in map.as_object().unwrap() {
                out.push((group.clone(), None, id.clone(), e.clone()));
            }
        }
    }
    out
}

/// The distances of a score equal the compare stub's own answer: one per figure, each comparable
/// one with the stub's measured, simulated and difference numbers and the distance the absolute
/// value of the difference, each not comparable one with the stub's reason; the tool's verdict
/// and unit as data. Returns the number of comparable figures.
fn distances_as_answered(s: &Score, own: &Value, at: &str) -> usize {
    let a = compare_text();
    let p = |k: &str| a[k].as_str().unwrap().to_string();
    let got = s
        .distance
        .as_ref()
        .unwrap_or_else(|| panic!("{at}: no distance in {s:?}"));
    let want = own_figures(own);
    assert_eq!(got.len(), want.len(), "{at}: {got:?}");
    let mut comparable = 0;
    for (group, subject, id, e) in &want {
        let d = got
            .iter()
            .find(|d| &d.group == group && &d.subject == subject && &d.id == id)
            .unwrap_or_else(|| panic!("{at}: no distance of {group} {subject:?} {id}"));
        assert_eq!(
            Some(&d.verdict),
            e.pointer(&p("verdict"))
                .and_then(Value::as_str)
                .map(String::from)
                .as_ref(),
            "{at} {id}"
        );
        assert_eq!(
            d.unit.as_deref(),
            e.pointer(&p("unit")).and_then(Value::as_str),
            "{at} {id}"
        );
        match e.pointer(&p("difference")) {
            Some(Value::Number(diff)) => {
                comparable += 1;
                assert_eq!(d.difference.as_ref(), Some(diff), "{at} {id}");
                assert_eq!(
                    d.measured.as_ref(),
                    e.pointer(&p("measured")).and_then(Value::as_number),
                    "{at} {id}"
                );
                assert_eq!(
                    d.simulated.as_ref(),
                    e.pointer(&p("simulated")).and_then(Value::as_number),
                    "{at} {id}"
                );
                let distance = d.distance.as_ref().unwrap().as_f64().unwrap();
                assert_eq!(distance, diff.as_f64().unwrap().abs(), "{at} {id}");
                assert!(d.reason.is_none(), "{at} {id}");
            }
            _ => {
                assert!(d.difference.is_none() && d.distance.is_none(), "{at} {id}");
                assert!(d.measured.is_none() && d.simulated.is_none(), "{at} {id}");
                assert_eq!(
                    d.reason.as_deref(),
                    e.pointer(&p("reason")).and_then(Value::as_str),
                    "{at} {id}"
                );
                assert!(
                    d.reason.is_some(),
                    "{at} {id}: a figure not compared keeps its reason"
                );
            }
        }
    }
    comparable
}

#[test]
fn reference_score_holds_the_distance_of_each_figure_the_compare_answered() {
    for (name, dir) in packs() {
        let copy = copy_with_sheet(&name, &dir, "score");
        let document = marked(&name);
        let pack = stubbed(&name, &copy, Some(compare_adapter(None)), false);
        let state = trusted(&pack, &format!("score-{name}"));
        let s = simulate::score_with(&pack, &document, Some(SHEET), Some(&state), tool::DEADLINE)
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(s.state, CheckState::Ran, "{name}: {:?}", s.message);
        let (own, code) = own_compare(&copy, &simulate_answer(&name, &copy, &document), None);
        assert_eq!(code, 1, "{name}: one figure is far: {own}");
        let comparable = distances_as_answered(&s, &own, &name);
        assert_eq!(comparable, 3, "{name}");
        // The counts of the tool's verdicts equal its own tally.
        let count = |word: &str| {
            s.distance
                .iter()
                .flatten()
                .filter(|d| d.verdict == word)
                .count()
        };
        for (word, n) in own["tally"].as_object().unwrap() {
            assert_eq!(count(word) as u64, n.as_u64().unwrap(), "{name}: {word}");
        }
        // The KPI values are those of the simulation, as without a reference.
        let plain = simulate::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        assert_eq!(s.kpis, plain.kpis, "{name}");
        assert!(plain.distance.is_none(), "{name}");
        let value = serde_json::to_value(&s).unwrap();
        assert_eq!(
            schema_errors("metaspec-score-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        // The file of the answer is gone with its scratch directory.
        let left: Vec<_> = std::fs::read_dir(state.join("compare"))
            .map(|d| d.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        assert_eq!(left, Vec::<PathBuf>::new(), "{name}");
    }
}

#[test]
fn reference_search_gives_each_candidate_the_distances_of_its_own_simulation() {
    for batched in [false, true] {
        for (name, dir) in packs() {
            let tag = format!("search-{batched}");
            let copy = copy_with_sheet(&name, &dir, &tag);
            let document = marked(&name);
            let pack = stubbed(&name, &copy, Some(compare_adapter(None)), batched);
            let state = trusted(&pack, &format!("{tag}-{name}"));
            let o = Options {
                simulate: true,
                reference: Some(SHEET.to_string()),
                ..Options::default()
            };
            let found: SearchResult = run::enumerate(&pack, &document, Some(&state), &o)
                .unwrap_or_else(|why| panic!("{name}: {why}"));
            let text = result::write(&found).unwrap_or_else(|i| panic!("{name}: {i:?}"));
            let value: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(
                schema_errors("metaspec-result-1.schema.json", &value),
                Vec::<String>::new(),
                "{name}"
            );
            assert!(!found.variants.is_empty(), "{name}");
            if !batched {
                assert_eq!(
                    found.runs,
                    3 * (found.variants.len() as u64 + 1),
                    "{name}: one check, one simulate and one compare run per scored document"
                );
            }
            let (own, _) = own_compare(&copy, &simulate_answer(&name, &copy, &document), None);
            distances_as_answered(&found.baseline.score, &own, &format!("{name} baseline"));
            let probe = Run::start(&pack, &document, Some(&state), &o).unwrap();
            let mut distances = Vec::new();
            for (n, v) in found.variants.iter().enumerate() {
                let at = format!("{name} {} batched {batched}", v.id);
                let candidate = probe.space.candidate(n as u64 + 1).unwrap();
                assert_eq!(candidate.edits, v.edits, "{at}");
                let written = candidate.write(&state, &document).unwrap();
                let file = written.path().to_string_lossy().into_owned();
                let (own, _) = own_compare(&copy, &simulate_answer(&name, &copy, &file), None);
                distances_as_answered(&v.score, &own, &at);
                distances.push(v.score.distance.clone());
            }
            distances.push(found.baseline.score.distance.clone());
            distances.sort_by_key(|d| format!("{d:?}"));
            distances.dedup();
            assert_eq!(
                distances.len(),
                found.variants.len() + 1,
                "{name}: each candidate has distances of its own"
            );
        }
    }
}

#[test]
fn reference_a_compare_that_fails_leaves_that_candidate_failed_and_the_others_their_scores() {
    for (name, dir) in packs() {
        let copy = copy_with_sheet(&name, &dir, "failed");
        let document = marked(&name);
        // The value of the sheet's first KPI in the first variant's simulation: there the stub
        // exits 2.
        let plain = stubbed(&name, &copy, None, false);
        let state = trusted(&plain, &format!("failed-plain-{name}"));
        let probe = Run::start(&plain, &document, Some(&state), &Options::default()).unwrap();
        let candidate = probe.space.candidate(1).unwrap();
        let written = candidate.write(&state, &document).unwrap();
        let answer = simulate_answer(&name, &copy, &written.path().to_string_lossy());
        let (whole, _) = whole_and_part(&name, &answer);
        let fail_at = whole[0].1.to_string();
        let (own, code) = own_compare(&copy, &answer, Some(&fail_at));
        assert_eq!(code, 2, "{name}: the stub fails there: {own}");

        let pack = stubbed(&name, &copy, Some(compare_adapter(Some(&fail_at))), false);
        let state = trusted(&pack, &format!("failed-{name}"));
        let o = Options {
            simulate: true,
            reference: Some(SHEET.to_string()),
            ..Options::default()
        };
        let found = run::enumerate(&pack, &document, Some(&state), &o)
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        result::write(&found).unwrap_or_else(|i| panic!("{name}: {i:?}"));
        let failed = &found.variants[0].score;
        assert_eq!(failed.state, CheckState::Failed, "{name}: {failed:?}");
        let message = failed.message.as_deref().unwrap_or("");
        assert!(message.contains("exit 2"), "{name}: {message}");
        assert!(failed.kpis.is_none() && failed.distance.is_none(), "{name}");
        assert!(
            failed.findings.is_some(),
            "{name}: the check's findings are kept"
        );
        let mut kept = vec![&found.baseline.score];
        kept.extend(found.variants.iter().skip(1).map(|v| &v.score));
        assert!(kept.len() >= 2, "{name}");
        for s in kept {
            assert_eq!(s.state, CheckState::Ran, "{name}: {:?}", s.message);
            assert!(s.distance.is_some(), "{name}");
        }
    }
}

#[test]
fn reference_without_it_score_and_search_are_byte_for_byte_as_before() {
    for (name, dir) in packs() {
        let copy = copy_with_sheet(&name, &dir, "none");
        let document = marked(&name);
        let before = stubbed(&name, &copy, None, false);
        let after = stubbed(&name, &copy, Some(compare_adapter(None)), false);
        let state_before = trusted(&before, &format!("none-before-{name}"));
        let state_after = trusted(&after, &format!("none-after-{name}"));
        let a = simulate::score(&before, &document, Some(&state_before), tool::DEADLINE).unwrap();
        let b = simulate::score_with(&after, &document, None, Some(&state_after), tool::DEADLINE)
            .unwrap();
        assert_eq!(
            serde_json::to_string_pretty(&a).unwrap(),
            serde_json::to_string_pretty(&b).unwrap(),
            "{name}: score"
        );
        let o = Options {
            simulate: true,
            ..Options::default()
        };
        let a = run::enumerate(&before, &document, Some(&state_before), &o).unwrap();
        let b = run::enumerate(&after, &document, Some(&state_after), &o).unwrap();
        assert_eq!(
            result::write(&a).unwrap(),
            result::write(&b).unwrap(),
            "{name}: search"
        );
        assert!(
            !state_after.join("compare").exists(),
            "{name}: no compare ran"
        );
    }
}

#[test]
fn reference_is_refused_outside_the_pack_without_a_file_without_a_compare_adapter_or_simulate() {
    for (name, dir) in packs() {
        let copy = copy_with_sheet(&name, &dir, "refused");
        let document = marked(&name);
        let pack = stubbed(&name, &copy, Some(compare_adapter(None)), false);
        let state = trusted(&pack, &format!("refused-{name}"));
        let outside = copy.parent().unwrap().join("zz-outside.txt");
        std::fs::write(&outside, "whole - zz 1 zz\n").unwrap();
        for reference in [
            "../zz-outside.txt",
            "zz-measured/zz-none.txt",
            "zz-measured",
            "/zz-absolute.txt",
        ] {
            let why = simulate::score_with(
                &pack,
                &document,
                Some(reference),
                Some(&state),
                tool::DEADLINE,
            )
            .unwrap_err();
            assert!(
                why.contains("the reference is refused"),
                "{name} {reference}: {why}"
            );
            let o = Options {
                simulate: true,
                reference: Some(reference.to_string()),
                ..Options::default()
            };
            let why = run::enumerate(&pack, &document, Some(&state), &o).unwrap_err();
            assert!(
                why.contains("the reference is refused"),
                "{name} {reference}: {why}"
            );
        }
        let plain = stubbed(&name, &copy, None, false);
        let state = trusted(&plain, &format!("refused-plain-{name}"));
        let why =
            simulate::score_with(&plain, &document, Some(SHEET), Some(&state), tool::DEADLINE)
                .unwrap_err();
        assert!(why.contains("compare adapter"), "{name}: {why}");
        let o = Options {
            simulate: true,
            reference: Some(SHEET.to_string()),
            ..Options::default()
        };
        let why = run::enumerate(&plain, &document, Some(&state), &o).unwrap_err();
        assert!(why.contains("compare adapter"), "{name}: {why}");
        let o = Options {
            reference: Some(SHEET.to_string()),
            ..Options::default()
        };
        let why = run::enumerate(&pack, &document, Some(&state), &o).unwrap_err();
        assert!(why.contains("--simulate"), "{name}: {why}");
    }
}

#[test]
fn reference_manifest_declares_compare_beside_simulate_and_asks_for_trust_again() {
    for (name, dir) in packs() {
        let pack = stubbed(&name, &dir, Some(compare_adapter(None)), false);
        let plain = stubbed(&name, &dir, None, false);
        assert_eq!(pack.manifest.level(), "L4", "{name}");
        assert_eq!(
            pack.manifest.tool.as_ref().unwrap().verbs.names(),
            vec!["check", "simulate", "compare"],
            "{name}"
        );
        let text = std::fs::read_to_string(super::common::manifest_of(&dir)).unwrap();
        let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
        m["tool"]["verbs"]["simulate"] = serde_json::to_value(adapter_of(&name)).unwrap();
        m["tool"]["verbs"]["compare"] = compare_text();
        assert!(
            manifest::parse(&serde_yaml_ng::to_string(&m).unwrap()).is_ok(),
            "{name}"
        );
        m["tool"]["verbs"]
            .as_object_mut()
            .unwrap()
            .remove("simulate");
        let refused = manifest::parse(&serde_yaml_ng::to_string(&m).unwrap()).unwrap_err();
        assert!(
            refused.iter().any(|i| i.message.contains("/tool/verbs")),
            "{name}: {refused:?}"
        );
        let state = scratch(&format!("search-reference-digest-{name}"));
        tool::trust(&state, &plain.root, plain.manifest.tool.as_ref().unwrap()).unwrap();
        assert!(
            !tool::trusted(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()),
            "{name}"
        );
    }
}

fn exit(code: i32, stdout: Value) -> Exit {
    Exit {
        code: Some(code),
        stdout: serde_json::to_vec(&stdout).unwrap(),
        stderr: String::new(),
    }
}

#[test]
fn reference_adapter_reads_groups_and_entries_and_fails_what_it_cannot_read() {
    let a: CompareAdapter = serde_json::from_value(compare_text()).unwrap();
    let answer = json!({
        "each": {"zz_s": {"zz_b": {"call": "far", "gap": -3, "seen": 5, "zz_model": 2}}},
        "whole": {
            "zz_a": {"call": "near", "gap": 0.25, "seen": 1, "zz_model": 1.25, "unit": "zz_u"},
            "zz_c": {"call": "unknown", "why": "zz no answer", "seen": 4}
        }
    });
    let Compared::Distances(d) = adapter::compare(&a, &exit(1, answer.clone())) else {
        panic!("exit 1 is an answer");
    };
    let got: Vec<(String, Option<String>, String)> = d
        .iter()
        .map(|d| (d.group.clone(), d.subject.clone(), d.id.clone()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("each".into(), Some("zz_s".into()), "zz_b".into()),
            ("whole".into(), None, "zz_a".into()),
            ("whole".into(), None, "zz_c".into()),
        ],
        "in the order of group, subject and id"
    );
    assert_eq!(d[0].distance, Some(Number::from(3)), "an integer stays one");
    assert_eq!(d[1].distance, Number::from_f64(0.25), "{d:?}");
    assert_eq!(d[1].unit.as_deref(), Some("zz_u"));
    assert!(d[2].measured.is_none() && d[2].distance.is_none(), "{d:?}");
    assert_eq!(d[2].reason.as_deref(), Some("zz no answer"));
    assert_eq!(d[2].verdict, "unknown");
    let value = serde_json::to_value(&d).unwrap();
    assert!(
        value[0].get("subject").is_some() && value[1].get("subject").is_none(),
        "{value}"
    );

    let Compared::Distances(none) = adapter::compare(&a, &exit(0, json!({}))) else {
        panic!("a group left out is none of it");
    };
    assert!(none.is_empty());

    let fails = [
        exit(2, answer.clone()),
        Exit {
            code: Some(0),
            stdout: b"zz".to_vec(),
            stderr: String::new(),
        },
        exit(0, json!({"whole": []})),
        exit(0, json!({"whole": {"zz_a": 1}})),
        exit(
            0,
            json!({"whole": {"zz_a": {"gap": 1, "seen": 1, "zz_model": 2}}}),
        ),
        exit(
            0,
            json!({"whole": {"zz_a": {"call": "x", "gap": "1", "seen": 1, "zz_model": 2}}}),
        ),
        exit(
            0,
            json!({"whole": {"zz_a": {"call": "x", "gap": 1, "zz_model": 2}}}),
        ),
        exit(0, json!({"each": {"zz_s": 1}})),
    ];
    for (n, e) in fails.iter().enumerate() {
        assert!(
            matches!(adapter::compare(&a, e), Compared::Failed(_)),
            "case {n}: {:?}",
            adapter::compare(&a, e)
        );
    }
}

/// A tool may list figures apart from those it compared, without a verdict of their own (a
/// figure measured that no KPI takes up yet): a group whose `verdict` names the word for them
/// reads each, not comparable with the tool's reason, so every figure of the answer is in the
/// distances. An entry without a verdict in a group without that word still fails the run.
#[test]
fn reference_adapter_reads_a_group_listed_apart_whose_entries_have_no_verdict() {
    let mut value = compare_text();
    value["groups"]["zz_apart_whole"] = json!({"at": "/zz_apart/whole", "verdict": "zz_apart"});
    value["groups"]["zz_apart_each"] =
        json!({"at": "/zz_apart/each", "per_subject": true, "verdict": "zz_apart"});
    let a: CompareAdapter = serde_json::from_value(value).unwrap();
    let answer = json!({
        "whole": {"zz_a": {"call": "near", "gap": 0.5, "seen": 1, "zz_model": 1.5}},
        "zz_apart": {
            "whole": {"zz b": {"zz_value": 12, "unit": "zz_u", "why": "zz no KPI yet"}},
            "each": {"zz_s": {"zz_c": {"zz_value": 3, "unit": "zz_v", "why": "zz no KPI either"}}}
        }
    });
    let Compared::Distances(d) = adapter::compare(&a, &exit(0, answer)) else {
        panic!("an answer with figures listed apart");
    };
    let got: Vec<(String, Option<String>, String, String)> = d
        .iter()
        .map(|d| {
            (
                d.group.clone(),
                d.subject.clone(),
                d.id.clone(),
                d.verdict.clone(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("whole".into(), None, "zz_a".into(), "near".into()),
            (
                "zz_apart_each".into(),
                Some("zz_s".into()),
                "zz_c".into(),
                "zz_apart".into()
            ),
            (
                "zz_apart_whole".into(),
                None,
                "zz b".into(),
                "zz_apart".into()
            ),
        ]
    );
    for apart in &d[1..] {
        assert!(!apart.comparable() && apart.distance.is_none(), "{apart:?}");
        assert!(apart.reason.is_some(), "{apart:?}");
    }
    assert_eq!(d[2].unit.as_deref(), Some("zz_u"));
    assert_eq!(d[2].reason.as_deref(), Some("zz no KPI yet"));
    let value = serde_json::to_value(&d).unwrap();
    assert_eq!(
        schema_errors(
            "metaspec-score-1.schema.json",
            &json!({"format": "metaspec-score/1", "pack": "zz", "document": "zz.yaml",
                    "state": "ran", "valid": true, "gated": 0,
                    "findings": {"format": "metaspec-findings/1", "valid": true, "findings": []},
                    "kpis": [], "distance": value})
        ),
        Vec::<String>::new()
    );

    let mut plain = compare_text();
    plain["groups"]["zz_apart_whole"] = json!({"at": "/zz_apart/whole"});
    let plain: CompareAdapter = serde_json::from_value(plain).unwrap();
    let apart_only = json!({"zz_apart": {"whole": {"zz b": {"zz_value": 1, "why": "zz"}}}});
    assert!(
        matches!(
            adapter::compare(&plain, &exit(0, apart_only)),
            Compared::Failed(_)
        ),
        "no verdict and no word of the group for it"
    );

    // The schema of the manifest takes the word.
    let text = std::fs::read_to_string(super::common::manifest_of(&packs()[0].1)).unwrap();
    let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
    m["tool"]["verbs"]["simulate"] = serde_json::to_value(adapter_of(&packs()[0].0)).unwrap();
    m["tool"]["verbs"]["compare"] = serde_json::to_value(&a).unwrap();
    let parsed = manifest::parse(&serde_yaml_ng::to_string(&m).unwrap());
    assert!(parsed.is_ok(), "{:?}", parsed.err());
}
