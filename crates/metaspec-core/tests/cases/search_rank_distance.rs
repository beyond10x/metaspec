//! A search with a reference ranks by distance (`story:reference-ranking`, D282, D283, D307,
//! D308): with `--reference`, `front`, `best` and the moves of hill climbing and beam search
//! order by dominance over the `distance` of each comparable entry of a score, keyed by group,
//! subject and id, lower is better; a not-comparable entry takes no part, two scores compare over
//! the keys both have, and a score whose compare or check failed is never in the front and never
//! best. The result records `order: distance` and the reference's path and digest; a result
//! without `order` is ordered by dominance over the KPIs.
//!
//! The order cases are scores written by hand with invented group, subject and figure ids. The
//! strategy cases run on the grid of `search_climb` (place A and place B, each 0 to 3, point n =
//! 4a + b) with the check `stub-check-grid.sh`, the simulation `stub-simulate-grid.sh` (the
//! table `D`) and the compare `stub-compare-distance.sh` against a sheet that measured the
//! simulated value 0, so the distance of point n is `D[n]`, while the check's KPI (the table `K`
//! of `search_climb`, higher is better) would rank them otherwise. No word of a pack is written
//! here.

use super::common::{load_changed, packs, repo, schema_errors, scratch};
use super::search_climb::{Grid, grid, point_of};
use metaspec_core::Pack;
use metaspec_core::adapter::Distance;
use metaspec_core::manifest::{CheckAdapter, CompareAdapter, SimulateAdapter};
use metaspec_core::search::beam;
use metaspec_core::search::climb;
use metaspec_core::search::order::{self, BASELINE, Order};
use metaspec_core::search::result::{self, Patch, SearchResult, Variant};
use metaspec_core::search::run::Options;
use metaspec_core::search::score::{self, Direction, KpiScore, Score};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Number, Value, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

// --- the order, on scores written by hand ---

/// A comparable entry of a distance: group, subject, id and the distance.
fn near(group: &str, subject: Option<&str>, id: &str, distance: f64) -> Distance {
    let n = |x: f64| Number::from_f64(x).unwrap();
    Distance {
        group: group.to_string(),
        subject: subject.map(String::from),
        id: id.to_string(),
        measured: Some(n(0.0)),
        simulated: Some(n(distance)),
        difference: Some(n(distance)),
        distance: Some(n(distance)),
        unit: None,
        verdict: String::from("zz_within"),
        reason: None,
    }
}

/// An entry the tool did not compare: no numbers, a reason.
fn apart(group: &str, subject: Option<&str>, id: &str) -> Distance {
    Distance {
        group: group.to_string(),
        subject: subject.map(String::from),
        id: id.to_string(),
        measured: None,
        simulated: None,
        difference: None,
        distance: None,
        unit: None,
        verdict: String::from("zz_not_compared"),
        reason: Some(String::from("zz not measured")),
    }
}

/// A valid score that ran with one KPI `zz_up` (higher is better) at `up` and the distances.
fn ran(up: i64, distance: Vec<Distance>) -> Score {
    Score {
        format: score::FORMAT.to_string(),
        pack: String::from("zz_pack"),
        document: String::from("zz_document.yaml"),
        state: CheckState::Ran,
        message: None,
        valid: Some(true),
        gated: Some(0),
        findings: None,
        kpis: Some(vec![KpiScore {
            id: String::from("zz_up"),
            value: Number::from(up),
            direction: Direction::Higher,
            gate: false,
            source: None,
            per_part: None,
        }]),
        figures: None,
        distance: Some(distance),
        verdicts: None,
        gate_failed: None,
        feasible: None,
    }
}

/// A score whose compare failed: the check's validity is kept, no KPI value, no distance.
fn compare_failed() -> Score {
    Score {
        state: CheckState::Failed,
        message: Some(String::from("zz the compare exited 2")),
        kpis: None,
        distance: None,
        ..ran(0, Vec::new())
    }
}

