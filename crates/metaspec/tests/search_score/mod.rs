//! `metaspec score`: the score of one document of a pack, `metaspec-score/1` with `--json`,
//! from the check of the pack's tool, run only for a trusted pack. Exit 0 when the document is
//! scored, 1 when the check did not answer (with its state), 2 on bad usage. No word of a pack is
//! written here: documents come from the fixture manifests.

use super::{manifest_of, metaspec, metaspec_with, packs, schema, scratch, trust, trust_with};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

/// The documents of the `parts-links/1` classes of a fixture pack, relative to the pack, read
/// with the globs of its manifest (`<folder>/*<suffix>`).
fn documents(dir: &Path) -> Vec<String> {
    let manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let mut found = Vec::new();
    for class in manifest["documents"].as_array().unwrap() {
        if class["shape"] != "parts-links/1" {
            continue;
        }
        for glob in class["paths"].as_array().unwrap() {
            let glob = glob.as_str().unwrap();
            let (folder, file) = glob.rsplit_once('/').unwrap();
            let suffix = file.strip_prefix('*').unwrap();
            let mut names: Vec<String> = std::fs::read_dir(dir.join(folder))
                .unwrap()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(suffix))
                .map(|n| format!("{folder}/{n}"))
                .collect();
            names.sort();
            found.extend(names);
        }
    }
    assert!(!found.is_empty(), "{}: a drawn document", dir.display());
    found
}

