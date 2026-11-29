//! Hill climbing (`metaspec_core::search::climb`): the baseline is the current candidate; each
//! step scores the neighbours of the current candidate not scored yet
//! (`metaspec_core::search::neighbours`), puts its neighbours in the order of the run's stream
//! (`metaspec_core::search::rng::shuffle`) and moves to the first that
//! `metaspec_core::search::order::better` ranks above the current candidate; the step then asks
//! `metaspec_core::search::run::stop_reason` whether the search stops.
//!
//! Every run is on one grid: a scratch copy of the marked document of a fixture pack
//! (`fixtures/expected/space/<pack>.json` names it and its place, place B), with one more
//! numeric field marked on an earlier part (place A), each place `{ value: 0, vary: { min: 0,
//! max: 3, step: 1 } }`; point n is (a, b) with n = 4a + b. The check is
//! `sh fixtures/search/stub-check-grid.sh <pack>` (or `stub-check-grid-invalid.sh`), read by a
//! neutral adapter, trusted in a state directory of the test's own. The stub answers the KPI
//! value of the table `K`; no KPI id, block, link or rule of a pack is written here.

use super::common::{copy_dir, load_changed, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::CheckAdapter;
use metaspec_core::search::climb::{self, Climb};
use metaspec_core::search::neighbours;
use metaspec_core::search::result::{self, Edit, SearchResult, Strategy};
use metaspec_core::search::rng::{self, Rng};
use metaspec_core::search::run::{self, Options};
use metaspec_core::search::score::Direction;
use metaspec_core::tool;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Place A of the grid per fixture pack: the pack, the part before the marked one and its
/// numeric field.
const PLACE_A: [(&str, &str, &str); 2] = [
    ("harbor", "lone_berth", "reach"),
    ("orchard", "apple", "age"),
];

/// The KPI value the grid stub answers at point n = 4a + b.
const K: [u64; 16] = [0, 3, 3, 0, 3, 3, 2, 1, 3, 1, 4, 5, 0, 2, 6, 9];

/// The grid of one fixture pack: the copy of the pack, its document and its two places.
pub(super) struct Grid {
    pub(super) name: String,
    pub(super) copy: PathBuf,
    pub(super) document: String,
    pub(super) a: (String, String),
    pub(super) b: (String, String),
}

/// The grid of the fixture pack `name` in `dir`, written into a scratch copy tagged `tag`.
pub(super) fn grid(name: &str, dir: &Path, tag: &str) -> Grid {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    let space: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let document = space["document"].as_str().unwrap().to_string();
    let place = &space["places"][0];
    let b_part = place["subject"]
        .as_str()
        .unwrap()
        .strip_prefix("part:")
        .expect("the place is on a part")
        .to_string();
    let b_path = place["path"].as_str().unwrap().to_string();
    let (_, a_part, a_path) = PLACE_A
        .iter()
        .find(|(pack, _, _)| *pack == name)
        .unwrap_or_else(|| panic!("{name}: place A of the grid"));

    let copy = scratch(&format!("search-climb-{tag}-{name}")).join(name);
    copy_dir(dir, &copy);
    let text = std::fs::read_to_string(copy.join(&document)).unwrap();
    let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    let marker = json!({ "value": 0, "vary": { "min": 0, "max": 3, "step": 1 } });
    let names: Vec<&String> = doc["parts"].as_object().unwrap().keys().collect();
    let at = |part: &str| names.iter().position(|n| *n == part);
    assert!(
        at(a_part).unwrap() < at(&b_part).unwrap(),
        "{name}: place A is on an earlier part"
    );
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

/// The copy of the grid's pack whose check is `sh fixtures/search/<stub> <pack>`, read by a
/// neutral adapter: `valid`, `kpis`, and each finding gated, about the document.
fn with_grid_stub(grid: &Grid, stub: &str) -> Pack {
    let stub = repo().join("fixtures/search").join(stub);
    let check: CheckAdapter = serde_json::from_value(json!({
        "args": [stub.to_string_lossy(), grid.name],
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
    }))
    .expect("a check adapter");
    let (report, pack) = load_changed(&grid.copy, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
    });
    assert!(report.valid, "{}: {:?}", grid.name, report.errors);
    pack.expect("the pack loads")
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-climb-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// Compares `text` with a committed file byte for byte, or writes it when `METASPEC_BLESS=1`.
fn golden(path: &Path, text: &str) {
    if std::env::var("METASPEC_BLESS").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        return;
    }
    let want = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e} (METASPEC_BLESS=1 writes it)", path.display()));
    assert!(
        want == text,
        "{} differs from the search (METASPEC_BLESS=1 rewrites it):\n{text}",
        path.display()
    );
}