/// The variants `v1` up of the scores, each judged against `base` as a search judges it.
fn variants(base: &Score, scores: Vec<Score>) -> Vec<Variant> {
    scores
        .into_iter()
        .enumerate()
        .map(|(n, s)| {
            let edits = Patch {
                format: result::PATCH_FORMAT.to_string(),
                edits: Vec::new(),
            };
            let mut v = Variant::new(&format!("v{}", n + 1), edits, base, s);
            score::gate(base, &mut v.score);
            v
        })
        .collect()
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn rank_distance_dominance_is_lower_or_equal_on_every_comparable_key_and_lower_on_one() {
    let a = ran(
        0,
        vec![near("g", None, "x", 1.0), near("g", Some("s"), "y", 2.0)],
    );
    let b = ran(
        0,
        vec![near("g", None, "x", 1.5), near("g", Some("s"), "y", 2.0)],
    );
    assert!(order::dominates_on_distance(&a, &b));
    assert!(!order::dominates_on_distance(&b, &a));
    assert!(
        !order::dominates_on_distance(&a, &a),
        "equal is no dominance"
    );
    // One key lower, one higher: neither.
    let c = ran(
        0,
        vec![near("g", None, "x", 0.5), near("g", Some("s"), "y", 3.0)],
    );
    assert!(!order::dominates_on_distance(&a, &c) && !order::dominates_on_distance(&c, &a));
    // An integer and a fraction compare as numbers.
    let whole = |d: i64| {
        let mut e = near("g", None, "x", 0.0);
        e.distance = Some(Number::from(d));
        ran(0, vec![e])
    };
    let half = ran(0, vec![near("g", None, "x", 1.5)]);
    assert!(order::dominates_on_distance(&whole(1), &half));
    assert!(order::dominates_on_distance(&half, &whole(2)));
}

#[test]
fn rank_distance_a_not_comparable_entry_and_a_key_one_side_lacks_take_no_part() {
    // z is comparable in b only: it is left out, and a is lower on x.
    let a = ran(0, vec![near("g", None, "x", 1.0), apart("g", None, "z")]);
    let b = ran(
        0,
        vec![near("g", None, "x", 2.0), near("g", None, "z", 0.0)],
    );
    assert!(order::dominates_on_distance(&a, &b));
    assert!(!order::dominates_on_distance(&b, &a));
    // Different sets of keys compare over the keys both have.
    let c = ran(
        0,
        vec![near("g", None, "x", 1.0), near("h", None, "w", 9.0)],
    );
    let d = ran(
        0,
        vec![near("g", None, "x", 2.0), near("h", None, "v", 0.0)],
    );
    assert!(order::dominates_on_distance(&c, &d));
    // A key is its group, subject and id: the same id in another group or of another subject
    // is another key, so these have none in common and no order.
    let e = ran(0, vec![near("g", Some("s"), "x", 1.0)]);
    let f = ran(0, vec![near("h", Some("s"), "x", 2.0)]);
    let g = ran(0, vec![near("g", Some("t"), "x", 2.0)]);
    let h = ran(0, vec![near("g", None, "x", 2.0)]);
    for other in [&f, &g, &h] {
        assert!(!order::dominates_on_distance(&e, other), "{other:?}");
        assert!(!order::dominates_on_distance(other, &e), "{other:?}");
    }
}

#[test]
fn rank_distance_ignores_the_kpis_and_the_kpi_order_ignores_the_distance() {
    // a is far worse on its KPI and closer to the reference.
    let a = ran(0, vec![near("g", None, "x", 1.0)]);
    let b = ran(9, vec![near("g", None, "x", 2.0)]);
    assert!(order::better_by(Order::Distance, &a, &b));
    assert!(!order::better_by(Order::Distance, &b, &a));
    assert!(order::better_by(Order::Kpis, &b, &a));
    assert!(!order::better_by(Order::Kpis, &a, &b));
    assert_eq!(order::better(&b, &a), order::better_by(Order::Kpis, &b, &a));
}

#[test]
fn rank_distance_front_and_best_of_a_result() {
    let base = ran(
        5,
        vec![near("g", None, "x", 3.0), near("g", None, "y", 3.0)],
    );
    let vs = variants(
        &base,
        vec![
            // Lower on x, higher on y: beside the baseline.
            ran(
                0,
                vec![near("g", None, "x", 1.0), near("g", None, "y", 4.0)],
            ),
            // Lower on both than the baseline, higher on x than v1.
            ran(
                0,
                vec![near("g", None, "x", 2.0), near("g", None, "y", 2.0)],
            ),
            // Dominated by v2.
            ran(
                9,
                vec![near("g", None, "x", 2.5), near("g", None, "y", 2.0)],
            ),
            // Its compare failed: never in the front.
            compare_failed(),
        ],
    );
    let r = order::rank_by(Order::Distance, &base, &vs);
    assert_eq!(r.front, ids(&["v1", "v2"]));
    assert_eq!(r.best, None, "a front of two variants");
    // The KPI order of the same scores: v3 alone is higher on zz_up than the baseline.
    let k = order::rank_by(Order::Kpis, &base, &vs);
    assert_eq!(k, order::rank(&base, &vs));
    assert_eq!(k.front, ids(&["v3"]));

    // A lone variant lower on every key is best; the baseline leaves the front.
    let vs = variants(
        &base,
        vec![
            ran(
                0,
                vec![near("g", None, "x", 1.0), near("g", None, "y", 1.0)],
            ),
            compare_failed(),
        ],
    );
    let r = order::rank_by(Order::Distance, &base, &vs);
    assert_eq!(r.front, ids(&["v1"]));
    assert_eq!(r.best.as_deref(), Some("v1"));

    // Equal distances are both in the front.
    let vs = variants(&base, vec![base.clone()]);
    let r = order::rank_by(Order::Distance, &base, &vs);
    assert_eq!(r.front, ids(&[BASELINE, "v1"]));
    assert_eq!(r.best, None);
}

/// Dominance over the keys both have is not transitive (D310): three scores whose keys overlap
/// pairwise dominate one another in a ring, and the front of a ring is empty, so a beam whose
/// round is such a ring keeps no member and stops.
#[test]
fn rank_distance_a_ring_of_dominance_has_an_empty_front() {
    let a = ran(
        0,
        vec![near("g", None, "x", 1.0), near("g", None, "z", 2.0)],
    );
    let b = ran(
        0,
        vec![near("g", None, "x", 2.0), near("g", None, "y", 1.0)],
    );
    let c = ran(
        0,
        vec![near("g", None, "y", 2.0), near("g", None, "z", 1.0)],
    );
    assert!(order::dominates_on_distance(&a, &b));
    assert!(order::dominates_on_distance(&b, &c));
    assert!(order::dominates_on_distance(&c, &a));
    assert_eq!(
        order::front_by(Order::Distance, &[&a, &b, &c]),
        Vec::<usize>::new()
    );
    let vs = variants(&a, vec![b.clone(), c.clone()]);
    let r = order::rank_by(Order::Distance, &a, &vs);
    assert_eq!(r.front, Vec::<String>::new());
    assert_eq!(r.best, None);
}

#[test]
fn rank_distance_a_failed_compare_is_never_in_the_front_nor_best() {
    // The baseline's compare failed; the one variant beside it is the front and best.
    let base = compare_failed();
    let vs = variants(&base, vec![ran(0, vec![near("g", None, "x", 9.0)])]);
    let r = order::rank_by(Order::Distance, &base, &vs);
    assert_eq!(r.front, ids(&["v1"]));
    assert_eq!(r.best.as_deref(), Some("v1"));
    // Every compare failed: no front, no best.
    let vs = variants(&base, vec![compare_failed(), compare_failed()]);
    let r = order::rank_by(Order::Distance, &base, &vs);
    assert_eq!(r.front, Vec::<String>::new());
    assert_eq!(r.best, None);
    // A score that ran without a distance had no compare to rank it: never in the front.
    let base = ran(0, vec![near("g", None, "x", 1.0)]);
    let none = Score {
        distance: None,
        ..ran(9, Vec::new())
    };
    let vs = variants(&base, vec![none]);
    let r = order::rank_by(Order::Distance, &base, &vs);
    assert_eq!(r.front, ids(&[BASELINE]));
    assert!(!order::better_by(Order::Distance, &vs[0].score, &base));
    assert!(order::better_by(Order::Distance, &base, &vs[0].score));
}

// --- the strategies, on the grid ---

/// The distance of point n = 4a + b: the value `stub-simulate-grid.sh` answers, measured 0.
const D: [u64; 16] = [5, 6, 6, 6, 4, 7, 5, 5, 3, 6, 4, 4, 2, 3, 1, 3];

/// The path of the reference sheet inside the grid's copy.
const SHEET: &str = "zz-measured/sheet.txt";

/// The grid of a fixture pack with the reference sheet: `grid_level` measured 0.
fn grid_with_sheet(name: &str, dir: &std::path::Path, tag: &str) -> Grid {
    let g = grid(name, dir, &format!("distance-{tag}"));
    let sheet = g.copy.join(SHEET);
    std::fs::create_dir_all(sheet.parent().unwrap()).unwrap();
    std::fs::write(&sheet, "whole - grid_level 0 zz-unit\n").unwrap();
    g
}

fn stub(file: &str) -> String {
    repo()
        .join("fixtures/search")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

/// The grid's pack with the check `stub-check-grid.sh`, the simulation `stub-simulate-grid.sh`
/// and the compare `stub-compare-distance.sh` (with `--fail-at <n>`), each read by a neutral
/// adapter (the compare's is `fixtures/search/compare-distance.yaml`).
fn with_distance_stubs(g: &Grid, fail_at: Option<&str>) -> Pack {
    let check: CheckAdapter = serde_json::from_value(json!({
        "args": [stub("stub-check-grid.sh"), g.name],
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
    .unwrap();
    let simulate: SimulateAdapter = serde_json::from_value(json!({
        "args": [stub("stub-simulate-grid.sh"), g.name],
        "error": "/error",
        "kpis": { "at": "/kpis" },
    }))
    .unwrap();
    let text =
        std::fs::read_to_string(repo().join("fixtures/search/compare-distance.yaml")).unwrap();
    let mut compare: CompareAdapter = serde_yaml_ng::from_str(&text).unwrap();
    let mut head = vec![stub("stub-compare-distance.sh")];
    if let Some(n) = fail_at {
        head.extend([String::from("--fail-at"), n.to_string()]);
    }
    head.append(&mut compare.args);
    compare.args = head;
    let (report, pack) = load_changed(&g.copy, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
        tool.verbs.simulate = Some(simulate);
        tool.verbs.compare = Some(compare);
    });
    assert!(report.valid, "{}: {:?}", g.name, report.errors);
    pack.expect("the pack loads")
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-rank-distance-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

fn options(seed: u64) -> Options {
    Options {
        seed,
        simulate: true,
        reference: Some(SHEET.to_string()),
        ..Options::default()
    }
}

/// The digest a result names of the sheet, computed here.
fn sheet_digest(g: &Grid) -> String {
    let bytes = std::fs::read(g.copy.join(SHEET)).unwrap();
    let hex: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

/// Checks what every result ranked by distance carries: `order` and `reference` as written,
/// valid against the schema, read back with the same front and best, and refused when `order`
/// is taken away, which reads it by the KPIs; each variant that ran has the distance of its
/// point, `D`, and the points of the variants in the order scored.
fn assert_ranked(g: &Grid, at: &str, r: &SearchResult) -> Vec<u64> {
    let text = result::write(r).unwrap_or_else(|i| panic!("{at}: {i:?}"));
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["order"], json!("distance"), "{at}");
    assert_eq!(
        value["reference"],
        json!({ "path": SHEET, "digest": sheet_digest(g) }),
        "{at}"
    );
    assert_eq!(
        schema_errors("metaspec-result-1.schema.json", &value),
        Vec::<String>::new(),
        "{at}"
    );
    let back = result::read(&text).unwrap_or_else(|i| panic!("{at}: read back: {i:?}"));
    assert_eq!((&back.front, &back.best), (&r.front, &r.best), "{at}");
    let mut by_kpis = value.clone();
    by_kpis.as_object_mut().unwrap().remove("order");
    by_kpis.as_object_mut().unwrap().remove("reference");
    let issues = result::validate(&by_kpis).expect_err("the KPI order gives another front");
    assert!(
        issues.iter().any(|i| i.subject == "/front"),
        "{at}: {issues:?}"
    );
    let mut points = Vec::new();
    for v in &r.variants {
        let p = point_of(g, &v.edits.edits);
        points.push(p);
        if v.score.state != CheckState::Ran {
            continue;
        }
        let d: Vec<Option<u64>> = v
            .score
            .distance
            .iter()
            .flatten()
            .map(|d| d.distance.as_ref().and_then(Number::as_u64))
            .collect();
        assert_eq!(d, vec![Some(D[p as usize])], "{at} {}", v.id);
    }
    points
}

#[test]
fn rank_distance_hill_climb_moves_to_a_neighbour_closer_to_the_reference() {
    for (name, dir) in packs() {
        let g = grid_with_sheet(&name, &dir, "climb");
        let pack = with_distance_stubs(&g, None);
        let state = trusted(&pack, &format!("climb-{name}"));
        let found = climb::hill_climb(&pack, &g.document, Some(&state), &options(1))
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let r = &found.result;
        let points = assert_ranked(&g, &name, r);
        // From 0 (5) the one closer neighbour is 4 (4), then 8 (3), then 12 (2); of 12's
        // neighbours 8 and 13 neither is closer. The KPI would move from 0 to 1 first.
        assert_eq!(found.path, vec![0, 4, 8, 12], "{name}: the moves");
        assert_eq!(points, vec![1, 4, 5, 8, 9, 12, 13], "{name}: the points");
        assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(
            r.runs,
            3 * 8,
            "{name}: check, simulate and compare per document"
        );
        assert_eq!(r.front, Some(ids(&["v6"])), "{name}: point 12 alone");
        assert_eq!(r.best.as_deref(), Some("v6"), "{name}");
        assert_eq!(r.seed, Some(1), "{name}");
    }
}

#[test]
fn rank_distance_hill_climb_never_moves_to_a_candidate_whose_compare_failed() {
    for (name, dir) in packs() {
        let g = grid_with_sheet(&name, &dir, "climb-failed");
        // The compare stub exits 2 for a simulated 4: point 4, the one closer neighbour of 0.
        let pack = with_distance_stubs(&g, Some("4"));
        let state = trusted(&pack, &format!("climb-failed-{name}"));
        let found = climb::hill_climb(&pack, &g.document, Some(&state), &options(1))
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let r = &found.result;
        let points = assert_ranked(&g, &name, r);
        assert_eq!(points, vec![1, 4], "{name}");
        assert_eq!(r.variants[1].score.state, CheckState::Failed, "{name}");
        assert_eq!(found.path, vec![0], "{name}: no move");
        assert_eq!(r.stop.reason, "no_better_neighbour", "{name}");
        assert_eq!(r.front, Some(ids(&[BASELINE])), "{name}");
        assert_eq!(r.best, None, "{name}");
    }
}

#[test]
fn rank_distance_beam_keeps_the_front_by_distance() {
    for (name, dir) in packs() {
        let g = grid_with_sheet(&name, &dir, "beam");
        let pack = with_distance_stubs(&g, None);
        let state = trusted(&pack, &format!("beam-{name}"));
        let found = beam::beam_search(&pack, &g.document, Some(&state), &options(1), 1)
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let r = &found.result;
        let points = assert_ranked(&g, &name, r);
        // Each round's front by distance is one point, so the width of 1 never draws; by the
        // KPI the first round's front would be 1 and 4, both 3.
        let want: Vec<Vec<u64>> = [0, 4, 8, 12, 13, 14, 15, 11, 7, 6, 2]
            .iter()
            .map(|&p| vec![p])
            .collect();
        assert_eq!(found.beams, want, "{name}: the beams");
        assert_eq!(
            points,
            vec![1, 4, 5, 8, 9, 12, 13, 14, 10, 15, 11, 7, 3, 6, 2],
            "{name}: the points"
        );
        assert_eq!(r.stop.reason, "exhausted", "{name}");
        assert_eq!(r.runs, 3 * 16, "{name}");
        assert_eq!(r.front, Some(ids(&["v8"])), "{name}: point 14 alone");
        assert_eq!(r.best.as_deref(), Some("v8"), "{name}");
        assert_eq!(r.seed, None, "{name}: no draw");
    }
}

#[test]
fn rank_distance_the_schema_takes_order_and_reference_only_together() {
    let path = repo().join("fixtures/expected/search/best/beam-best.json");
    let text = std::fs::read_to_string(path).unwrap();
    let plain: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        schema_errors("metaspec-result-1.schema.json", &plain),
        Vec::<String>::new()
    );
    let reference =
        json!({ "path": "zz/sheet.txt", "digest": format!("sha256:{}", "0".repeat(64)) });
    let with = |order: Option<Value>, reference: Option<Value>| {
        let mut v = plain.clone();
        let o = v.as_object_mut().unwrap();
        if let Some(order) = order {
            o.insert(String::from("order"), order);
        }
        if let Some(reference) = reference {
            o.insert(String::from("reference"), reference);
        }
        schema_errors("metaspec-result-1.schema.json", &v)
    };
    assert_eq!(
        with(Some(json!("distance")), Some(reference.clone())),
        Vec::<String>::new()
    );
    assert!(
        !with(Some(json!("distance")), None).is_empty(),
        "order without reference"
    );
    assert!(
        !with(None, Some(reference.clone())).is_empty(),
        "reference without order"
    );
    assert!(
        !with(Some(json!("zz")), Some(reference.clone())).is_empty(),
        "another order"
    );
    let bad = json!({ "path": "zz/sheet.txt", "digest": "zz" });
    assert!(
        !with(Some(json!("distance")), Some(bad)).is_empty(),
        "a digest"
    );
    let extra = json!({ "path": "zz", "digest": format!("sha256:{}", "0".repeat(64)), "zz": 1 });
    assert!(
        !with(Some(json!("distance")), Some(extra)).is_empty(),
        "a member more"
    );
}
