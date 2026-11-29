//! The ratchet (`metaspec quality ratchet`): one baseline per pack and measure, format
//! `metaspec-quality-baseline/1`; the first value sets it, a better or equal value is taken into
//! it, a worse one exits 1 and leaves it as it is, and a gap reading keeps it.
//!
//! The cases read the recorded reports of the fixture pack harbor, one per question:
//! `fixtures/ratchet/harbor-kpis.json` and `fixtures/ratchet/harbor-spec.json`, written by
//! `metaspec quality kpis --manifest fixtures/manifests/harbor.yaml --pack fixtures/packs/harbor
//! --json` and the same with `quality spec` and `METASPEC_ESS=fixtures/ess/ess`. A better or
//! worse value is made here from the recorded one. Every case but the location case gives the
//! directory of the baselines (`Place::Dir`, `--baselines`), under its own scratch directory.

use super::super::common::{compiled, copy_dir, load_pack, packs, repo, schema_errors, scratch};
use metaspec_core::manifest::{self, Visibility};
use metaspec_core::quality::catalogue::{self, Catalogue, Direction};
use metaspec_core::quality::ratchet::{self, Held, Place};
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Question;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

fn embedded() -> Catalogue {
    catalogue::embedded().expect("metaspec's catalogue loads")
}

/// A recorded report: `kpis` or `spec`.
fn recorded(question: &str) -> Value {
    let path = repo().join(format!("fixtures/ratchet/harbor-{question}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("a recorded report is JSON")
}

/// Writes a report into `dir` as `<name>.json`.
fn write(dir: &Path, name: &str, report: &Value) -> PathBuf {
    let path = dir.join(format!("{name}.json"));
    std::fs::write(&path, serde_json::to_string_pretty(report).unwrap() + "\n").unwrap();
    path
}

fn hold(reports: &[PathBuf], place: &Place) -> Held {
    ratchet::ratchet(reports, place, &embedded())
}

/// The value a report reads for a measure.
fn value_of(report: &Value, measure: &str) -> Value {
    let m = measurement(report, measure);
    assert_eq!(
        m["reading"]["kind"], "value",
        "{measure} is a value in the recorded report: {m}"
    );
    m["reading"]["value"].clone()
}

fn measurement<'a>(report: &'a Value, measure: &str) -> &'a Value {
    report["measurements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["measure"] == measure)
        .unwrap_or_else(|| panic!("the report measures {measure}"))
}

/// The report with another value for a measure.
fn with_value(report: &Value, measure: &str, value: Value) -> Value {
    let mut report = report.clone();
    for m in report["measurements"].as_array_mut().unwrap() {
        if m["measure"] == measure {
            m["reading"]["value"] = value.clone();
        }
    }
    report
}

/// The measures a report reads as a value.
fn values(report: &Value) -> BTreeSet<String> {
    report["measurements"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["reading"]["kind"] == "value")
        .map(|m| m["measure"].as_str().unwrap().to_string())
        .collect()
}

/// Every file under `dir`, by its path relative to `dir`, with its bytes.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                out.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// The baseline file of a measure, read.
fn baseline(dir: &Path, pack: &str, measure: &str) -> Value {
    let path = dir.join(pack).join(format!("{measure}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("a baseline is JSON")
}

/// The measures of the cases with a better and a worse value, one per direction: the report
/// that measures each, and a value worse than `v` in the measure's direction.
fn directed() -> [(&'static str, &'static str, Direction); 2] {
    [
        ("coverage.blocks", "kpis", Direction::HigherIsBetter),
        ("honesty", "spec", Direction::LowerIsBetter),
    ]
}

/// A value worse than `v` for a direction: half of it (one less when it is 0) for
/// `higher_is_better`, one more for `lower_is_better`.
fn worse(v: &Value, direction: Direction) -> Value {
    let v = v.as_f64().unwrap();
    match direction {
        Direction::HigherIsBetter if v > 0.0 => json!(v * 0.5),
        Direction::HigherIsBetter => json!(v - 1.0),
        Direction::LowerIsBetter => json!(v + 1.0),
    }
}

#[test]
fn first_run_writes_baseline() {
    let dir = scratch("ratchet-first");
    let kpis = recorded("kpis");
    let spec = recorded("spec");
    let reports = [write(&dir, "kpis", &kpis), write(&dir, "spec", &spec)];
    let place = Place::Dir(dir.join("baselines"));
    let catalogue = embedded();

    let first = hold(&reports, &place);
    assert_eq!(first.code, 0, "{first:?}");
    let written = files(&dir.join("baselines"));
    let mut want = BTreeSet::new();
    for report in [&kpis, &spec] {
        for measure in values(report) {
            want.insert(format!("harbor/{measure}.json"));
        }
    }
    assert!(want.len() >= 2, "both reports hold values: {want:?}");
    assert_eq!(
        written.keys().cloned().collect::<BTreeSet<_>>(),
        want,
        "one baseline file per measure read as a value, none for a gap"
    );
    for report in [&kpis, &spec] {
        for measure in values(report) {
            let file = baseline(&dir.join("baselines"), "harbor", &measure);
            assert_eq!(
                schema_errors("metaspec-quality-baseline-1.schema.json", &file),
                Vec::<String>::new(),
                "{measure}: {file}"
            );
            let row = catalogue.get(&measure).unwrap();
            assert_eq!(
                file,
                json!({
                    "format": "metaspec-quality-baseline/1",
                    "pack": "harbor",
                    "measure": measure,
                    "value": value_of(report, &measure),
                    "direction": row.direction.as_str(),
                    "source_digest": report["source_digest"],
                }),
                "{measure}"
            );
        }
    }

    let again = hold(&reports, &place);
    assert_eq!(again.code, 0, "an equal run exits 0: {again:?}");
    assert_eq!(
        files(&dir.join("baselines")),
        written,
        "an equal run leaves every file as it is"
    );
}

#[test]
fn better_value_taken() {
    for (measure, question, direction) in directed() {
        assert_eq!(embedded().get(measure).unwrap().direction, direction);
        let dir = scratch(&format!("ratchet-better-{measure}"));
        let report = recorded(question);
        let v = value_of(&report, measure);
        let lesser = write(
            &dir,
            "lesser",
            &with_value(&report, measure, worse(&v, direction)),
        );
        let mut better = report.clone();
        better["source_digest"] = json!("sha256:the-better-report");
        let better = write(&dir, "better", &better);
        let place = Place::Dir(dir.join("baselines"));

        let first = hold(&[lesser], &place);
        assert_eq!(first.code, 0, "{measure}: {first:?}");
        assert_eq!(
            baseline(&dir.join("baselines"), "harbor", measure)["value"],
            worse(&v, direction)
        );
        let taken = hold(&[better], &place);
        assert_eq!(
            taken.code, 0,
            "{measure}: a better value is taken: {taken:?}"
        );
        let file = baseline(&dir.join("baselines"), "harbor", measure);
        assert_eq!(
            file["value"], v,
            "{measure}: the better value is in the file"
        );
        assert_eq!(
            file["source_digest"], "sha256:the-better-report",
            "{measure}"
        );
        assert_eq!(file["direction"], direction.as_str(), "{measure}");
    }
}

#[test]
fn worse_value_exits_1() {
    for (measure, question, direction) in directed() {
        let dir = scratch(&format!("ratchet-worse-{measure}"));
        let report = recorded(question);
        let v = value_of(&report, measure);
        let bad = worse(&v, direction);
        let recorded = write(&dir, "recorded", &report);
        let lesser = write(&dir, "lesser", &with_value(&report, measure, bad.clone()));
        let place = Place::Dir(dir.join("baselines"));

        let first = hold(&[recorded], &place);
        assert_eq!(first.code, 0, "{measure}: {first:?}");
        let before = files(&dir.join("baselines"));
        let held = hold(&[lesser], &place);
        assert_eq!(held.code, 1, "{measure}: a worse value exits 1: {held:?}");
        let line = held
            .err
            .lines()
            .find(|l| l.contains(measure))
            .unwrap_or_else(|| panic!("{measure}: the measure is named: {held:?}"));
        assert!(
            line.contains(&bad.to_string()) && line.contains(&format!("baseline {v}")),
            "{measure}: the value {bad} and the baseline {v} are named: {line}"
        );
        assert_eq!(
            files(&dir.join("baselines")),
            before,
            "{measure}: the baseline file is unchanged"
        );
    }
}

#[test]
fn gap_keeps_baseline() {
    let dir = scratch("ratchet-gap");
    let report = recorded("kpis");
    let measure = "coverage.blocks";
    let recorded = write(&dir, "recorded", &report);
    let mut gap = report.clone();
    for m in gap["measurements"].as_array_mut().unwrap() {
        if m["measure"] == measure {
            m["reading"] = json!({ "kind": "gap", "gap": "an invented missing input" });
            m["behind"] = json!([]);
        }
    }
    gap["gaps"].as_array_mut().unwrap().push(json!({
        "kind": "measure",
        "feature": measure,
        "needs": "L1",
        "summary": "an invented missing input",
    }));
    let gap = write(&dir, "gap", &gap);
    let place = Place::Dir(dir.join("baselines"));

    let first = hold(&[recorded], &place);
    assert_eq!(first.code, 0, "{first:?}");
    let before = files(&dir.join("baselines"));
    let held = hold(&[gap], &place);
    assert_eq!(held.code, 0, "a gap reading does not fail: {held:?}");
    assert_eq!(
        files(&dir.join("baselines")),
        before,
        "the baseline is kept"
    );
    assert!(
        held.out
            .lines()
            .any(|l| l.contains(measure) && l.contains("an invented missing input")),
        "the gap is printed: {held:?}"
    );
}

#[test]
fn private_pack_baseline() {
    let dir = scratch("ratchet-private");
    // A checkout as the ratchet sees one: the fixture manifests, and an empty quality/baselines.
    let checkout = dir.join("checkout");
    std::fs::create_dir_all(checkout.join("quality/baselines")).unwrap();
    std::fs::create_dir_all(checkout.join("fixtures/manifests")).unwrap();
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
    // A private pack: a manifest of its own, outside the checkout, from the harbor fixture's.
    let text = std::fs::read_to_string(repo().join("fixtures/manifests/harbor.yaml")).unwrap();
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with("pack: ") {
                String::from("pack: sealed\n")
            } else if l.starts_with("visibility: ") {
                String::from("visibility: private\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    std::fs::write(dir.join("sealed.yaml"), &text).unwrap();
    let written = manifest::parse(&text).expect("the private manifest parses");
    assert_eq!(written.visibility, Visibility::Private);
    let pack = written.pack.clone();

    let mut reports = Vec::new();
    let mut want = BTreeSet::new();
    for question in ["kpis", "spec"] {
        let mut report = recorded(question);
        report["pack"] = json!(pack);
        // A report carries the visibility of the manifest it was measured with.
        report["visibility"] = json!("private");
        for measure in values(&report) {
            want.insert(format!("{measure}.json"));
        }
        reports.push(write(&dir, question, &report));
    }
    let state = dir.join("state");
    // SAFETY: cargo-nextest runs each test in its own process; no other thread of it reads the
    // environment.
    unsafe { std::env::set_var("XDG_STATE_HOME", &state) };

    let held = hold(&reports, &Place::by_pack(Some(checkout.clone())));
    assert_eq!(held.code, 0, "{held:?}");
    let kept = files(&state.join("metaspec/quality/baselines").join(&pack));
    assert_eq!(
        kept.keys().cloned().collect::<BTreeSet<_>>(),
        want,
        "one file per measure under $XDG_STATE_HOME/metaspec/quality/baselines/{pack}/"
    );
    assert_eq!(
        files(&checkout.join("quality/baselines")),
        BTreeMap::new(),
        "nothing of a private pack under the checkout's quality/baselines/"
    );
}

/// A checkout as `ratchet::checkout` finds one, under `dir`: the catalogue, the baseline schema,
/// the fixture manifests and an empty `quality/baselines/`; with the fixture pack directories
/// when `packs` is true.
fn scratch_checkout(dir: &Path, packs: bool) -> PathBuf {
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
    copy_dir(
        &repo().join("fixtures/manifests"),
        &checkout.join("fixtures/manifests"),
    );
    if packs {
        copy_dir(
            &repo().join("fixtures/packs"),
            &checkout.join("fixtures/packs"),
        );
    }
    assert_eq!(ratchet::checkout(&checkout), Some(checkout.clone()));
    checkout
}

/// Both recorded reports with another pack, visibility and source digest.
fn reports_as(dir: &Path, pack: &str, visibility: &str, digest: &str) -> Vec<PathBuf> {
    ["kpis", "spec"]
        .into_iter()
        .map(|question| {
            let mut report = recorded(question);
            report["pack"] = json!(pack);
            report["visibility"] = json!(visibility);
            report["source_digest"] = json!(digest);
            write(dir, question, &report)
        })
        .collect()
}

/// The baseline files the recorded reports write for a pack, `<pack>/<measure>.json`.
fn want_files(pack: &str) -> BTreeSet<String> {
    let mut want = BTreeSet::new();
    for question in ["kpis", "spec"] {
        for measure in values(&recorded(question)) {
            want.insert(format!("{pack}/{measure}.json"));
        }
    }
    want
}

/// The names of the files under `dir`.
fn names(dir: &Path) -> BTreeSet<String> {
    files(dir).keys().cloned().collect()
}

/// The first fixture manifest, by name, whose visibility is `visibility`: its pack name.
fn fixture_with(visibility: Visibility) -> String {
    let mut names: Vec<String> = std::fs::read_dir(repo().join("fixtures/manifests"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let text = std::fs::read_to_string(p).unwrap();
            manifest::parse(&text).unwrap().visibility == visibility
        })
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("a fixture manifest with visibility {visibility:?}"))
}

/// The source digest of a fixture pack with its own manifest, as `metaspec quality` writes it.
fn fixture_digest(name: &str) -> String {
    let dir = repo().join("fixtures/packs").join(name);
    let (report, pack) = load_pack(&dir);
    let pack = pack.unwrap_or_else(|| panic!("{name} loads: {:?}", report.errors));
    registry::source_digest(&pack)
}

fn hold_by_pack(reports: &[PathBuf], checkout: Option<PathBuf>, state: &Path) -> Held {
    let place = Place::ByPack {
        checkout,
        state: Some(state.to_path_buf()),
    };
    ratchet::ratchet_with(reports, &place, &embedded(), &compiled)
}

/// Every report `metaspec quality` writes carries the visibility of the manifest it measured
/// the pack with, on both fixture packs.
#[test]
fn report_carries_the_visibility_of_its_manifest() {
    for (name, dir) in packs() {
        let (loaded, pack) = load_pack(&dir);
        let pack = pack.unwrap_or_else(|| panic!("{name} loads: {:?}", loaded.errors));
        let input = Input::new(&pack, None, Duration::from_secs(5));
        let report = registry::run(Question::KpiCatalogue, &embedded(), &input).unwrap();
        assert_eq!(report.visibility, Some(pack.manifest.visibility), "{name}");
        let value = serde_json::to_value(&report).unwrap();
        let word = match pack.manifest.visibility {
            Visibility::Public => "public",
            Visibility::Private => "private",
        };
        assert_eq!(value["visibility"], word, "{name}");
        assert_eq!(
            schema_errors("metaspec-quality-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
    }
}

/// D392: a report of a public pack of `packs/` goes to the checkout, nothing to the state
/// directory.
#[test]
fn public_pack_by_pack_lands_in_the_checkout() {
    let dir = scratch("ratchet-public-by-pack");
    let checkout = scratch_checkout(&dir, false);
    let name = metaspec_core::known::names()[0];
    let manifest = metaspec_core::pack::known_manifest(name).unwrap().unwrap();
    assert_eq!(manifest.visibility, Visibility::Public, "{name}");
    let reports = reports_as(&dir, name, "public", "sha256:a-public-pack");
    let state = dir.join("state");
    let held = hold_by_pack(&reports, Some(checkout.clone()), &state);
    assert_eq!(held.code, 0, "{held:?}");
    assert_eq!(names(&checkout.join("quality/baselines")), want_files(name));
    assert_eq!(
        names(&state),
        BTreeSet::new(),
        "nothing in the state directory"
    );
}

/// D390: a private fixture pack measured with its own manifest (its pack and source digest are
/// those of the fixture metaspec carries) goes to the checkout.
#[test]
fn private_fixture_pack_with_its_own_digest_lands_in_the_checkout() {
    let dir = scratch("ratchet-private-fixture");
    let checkout = scratch_checkout(&dir, true);
    let name = fixture_with(Visibility::Private);
    let reports = reports_as(&dir, &name, "private", &fixture_digest(&name));
    let state = dir.join("state");
    let held = hold_by_pack(&reports, Some(checkout.clone()), &state);
    assert_eq!(held.code, 0, "{held:?}");
    assert_eq!(
        names(&checkout.join("quality/baselines")),
        want_files(&name)
    );
    assert_eq!(
        names(&state),
        BTreeSet::new(),
        "nothing in the state directory"
    );
}

/// D390: a private manifest that keeps the name of a fixture pack of either visibility, and
/// measures other sources, goes to the state directory, nothing to the checkout.
#[test]
fn private_copy_of_a_fixture_name_lands_in_the_state_directory() {
    for visibility in [Visibility::Private, Visibility::Public] {
        let dir = scratch(&format!("ratchet-private-copy-{visibility:?}"));
        let checkout = scratch_checkout(&dir, true);
        let name = fixture_with(visibility);
        let reports = reports_as(&dir, &name, "private", "sha256:another-pack-of-that-name");
        let state = dir.join("state");
        let held = hold_by_pack(&reports, Some(checkout.clone()), &state);
        assert_eq!(held.code, 0, "{held:?}");
        assert_eq!(
            names(&checkout.join("quality/baselines")),
            BTreeSet::new(),
            "{name}: nothing under the checkout"
        );
        assert_eq!(
            names(&state.join("quality/baselines")),
            want_files(&name),
            "{name}"
        );
    }
}

/// D390: a report without `visibility` (written before the field) is private.
#[test]
fn report_without_visibility_lands_in_the_state_directory() {
    let dir = scratch("ratchet-no-visibility");
    let checkout = scratch_checkout(&dir, false);
    let name = metaspec_core::known::names()[0];
    let reports: Vec<PathBuf> = ["kpis", "spec"]
        .into_iter()
        .map(|question| {
            let mut report = recorded(question);
            report["pack"] = json!(name);
            report.as_object_mut().unwrap().remove("visibility");
            write(&dir, question, &report)
        })
        .collect();
    let state = dir.join("state");
    let held = hold_by_pack(&reports, Some(checkout.clone()), &state);
    assert_eq!(held.code, 0, "{held:?}");
    assert_eq!(names(&checkout.join("quality/baselines")), BTreeSet::new());
    assert_eq!(names(&state.join("quality/baselines")), want_files(name));
}

/// D394: an equal value from a report with another source digest leaves the file as it is; only
/// a first or a better value writes it.
#[test]
fn equal_value_leaves_the_file_untouched() {
    let dir = scratch("ratchet-equal");
    let report = recorded("kpis");
    let first = write(&dir, "first", &report);
    let mut moved = report.clone();
    moved["source_digest"] = json!("sha256:the-sources-moved-on");
    let moved = write(&dir, "moved", &moved);
    let place = Place::Dir(dir.join("baselines"));
    assert_eq!(hold(&[first], &place).code, 0);
    let before = files(&dir.join("baselines"));
    let held = hold(&[moved], &place);
    assert_eq!(held.code, 0, "{held:?}");
    assert_eq!(
        files(&dir.join("baselines")),
        before,
        "an equal value keeps the file and its source digest"
    );
}

/// D393: two integers are compared exactly; one better by one above 2^53 is taken.
#[test]
fn better_by_one_beyond_f64_precision_is_taken() {
    let dir = scratch("ratchet-huge-better");
    let measure = "honesty";
    let report = recorded("spec");
    let base = 9_007_199_254_740_993_u64;
    let first = write(&dir, "first", &with_value(&report, measure, json!(base)));
    let better = write(
        &dir,
        "better",
        &with_value(&report, measure, json!(base - 1)),
    );
    let place = Place::Dir(dir.join("baselines"));
    assert_eq!(hold(&[first], &place).code, 0);
    let held = hold(&[better], &place);
    assert_eq!(held.code, 0, "{held:?}");
    assert_eq!(
        baseline(&dir.join("baselines"), "harbor", measure)["value"],
        json!(base - 1)
    );
}
