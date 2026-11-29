//! Adversarial cases of `metaspec search --strategy beam`: the built binary on the grid of
//! `story:search-hill-climb` in a copy of a fixture pack, with a copy of the fixture manifest
//! whose check is `sh fixtures/search/stub-check-grid.sh <pack>`, read by a neutral adapter,
//! trusted in a state directory of the test's own. Only the names the story gives the grid (the
//! places A) are written here.

use super::{manifest_of, metaspec_with, packs, repo, scratch, trust_with};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

/// Place A of the grid per fixture pack, as the story names it.
const PLACE_A: [(&str, &str, &str); 2] = [
    ("harbor", "lone_berth", "reach"),
    ("orchard", "apple", "age"),
];

/// The grid in a copy of the pack under `at`, and a copy of the fixture manifest whose check is
/// the grid stub.
fn grid(dir: &Path, at: &Path) -> (PathBuf, PathBuf, String) {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(repo().join(format!("fixtures/expected/space/{name}.json")))
        .unwrap();
    let space: Value = serde_json::from_str(&text).unwrap();
    let document = space["document"].as_str().unwrap().to_string();
    let place = &space["places"][0];
    let b_part = place["subject"]
        .as_str()
        .unwrap()
        .strip_prefix("part:")
        .unwrap();
    let b_path = place["path"].as_str().unwrap();
    let (_, a_part, a_path) = PLACE_A.iter().find(|(p, _, _)| *p == name).unwrap();

    let copy = at.join(&name);
    super::copy(dir, &copy);
    let text = std::fs::read_to_string(copy.join(&document)).unwrap();
    let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    let marker = serde_json::json!({ "value": 0, "vary": { "min": 0, "max": 3, "step": 1 } });
    doc["parts"][*a_part][*a_path] = marker.clone();
    doc["parts"][b_part][b_path] = marker;
    std::fs::write(
        copy.join(&document),
        serde_yaml_ng::to_string(&doc).unwrap(),
    )
    .unwrap();

    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let stub = repo().join("fixtures/search/stub-check-grid.sh");
    manifest["tool"] = serde_json::json!({
        "run": ["sh"],
        "verbs": { "check": {
            "args": [stub.to_string_lossy(), name],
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
        } },
    });
    let path = at.join(format!("{name}.yaml"));
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    (copy, path, document)
}

fn search(state: &Path, manifest: &Path, dir: &Path, document: &str, extra: &[&str]) -> Output {
    let mut args: Vec<OsString> = vec![
        "search".into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        document.into(),
    ];
    args.extend(extra.iter().map(OsString::from));
    metaspec_with(state, &args)
}

/// The story: `--beam-width N` is "at least 1, default 4, printed by `--help` and recorded as
/// `beam_width`". The unit's CLI test checks the default only in the help text. `--strategy beam`
/// without the flag records `beam_width` 4 and searches as width 4: on the grid with seed 2 no
/// front is wider than 4, so every point is scored (`exhausted`, 16 runs) and no shuffle draws
/// (`seed` null). `--strategy hill_climb` records no `beam_width`.
#[test]
fn search_beam_adv_cli_the_default_width_is_4_and_only_beam_records_it() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let at = scratch(&format!("search-beam-adv-cli-default-{name}"));
        let state = at.join("state");
        let (copy, manifest, document) = grid(&dir, &at);
        let trusted = trust_with(&state, &copy, &manifest);
        assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");

        let run = search(
            &state,
            &manifest,
            &copy,
            &document,
            &["--strategy", "beam", "--seed", "2"],
        );
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        let result: Value = serde_json::from_slice(&run.stdout).unwrap();
        assert_eq!(result["strategy"], "beam", "{name}");
        assert_eq!(result["beam_width"], 4, "{name}");
        assert_eq!(result["runs"], 16, "{name}");
        assert_eq!(result["stop"]["reason"], "exhausted", "{name}");
        assert_eq!(result["seed"], Value::Null, "{name}: no shuffle drew");

        let climb = search(
            &state,
            &manifest,
            &copy,
            &document,
            &["--strategy", "hill_climb", "--seed", "2"],
        );
        assert_eq!(climb.status.code(), Some(0), "{name}: {climb:?}");
        let result: Value = serde_json::from_slice(&climb.stdout).unwrap();
        assert_eq!(result["strategy"], "hill_climb", "{name}");
        assert!(
            result.get("beam_width").is_none(),
            "{name}: a climb records no beam_width: {result}"
        );
    }
}

/// The story: "One seed on one document gives one result, byte for byte", and `--out` is that of
/// `story:search-enumerate`. Width 1, seed 2, written to `--out` twice: the same bytes, the same
/// as stdout of a third run.
#[test]
fn search_beam_adv_cli_width_1_writes_the_same_bytes_to_out_and_stdout() {
    let dir = packs().remove(0);
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let at = scratch(&format!("search-beam-adv-cli-bytes-{name}"));
    let state = at.join("state");
    let (copy, manifest, document) = grid(&dir, &at);
    let trusted = trust_with(&state, &copy, &manifest);
    assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");
    let args = ["--strategy", "beam", "--beam-width", "1", "--seed", "2"];
    let mut written = Vec::new();
    for n in 0..2 {
        let out = at.join(format!("zz-result-{n}.json"));
        let mut extra: Vec<&str> = args.to_vec();
        let out_text = out.to_string_lossy().into_owned();
        extra.extend(["--out", out_text.as_str()]);
        let run = search(&state, &manifest, &copy, &document, &extra);
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        assert!(run.stdout.is_empty(), "{name}: the result goes to --out");
        written.push(std::fs::read(&out).unwrap());
    }
    let shown = search(&state, &manifest, &copy, &document, &args);
    assert_eq!(shown.status.code(), Some(0), "{name}: {shown:?}");
    assert!(written[0] == written[1], "{name}: two runs, two results");
    assert!(
        written[0] == shown.stdout,
        "{name}: --out and stdout differ"
    );
    let result: Value = serde_json::from_slice(&shown.stdout).unwrap();
    assert_eq!(result["beam_width"], 1, "{name}");
    assert_eq!(result["runs"], 13, "{name}");
    assert_eq!(result["stop"]["reason"], "no_better_neighbour", "{name}");
}
