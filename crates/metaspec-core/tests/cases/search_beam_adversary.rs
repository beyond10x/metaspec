//! Adversarial cases of beam search (`metaspec_core::search::beam`), driven from the words of its
//! story: a width wider than the front keeps the front as scored and draws nothing (`seed` null);
//! width 1 leaves the local top where hill climbing stops; a round without a feasible candidate is
//! ranked by `search::order::better` before the seeded order breaks a tie; the budget cuts a
//! round; a neighbour killed at its deadline is scored once and is no beam member; the time limit
//! stops the round it cuts; a declared `batch` scores a round in one run.
//!
//! Every run is on the grid of `search_climb.rs` / `search_beam.rs`: a scratch copy of the marked
//! document of a fixture pack with place A and place B, each `{ value: 0, vary: { min: 0, max: 3,
//! step: 1 } }`, point n = 4a + b, and `sh fixtures/search/stub-check-grid.sh <pack>` as the
//! check, or a wrapper of it written into the test's scratch directory. Only the names the story
//! itself gives the grid (the places A) are written here.

use super::common::{copy_dir, load_changed, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::CheckAdapter;
use metaspec_core::search::beam::{self, Beam};
use metaspec_core::search::result::{self, Edit, Strategy};
use metaspec_core::search::run::{Options, StopReason};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Place A of the grid per fixture pack, as the story names it.
const PLACE_A: [(&str, &str, &str); 2] = [
    ("harbor", "lone_berth", "reach"),
    ("orchard", "apple", "age"),
];

struct Grid {
    name: String,
    copy: PathBuf,
    document: String,
    a: (String, String),
    b: (String, String),
}

/// The grid of the story in a scratch copy of the fixture pack `name`.
fn grid(name: &str, dir: &Path, tag: &str) -> Grid {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    let space: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let document = space["document"].as_str().unwrap().to_string();
    let place = &space["places"][0];
    let b_part = place["subject"]
        .as_str()
        .unwrap()
        .strip_prefix("part:")
        .unwrap()
        .to_string();
    let b_path = place["path"].as_str().unwrap().to_string();
    let (_, a_part, a_path) = PLACE_A.iter().find(|(p, _, _)| *p == name).unwrap();
    let copy = scratch(&format!("search-beam-adv-{tag}-{name}")).join(name);
    copy_dir(dir, &copy);
    let text = std::fs::read_to_string(copy.join(&document)).unwrap();
    let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    let marker = json!({ "value": 0, "vary": { "min": 0, "max": 3, "step": 1 } });
    doc["parts"][*a_part][*a_path] = marker.clone();
    doc["parts"][&b_part][&b_path] = marker;
    std::fs::write(
        copy.join(&document),
        serde_yaml_ng::to_string(&doc).unwrap(),
    )
    .unwrap();
    Grid {
        name: name.to_string(),
        copy,
        document,
        a: (format!("part:{a_part}"), a_path.to_string()),
        b: (format!("part:{b_part}"), b_path),
    }
}

/// The grid stub of `fixtures/search/`.
fn grid_stub() -> PathBuf {
    repo().join("fixtures/search/stub-check-grid.sh")
}

/// The shell text that reads the marked value of `field` from the document `$2`.
fn marked(field: &str) -> String {
    format!(
        "$(tr '\\n' ' ' <\"$2\" | tr -d \"'\\\"\" | sed -n \"s/.*[ {{]{field}:[ {{]*value: *\\([^ ,}}]*\\).*/\\1/p\")"
    )
}

/// A wrapper of the grid stub in the scratch directory `tag`: `cases` is the body of a shell
/// `case "$a$b" in ... esac` tried first; every other point is the grid stub.
fn wrapper(g: &Grid, tag: &str, cases: &str) -> PathBuf {
    let dir = scratch(&format!("search-beam-adv-script-{tag}-{}", g.name));
    let script = dir.join("zz_wrapper.sh");
    let text = format!(
        "a={}\nb={}\ncase \"$a$b\" in\n{cases}\nesac\nexec sh '{}' \"$@\"\n",
        marked(&g.a.1),
        marked(&g.b.1),
        grid_stub().to_string_lossy()
    );
    std::fs::write(&script, text).unwrap();
    script
}

/// A wrapper of the grid stub that runs `sleep 5` at the point (a, b) = `at` first.
fn slow_at(g: &Grid, tag: &str, at: (u64, u64)) -> PathBuf {
    wrapper(g, tag, &format!("{}{}) sleep 5 ;;", at.0, at.1))
}

/// A batch wrapper of the grid stub: `<pack> <file>...` answers a list, one grid answer per file.
fn batch_stub(g: &Grid, tag: &str) -> PathBuf {
    let dir = scratch(&format!("search-beam-adv-batch-{tag}-{}", g.name));
    let script = dir.join("zz_batch.sh");
    let text = format!(
        "pack=$1\nshift\nprintf '['\nsep=''\nfor d in \"$@\"; do\n  printf '%s' \"$sep\"\n  sh '{}' \"$pack\" \"$d\" | tr -d '\\n'\n  sep=','\ndone\nprintf ']\\n'\n",
        grid_stub().to_string_lossy()
    );
    std::fs::write(&script, text).unwrap();
    script
}

/// The copy of the grid's pack whose check is `sh <script> <pack>`, with a check `batch` of
/// limit 4 when given.
fn with_stub(g: &Grid, script: &Path, batch: Option<&Path>) -> Pack {
    let mut adapter = json!({
        "args": [script.to_string_lossy(), g.name],
        "error": "/error",
        "valid": { "at": "/valid" },
        "kpis": "/kpis",
        "findings": [{
            "at": "/findings",
            "rule": "{/rule}",
            "gate": true,
            "message": "{/message}",
            "subject": "document",
        }],
    });
    if let Some(b) = batch {
        adapter["batch"] = json!({ "args": [b.to_string_lossy(), g.name], "limit": 4 });
    }
    let check: CheckAdapter = serde_json::from_value(adapter).expect("a check adapter");
    let (report, pack) = load_changed(&g.copy, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
    });
    assert!(report.valid, "{}: {:?}", g.name, report.errors);
    pack.expect("the pack loads")
}

