//! Adversarial cases of the batch adapter (`story:search-batch-scoring`): a declared batch
//! gives the same result as one run per candidate, apart from `runs`.
//!
//! Every run is on a fixture pack with a copy of its manifest whose tool is `sh` and the stubs of
//! `fixtures/search/`, sometimes behind a wrapper this file writes into its scratch directory: a
//! wrapper that sleeps at its n-th start, or one that hides the documents holding a marked value
//! `zz_refuse` from the stub, so that the stub refuses them as it refuses a missing document. No
//! word of a pack is written here.

use super::common::{load_changed, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::{Batch, SimulateAdapter};
use metaspec_core::search::result::{self, SearchResult};
use metaspec_core::search::run::{self, Options};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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

fn batch_of(verb: &str, name: &str) -> Batch {
    let path = repo().join(format!("fixtures/search/batch-{verb}-{name}.yaml"));
    serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn simulate_of(name: &str) -> SimulateAdapter {
    let path = repo().join(format!("fixtures/search/simulate-{name}.yaml"));
    serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A wrapper that counts its starts in the file of its first argument and sleeps 10 s at the
/// start named by its second, then runs the rest of its arguments with `sh`.
const ZZ_NTH_SLEEP: &str = "count=$1\nnth=$2\nshift 2\nn=0\n[ -f \"$count\" ] && n=$(cat \"$count\")\nn=$((n + 1))\nprintf '%s\\n' \"$n\" >\"$count\"\n[ \"$n\" = \"$nth\" ] && sleep 10\nexec sh \"$@\"\n";

/// A wrapper that names every document holding `value: zz_refuse` by a path that does not
/// exist, then runs its arguments with `sh`: the stub refuses that document as a missing one.
const ZZ_REFUSE: &str = "for a do\n  shift\n  if [ -f \"$a\" ] && grep -q 'value: zz_refuse' \"$a\"; then\n    a=\"$a.zz_missing\"\n  fi\n  set -- \"$@\" \"$a\"\ndone\nexec sh \"$@\"\n";

fn wrapper(dir: &Path, file: &str, text: &str) -> String {
    let path = dir.join(file);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// A copy of a fixture pack whose marked document has a second place, the field `zz_second` of
/// the part of the first place, marked `{value, vary}`.
fn with_place(name: &str, dir: &Path, tag: &str, value: Value, vary: Value) -> (PathBuf, String) {
    let space = space_of(name);
    let document = space["document"].as_str().unwrap().to_string();
    let part = space["places"][0]["subject"]
        .as_str()
        .unwrap()
        .strip_prefix("part:")
        .unwrap()
        .to_string();
    let copy = scratch(&format!("search-batch-adv-{tag}-{name}")).join(name);
    super::common::copy_dir(dir, &copy);
    let text = std::fs::read_to_string(copy.join(&document)).unwrap();
    let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    doc["parts"][&part]["zz_second"] = json!({ "value": value, "vary": vary });
    std::fs::write(
        copy.join(&document),
        serde_yaml_ng::to_string(&doc).unwrap(),
    )
    .unwrap();
    (copy, document)
}

/// The tool of a search: the words before each verb's own arguments (a wrapper and the stub,
/// or the stub), and each verb's batch limit, none for no batch.
struct Tool {
    check: Vec<String>,
    check_limit: Option<u64>,
    simulate: Option<(Vec<String>, Option<u64>)>,
}

fn joined(prefix: &[String], rest: Vec<String>) -> Vec<String> {
    let mut all = prefix.to_vec();
    all.extend(rest);
    all
}

fn stubbed(name: &str, dir: &Path, t: &Tool) -> Pack {
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        let check = tool.verbs.check.as_mut().expect("a check adapter");
        check.args = joined(&t.check, std::mem::take(&mut check.args));
        check.batch = t.check_limit.map(|limit| {
            let b = batch_of("check", name);
            Batch {
                args: joined(&t.check, b.args),
                limit,
                at: b.at,
            }
        });
        if let Some((prefix, limit)) = &t.simulate {
            let mut s = simulate_of(name);
            s.args = joined(prefix, s.args);
            s.batch = limit.map(|limit| {
                let b = batch_of("simulate", name);
                Batch {
                    args: joined(prefix, b.args),
                    limit,
                    at: b.at,
                }
            });
            tool.verbs.simulate = Some(s);
        }
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    pack.expect("the pack loads")
}

fn search(
    name: &str,
    dir: &Path,
    document: &str,
    t: &Tool,
    o: &Options,
    tag: &str,
) -> SearchResult {
    let pack = stubbed(name, dir, t);
    let state = scratch(&format!("search-batch-adv-state-{tag}-{name}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    run::enumerate(&pack, document, Some(&state), o)
        .unwrap_or_else(|why| panic!("{name}: the search runs: {why}"))
}

fn outcomes(found: &SearchResult) -> Vec<(CheckState, Option<String>)> {
    found
        .variants
        .iter()
        .map(|v| (v.score.state, v.score.message.clone()))
        .collect()
}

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

/// A simulation the tool refuses: the simulate stub refuses a document it cannot read with its
/// entry's `error` text, alone with an exit code outside the adapter's `exit`, in its batch mode
/// as an entry of an answer with exit 0, as the story's contract asks. One run per candidate and
/// the batch must give that candidate the same state and message.
#[test]
fn search_batch_adv_a_simulation_the_tool_refuses_scores_as_one_run_per_candidate() {
    for (name, dir) in packs() {
        let (copy, document) = with_place(
            &name,
            &dir,
            "refuse",
            json!("zz_keep"),
            json!(["zz_keep", "zz_refuse"]),
        );
        let wrappers = scratch(&format!("search-batch-adv-refuse-wrap-{name}"));
        let refuse = wrapper(&wrappers, "zz_refuse.sh", ZZ_REFUSE);
        let check = vec![stub(&format!("stub-check-{name}.sh"))];
        let simulate = vec![refuse, stub(&format!("stub-simulate-{name}.sh"))];
        let o = Options {
            simulate: true,
            ..Options::default()
        };
        let single = Tool {
            check: check.clone(),
            check_limit: None,
            simulate: Some((simulate.clone(), None)),
        };
        let batched = Tool {
            check,
            check_limit: None,
            simulate: Some((simulate, Some(4))),
        };
        let one = search(&name, &copy, &document, &single, &o, "refuse-single");
        let many = search(&name, &copy, &document, &batched, &o, "refuse-batch");
        assert_eq!(one.variants.len(), 5, "{name}: 6 points, 5 candidates");
        assert!(
            one.variants
                .iter()
                .any(|v| v.score.state != CheckState::Ran),
            "{name}: the simulation refuses some candidate: {:?}",
            outcomes(&one)
        );
        assert_eq!(
            outcomes(&many),
            outcomes(&one),
            "{name}: batched (left) against one run per candidate (right)"
        );
        same_apart_from_runs(&name, &many, &one);
    }
}

/// The time limit cuts the simulation of the first candidate, whose check ran in a batch with
/// the second. One run per candidate stops there, with that candidate alone; the batch lists the
/// second candidate too, with a simulation that never ran.
#[test]
fn search_batch_adv_after_a_simulation_cut_by_the_time_limit_no_later_candidate_is_listed() {
    for (name, dir) in packs() {
        let document = space_of(&name)["document"].as_str().unwrap().to_string();
        let o = Options {
            simulate: true,
            time_limit_seconds: 1,
            ..Options::default()
        };
        let run_with = |check_limit: Option<u64>, tag: &str| {
            let wrappers = scratch(&format!("search-batch-adv-cut-wrap-{tag}-{name}"));
            let sleepy = wrapper(&wrappers, "zz_nth_sleep.sh", ZZ_NTH_SLEEP);
            let count = wrappers.join("zz_count").to_string_lossy().into_owned();
            let t = Tool {
                check: vec![stub(&format!("stub-check-{name}.sh"))],
                check_limit,
                // The baseline's simulation is start 1; the first candidate's is start 2.
                simulate: Some((
                    vec![
                        sleepy,
                        count,
                        String::from("2"),
                        stub(&format!("stub-simulate-{name}.sh")),
                    ],
                    None,
                )),
            };
            let started = Instant::now();
            let found = search(&name, &dir, &document, &t, &o, tag);
            let took = started.elapsed();
            assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
            found
        };
        let one = run_with(None, "cut-single");
        let many = run_with(Some(4), "cut-batch");
        assert_eq!(one.stop.reason, "deadline", "{name}");
        assert_eq!(
            outcomes(&many),
            outcomes(&one),
            "{name}: batched check (left) against one run per candidate (right)"
        );
        same_apart_from_runs(&name, &many, &one);
    }
}

/// Twelve points, the check in batches of 4, the simulation in batches of 2: the time limit cuts
/// the first simulate batch. Its two candidates are listed `timed_out`; the next batch of the
/// group must not be listed with a simulation that never ran.
#[test]
fn search_batch_adv_after_a_simulate_batch_cut_by_the_time_limit_no_later_batch_is_listed() {
    for (name, dir) in packs() {
        let (copy, document) = with_place(&name, &dir, "cut2", json!(1), json!([1, 2, 3, 4]));
        let wrappers = scratch(&format!("search-batch-adv-cut2-wrap-{name}"));
        let sleepy = wrapper(&wrappers, "zz_nth_sleep.sh", ZZ_NTH_SLEEP);
        let count = wrappers.join("zz_count").to_string_lossy().into_owned();
        let t = Tool {
            check: vec![stub(&format!("stub-check-{name}.sh"))],
            check_limit: Some(4),
            simulate: Some((
                vec![
                    sleepy,
                    count,
                    String::from("2"),
                    stub(&format!("stub-simulate-{name}.sh")),
                ],
                Some(2),
            )),
        };
        let o = Options {
            simulate: true,
            time_limit_seconds: 1,
            ..Options::default()
        };
        let started = Instant::now();
        let found = search(&name, &copy, &document, &t, &o, "cut2");
        let took = started.elapsed();
        assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
        assert_eq!(found.stop.reason, "deadline", "{name}");
        let never: Vec<String> = found
            .variants
            .iter()
            .filter(|v| {
                v.score
                    .message
                    .as_deref()
                    .is_some_and(|m| m.contains("passed before the simulation ran"))
            })
            .map(|v| v.id.clone())
            .collect();
        assert_eq!(
            never,
            Vec::<String>::new(),
            "{name}: candidates listed after the cut: {:?}",
            outcomes(&found)
        );
        assert_eq!(
            found.variants.len(),
            2,
            "{name}: the cut batch's two candidates: {:?}",
            outcomes(&found)
        );
    }
}
