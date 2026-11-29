//! Adversarial cases of hill climbing (`metaspec_core::search::climb`), driven from the words of
//! its story: every step scores through the one scoring path (a declared `batch` included), a
//! neighbour whose run did not answer is scored once and never ranks above an answer, the time
//! limit stops a step before it moves, a climb that scores every point ends `exhausted` and a
//! climb that never shuffles two neighbours writes `seed` null, and `best` is written for a climb
//! that reaches a single top.
//!
//! Every run is on the grid of `search_climb.rs`: a scratch copy of the marked document of a
//! fixture pack with place A and place B, and `sh fixtures/search/stub-check-grid.sh <pack>` as
//! the check, or a wrapper of it written into the test's scratch directory. Only the names the
//! story itself gives the grid (the places A) are written here.

use super::common::{copy_dir, load_changed, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::CheckAdapter;
use metaspec_core::search::climb::{self, Climb};
use metaspec_core::search::result::{self, Edit};
use metaspec_core::search::run::{Options, StopReason};
use metaspec_core::search::score::{self, Direction};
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

/// The grid of a fixture pack with place A marked `a` and place B marked `b`.
fn grid(name: &str, dir: &Path, tag: &str, a: Value, b: Value) -> Grid {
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
    let copy = scratch(&format!("search-climb-adv-{tag}-{name}")).join(name);
    copy_dir(dir, &copy);
    let text = std::fs::read_to_string(copy.join(&document)).unwrap();
    let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    doc["parts"][*a_part][*a_path] = a;
    doc["parts"][&b_part][&b_path] = b;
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

/// The grid of the story: both places `{ value: 0, vary: { min: 0, max: 3, step: 1 } }`.
fn story_grid(name: &str, dir: &Path, tag: &str) -> Grid {
    let marker = json!({ "value": 0, "vary": { "min": 0, "max": 3, "step": 1 } });
    grid(name, dir, tag, marker.clone(), marker)
}

/// The grid stub of `fixtures/search/`.
fn grid_stub() -> PathBuf {
    repo().join("fixtures/search/stub-check-grid.sh")
}

/// A wrapper of the grid stub in the scratch directory `tag`: at the point (a, b) = `at` it runs
/// `sleep 5` first; elsewhere it is the grid stub.
fn slow_at(g: &Grid, tag: &str, at: (u64, u64)) -> PathBuf {
    let dir = scratch(&format!("search-climb-adv-script-{tag}-{}", g.name));
    let script = dir.join("zz_slow_at.sh");
    let marked = |field: &str| {
        format!(
            "$(tr '\\n' ' ' <\"$2\" | tr -d \"'\\\"\" | sed -n \"s/.*[ {{]{field}:[ {{]*value: *\\([^ ,}}]*\\).*/\\1/p\")"
        )
    };
    let text = format!(
        "a={}\nb={}\nif [ \"$a$b\" = \"{}{}\" ]; then sleep 5; fi\nexec sh '{}' \"$@\"\n",
        marked(&g.a.1),
        marked(&g.b.1),
        at.0,
        at.1,
        grid_stub().to_string_lossy()
    );
    std::fs::write(&script, text).unwrap();
    script
}

/// A batch wrapper of the grid stub: `<pack> <file>...` answers a list, one grid answer per file.
fn batch_stub(g: &Grid, tag: &str) -> PathBuf {
    let dir = scratch(&format!("search-climb-adv-batch-{tag}-{}", g.name));
    let script = dir.join("zz_batch.sh");
    let text = format!(
        "pack=$1\nshift\nprintf '['\nsep=''\nfor d in \"$@\"; do\n  printf '%s' \"$sep\"\n  sh '{}' \"$pack\" \"$d\" | tr -d '\\n'\n  sep=','\ndone\nprintf ']\\n'\n",
        grid_stub().to_string_lossy()
    );
    std::fs::write(&script, text).unwrap();
    script
}

/// The copy of the grid's pack whose check is `sh <script> <pack>`, with `batch` when given.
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

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-climb-adv-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// One climb, its result validated by `result::write`.
fn climbed(g: &Grid, pack: &Pack, tag: &str, options: &Options) -> Climb {
    let state = trusted(pack, &format!("{tag}-{}", g.name));
    let found = climb::hill_climb(pack, &g.document, Some(&state), options)
        .unwrap_or_else(|why| panic!("{}: the climb runs: {why}", g.name));
    result::write(&found.result).unwrap_or_else(|i| panic!("{}: {i:?}", g.name));
    found
}

/// The (a, b) of a variant's edits, a place without an edit at its original `orig`.
fn at_of(g: &Grid, edits: &[Edit], orig: (u64, u64)) -> (u64, u64) {
    let (mut a, mut b) = orig;
    for edit in edits {
        let Edit::SetField {
            subject,
            path,
            value,
        } = edit
        else {
            panic!("{}: a set_field, not {edit:?}", g.name);
        };
        let place = (subject.clone(), path.clone());
        let v = value.as_u64().expect("a grid value");
        if place == g.a {
            a = v;
        } else if place == g.b {
            b = v;
        } else {
            panic!("{}: an edit of no grid place: {edit:?}", g.name);
        }
    }
    (a, b)
}

/// The grid points n = 4a + b of a climb's variants, on the story's grid.
fn points(g: &Grid, found: &Climb) -> Vec<u64> {
    found
        .result
        .variants
        .iter()
        .map(|v| {
            let (a, b) = at_of(g, &v.edits.edits, (0, 0));
            4 * a + b
        })
        .collect()
}

fn ids(r: &[&str]) -> Option<Vec<String>> {
    Some(r.iter().map(|s| s.to_string()).collect())
}

/// The story: each step scores its neighbourhood "through `search::run::score_points` ... in one
/// batch run per verb where the manifest declares a `batch` and the neighbourhood fits its
/// limit". Case 1 with a check batch of limit 4: the same variants, and one run for the baseline
/// and one per step.
#[test]
fn search_climb_adv_a_declared_batch_scores_each_neighbourhood_in_one_run() {
    for (name, dir) in packs() {
        let g = story_grid(&name, &dir, "batch");
        let batch = batch_stub(&g, "batch");
        let pack = with_stub(&g, &grid_stub(), Some(&batch));
        let options = Options {
            seed: 1,
            ..Options::default()
        };
        let found = climbed(&g, &pack, "batch", &options);
        assert_eq!(points(&g, &found), [1, 4, 2, 5], "{name}: as case 1");
        assert_eq!(found.path, [0, 1], "{name}");
        assert_eq!(found.result.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(
            found.result.runs, 3,
            "{name}: the baseline, then one batch run per step"
        );
    }
}

/// The story: "A point scored once is not scored again", and a candidate that did not answer
/// ranks below one that did (`search::order::better`). Seed 2 on the grid with p4 killed at a
/// deadline of 1 s: p4 is a `timed_out` variant, never better than the feasible original, so the
/// climb moves to p1, scores p2 and p5 and stops at the plateau; p4 is not scored again.
#[test]
fn search_climb_adv_a_neighbour_killed_at_its_deadline_is_scored_once_and_ranks_below() {
    let (name, dir) = packs().remove(0);
    let g = story_grid(&name, &dir, "deadline");
    let script = slow_at(&g, "deadline", (1, 0));
    let pack = with_stub(&g, &script, None);
    let options = Options {
        seed: 2,
        deadline_seconds: 1,
        ..Options::default()
    };
    let found = climbed(&g, &pack, "deadline", &options);
    let r = &found.result;
    assert_eq!(points(&g, &found), [1, 4, 2, 5], "{name}");
    assert_eq!(
        r.variants[1].score.state,
        CheckState::TimedOut,
        "{name}: p4"
    );
    assert_eq!(
        found.path,
        [0, 1],
        "{name}: the move skips the timed-out p4"
    );
    assert_eq!(r.runs, 5, "{name}");
    assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
    assert_eq!(
        r.front,
        ids(&["v1", "v3", "v4"]),
        "{name}: p4 is not feasible"
    );
    assert_eq!(r.best, None, "{name}");
}

/// The story: "a move is made only when [stop_reason] returns `None`", and `deadline` comes first.
/// Seed 1 with a time limit of 1 s and p4 sleeping past it: step 1 scores p1, then p4 is cut at
/// the time limit; p1 is better than the original, but the step stops with `deadline` and makes
/// no move.
#[test]
fn search_climb_adv_the_time_limit_mid_step_stops_before_the_move() {
    let (name, dir) = packs().remove(0);
    let g = story_grid(&name, &dir, "limit");
    let script = slow_at(&g, "limit", (1, 0));
    let pack = with_stub(&g, &script, None);
    let options = Options {
        seed: 1,
        time_limit_seconds: 1,
        ..Options::default()
    };
    let found = climbed(&g, &pack, "limit", &options);
    let r = &found.result;
    assert_eq!(points(&g, &found), [1, 4], "{name}");
    assert_eq!(r.variants[1].score.state, CheckState::TimedOut, "{name}");
    assert_eq!(r.stop.reason, StopReason::Deadline.word(), "{name}");
    assert_eq!(found.path, [0], "{name}: no move after the time limit");
    assert_eq!(r.runs, 3, "{name}");
}

/// The story: "A climb that ends with every point scored ends `exhausted`"; the coordinator's
/// decision: `seed` is written only when a step draws. A of one value and B of the values 0 and
/// 3: the space has 2 points, step 1 scores p (0, 3) (value 0, not above the original's 0), no
/// move, every point scored; no step shuffled two neighbours, so `seed` is null.
#[test]
fn search_climb_adv_a_climb_that_scores_every_point_ends_exhausted_without_a_seed() {
    for (name, dir) in packs() {
        let g = grid(
            &name,
            &dir,
            "exhausted",
            json!({ "value": 0, "vary": [0] }),
            json!({ "value": 0, "vary": [0, 3] }),
        );
        let pack = with_stub(&g, &grid_stub(), None);
        let options = Options {
            seed: 7,
            ..Options::default()
        };
        let found = climbed(&g, &pack, "exhausted", &options);
        let r = &found.result;
        assert_eq!(points(&g, &found), [3], "{name}");
        assert_eq!(r.stop.reason, "exhausted", "{name}");
        assert_eq!(found.path, [0], "{name}");
        assert_eq!(r.seed, None, "{name}: no step drew");
        assert_eq!(r.front, ids(&["baseline", "v1"]), "{name}: equal values");
    }
}

/// The story: the result carries "`front` and `best` as `story:search-dominance` defines them".
/// Both originals at 2: the original is (2, 2) with 4; whatever the order, the climb ends on the
/// global top (3, 3) with 9, the one variant of the front, so `best` is that variant; the last
/// step finds its neighbours scored and runs nothing.
#[test]
fn search_climb_adv_a_climb_to_the_single_top_writes_best() {
    for (name, dir) in packs() {
        let marker = json!({ "value": 2, "vary": { "min": 0, "max": 3, "step": 1 } });
        let g = grid(&name, &dir, "best", marker.clone(), marker);
        let pack = with_stub(&g, &grid_stub(), None);
        let options = Options {
            seed: 1,
            ..Options::default()
        };
        let found = climbed(&g, &pack, "best", &options);
        let r = &found.result;
        let top: Vec<&str> = r
            .variants
            .iter()
            .filter(|v| at_of(&g, &v.edits.edits, (2, 2)) == (3, 3))
            .map(|v| v.id.as_str())
            .collect();
        assert_eq!(top.len(), 1, "{name}: (3, 3) is scored once");
        assert_eq!(r.best.as_deref(), Some(top[0]), "{name}: best");
        assert_eq!(r.front, ids(&[top[0]]), "{name}: front");
        assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(
            found.path.last(),
            Some(&15),
            "{name}: the climb ends on (3, 3)"
        );
        assert_eq!(r.variants.len(), 6, "{name}");
        assert_eq!(r.runs, 7, "{name}");
    }
}

/// The first KPI of the pack's catalogue that is gated and has a direction, read through
/// `score::kpi`, so no id is written here.
fn gated_kpi(pack: &Pack) -> (String, Direction) {
    pack.kpis
        .iter()
        .filter_map(|row| row.get("id").and_then(Value::as_str))
        .map(|id| score::kpi(pack, id, &serde_json::Number::from(0)))
        .find(|k| k.gate && k.direction != Direction::Unordered)
        .map(|k| (k.id, k.direction))
        .expect("a gated KPI with a direction")
}

/// Mutant: the climb ranks its neighbours by their scores as answered, without the gate test
/// against the baseline (`score::gate` dropped from the climb's own table). The suite runs no
/// climb with a gated KPI, so it stays green. Here the original is invalid with 2 gated findings
/// and answers the gated KPI at a floor; every neighbour is valid and fails that gate, p5 and p8
/// less than p1 and p4. Seed 2 moves to p4 (fewer gated findings than the original); from p4, p5
/// and p8 fail the gate as p4 does, so neither ranks above it and the climb stops. Without the
/// gate test p5 would dominate p4 and the climb would move on.
#[test]
fn search_climb_adv_a_neighbour_failing_the_gate_like_the_current_one_is_no_move() {
    for (name, dir) in packs() {
        let g = story_grid(&name, &dir, "gate");
        let probe = with_stub(&g, &grid_stub(), None);
        let (kpi, direction) = gated_kpi(&probe);
        // The floor, the far side of the gate, and a step towards the floor.
        let (floor, far, nearer) = match direction {
            Direction::Higher => (9, 1, 2),
            _ => (0, 9, 8),
        };
        let scripts = scratch(&format!("search-climb-adv-script-gate-{name}"));
        let script = scripts.join("zz_gate.sh");
        let marked = |field: &str| {
            format!(
                "$(tr '\\n' ' ' <\"$2\" | tr -d \"'\\\"\" | sed -n \"s/.*[ {{]{field}:[ {{]*value: *\\([^ ,}}]*\\).*/\\1/p\")"
            )
        };
        let answer = |valid: bool, findings: &str, v: i64| {
            format!(
                "printf '%s\\n' '{{\"valid\": {valid}, \"findings\": [{findings}], \"kpis\": {{\"{kpi}\": {v}}}}}'"
            )
        };
        let two =
            r#"{"rule": "zz_one", "message": "zz_one"}, {"rule": "zz_two", "message": "zz_two"}"#;
        let text = format!(
            "a={}\nb={}\ncase \"$a$b\" in\n00) {} ;;\n01 | 10) {} ;;\n*) {} ;;\nesac\n",
            marked(&g.a.1),
            marked(&g.b.1),
            answer(false, two, floor),
            answer(true, "", far),
            answer(true, "", nearer),
        );
        std::fs::write(&script, text).unwrap();
        let pack = with_stub(&g, &script, None);
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let found = climbed(&g, &pack, "gate", &options);
        let r = &found.result;
        assert_eq!(r.baseline.score.gated, Some(2), "{name}: the original");
        assert!(
            r.variants
                .iter()
                .all(|v| v.score.feasible == Some(false) && v.score.gate_failed.is_some()),
            "{name}: every neighbour fails the gate"
        );
        assert_eq!(points(&g, &found), [1, 4, 5, 8], "{name}");
        assert_eq!(found.path, [0, 4], "{name}: no move from p4");
        assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(r.runs, 5, "{name}");
    }
}