/// One beam search, its result validated by `result::write`.
fn beamed(g: &Grid, pack: &Pack, tag: &str, options: &Options, width: u64) -> Beam {
    let state = scratch(&format!("search-beam-adv-state-{tag}-{}", g.name));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    let found = beam::beam_search(pack, &g.document, Some(&state), options, width)
        .unwrap_or_else(|why| panic!("{}: the beam search runs: {why}", g.name));
    result::write(&found.result).unwrap_or_else(|i| panic!("{}: {i:?}", g.name));
    found
}

/// The grid points n = 4a + b of a search's variants, in the order scored.
fn points(g: &Grid, found: &Beam) -> Vec<u64> {
    found
        .result
        .variants
        .iter()
        .map(|v| {
            let (mut a, mut b) = (0, 0);
            for edit in &v.edits.edits {
                let Edit::SetField {
                    subject,
                    path,
                    value,
                } = edit
                else {
                    panic!("{}: a set_field, not {edit:?}", g.name);
                };
                let place = (subject.clone(), path.clone());
                let n = value.as_u64().expect("a grid value");
                if place == g.a {
                    a = n;
                } else if place == g.b {
                    b = n;
                } else {
                    panic!("{}: an edit of no grid place: {edit:?}", g.name);
                }
            }
            4 * a + b
        })
        .collect()
}

fn beams(want: &[&[u64]]) -> Vec<Vec<u64>> {
    want.iter().map(|b| b.to_vec()).collect()
}

fn ids(r: &[&str]) -> Option<Vec<String>> {
    Some(r.iter().map(|s| s.to_string()).collect())
}

/// The story: "when that front is larger than `--beam-width` it is put in the order of
/// `search::rng::shuffle` ... and the first `--beam-width` are kept"; a front not larger is the
/// next beam as it is, in the order scored, and draws nothing; the design: the result writes
/// "`seed` when a shuffle drew". Width 4, seed 2: no front is wider than 4, so the beams are the
/// fronts as scored, every point is scored (`exhausted`), and `seed` is null. Every case of the
/// unit asserts `seed` 2; a search that always wrote the seed would pass them.
#[test]
fn search_beam_adv_a_width_wider_than_every_front_keeps_it_as_scored_and_writes_no_seed() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "wide");
        let pack = with_stub(&g, &grid_stub(), None);
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let found = beamed(&g, &pack, "wide", &options, 4);
        let r = &found.result;
        assert_eq!(
            points(&g, &found),
            [1, 4, 2, 5, 8, 3, 6, 9, 12, 7, 10, 11, 14, 13, 15],
            "{name}"
        );
        assert_eq!(
            found.beams,
            beams(&[&[0], &[1, 4], &[2, 5, 8], &[6], &[10], &[14], &[15]]),
            "{name}: the fronts, uncut"
        );
        assert_eq!(r.stop.reason, "exhausted", "{name}");
        assert_eq!(r.runs, 16, "{name}");
        assert_eq!(r.seed, None, "{name}: no shuffle drew");
        assert_eq!(r.beam_width, Some(4), "{name}");
        assert_eq!(r.strategy, Some(Strategy::Beam), "{name}");
        assert_eq!(r.front, ids(&["v15"]), "{name}");
        assert_eq!(r.best.as_deref(), Some("v15"), "{name}");
    }
}