/// `metaspec score --manifest <manifest> --pack <dir> <document> <extra>`.
fn score_with(state: &Path, manifest: &Path, dir: &Path, document: &str, extra: &[&str]) -> Output {
    let mut args: Vec<OsString> = vec![
        "score".into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        document.into(),
    ];
    args.extend(extra.iter().map(OsString::from));
    metaspec_with(state, &args)
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn trusted_state(name: &str) -> PathBuf {
    let state = scratch(&format!("score-state-{name}"));
    for dir in packs() {
        assert_eq!(trust(&state, &dir).status.code(), Some(0));
    }
    state
}

#[test]
fn search_score_cli_json_scores_every_fixture_document_and_exits_0() {
    let state = trusted_state("json");
    let mut kpis = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        for document in documents(&dir) {
            let at = format!("{name} {document}");
            let out = score_with(&state, &manifest_of(&dir), &dir, &document, &["--json"]);
            assert_eq!(
                out.status.code(),
                Some(0),
                "{at}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let score = json(&out);
            assert_eq!(
                schema("metaspec-score-1.schema.json", &score),
                Vec::<String>::new(),
                "{at}"
            );
            assert_eq!(
                schema("metaspec-findings-1.schema.json", &score["findings"]),
                Vec::<String>::new(),
                "{at}"
            );
            assert_eq!(score["format"], "metaspec-score/1");
            assert_eq!(score["pack"], name.as_str());
            assert_eq!(score["document"], document.as_str());
            assert_eq!(score["state"], "ran", "{at}");
            assert_eq!(score["valid"], score["findings"]["valid"], "{at}");
            let gated = score["findings"]["findings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|f| f["gate"] == true)
                .count();
            assert_eq!(score["gated"], gated, "{at}");
            kpis += score["kpis"].as_array().unwrap().len();
        }
    }
    assert!(kpis > 0, "a fixture document with KPI values");
}

#[test]
fn search_score_cli_text_names_the_state_and_each_kpi_with_its_direction() {
    let state = trusted_state("text");
    let mut seen = 0;
    for dir in packs() {
        for document in documents(&dir) {
            let manifest = manifest_of(&dir);
            let score = json(&score_with(&state, &manifest, &dir, &document, &["--json"]));
            let out = score_with(&state, &manifest, &dir, &document, &[]);
            assert_eq!(out.status.code(), Some(0));
            let text = String::from_utf8(out.stdout).unwrap();
            let first = text.lines().next().unwrap();
            assert!(
                first.contains(&document) && first.contains("check ran"),
                "{text}"
            );
            let valid = if score["valid"] == true {
                "valid"
            } else {
                "invalid"
            };
            assert!(first.contains(&format!(", {valid}, ")), "{text}");
            assert!(
                first.contains(&format!("{} gated", score["gated"])),
                "{text}"
            );
            let lines: Vec<&str> = text.lines().filter(|l| l.starts_with("kpi ")).collect();
            let kpis = score["kpis"].as_array().unwrap();
            assert_eq!(lines.len(), kpis.len(), "{text}");
            for (line, k) in lines.iter().zip(kpis) {
                let mut want = format!(
                    "kpi {} {} {}",
                    k["id"].as_str().unwrap(),
                    k["value"],
                    k["direction"].as_str().unwrap()
                );
                if k["gate"] == true {
                    want.push_str(" gate");
                }
                assert_eq!(*line, want);
                seen += 1;
            }
        }
    }
    assert!(seen > 0);
}

#[test]
fn search_score_cli_an_untrusted_pack_exits_1_with_its_check_state() {
    let state = scratch("score-untrusted");
    for dir in packs() {
        let document = documents(&dir).remove(0);
        let out = score_with(&state, &manifest_of(&dir), &dir, &document, &["--json"]);
        assert_eq!(out.status.code(), Some(1));
        let score = json(&out);
        assert_eq!(
            schema("metaspec-score-1.schema.json", &score),
            Vec::<String>::new()
        );
        assert_eq!(score["state"], "not_trusted");
        assert!(score.get("kpis").is_none());
        let out = score_with(&state, &manifest_of(&dir), &dir, &document, &[]);
        assert_eq!(out.status.code(), Some(1));
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(text.contains("check not_trusted"), "{text}");
    }
}

#[test]
fn search_score_cli_a_check_over_its_deadline_exits_1_timed_out() {
    let dir = packs().remove(0);
    let root = scratch("score-deadline");
    let mut manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap();
    manifest["tool"]["run"] = serde_json::json!(["sh", "-c", "sleep 5"]);
    let file = root.join("zz_sleeps.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = root.join("state");
    assert_eq!(trust_with(&state, &dir, &file).status.code(), Some(0));
    let document = documents(&dir).remove(0);
    let out = score_with(
        &state,
        &file,
        &dir,
        &document,
        &["--json", "--deadline", "0.3"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["state"], "timed_out");
}

#[test]
fn search_score_cli_bad_usage_exits_2() {
    let dir = packs().remove(0);
    let state = trusted_state("cli-bad-usage");
    let manifest = manifest_of(&dir);
    let document = documents(&dir).remove(0);
    for (label, args) in [
        ("leaves the pack", vec![String::from("../zz_away.yaml")]),
        ("absolute", vec![String::from("/zz_away.yaml")]),
        ("no such file", vec![String::from("zz_none.yaml")]),
        (
            "deadline 0",
            vec![document.clone(), "--deadline".into(), "0".into()],
        ),
        ("two documents", vec![document.clone(), document.clone()]),
        ("no document", vec![]),
    ] {
        let mut all: Vec<OsString> = vec![
            "score".into(),
            "--manifest".into(),
            manifest.clone().into(),
            "--pack".into(),
            dir.clone().into(),
        ];
        all.extend(args.iter().map(OsString::from));
        let out = metaspec_with(&state, &all);
        assert_eq!(
            out.status.code(),
            Some(2),
            "{label}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stdout.is_empty(), "{label}");
    }
    let out = metaspec(&["score", "zz_unknown_pack", "--pack", ".", "zz.yaml"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("knows no pack"));
}

#[test]
fn search_score_cli_a_refused_pack_exits_1() {
    let root = scratch("score-refused");
    let manifest = root.join("leaving.yaml");
    std::fs::write(
        &manifest,
        "format: metaspec-pack/1\npack: leaving\ntitle: Leaving\nvisibility: public\nblocks: { path: ../outside }\n",
    )
    .unwrap();
    let dir = packs().remove(0);
    let out = score_with(
        &root,
        &manifest,
        &dir,
        &documents(&dir).remove(0),
        &["--json"],
    );
    assert_eq!(out.status.code(), Some(1));
}
