//! Adversarial cases of a search ranked by distance (`story:reference-ranking`, D282, D307).
//!
//! Dominance on distance compares two candidates over the keys both have (D307), so it is not
//! transitive: four candidates whose comparable keys overlap pairwise, each nearer than the one
//! before on the one key they share, dominate one another in a ring. On the grid of
//! `search_climb` (point n = 4a + b) the points 0, 1, 5 and 4 are such a ring and neighbours in
//! that order, so a hill climb that may move to a neighbour scored before moves round it.
//!
//! Every run is on a copy of a fixture pack whose tool is `sh`: the check `stub-check-grid.sh`,
//! the compare `stub-compare-distance.sh`, and a simulation this file writes into its scratch
//! directory that answers, per point, a different set of the figures `zz_k1` to `zz_k4` of the
//! reference sheet (every other point answers none of them). No word of a pack is written here.

use super::common::{load_changed, packs, repo, scratch};
use super::search_climb::{Grid, grid};
use metaspec_core::Pack;
use metaspec_core::manifest::{CheckAdapter, CompareAdapter, SimulateAdapter};
use metaspec_core::search::climb;
use metaspec_core::search::run::Options;
use metaspec_core::tool;
use serde_json::json;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

/// The simulation of the ring: the figures of points 0, 1, 5 and 4, the distance of each from
/// the sheet's 0 the number answered.
///
///   p0 (a 0, b 0): zz_k1 2, zz_k4 1
///   p1 (a 0, b 1): zz_k1 1, zz_k2 2     nearer than p0 on zz_k1
///   p5 (a 1, b 1): zz_k2 1, zz_k3 2     nearer than p1 on zz_k2
///   p4 (a 1, b 0): zz_k3 1, zz_k4 2     nearer than p5 on zz_k3; p0 is nearer than p4 on zz_k4
const RING_STUB: &str = r#"#!/bin/sh
fail() { printf '{"error": "%s"}\n' "$1"; exit 2; }
[ $# -eq 2 ] || fail "usage"
[ -f "$2" ] || fail "no such document"
marked() {
  tr '\n' ' ' <"$2" | tr -d "'\"" | sed -n "s/.*[ {]$1:[ {]*value: *\([^ ,}]*\).*/\1/p"
}
case "$1" in
harbor) a=$(marked reach "$2"); b=$(marked draught "$2") ;;
orchard) a=$(marked age "$2"); b=$(marked hands "$2") ;;
*) fail "no pack this stub answers" ;;
esac
case "$a$b" in
00) printf '{"kpis": {"zz_k1": 2, "zz_k4": 1}}\n' ;;
01) printf '{"kpis": {"zz_k1": 1, "zz_k2": 2}}\n' ;;
11) printf '{"kpis": {"zz_k2": 1, "zz_k3": 2}}\n' ;;
10) printf '{"kpis": {"zz_k3": 1, "zz_k4": 2}}\n' ;;
*) printf '{"kpis": {"zz_other": 0}}\n' ;;
esac
"#;

/// The path of the reference sheet inside the grid's copy.
const SHEET: &str = "zz-measured/ring.txt";

fn stub(file: &str) -> String {
    repo()
        .join("fixtures/search")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

/// The grid of a fixture pack with the ring's sheet and the ring's simulation, trusted.
fn ring(name: &str, dir: &std::path::Path, tag: &str, simulation: &str) -> (Grid, Pack, PathBuf) {
    let g = grid(name, dir, &format!("rank-distance-adversary-{tag}"));
    let sheet = g.copy.join(SHEET);
    std::fs::create_dir_all(sheet.parent().unwrap()).unwrap();
    std::fs::write(
        &sheet,
        "whole - zz_k1 0 zz-unit\nwhole - zz_k2 0 zz-unit\nwhole - zz_k3 0 zz-unit\nwhole - zz_k4 0 zz-unit\n",
    )
    .unwrap();
    let base = scratch(&format!("search-rank-distance-adversary-{tag}-{name}"));
    let simulate_stub = base.join("zz-ring-simulate.sh");
    std::fs::write(&simulate_stub, simulation).unwrap();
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
        "args": [simulate_stub.to_string_lossy(), g.name],
        "error": "/error",
        "kpis": { "at": "/kpis" },
    }))
    .unwrap();
    let text =
        std::fs::read_to_string(repo().join("fixtures/search/compare-distance.yaml")).unwrap();
    let mut compare: CompareAdapter = serde_yaml_ng::from_str(&text).unwrap();
    let mut head = vec![stub("stub-compare-distance.sh")];
    head.append(&mut compare.args);
    compare.args = head;
    let (report, pack) = load_changed(&g.copy, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
        tool.verbs.simulate = Some(simulate);
        tool.verbs.compare = Some(compare);
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    let pack = pack.expect("the pack loads");
    let state = base.join("state");
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    (g, pack, state)
}

/// The hill climb of the grid of `name` with the simulation `stub` (scratch tagged `tag`), on its
/// own thread, given
/// 20 s: its path and stop reason, or why it did not end.
fn climb_within(
    name: &str,
    dir: &std::path::Path,
    tag: &str,
    stub: &str,
) -> Result<(Vec<u64>, String), String> {
    let (g, pack, state) = ring(name, dir, tag, stub);
    let options = Options {
        seed: 1,
        simulate: true,
        reference: Some(SHEET.to_string()),
        time_limit_seconds: 10,
        ..Options::default()
    };
    let document = g.document.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let found = climb::hill_climb(&pack, &document, Some(&state), &options);
        let _ = tx.send(found.map(|c| (c.path, c.result.stop.reason.clone())));
    });
    match rx.recv_timeout(Duration::from_secs(20)) {
        Ok(Ok(found)) => Ok(found),
        Ok(Err(why)) => panic!("{name}: the climb was refused: {why}"),
        Err(_) => Err(format!(
            "{name}: the hill climb by distance did not end within 20 s (its time limit is 10 s)"
        )),
    }
}

/// The control: the ring broken at one edge (point 4 answers no `zz_k4`, so it has no key in
/// common with point 0) is climbed 0, 1, 5, 4 and the climb stops there.
#[test]
fn rank_distance_adversary_hill_climb_ends_when_the_ring_is_broken() {
    let broken = RING_STUB.replace(
        r#"10) printf '{"kpis": {"zz_k3": 1, "zz_k4": 2}}\n' ;;"#,
        r#"10) printf '{"kpis": {"zz_k3": 1}}\n' ;;"#,
    );
    assert_ne!(broken, RING_STUB);
    for (name, dir) in packs() {
        let (path, reason) =
            climb_within(&name, &dir, "broken", &broken).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(path, vec![0, 1, 5, 4], "{name}");
        assert_eq!(reason, "no_better_neighbour", "{name}");
    }
}

/// A hill climb ranked by distance ends: the ring of points 0, 1, 5, 4 has a better neighbour at
/// every step, all of them scored after the first lap, so a climb that moves to a neighbour it
/// scored before neither scores nor reaches its budget nor checks its time limit again. The
/// whole space is 16 points of three `sh` runs each.
#[test]
fn rank_distance_adversary_hill_climb_ends_on_a_ring_of_dominance() {
    for (name, dir) in packs() {
        let found = climb_within(&name, &dir, "ring", RING_STUB);
        match found {
            Ok((path, reason)) => {
                assert!(
                    path.len() <= 16,
                    "{name}: {} moves, stop {reason}",
                    path.len()
                );
            }
            Err(why) => panic!(
                "{why}: it moves round the ring 0 -> 1 -> 5 -> 4 -> 0 of points it scored before"
            ),
        }
    }
}