/// The story's context: beam search keeps candidates "so that a search can leave a local top",
/// and its rule takes the front of the round even below the beam it leaves. Width 1, seed 2 on
/// the valid grid: round 1 cuts `[p1, p4]` to `[p4]` (r1 mod 2 = 0), round 2 cuts `[p5, p8]` to
/// `[p8]` (r2 mod 2 = 0), then p9 (1, below the 3 of p8), p10, p14, p15; round 7 has no
/// candidate. Hill climbing with seed 2 stops on p4 (case 2 of `story:search-hill-climb`).
#[test]
fn search_beam_adv_width_1_leaves_the_local_top_where_hill_climbing_stops() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "width-1");
        let pack = with_stub(&g, &grid_stub(), None);
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let found = beamed(&g, &pack, "width-1", &options, 1);
        let r = &found.result;
        assert_eq!(
            points(&g, &found),
            [1, 4, 5, 8, 9, 12, 10, 13, 6, 11, 14, 15],
            "{name}"
        );
        assert_eq!(
            found.beams,
            beams(&[&[0], &[4], &[8], &[9], &[10], &[14], &[15]]),
            "{name}"
        );
        assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(r.runs, 13, "{name}");
        assert_eq!(r.seed, Some(2), "{name}");
        assert_eq!(r.best.as_deref(), Some("v12"), "{name}");
    }
}

/// Mutant: the round without a feasible candidate takes the first `--beam-width` of the shuffled
/// order and skips the ranking by `search::order::better`. The unit's case 3 has a tie in that
/// round (p1 and p4 with 1 gated finding each), so both rules give `[p4]` and the suite stays
/// green. Here p1 answers 1 gated finding and p4 2: the shuffle (r1 mod 2 = 0) gives `[p4, p1]`,
/// p1 beats p4 (fewer gated findings), so the next beam is `[p1]`; round 2 cuts `[p2, p5]` to
/// `[p5]` (r2 mod 2 = 0), then p6, p10, p14, p15.
#[test]
fn search_beam_adv_a_round_without_a_feasible_candidate_is_ranked_before_the_seed_decides() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "ranked");
        let one = r#"{"rule": "zz_one", "message": "zz_one"}"#;
        let two =
            r#"{"rule": "zz_one", "message": "zz_one"}, {"rule": "zz_two", "message": "zz_two"}"#;
        let say = |findings: &str| {
            format!("printf '%s\\n' '{{\"valid\": false, \"findings\": [{findings}]}}'; exit 0")
        };
        let cases = format!("00 | 10) {} ;;\n01) {} ;;", say(two), say(one));
        let script = wrapper(&g, "ranked", &cases);
        let pack = with_stub(&g, &script, None);
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let found = beamed(&g, &pack, "ranked", &options, 1);
        let r = &found.result;
        assert_eq!(r.baseline.score.gated, Some(2), "{name}: the original");
        assert_eq!(
            (r.variants[0].score.gated, r.variants[1].score.gated),
            (Some(1), Some(2)),
            "{name}: p1 and p4"
        );
        assert_eq!(
            found.beams,
            beams(&[&[0], &[1], &[5], &[6], &[10], &[14], &[15]]),
            "{name}: p1 ranks above p4 whatever the seeded order"
        );
        assert_eq!(
            points(&g, &found),
            [1, 4, 2, 5, 6, 9, 7, 10, 11, 14, 13, 15],
            "{name}"
        );
        assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(r.runs, 13, "{name}");
    }
}

/// The story: the round is scored through `search::run::score_points`, which "stops when the
/// budget is used ... the first points up to the budget are scored", and the next beam is made
/// from "the candidates scored in this round". Width 4, seed 2, budget 4: round 2 has p2, p5, p8
/// and 2 of the budget left, so it scores p2 and p5, and the next beam is `[p2, p5]`, without p8.
#[test]
fn search_beam_adv_the_budget_cuts_a_round_and_the_beam_holds_only_what_it_scored() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "budget-4");
        let pack = with_stub(&g, &grid_stub(), None);
        let options = Options {
            seed: 2,
            budget: 4,
            ..Options::default()
        };
        let found = beamed(&g, &pack, "budget-4", &options, 4);
        let r = &found.result;
        assert_eq!(points(&g, &found), [1, 4, 2, 5], "{name}");
        assert_eq!(
            found.beams,
            beams(&[&[0], &[1, 4], &[2, 5]]),
            "{name}: p8 is not scored"
        );
        assert_eq!(r.stop.reason, StopReason::Budget.word(), "{name}");
        assert_eq!(r.runs, 5, "{name}");
        assert_eq!(r.seed, None, "{name}");
        assert_eq!(r.front, ids(&["v1", "v2", "v3", "v4"]), "{name}");
        assert_eq!(r.best, None, "{name}");
    }
}

