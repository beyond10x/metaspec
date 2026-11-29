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
