//! Adversarial cases of `metaspec score`: a deadline too large for a duration, a document whose
//! file name has a space and starts with `-`, and a tool that refuses or answers no JSON. The tool
//! is a stub of the test's own words where one is needed. No word of a pack is written here.

use super::{copy, manifest_of, metaspec_with, packs, schema, scratch, trust_with};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

/// The first document of the first `parts-links/1` class of a manifest, relative to the pack.
fn first_document(dir: &Path, manifest: &Path) -> String {
    let manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest).unwrap()).unwrap();
    for class in manifest["documents"].as_array().unwrap() {
        if class["shape"] != "parts-links/1" {
            continue;
        }
        let glob = class["paths"][0].as_str().unwrap();
        let (folder, file) = glob.rsplit_once('/').unwrap();
        let suffix = file.strip_prefix('*').unwrap();
        let mut names: Vec<String> = std::fs::read_dir(dir.join(folder))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(suffix))
            .collect();
        names.sort();
        return format!("{folder}/{}", names[0]);
    }
    panic!("no parts-links/1 class");
}

fn score(state: &Path, manifest: &Path, dir: &Path, head: &[&str], document: &str) -> Output {
    let mut args: Vec<OsString> = vec![
        "score".into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
    ];
    args.extend(head.iter().map(OsString::from));
    args.push("--".into());
    args.push(document.into());
    metaspec_with(state, &args)
}

fn said(out: &Output) -> String {
    format!(
        "exit {:?}: {}{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// A copy of the first fixture pack and a manifest whose tool prints `answer` and exits with
/// `code`, read by an adapter of the test's own words; trusted in the returned state directory.
fn stubbed(tag: &str, answer: &str, code: i32) -> (PathBuf, PathBuf, PathBuf) {
    let fixture = &packs()[0];
    let root = scratch(&format!("score-adversary-{tag}"));
    let dir = root.join(fixture.file_name().unwrap());
    copy(fixture, &dir);
    let answer_file = root.join("zz_answer.json");
    std::fs::write(&answer_file, answer).unwrap();
    let mut value: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(fixture)).unwrap()).unwrap();
    value["tool"] = json!({
        "run": ["sh", "-c", format!("cat '{}'; exit {code}", answer_file.display())],
        "verbs": { "check": {
            "exit": [0, 1],
            "error": "/zz_error",
            "kpis": "/zz_kpis",
            "findings": [{
                "at": "/zz_list", "rule": "{/zz_rule}", "gate": { "at": "/zz_gate" },
                "message": "{/zz_says}", "subject": "document"
            }]
        }}
    });
    let manifest = root.join("zz_manifest.yaml");
    std::fs::write(&manifest, serde_yaml_ng::to_string(&value).unwrap()).unwrap();
    let state = root.join("state");
    let out = trust_with(&state, &dir, &manifest);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    (dir, manifest, state)
}

/// `--deadline` takes any number of seconds above 0; one too large for a duration is bad usage
/// or no limit, never a panic.
#[test]
fn search_score_adversary_cli_a_huge_deadline_does_not_panic() {
    let (dir, manifest, state) =
        stubbed("deadline", r#"{"zz_list": [], "zz_kpis": {"zz_k": 1}}"#, 0);
    let document = first_document(&dir, &manifest);
    for deadline in ["1e30", "1e20"] {
        let out = score(
            &state,
            &manifest,
            &dir,
            &["--json", "--deadline", deadline],
            &document,
        );
        assert!(
            matches!(out.status.code(), Some(0) | Some(2)),
            "--deadline {deadline}: {}",
            said(&out)
        );
        assert!(
            !String::from_utf8_lossy(&out.stderr).contains("panicked"),
            "--deadline {deadline}: {}",
            said(&out)
        );
    }
}

/// A document whose file name has a space and starts with `-`, given after `--`: scored, and
/// named as it is.
#[test]
fn search_score_adversary_cli_a_document_with_a_space_and_a_leading_dash() {
    let (dir, manifest, state) =
        stubbed("odd-name", r#"{"zz_list": [], "zz_kpis": {"zz_k": 1}}"#, 0);
    let document = first_document(&dir, &manifest);
    let (folder, _) = document.rsplit_once('/').unwrap();
    let odd = format!("{folder}/-zz odd.yaml");
    std::fs::copy(dir.join(&document), dir.join(&odd)).unwrap();
    let out = score(&state, &manifest, &dir, &["--json"], &odd);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["document"], odd.as_str());
    assert_eq!(value["state"], "ran");
}

/// A tool that refuses the document, and one that answers no JSON: exit 1, the state printed as
/// a score that follows its schema.
#[test]
fn search_score_adversary_cli_a_refusal_and_no_json_exit_1_with_their_state() {
    for (tag, answer, code, want) in [
        ("refused", r#"{"zz_error": "zz_no"}"#, 1, "refused"),
        ("no-json", "zz_not_json\n", 0, "failed"),
    ] {
        let (dir, manifest, state) = stubbed(tag, answer, code);
        let document = first_document(&dir, &manifest);
        let out = score(&state, &manifest, &dir, &["--json"], &document);
        assert_eq!(out.status.code(), Some(1), "{tag}: {}", said(&out));
        let value: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{tag}: {e}: {}", said(&out)));
        assert_eq!(value["state"], want, "{tag}");
        assert_eq!(
            schema("metaspec-score-1.schema.json", &value),
            Vec::<String>::new(),
            "{tag}"
        );
        let text = score(&state, &manifest, &dir, &[], &document);
        assert_eq!(text.status.code(), Some(1), "{tag}: {}", said(&text));
        assert!(
            String::from_utf8_lossy(&text.stdout).contains(&format!("check {want}")),
            "{tag}: {}",
            said(&text)
        );
    }
}