/// The point of a variant's edits on the grid: n = 4a + b, a place without an edit at 0.
pub(super) fn point_of(grid: &Grid, edits: &[Edit]) -> u64 {
    let (mut a, mut b) = (0, 0);
    for edit in edits {
        let Edit::SetField {
            subject,
            path,
            value,
        } = edit
        else {
            panic!("{}: a set_field, not {edit:?}", grid.name);
        };
        let place = (subject.clone(), path.clone());
        let v = value.as_u64().expect("a grid value");
        if place == grid.a {
            a = v;
        } else if place == grid.b {
            b = v;
        } else {
            panic!("{}: an edit of no grid place: {edit:?}", grid.name);
        }
    }
    4 * a + b
}

/// One climb on the grid with `stub` and `options`, run twice: the climb, its written result,
/// and whether the second run wrote the same bytes.
fn climbed(grid: &Grid, stub: &str, options: &Options, tag: &str) -> (Climb, String, bool) {
    let pack = with_grid_stub(grid, stub);
    let state = trusted(&pack, &format!("{tag}-{}", grid.name));
    let before = std::fs::read(grid.copy.join(&grid.document)).unwrap();
    let run = || {
        let found = climb::hill_climb(&pack, &grid.document, Some(&state), options)
            .unwrap_or_else(|why| panic!("{}: the climb runs: {why}", grid.name));
        let text = result::write(&found.result).unwrap_or_else(|i| panic!("{i:?}"));
        (found, text)
    };
    let (found, text) = run();
    let (_, again) = run();
    assert_eq!(
        std::fs::read(grid.copy.join(&grid.document)).unwrap(),
        before,
        "{}: the original document is not changed",
        grid.name
    );
    let left: Vec<PathBuf> = std::fs::read_dir(state.join("search"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert!(left.is_empty(), "{}: candidates left: {left:?}", grid.name);
    let value: Value = serde_json::from_str(&text).unwrap();
    let errors = schema_errors("metaspec-result-1.schema.json", &value);
    assert!(errors.is_empty(), "{}: {errors:?}", grid.name);
    let same = text == again;
    (found, text, same)
}

/// What a case expects of a climb.
struct Expected {
    points: &'static [u64],
    path: &'static [u64],
    runs: u64,
    reason: &'static str,
    front: &'static [&'static str],
}

/// Checks a climb against a case: the points of its variants in the order scored, the moves,
/// `runs`, the stop, `strategy`, the `front`, no `best`, and each variant's KPI value from `K`.
fn assert_case(grid: &Grid, at: &str, found: &Climb, want: &Expected) {
    let r: &SearchResult = &found.result;
    let at = format!("{} {at}", grid.name);
    let points: Vec<u64> = r
        .variants
        .iter()
        .map(|v| point_of(grid, &v.edits.edits))
        .collect();
    assert_eq!(points, want.points, "{at}: the points scored, in order");
    let ids: Vec<String> = (1..=points.len()).map(|n| format!("v{n}")).collect();
    let got: Vec<String> = r.variants.iter().map(|v| v.id.clone()).collect();
    assert_eq!(got, ids, "{at}");
    assert_eq!(found.path, want.path, "{at}: the moves");
    assert_eq!(r.runs, want.runs, "{at}: runs");
    assert_eq!(r.stop.reason, want.reason, "{at}: stop.reason");
    assert_eq!(
        r.stop.evaluated,
        points.len() as u64,
        "{at}: stop.evaluated"
    );
    assert_eq!(r.strategy, Some(Strategy::HillClimb), "{at}: strategy");
    assert_eq!(r.beam_width, None, "{at}");
    assert_eq!(
        r.front.as_deref(),
        Some(&want.front.iter().map(|s| s.to_string()).collect::<Vec<_>>()[..]),
        "{at}: front"
    );
    assert_eq!(r.best, None, "{at}: best");
    assert!(r.seed.is_some(), "{at}: the climb drew from the stream");
    for (v, &p) in r.variants.iter().zip(&points) {
        // A point the invalid-grid stub closes answers no KPI.
        let kpis = v.score.kpis.as_deref().unwrap_or_default();
        if kpis.is_empty() && v.score.valid == Some(false) {
            continue;
        }
        assert_eq!(kpis.len(), 1, "{at} {}: one KPI", v.id);
        assert_eq!(kpis[0].direction, Direction::Higher, "{at} {}", v.id);
        assert_eq!(kpis[0].value.as_u64(), Some(K[p as usize]), "{at} {}", v.id);
    }
}

#[test]
fn search_climb_the_neighbours_of_a_point_are_one_step_of_one_place() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "neighbours");
        let pack = with_grid_stub(&g, "stub-check-grid.sh");
        let state = trusted(&pack, &format!("neighbours-{name}"));
        let started = run::Run::start(&pack, &g.document, Some(&state), &Options::default())
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let space = &started.space;
        assert_eq!(space.size(), 16, "{name}: 16 points");
        let first = &space.places[0];
        assert_eq!(
            (first.subject.clone(), first.path.clone()),
            g.a,
            "{name}: A is the first place"
        );
        for (point, want) in [
            (0, vec![1, 4]),
            (1, vec![0, 2, 5]),
            (5, vec![1, 4, 6, 9]),
            (15, vec![11, 14]),
            (12, vec![8, 13]),
        ] {
            assert_eq!(neighbours::of(space, point), want, "{name}: point {point}");
        }
        assert_eq!(
            space.point(6),
            Some(vec![json!(1), json!(2)]),
            "{name}: point 6 is (1, 2)"
        );
    }
}

