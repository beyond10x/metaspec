//! `metaspec search`: the built binary on the marked document of a fixture pack, with a copy of
//! its manifest whose `tool.run` is the pack's stub of `fixtures/search/`, trusted in a state
//! directory of the test's own. The result written to `--out` is byte-equal to the committed
//! `fixtures/expected/search/<pack>.json`. No word of a pack is written here.

use super::{manifest_of, metaspec_with, packs, repo, scratch, trust_with};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

/// A copy of the fixture manifest whose `tool.run` is `sh fixtures/search/stub-check-<name>.sh`.
fn stub_manifest(dir: &Path, at: &Path) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let stub = repo().join(format!("fixtures/search/stub-check-{name}.sh"));
    manifest["tool"]["run"] = serde_json::json!(["sh", stub.to_string_lossy()]);
    let path = at.join(format!("{name}.yaml"));
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    path
}

/// The marked document of a fixture pack, as `fixtures/expected/space/<name>.json` names it.
fn marked(dir: &Path) -> String {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(repo().join(format!("fixtures/expected/space/{name}.json")))
        .unwrap();
    let space: Value = serde_json::from_str(&text).unwrap();
    space["document"].as_str().unwrap().to_string()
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

#[test]
fn search_run_cli_writes_the_golden_to_out_and_refuses_a_budget_of_0() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let at = scratch(&format!("search-run-cli-{name}"));
        let state = at.join("state");
        let manifest = stub_manifest(&dir, &at);
        let document = marked(&dir);
        let trusted = trust_with(&state, &dir, &manifest);
        assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");

        let out = at.join("result.json");
        let run = search(
            &state,
            &manifest,
            &dir,
            &document,
            &["--seed", "7", "--out", out.to_str().unwrap()],
        );
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        assert!(run.stdout.is_empty(), "{name}: the result goes to --out");
        let golden = repo().join(format!("fixtures/expected/search/{name}.json"));
        assert!(
            std::fs::read(&out).unwrap() == std::fs::read(&golden).unwrap(),
            "{name}: {} differs from {}",
            out.display(),
            golden.display()
        );

        let zero = search(&state, &manifest, &dir, &document, &["--budget", "0"]);
        assert_eq!(zero.status.code(), Some(2), "{name}: {zero:?}");
    }
}

/// Place A of the grid of `metaspec-core`'s `search_climb` per fixture pack: the pack, the part
/// before the marked one and its numeric field.
const PLACE_A: [(&str, &str, &str); 2] = [
    ("harbor", "lone_berth", "reach"),
    ("orchard", "apple", "age"),
];

/// The grid of `story:search-hill-climb` in a copy of the pack under `at`: the marked place of
/// the marked document (place B) and place A each `{ value: 0, vary: { min: 0, max: 3, step: 1 } }`,
/// written as `metaspec-core`'s `search_climb` writes it; and a copy of the fixture manifest whose
/// check is `sh fixtures/search/stub-check-grid.sh <pack>`, read by a neutral adapter.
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

#[test]
fn search_run_cli_strategy_hill_climb_climbs_the_grid() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let at = scratch(&format!("search-run-cli-climb-{name}"));
        let state = at.join("state");
        let (copy, manifest, document) = grid(&dir, &at);
        let trusted = trust_with(&state, &copy, &manifest);
        assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");

        let run = search(
            &state,
            &manifest,
            &copy,
            &document,
            &["--strategy", "hill_climb", "--seed", "1"],
        );
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        let text = String::from_utf8(run.stdout).unwrap();
        assert!(
            text.contains(r#""strategy": "hill_climb""#),
            "{name}: {text}"
        );
        let result: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(result["runs"], 5, "{name}: the baseline and 4 candidates");
        assert_eq!(result["stop"]["reason"], "no_better_neighbour", "{name}");
        let golden = repo().join(format!("fixtures/expected/search/climb/{name}-seed1.json"));
        assert!(
            text.as_bytes() == std::fs::read(&golden).unwrap(),
            "{name}: the result differs from {}",
            golden.display()
        );
    }
}

#[test]
fn search_run_cli_strategy_beam_searches_the_grid_and_refuses_a_width_of_0() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let at = scratch(&format!("search-run-cli-beam-{name}"));
        let state = at.join("state");
        let (copy, manifest, document) = grid(&dir, &at);
        let trusted = trust_with(&state, &copy, &manifest);
        assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");

        let run = search(
            &state,
            &manifest,
            &copy,
            &document,
            &["--strategy", "beam", "--beam-width", "2", "--seed", "2"],
        );
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        let text = String::from_utf8(run.stdout).unwrap();
        assert!(text.contains(r#""strategy": "beam""#), "{name}: {text}");
        let result: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(result["beam_width"], 2, "{name}");
        assert_eq!(result["runs"], 16, "{name}: the baseline and 15 candidates");
        assert_eq!(result["stop"]["reason"], "exhausted", "{name}");
        let golden = repo().join(format!("fixtures/expected/search/beam/{name}-seed2.json"));
        assert!(
            text.as_bytes() == std::fs::read(&golden).unwrap(),
            "{name}: the result differs from {}",
            golden.display()
        );

        let zero = search(
            &state,
            &manifest,
            &copy,
            &document,
            &["--strategy", "beam", "--beam-width", "0"],
        );
        assert_eq!(zero.status.code(), Some(2), "{name}: {zero:?}");
    }
}

#[test]
fn search_run_cli_help_names_beam_and_the_default_width_4() {
    let state = scratch("search-run-cli-beam-help");
    let help = metaspec_with(&state, &["search".into(), "--help".into()]);
    assert_eq!(help.status.code(), Some(0), "{help:?}");
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(text.contains("beam"), "{text}");
    assert!(text.contains("--beam-width <N>"), "{text}");
    assert!(text.contains("[default: 4]"), "{text}");
}

/// D146: `--beam-width` with a strategy other than `beam` is refused with exit 2 and one line
/// naming the flag and the strategy, on a grid where the same search without the flag runs.
fn assert_width_refused(strategy: &str, extra: &[&str]) {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let at = scratch(&format!("search-run-cli-beam-width-{strategy}-{name}"));
        let state = at.join("state");
        let (copy, manifest, document) = grid(&dir, &at);
        let trusted = trust_with(&state, &copy, &manifest);
        assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");

        let plain = search(&state, &manifest, &copy, &document, extra);
        assert_eq!(plain.status.code(), Some(0), "{name}: {plain:?}");

        let mut with_width = extra.to_vec();
        with_width.extend(["--beam-width", "2"]);
        let refused = search(&state, &manifest, &copy, &document, &with_width);
        assert_eq!(refused.status.code(), Some(2), "{name}: {refused:?}");
        assert!(refused.stdout.is_empty(), "{name}: {refused:?}");
        let text = String::from_utf8(refused.stderr).unwrap();
        assert_eq!(text.lines().count(), 1, "{name}: one line: {text}");
        assert!(text.contains("--beam-width"), "{name}: {text}");
        assert!(text.contains(strategy), "{name}: {text}");
    }
}

#[test]
fn search_run_cli_beam_width_with_hill_climb_is_refused() {
    assert_width_refused("hill_climb", &["--strategy", "hill_climb"]);
}

#[test]
fn search_run_cli_beam_width_with_enumerate_or_no_strategy_is_refused() {
    assert_width_refused("enumerate", &[]);
    assert_width_refused("enumerate", &["--strategy", "enumerate"]);
}
