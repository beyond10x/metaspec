//! Beam search (`metaspec_core::search::beam`): the beam starts as the baseline; each round
//! scores the neighbours of the beam's members not scored yet, in ascending point order and each
//! point once, through `metaspec_core::search::run::score_points`; the next beam is the front of
//! the round's candidates (`metaspec_core::search::order::front`), cut to the width in the order
//! of `metaspec_core::search::rng::shuffle` when it is wider, or, when the round has no feasible
//! candidate, the first candidates `metaspec_core::search::order::better` ranks, ties in the
//! seeded order; `metaspec_core::search::run::stop_reason` decides after each round.
//!
//! Every run is on the grid of `search_climb` (`story:search-hill-climb`): a scratch copy of the
//! marked document of a fixture pack (`fixtures/expected/space/<pack>.json` names it and its
//! place, place B), with one more numeric field marked on an earlier part (place A), each place
//! `{ value: 0, vary: { min: 0, max: 3, step: 1 } }`; point n is (a, b) with n = 4a + b. The check
//! is `sh fixtures/search/stub-check-grid.sh <pack>` (or `stub-check-grid-invalid.sh`), read by a
//! neutral adapter, trusted in a state directory of the test's own. The stub answers the KPI value
//! of the table `K`; no KPI id, block, link or rule of a pack is written here.

use super::common::{copy_dir, load_changed, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::CheckAdapter;
use metaspec_core::search::beam::{self, Beam};
use metaspec_core::search::result::{self, Edit, SearchResult, Strategy};
use metaspec_core::search::run::Options;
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
struct Grid {
    name: String,
    copy: PathBuf,
    document: String,
    a: (String, String),
    b: (String, String),
}

/// The grid of the fixture pack `name` in `dir`, written into a scratch copy tagged `tag`.
fn grid(name: &str, dir: &Path, tag: &str) -> Grid {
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

    let copy = scratch(&format!("search-beam-{tag}-{name}")).join(name);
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
    let state = scratch(&format!("search-beam-state-{tag}"));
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
fn point_of(grid: &Grid, edits: &[Edit]) -> u64 {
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

/// One beam search on the grid with `stub`, `options` and `width`, run twice: the search, its
/// written result, and whether the second run wrote the same bytes.
fn searched(
    grid: &Grid,
    stub: &str,
    options: &Options,
    width: u64,
    tag: &str,
) -> (Beam, String, bool) {
    let pack = with_grid_stub(grid, stub);
    let state = trusted(&pack, &format!("{tag}-{}", grid.name));
    let before = std::fs::read(grid.copy.join(&grid.document)).unwrap();
    let run = || {
        let found = beam::beam_search(&pack, &grid.document, Some(&state), options, width)
            .unwrap_or_else(|why| panic!("{}: the beam search runs: {why}", grid.name));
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

/// What a case expects of a beam search.
struct Expected {
    points: &'static [u64],
    beams: &'static [&'static [u64]],
    width: u64,
    runs: u64,
    reason: &'static str,
    front: &'static [&'static str],
    best: Option<&'static str>,
}

/// Checks a beam search against a case: the points of its variants in the order scored, the
/// beams, `runs`, the stop, `strategy`, `beam_width`, `seed`, the `front`, the `best`, and each
/// variant's KPI value from `K`.
fn assert_case(grid: &Grid, at: &str, found: &Beam, want: &Expected) {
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
    let beams: Vec<Vec<u64>> = want.beams.iter().map(|b| b.to_vec()).collect();
    assert_eq!(found.beams, beams, "{at}: the beams, from the baseline on");
    assert_eq!(r.runs, want.runs, "{at}: runs");
    assert_eq!(r.stop.reason, want.reason, "{at}: stop.reason");
    assert_eq!(
        r.stop.evaluated,
        points.len() as u64,
        "{at}: stop.evaluated"
    );
    assert_eq!(r.strategy, Some(Strategy::Beam), "{at}: strategy");
    assert_eq!(r.beam_width, Some(want.width), "{at}: beam_width");
    assert_eq!(r.seed, Some(2), "{at}: the search drew from the stream");
    assert_eq!(
        r.front.as_deref(),
        Some(&want.front.iter().map(|s| s.to_string()).collect::<Vec<_>>()[..]),
        "{at}: front"
    );
    assert_eq!(r.best.as_deref(), want.best, "{at}: best");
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
fn search_beam_width_2_seed_2_leaves_the_local_tops_and_writes_the_same_bytes() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "seed-2");
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let (found, text, same) = searched(&g, "stub-check-grid.sh", &options, 2, "seed-2");
        assert!(same, "{name}: the same bytes on a second run");
        assert_case(
            &g,
            "width 2, seed 2",
            &found,
            &Expected {
                points: &[1, 4, 2, 5, 8, 3, 6, 9, 12, 7, 10, 11, 14, 13, 15],
                beams: &[&[0], &[1, 4], &[8, 2], &[6], &[10], &[14], &[15]],
                width: 2,
                runs: 16,
                reason: "exhausted",
                front: &["v15"],
                best: Some("v15"),
            },
        );
        golden(
            &repo().join(format!("fixtures/expected/search/beam/{name}-seed2.json")),
            &text,
        );
    }
}

#[test]
fn search_beam_the_budget_stops_the_round_that_reaches_it() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "budget-9");
        let options = Options {
            seed: 2,
            budget: 9,
            ..Options::default()
        };
        let (found, _, same) = searched(&g, "stub-check-grid.sh", &options, 2, "budget-9");
        assert!(same, "{name}: the same bytes on a second run");
        assert_case(
            &g,
            "width 2, seed 2, budget 9",
            &found,
            &Expected {
                points: &[1, 4, 2, 5, 8, 3, 6, 9, 12],
                beams: &[&[0], &[1, 4], &[8, 2], &[6]],
                width: 2,
                runs: 10,
                reason: "budget",
                front: &["v1", "v2", "v3", "v4", "v5"],
                best: None,
            },
        );
    }
}

#[test]
fn search_beam_a_round_without_a_feasible_candidate_ranks_by_better_ties_in_seeded_order() {
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "invalid");
        let options = Options {
            seed: 2,
            ..Options::default()
        };
        let (found, text, same) =
            searched(&g, "stub-check-grid-invalid.sh", &options, 1, "invalid");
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
            "invalid, width 1, seed 2",
            &found,
            &Expected {
                points: &[1, 4, 5, 8, 9, 12, 10, 13, 6, 11, 14, 15],
                beams: &[&[0], &[4], &[8], &[9], &[10], &[14], &[15]],
                width: 1,
                runs: 13,
                reason: "no_better_neighbour",
                front: &["v12"],
                best: Some("v12"),
            },
        );
        golden(
            &repo().join(format!("fixtures/expected/search/beam/{name}-invalid.json")),
            &text,
        );
    }
}

#[test]
fn search_beam_a_width_of_0_is_refused_and_the_default_is_4() {
    assert_eq!(beam::WIDTH, 4);
    for (name, dir) in packs() {
        let g = grid(&name, &dir, "width-0");
        let pack = with_grid_stub(&g, "stub-check-grid.sh");
        let state = trusted(&pack, &format!("width-0-{name}"));
        let refused = beam::beam_search(&pack, &g.document, Some(&state), &Options::default(), 0);
        assert!(refused.is_err(), "{name}: {refused:?}");
    }
}
