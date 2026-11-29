//! The batch adapter (`batch` inside the adapter of `check` and of `simulate`): a search scores
//! many candidates in one run of the pack's tool when the manifest declares it, with the same
//! result as one run per candidate apart from `runs`.
//!
//! Every run is on a fixture pack with a copy of its manifest whose tool is the stubs of
//! `fixtures/search/`: `tool.run` is `sh`, each adapter's arguments start with the stub and
//! `--starts <file>` (the stub appends `single` or `batch <n>` to that file at each start), and a
//! batch is `fixtures/search/batch-<verb>-<pack>.yaml` (limit 4) with the same start before its
//! arguments. No word of a pack is written here; every value a test expects comes from those
//! files and `fixtures/expected/space/<pack>.json`.

use super::common::{load_changed, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::adapter::{self, Exit, Mapped, Simulated};
use metaspec_core::manifest::{self, Batch, CheckAdapter, SimulateAdapter};
use metaspec_core::search::result::{self, SearchResult};
use metaspec_core::search::run::{self, Options};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The marked document of a fixture pack and its space, `fixtures/expected/space/<name>.json`.
fn space_of(name: &str) -> Value {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn stub(file: &str) -> String {
    repo()
        .join("fixtures/search")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

/// The batch of a stub, `fixtures/search/batch-<verb>-<name>.yaml`.
fn batch_of(verb: &str, name: &str) -> Batch {
    let path = repo().join(format!("fixtures/search/batch-{verb}-{name}.yaml"));
    serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The simulate adapter of a stub, `fixtures/search/simulate-<name>.yaml`.
fn simulate_of(name: &str) -> SimulateAdapter {
    let path = repo().join(format!("fixtures/search/simulate-{name}.yaml"));
    serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A copy of a fixture pack under a scratch directory of its own, in which the marked document
/// has a second place: the field `zz_second` of the part of the first place, marked
/// `{value: 1, vary: [1, 2, 3, 4]}`. Returns the copy and the document's path in it.
fn with_second_place(name: &str, dir: &Path, tag: &str) -> (PathBuf, String) {
    let space = space_of(name);
    let document = space["document"].as_str().unwrap().to_string();
    let part = space["places"][0]["subject"]
        .as_str()
        .unwrap()
        .strip_prefix("part:")
        .expect("the place is on a part")
        .to_string();
    let copy = scratch(&format!("search-batch-{tag}-{name}")).join(name);
    super::common::copy_dir(dir, &copy);
    let text = std::fs::read_to_string(copy.join(&document)).unwrap();
    let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    doc["parts"][&part]["zz_second"] = json!({ "value": 1, "vary": [1, 2, 3, 4] });
    std::fs::write(
        copy.join(&document),
        serde_yaml_ng::to_string(&doc).unwrap(),
    )
    .unwrap();
    (copy, document)
}

/// How the stubbed tool is declared: the check stub, whether `check` has its batch, and with
/// a simulation, the simulate stub and whether `simulate` has its batch.
struct Stubs<'a> {
    check: &'a str,
    check_batch: bool,
    simulate: Option<(&'a str, bool)>,
}

/// The arguments a stub starts with: the stub, and `--starts <file>` when a file is given.
fn prefix(stub_file: &str, starts: Option<&Path>) -> Vec<String> {
    let mut args = vec![stub(stub_file)];
    if let Some(starts) = starts {
        args.push(String::from("--starts"));
        args.push(starts.to_string_lossy().into_owned());
    }
    args
}

fn before(mut args: Vec<String>, prefix: &[String]) -> Vec<String> {
    let mut all = prefix.to_vec();
    all.append(&mut args);
    all
}

/// The pack in `dir` (a fixture pack, or a copy of one under its name) with its tool the stubs:
/// the check stub counts its starts in `<starts>/check`, the simulate stub in
/// `<starts>/simulate`; no start is counted without `starts`.
fn stubbed(name: &str, dir: &Path, stubs: &Stubs, starts: Option<&Path>) -> Pack {
    let check_file = starts.map(|s| s.join("check"));
    let simulate_file = starts.map(|s| s.join("simulate"));
    let check_prefix = prefix(stubs.check, check_file.as_deref());
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        let check = tool.verbs.check.as_mut().expect("a check adapter");
        check.args = before(std::mem::take(&mut check.args), &check_prefix);
        check.batch = stubs.check_batch.then(|| {
            let mut b = batch_of("check", name);
            b.args = before(b.args, &check_prefix);
            b
        });
        if let Some((simulate_stub, batched)) = stubs.simulate {
            let p = prefix(simulate_stub, simulate_file.as_deref());
            let mut s = simulate_of(name);
            s.args = before(s.args, &p);
            s.batch = batched.then(|| {
                let mut b = batch_of("simulate", name);
                b.args = before(b.args, &p);
                b
            });
            tool.verbs.simulate = Some(s);
        }
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    pack.expect("the pack loads")
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-batch-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// The lines a stub appended to its starts file, none when it never started.
fn starts(file: &Path) -> Vec<String> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

fn lines(spec: &[(&str, usize)]) -> Vec<String> {
    spec.iter()
        .flat_map(|(line, n)| std::iter::repeat_n(line.to_string(), *n))
        .collect()
}

/// One search of `document` with the stubs, in a state directory and a starts directory of its
/// own: the result and the starts of each verb.
fn search(
    name: &str,
    dir: &Path,
    document: &str,
    stubs: &Stubs,
    options: &Options,
    tag: &str,
) -> (SearchResult, Vec<String>, Vec<String>) {
    let counted = scratch(&format!("search-batch-starts-{tag}-{name}"));
    let pack = stubbed(name, dir, stubs, Some(&counted));
    let state = trusted(&pack, &format!("{tag}-{name}"));
    let found = run::enumerate(&pack, document, Some(&state), options)
        .unwrap_or_else(|why| panic!("{name}: the search runs: {why}"));
    let left: Vec<PathBuf> = std::fs::read_dir(state.join("search"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert!(left.is_empty(), "{name}: candidates left behind: {left:?}");
    (
        found,
        starts(&counted.join("check")),
        starts(&counted.join("simulate")),
    )
}

/// `batched` and `single` written as `metaspec-result/1` are the same bytes once `runs` of
/// `batched` is set to that of `single`.
fn same_apart_from_runs(name: &str, batched: &SearchResult, single: &SearchResult) {
    let mut b = batched.clone();
    b.runs = single.runs;
    let b = result::write(&b).unwrap_or_else(|i| panic!("{name}: {i:?}"));
    let s = result::write(single).unwrap_or_else(|i| panic!("{name}: {i:?}"));
    assert!(
        b == s,
        "{name}: the batched result differs from the single one:\n{b}\n---\n{s}"
    );
}

fn all_ran(name: &str, found: &SearchResult) {
    assert_eq!(found.baseline.score.state, CheckState::Ran, "{name}");
    for v in &found.variants {
        assert_eq!(v.score.state, CheckState::Ran, "{name}: {v:?}");
    }
}

#[test]
fn search_batch_scores_twelve_points_in_four_runs_with_the_result_of_twelve_single_runs() {
    for (name, dir) in packs() {
        let (copy, document) = with_second_place(&name, &dir, "twelve");
        let single = Stubs {
            check: &format!("stub-check-{name}.sh"),
            check_batch: false,
            simulate: None,
        };
        let batched = Stubs {
            check_batch: true,
            ..single
        };
        let o = Options::default();
        let (one, one_starts, _) = search(&name, &copy, &document, &single, &o, "twelve-single");
        let (many, many_starts, _) = search(&name, &copy, &document, &batched, &o, "twelve-batch");

        assert_eq!(one.variants.len(), 11, "{name}: 12 points, 11 candidates");
        assert_eq!(one.stop.reason, "exhausted", "{name}");
        all_ran(&name, &one);
        all_ran(&name, &many);
        assert_eq!(
            one.runs, 12,
            "{name}: the baseline and one run per candidate"
        );
        assert_eq!(many.runs, 4, "{name}: the baseline and 3 batches");
        assert_eq!(one_starts, lines(&[("single", 12)]), "{name}");
        assert_eq!(
            many_starts,
            lines(&[("single", 1), ("batch 4", 2), ("batch 3", 1)]),
            "{name}: the baseline alone, then batches up to the limit"
        );
        same_apart_from_runs(&name, &many, &one);
    }
}

#[test]
fn search_batch_never_groups_beyond_the_budget_left_and_draws_the_same_points() {
    for (name, dir) in packs() {
        let (copy, document) = with_second_place(&name, &dir, "budget");
        let single = Stubs {
            check: &format!("stub-check-{name}.sh"),
            check_batch: false,
            simulate: None,
        };
        let batched = Stubs {
            check_batch: true,
            ..single
        };
        let o = Options {
            budget: 6,
            seed: 3,
            ..Options::default()
        };
        let (one, _, _) = search(&name, &copy, &document, &single, &o, "budget-single");
        let (many, many_starts, _) = search(&name, &copy, &document, &batched, &o, "budget-batch");
        assert_eq!(one.variants.len(), 6, "{name}");
        assert_eq!(
            one.seed,
            Some(3),
            "{name}: 11 candidates over a budget of 6 draw"
        );
        assert_eq!((one.runs, many.runs), (7, 3), "{name}");
        assert_eq!(
            many_starts,
            lines(&[("single", 1), ("batch 4", 1), ("batch 2", 1)]),
            "{name}: the second batch holds the 2 candidates the budget leaves"
        );
        assert_eq!(many.stop.reason, "budget", "{name}");
        same_apart_from_runs(&name, &many, &one);
    }
}

#[test]
fn search_batch_with_simulate_each_verb_counts_its_own_batch_runs_and_baseline() {
    for (name, dir) in packs() {
        let (copy, document) = with_second_place(&name, &dir, "simulate");
        let check = format!("stub-check-{name}.sh");
        let simulate = format!("stub-simulate-{name}.sh");
        let o = Options {
            simulate: true,
            ..Options::default()
        };
        let case = |check_batch: bool, simulate_batch: bool, tag: &str| {
            let stubs = Stubs {
                check: &check,
                check_batch,
                simulate: Some((&simulate, simulate_batch)),
            };
            search(&name, &copy, &document, &stubs, &o, tag)
        };
        let (none, c0, s0) = case(false, false, "sim-none");
        let (check_only, c1, s1) = case(true, false, "sim-check");
        let (simulate_only, c2, s2) = case(false, true, "sim-simulate");
        let (both, c3, s3) = case(true, true, "sim-both");

        all_ran(&name, &none);
        for v in &none.variants {
            assert!(
                v.score.kpis.iter().flatten().any(|k| k.source.is_some()),
                "{name}: the simulation answered: {v:?}"
            );
        }
        let batches = lines(&[("single", 1), ("batch 4", 2), ("batch 3", 1)]);
        let singles = lines(&[("single", 12)]);
        assert_eq!((none.runs, &c0, &s0), (24, &singles, &singles), "{name}");
        assert_eq!(
            (check_only.runs, &c1, &s1),
            (16, &batches, &singles),
            "{name}"
        );
        assert_eq!(
            (simulate_only.runs, &c2, &s2),
            (16, &singles, &batches),
            "{name}"
        );
        assert_eq!((both.runs, &c3, &s3), (8, &batches, &batches), "{name}");
        same_apart_from_runs(&name, &check_only, &none);
        same_apart_from_runs(&name, &simulate_only, &none);
        same_apart_from_runs(&name, &both, &none);
    }
}

/// The one slow stub of a verb, `fixtures/search/stub-<verb>-slow-*.sh`, which serves both packs.
fn slow_stub(verb: &str) -> String {
    let start = format!("stub-{verb}-slow-");
    let names: Vec<String> = std::fs::read_dir(repo().join("fixtures/search"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&start) && n.ends_with(".sh"))
        .collect();
    assert_eq!(names.len(), 1, "one slow {verb} stub: {names:?}");
    names[0].clone()
}

/// A search of the marked document (one place, two candidates, one batch of both) with the slow
/// check stub: the candidate at the top of its range is the batch's last document, so the stub
/// sleeps for the whole batch.
fn slow_batch(name: &str, dir: &Path, options: &Options, tag: &str) -> (SearchResult, Duration) {
    let document = space_of(name)["document"].as_str().unwrap().to_string();
    let slow = slow_stub("check");
    let stubs = Stubs {
        check: &slow,
        check_batch: true,
        simulate: None,
    };
    let pack = stubbed(name, dir, &stubs, None);
    let state = trusted(&pack, &format!("{tag}-{name}"));
    let started = Instant::now();
    let found = run::enumerate(&pack, &document, Some(&state), options)
        .unwrap_or_else(|why| panic!("{name}: {why}"));
    (found, started.elapsed())
}

#[test]
fn search_batch_a_batch_over_the_deadline_lists_every_candidate_of_it_timed_out() {
    for (name, dir) in packs() {
        let o = Options {
            deadline_seconds: 1,
            ..Options::default()
        };
        let (found, took) = slow_batch(&name, &dir, &o, "deadline");
        assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
        assert_eq!(found.baseline.score.state, CheckState::Ran, "{name}");
        assert_eq!(found.variants.len(), 2, "{name}");
        for v in &found.variants {
            assert_eq!(v.score.state, CheckState::TimedOut, "{name}: {v:?}");
            assert_eq!(
                v.score.message.as_deref(),
                Some("the check ran over its deadline of 1 s and was killed"),
                "{name}"
            );
        }
        assert_eq!(found.runs, 2, "{name}: the baseline and one batch");
        assert_eq!(found.stop.reason, "exhausted", "{name}");
    }
}

#[test]
fn search_batch_a_batch_cut_by_the_time_limit_lists_every_candidate_of_it_and_stops() {
    for (name, dir) in packs() {
        let o = Options {
            time_limit_seconds: 1,
            ..Options::default()
        };
        let (found, took) = slow_batch(&name, &dir, &o, "time-limit");
        assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
        assert_eq!(found.variants.len(), 2, "{name}");
        for v in &found.variants {
            assert_eq!(v.score.state, CheckState::TimedOut, "{name}: {v:?}");
            assert_eq!(
                v.score.message.as_deref(),
                Some("the check was killed at the time limit of 1 s"),
                "{name}"
            );
        }
        assert_eq!(found.stop.reason, "deadline", "{name}");
        assert_eq!(found.runs, 2, "{name}");
    }
}

#[test]
fn search_batch_a_simulate_batch_over_the_deadline_lists_its_candidates_timed_out_with_the_check() {
    for (name, dir) in packs() {
        let document = space_of(&name)["document"].as_str().unwrap().to_string();
        let check = format!("stub-check-{name}.sh");
        let slow = slow_stub("simulate");
        let stubs = Stubs {
            check: &check,
            check_batch: true,
            simulate: Some((&slow, true)),
        };
        let pack = stubbed(&name, &dir, &stubs, None);
        let state = trusted(&pack, &format!("simulate-deadline-{name}"));
        let o = Options {
            deadline_seconds: 1,
            simulate: true,
            ..Options::default()
        };
        let started = Instant::now();
        let found = run::enumerate(&pack, &document, Some(&state), &o).unwrap();
        let took = started.elapsed();
        assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
        assert_eq!(found.variants.len(), 2, "{name}");
        for v in &found.variants {
            assert_eq!(v.score.state, CheckState::TimedOut, "{name}: {v:?}");
            assert_eq!(
                v.score.message.as_deref(),
                Some("the simulation ran over its deadline of 1 s and was killed"),
                "{name}"
            );
            assert!(
                v.score.findings.is_some(),
                "{name}: the check's findings stay"
            );
        }
        assert_eq!(found.runs, 4, "{name}: per verb its baseline and one batch");
    }
}

#[test]
fn search_batch_a_failed_batch_marks_its_candidates_failed_and_the_search_goes_on() {
    for (name, dir) in packs() {
        let (copy, document) = with_second_place(&name, &dir, "failed");
        let check = format!("stub-check-{name}.sh");
        let stubs = Stubs {
            check: &check,
            check_batch: true,
            simulate: None,
        };
        let counted = scratch(&format!("search-batch-starts-failed-{name}"));
        let mut pack = stubbed(&name, &copy, &stubs, Some(&counted));
        let tool = pack.manifest.tool.as_mut().unwrap();
        tool.verbs
            .check
            .as_mut()
            .unwrap()
            .batch
            .as_mut()
            .unwrap()
            .at = String::from("/zz_missing");
        let state = trusted(&pack, &format!("failed-{name}"));
        let found = run::enumerate(&pack, &document, Some(&state), &Options::default()).unwrap();
        assert_eq!(found.baseline.score.state, CheckState::Ran, "{name}");
        assert_eq!(
            found.variants.len(),
            11,
            "{name}: every candidate is listed"
        );
        for v in &found.variants {
            assert_eq!(v.score.state, CheckState::Failed, "{name}: {v:?}");
            let message = v.score.message.as_deref().unwrap_or("");
            assert!(message.contains("/zz_missing"), "{name}: {message}");
        }
        assert_eq!(found.runs, 4, "{name}");
        assert_eq!(found.stop.reason, "exhausted", "{name}");
        assert_eq!(
            starts(&counted.join("check")),
            lines(&[("single", 1), ("batch 4", 2), ("batch 3", 1)]),
            "{name}: each batch ran"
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

const ZZ_CHECK: &str = "args: [zz_one]\nexit: [0, 1]\nat: /zz_single\nerror: /zz_error\nvalid: { at: /zz_ok }\nfindings:\n  - { at: /zz_items, rule: \"{/zz_rule}\", gate: true, message: \"{/zz_text}\", subject: document }\nbatch: { args: [zz_many], limit: 3, at: /zz_all }\n";

const ZZ_SIMULATE: &str = "args: [zz_one]\nexit: [0, 3]\nat: /zz_single\nerror: /zz_error\nvalid: { at: /zz_ok }\nkpis: { at: /zz_kpis }\nbatch: { args: [zz_many], limit: 3, at: /zz_all }\n";

#[test]
fn search_batch_adapter_maps_each_entry_alone_and_fails_the_whole_run_otherwise() {
    let check: CheckAdapter = serde_yaml_ng::from_str(ZZ_CHECK).unwrap();
    let batch = check.batch.clone().expect("the batch is read");
    assert_eq!(
        (batch.args.clone(), batch.limit, batch.at.as_str()),
        (vec![String::from("zz_many")], 3, "/zz_all")
    );
    let answered = exit(
        1,
        json!({"zz_all": [
            {"zz_ok": true, "zz_items": []},
            {"zz_error": "zz refused"},
            {"zz_ok": false, "zz_items": [{"zz_rule": "zz_r", "zz_text": "zz t"}]}
        ]}),
    );
    let mapped = adapter::check_batch(&check, &batch, &answered, &[None, None, None]).unwrap();
    assert_eq!(mapped.len(), 3);
    match &mapped[0] {
        Mapped::Findings(f) => assert!(f.valid && f.findings.is_empty(), "{f:?}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(mapped[1], Mapped::Refused(String::from("zz refused")));
    match &mapped[2] {
        Mapped::Findings(f) => {
            assert!(!f.valid);
            assert_eq!(f.findings[0].rule, "zz_r");
        }
        other => panic!("{other:?}"),
    }

    let whole: [(&str, Exit); 4] = [
        (
            "exit 2",
            exit(
                2,
                json!({"zz_all": [{"zz_ok": true}, {"zz_ok": true}, {"zz_ok": true}]}),
            ),
        ),
        ("/zz_all", exit(0, json!({"zz_other": []}))),
        (
            "2 entries",
            exit(0, json!({"zz_all": [{"zz_ok": true}, {"zz_ok": true}]})),
        ),
        (
            "no JSON",
            Exit {
                code: Some(0),
                stdout: b"zz".to_vec(),
                stderr: String::new(),
            },
        ),
    ];
    for (says, run) in &whole {
        let why = adapter::check_batch(&check, &batch, run, &[None, None, None]).unwrap_err();
        assert!(why.contains(says), "{says}: {why}");
    }

    let simulate: SimulateAdapter = serde_yaml_ng::from_str(ZZ_SIMULATE).unwrap();
    let batch = simulate.batch.clone().expect("the batch is read");
    let answered = exit(
        0,
        json!({"zz_all": [
            {"zz_ok": true, "zz_kpis": {"zz_a": 1}},
            {"zz_error": "zz refused"},
            {"zz_ok": false, "zz_kpis": {}},
            {"zz_ok": true, "zz_kpis": {"zz_a": "zz"}}
        ]}),
    );
    let read = adapter::simulate_batch(&simulate, &batch, &answered, 4).unwrap();
    assert!(
        matches!(&read[0], Simulated::Values(v) if v.kpis["zz_a"] == serde_json::Number::from(1)),
        "{:?}",
        read[0]
    );
    assert_eq!(read[1], Simulated::Refused(String::from("zz refused")));
    assert!(matches!(read[2], Simulated::Refused(_)), "{:?}", read[2]);
    assert!(matches!(read[3], Simulated::Failed(_)), "{:?}", read[3]);
    for (says, run) in &whole {
        let why = adapter::simulate_batch(&simulate, &batch, run, 3).unwrap_err();
        assert!(why.contains(says), "{says}: {why}");
    }
}

#[test]
fn search_batch_schema_takes_a_batch_in_both_adapters_and_the_digest_covers_it() {
    for (name, dir) in packs() {
        let text = std::fs::read_to_string(super::common::manifest_of(&dir)).unwrap();
        let mut value: Value = serde_yaml_ng::from_str(&text).unwrap();
        let check_batch = serde_json::to_value(batch_of("check", &name)).unwrap();
        let mut simulate = serde_json::to_value(simulate_of(&name)).unwrap();
        simulate["batch"] = serde_json::to_value(batch_of("simulate", &name)).unwrap();
        value["tool"]["verbs"]["check"]["batch"] = check_batch.clone();
        value["tool"]["verbs"]["simulate"] = simulate;
        assert_eq!(
            schema_errors("metaspec-pack-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        let parsed = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let verbs = &parsed.tool.as_ref().unwrap().verbs;
        assert_eq!(
            verbs.check.as_ref().unwrap().batch.as_ref().unwrap().limit,
            4
        );
        assert_eq!(
            verbs
                .simulate
                .as_ref()
                .unwrap()
                .batch
                .as_ref()
                .unwrap()
                .limit,
            4
        );

        let refused = |change: &dyn Fn(&mut Value), why: &str| {
            for verb in ["check", "simulate"] {
                let mut wrong = value.clone();
                change(&mut wrong["tool"]["verbs"][verb]["batch"]);
                assert!(
                    !schema_errors("metaspec-pack-1.schema.json", &wrong).is_empty(),
                    "{name}: {verb}: {why}"
                );
                assert!(
                    manifest::parse(&serde_yaml_ng::to_string(&wrong).unwrap()).is_err(),
                    "{name}: {verb}: {why}"
                );
            }
        };
        refused(&|b| b["limit"] = json!(1), "a limit under 2");
        refused(
            &|b| b["limit"] = json!(manifest::BATCH_LIMIT_MAX + 1),
            "a limit over the most",
        );
        // The most a limit may be is the same in the schema and in the code.
        let schema: Value = serde_json::from_str(manifest::SCHEMA).unwrap();
        assert_eq!(
            schema["$defs"]["batch"]["properties"]["limit"]["maximum"],
            json!(manifest::BATCH_LIMIT_MAX)
        );
        let mut most = value.clone();
        most["tool"]["verbs"]["check"]["batch"]["limit"] = json!(manifest::BATCH_LIMIT_MAX);
        assert!(
            manifest::parse(&serde_yaml_ng::to_string(&most).unwrap()).is_ok(),
            "{name}: the most a limit may be"
        );
        refused(
            &|b| {
                b.as_object_mut().unwrap().remove("limit");
            },
            "no limit",
        );
        refused(&|b| b["zz_other"] = json!(true), "an unknown property");
        refused(&|b| b["at"] = json!("zz"), "a pointer without a slash");

        // A tool without a batch is written without one, so its digest is the one trusted
        // before; a batch changes the digest, and the pack is asked for trust again.
        let plain = load_changed(&dir, |_| {}).1.unwrap();
        let mut tool_section = plain.manifest.tool.clone().unwrap();
        let written = serde_json::to_value(&tool_section).unwrap();
        assert!(
            written["verbs"]["check"].get("batch").is_none(),
            "{name}: {written}"
        );
        let state = scratch(&format!("search-batch-digest-{name}"));
        tool::trust(&state, &plain.root, &tool_section).unwrap();
        tool_section.verbs.check.as_mut().unwrap().batch = Some(batch_of("check", &name));
        assert!(!tool::trusted(&state, &plain.root, &tool_section), "{name}");
    }
}
