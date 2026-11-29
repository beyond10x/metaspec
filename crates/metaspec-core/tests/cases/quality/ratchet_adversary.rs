//! Adversarial pass over the ratchet (`story:quality-ratchet`). Each case names the defect it is
//! red for, or the line of the suite it guards.

use super::super::common::{repo, scratch};
use metaspec_core::quality::catalogue;
use metaspec_core::quality::ratchet::{self, Held, Place};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn recorded(question: &str) -> Value {
    let path = repo().join(format!("fixtures/ratchet/harbor-{question}.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

fn write(dir: &Path, name: &str, report: &Value) -> PathBuf {
    let path = dir.join(format!("{name}.json"));
    std::fs::write(&path, serde_json::to_string_pretty(report).unwrap() + "\n").unwrap();
    path
}

fn hold(reports: &[PathBuf], place: &Place) -> Held {
    ratchet::ratchet(reports, place, &catalogue::embedded().unwrap())
}

/// Every file under `dir`, relative to it.
fn files(dir: &Path) -> BTreeSet<String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.insert(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(dir, dir, &mut out);
    out
}

/// A checkout as `ratchet::checkout` finds one: the catalogue, the baseline schema and the
/// fixture manifests, and no baselines.
fn checkout(dir: &Path) -> PathBuf {
    let checkout = dir.join("checkout");
    for sub in ["kpis", "schema", "fixtures/manifests", "quality/baselines"] {
        std::fs::create_dir_all(checkout.join(sub)).unwrap();
    }
    for file in [
        "kpis/catalogue.yaml",
        "schema/metaspec-quality-baseline-1.schema.json",
    ] {
        std::fs::copy(repo().join(file), checkout.join(file)).unwrap();
    }
    for entry in std::fs::read_dir(repo().join("fixtures/manifests"))
        .unwrap()
        .flatten()
    {
        std::fs::copy(
            entry.path(),
            checkout.join("fixtures/manifests").join(entry.file_name()),
        )
        .unwrap();
    }
    assert_eq!(ratchet::checkout(&checkout), Some(checkout.clone()));
    checkout
}

/// Guards the first location bullet of the story, which no case of the suite reaches: every
/// case but `private_pack_baseline` gives `Place::Dir`, and that one holds an unknown pack. A
/// fixture pack held by the pack goes to the checkout and nothing goes to the state directory.
/// Green on the tree; red when `private` answers true for every pack.
#[test]
fn adversary_fixture_pack_by_pack_lands_in_the_checkout_only() {
    let dir = scratch("ratchet-adv-fixture-by-pack");
    let checkout = checkout(&dir);
    let report = recorded("kpis");
    let pack = report["pack"].as_str().unwrap().to_string();
    let reports = [write(&dir, "kpis", &report)];
    let state = dir.join("state");
    let place = Place::ByPack {
        checkout: Some(checkout.clone()),
        state: Some(state.clone()),
    };
    let held = hold(&reports, &place);
    assert_eq!(held.code, 0, "{held:?}");
    let want: BTreeSet<String> = report["measurements"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["reading"]["kind"] == "value")
        .map(|m| format!("{pack}/{}.json", m["measure"].as_str().unwrap()))
        .collect();
    assert!(!want.is_empty());
    assert_eq!(files(&checkout.join("quality/baselines")), want);
    assert_eq!(
        files(&state),
        BTreeSet::new(),
        "a fixture pack writes nothing to the state directory"
    );
}

/// design/metaspec.md, the ratchet: "a fixture pack (`fixtures/manifests/<pack>.yaml`) and a
/// public pack of `packs/` in `quality/baselines/<pack>/` of the metaspec checkout that holds
/// the current directory (...; none: exit 2)". Outside a checkout the ratchet takes a fixture
/// pack for one it knows no manifest of, writes its baselines to the state directory and exits
/// 0. Red on the tree.
#[test]
fn adversary_fixture_pack_outside_a_checkout_exits_2() {
    let dir = scratch("ratchet-adv-fixture-no-checkout");
    let reports = [write(&dir, "kpis", &recorded("kpis"))];
    let state = dir.join("state");
    let place = Place::ByPack {
        checkout: None,
        state: Some(state.clone()),
    };
    let held = hold(&reports, &place);
    assert_eq!(
        (held.code, files(&state)),
        (2, BTreeSet::new()),
        "no checkout: exit 2, and a fixture pack's baselines are not forked into the state directory: {held:?}"
    );
}

/// A value worse by one than an integer baseline above 2^53 is compared as an f64, found equal,
/// and written over the baseline. Red on the tree; no measure of the catalogue reaches such a
/// value today.
#[test]
fn adversary_worse_by_one_beyond_f64_precision_exits_1() {
    let dir = scratch("ratchet-adv-huge");
    let report = recorded("spec");
    let measure = "honesty";
    assert_eq!(
        catalogue::embedded()
            .unwrap()
            .get(measure)
            .unwrap()
            .direction
            .as_str(),
        "lower_is_better"
    );
    let with = |v: u64| {
        let mut r = report.clone();
        for m in r["measurements"].as_array_mut().unwrap() {
            if m["measure"] == measure {
                m["reading"]["value"] = json!(v);
            }
        }
        r
    };
    let base = 9_007_199_254_740_992_u64;
    let first = write(&dir, "first", &with(base));
    let worse = write(&dir, "worse", &with(base + 1));
    let place = Place::Dir(dir.join("baselines"));
    assert_eq!(hold(&[first], &place).code, 0);
    let held = hold(&[worse], &place);
    let file: Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join("baselines/harbor").join(format!("{measure}.json")))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        (held.code, file["value"].clone()),
        (1, json!(base)),
        "{held:?}"
    );
}