/// The story: "The baseline and the members of earlier beams are not candidates again", a point
/// is scored once, and the front holds feasible candidates only. Width 2, seed 2, a deadline of
/// 1 s, p4 sleeping past it: round 1 scores p1 (3) and p4 (`timed_out`); the front is `[p1]`.
/// p4 is a neighbour of p5 in round 3 and is not scored again; p8 and p12 are never reached, so
/// the search ends `no_better_neighbour` with 2 points unscored. No front is wider than 2, so no
/// shuffle draws.
#[test]
fn search_beam_adv_a_neighbour_killed_at_its_deadline_is_scored_once_and_never_in_a_beam() {
    let (name, dir) = packs().remove(0);
    let g = grid(&name, &dir, "deadline");
    let script = slow_at(&g, "deadline", (1, 0));
    let pack = with_stub(&g, &script, None);
    let options = Options {
        seed: 2,
        deadline_seconds: 1,
        ..Options::default()
    };
    let found = beamed(&g, &pack, "deadline", &options, 2);
    let r = &found.result;
    assert_eq!(
        points(&g, &found),
        [1, 4, 2, 5, 3, 6, 9, 7, 10, 11, 14, 13, 15],
        "{name}"
    );
    assert_eq!(
        r.variants[1].score.state,
        CheckState::TimedOut,
        "{name}: p4"
    );
    assert_eq!(
        found.beams,
        beams(&[&[0], &[1], &[2, 5], &[6], &[10], &[14], &[15]]),
        "{name}"
    );
    assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
    assert_eq!(r.runs, 14, "{name}");
    assert_eq!(r.seed, None, "{name}");
    assert_eq!(r.front, ids(&["v13"]), "{name}");
    assert_eq!(r.best.as_deref(), Some("v13"), "{name}");
}

/// The story: `search::run::stop_reason` decides after each round and `deadline` comes first. A
/// time limit of 1 s with p4 sleeping past it: round 1 scores p1, then p4 is cut at the time
/// limit; the search stops with `deadline` after round 1.
#[test]
fn search_beam_adv_the_time_limit_mid_round_stops_after_that_round() {
    let (name, dir) = packs().remove(0);
    let g = grid(&name, &dir, "limit");
    let script = slow_at(&g, "limit", (1, 0));
    let pack = with_stub(&g, &script, None);
    let options = Options {
        seed: 2,
        time_limit_seconds: 1,
        ..Options::default()
    };
    let found = beamed(&g, &pack, "limit", &options, 2);
    let r = &found.result;
    assert_eq!(points(&g, &found), [1, 4], "{name}");
    assert_eq!(r.variants[1].score.state, CheckState::TimedOut, "{name}");
    assert_eq!(r.stop.reason, StopReason::Deadline.word(), "{name}");
    assert_eq!(found.beams, beams(&[&[0], &[1]]), "{name}");
    assert_eq!(r.runs, 3, "{name}");
}

/// The story: "`--simulate` and a declared `batch` apply as in bounded enumeration (one batch run
/// per verb per round where the round fits the limit)". Case 1 with a check batch of limit 4: the
/// rounds hold 2, 3, 4, 2, 2 and 2 candidates, each within the limit, so the same variants and
/// beams as case 1, and one run for the baseline and one per round.
#[test]
fn search_beam_adv_a_declared_batch_scores_each_round_in_one_run() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "batch");
        let batch = batch_stub(&g, "batch");
        let pack = with_stub(&g, &grid_stub(), Some(&batch));
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let found = beamed(&g, &pack, "batch", &options, 2);
        let r = &found.result;
        assert_eq!(
            points(&g, &found),
            [1, 4, 2, 5, 8, 3, 6, 9, 12, 7, 10, 11, 14, 13, 15],
            "{name}: as case 1"
        );
        assert_eq!(
            found.beams,
            beams(&[&[0], &[1, 4], &[8, 2], &[6], &[10], &[14], &[15]]),
            "{name}"
        );
        assert_eq!(r.stop.reason, "exhausted", "{name}");
        assert_eq!(
            r.runs, 7,
            "{name}: the baseline, then one batch run per round"
        );
    }
}