#[test]
fn search_climb_a_place_of_one_value_has_no_neighbour_and_points_skip_the_original() {
    for (name, dir) in packs() {
        // A of one value (2), B from 0 to 3 with the original 1: point 0 is (2, 1) and points 1
        // to 3 are b = 0, 2, 3.
        let g = grid(&name, &dir, "one-value");
        let text = std::fs::read_to_string(g.copy.join(&g.document)).unwrap();
        let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
        let part = |s: &str| s.strip_prefix("part:").unwrap().to_string();
        doc["parts"][part(&g.a.0)][&g.a.1] = json!({ "value": 2, "vary": [2] });
        doc["parts"][part(&g.b.0)][&g.b.1] =
            json!({ "value": 1, "vary": { "min": 0, "max": 3, "step": 1 } });
        std::fs::write(
            g.copy.join(&g.document),
            serde_yaml_ng::to_string(&doc).unwrap(),
        )
        .unwrap();
        let pack = with_grid_stub(&g, "stub-check-grid.sh");
        let state = trusted(&pack, &format!("one-value-{name}"));
        let started = run::Run::start(&pack, &g.document, Some(&state), &Options::default())
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let space = &started.space;
        assert_eq!(space.size(), 4, "{name}");
        assert_eq!(neighbours::of(space, 0), vec![1, 2], "{name}: b = 0 and 2");
        assert_eq!(neighbours::of(space, 1), vec![0], "{name}: b = 1 only");
        assert_eq!(neighbours::of(space, 3), vec![2], "{name}: b = 2 only");
        assert_eq!(
            neighbours::of(space, 4),
            Vec::<u64>::new(),
            "{name}: past the last"
        );
    }
}

#[test]
fn search_climb_the_stream_and_its_shuffle_are_those_of_the_cases() {
    let mut one = Rng::new(1);
    let outputs: Vec<u64> = (0..3).map(|_| one.next_u64()).collect();
    assert_eq!(
        outputs,
        [
            10451216379200822465,
            13757245211066428519,
            17911839290282890590
        ]
    );
    let mut two = Rng::new(2);
    let outputs: Vec<u64> = (0..3).map(|_| two.next_u64()).collect();
    assert_eq!(
        outputs,
        [
            10905525725756348110,
            13819372491320860226,
            10987583248141275951
        ]
    );

    // Case 1: r1 keeps [1, 4]; r2, r3 make [0, 2, 5] into [5, 0, 2].
    let mut s = Rng::new(1);
    let mut first = [1u64, 4];
    rng::shuffle(&mut s, &mut first);
    assert_eq!(first, [1, 4]);
    let mut second = [0u64, 2, 5];
    rng::shuffle(&mut s, &mut second);
    assert_eq!(second, [5, 0, 2]);

    // Case 2: r1 swaps [1, 4]; r2, r3 keep [0, 5, 8].
    let mut s = Rng::new(2);
    let mut first = [1u64, 4];
    rng::shuffle(&mut s, &mut first);
    assert_eq!(first, [4, 1]);
    let mut second = [0u64, 5, 8];
    rng::shuffle(&mut s, &mut second);
    assert_eq!(second, [0, 5, 8]);
    let mut third = [1u64, 4, 6, 9];
    rng::shuffle(&mut s, &mut third);
    assert_eq!(third, [9, 6, 4, 1], "case 4, step 3");

    // One item draws nothing.
    let mut s = Rng::new(2);
    let mut lone = [7u64];
    rng::shuffle(&mut s, &mut lone);
    assert_eq!(s, Rng::new(2), "no draw for one item");
}

#[test]
fn search_climb_seed_1_stops_at_a_local_top_and_writes_the_same_bytes() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "seed-1");
        let options = Options {
            seed: 1,
            ..Options::default()
        };
        let (found, text, same) = climbed(&g, "stub-check-grid.sh", &options, "seed-1");
        assert!(same, "{name}: the same bytes on a second run");
        assert_case(
            &g,
            "seed 1",
            &found,
            &Expected {
                points: &[1, 4, 2, 5],
                path: &[0, 1],
                runs: 5,
                reason: "no_better_neighbour",
                front: &["v1", "v2", "v3", "v4"],
            },
        );
        assert_eq!(found.result.seed, Some(1), "{name}");
        golden(
            &repo().join(format!("fixtures/expected/search/climb/{name}-seed1.json")),
            &text,
        );
    }
}

#[test]
fn search_climb_seed_2_takes_another_first_improvement() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "seed-2");
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let (found, text, same) = climbed(&g, "stub-check-grid.sh", &options, "seed-2");
        assert!(same, "{name}: the same bytes on a second run");
        assert_case(
            &g,
            "seed 2",
            &found,
            &Expected {
                points: &[1, 4, 5, 8],
                path: &[0, 4],
                runs: 5,
                reason: "no_better_neighbour",
                front: &["v1", "v2", "v3", "v4"],
            },
        );
        golden(
            &repo().join(format!("fixtures/expected/search/climb/{name}-seed2.json")),
            &text,
        );
    }
}

#[test]
fn search_climb_the_budget_stops_a_step_before_it_moves() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "budget-3");
        let options = Options {
            seed: 1,
            budget: 3,
            ..Options::default()
        };
        let (found, _, same) = climbed(&g, "stub-check-grid.sh", &options, "budget-3");
        assert!(same, "{name}: the same bytes on a second run");
        assert_case(
            &g,
            "seed 1, budget 3",
            &found,
            &Expected {
                points: &[1, 4, 2],
                path: &[0, 1],
                runs: 4,
                reason: "budget",
                front: &["v1", "v2", "v3"],
            },
        );
    }
}

#[test]
fn search_climb_from_an_infeasible_original_moves_to_what_ranks_above_it() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "invalid");
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let (found, text, same) = climbed(&g, "stub-check-grid-invalid.sh", &options, "invalid");
        assert!(same, "{name}: the same bytes on a second run");
        let baseline = &found.result.baseline.score;
        assert_eq!(
            (baseline.valid, baseline.gated),
            (Some(false), Some(2)),
            "{name}: the original is infeasible with 2 gated findings"
        );
        for v in &found.result.variants[..2] {
            assert_eq!(
                (v.score.valid, v.score.gated, v.score.feasible),
                (Some(false), Some(1), Some(false)),
                "{name} {}",
                v.id
            );
        }
        assert_case(
            &g,
            "invalid, seed 2",
            &found,
            &Expected {
                points: &[1, 4, 5, 8, 6, 9],
                path: &[0, 4, 5],
                runs: 7,
                reason: "no_better_neighbour",
                front: &["v3", "v4"],
            },
        );
        golden(
            &repo().join(format!(
                "fixtures/expected/search/climb/{name}-invalid.json"
            )),
            &text,
        );
    }
}
