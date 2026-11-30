//! Adversary case of story:graph-nested-expand: the docs site of each invented pack under
//! `fixtures/nests/`. A digest no document has is metaspec's own note (D464): the document's
//! page lists it, the rules page does not count it as a rule a document breaks.

use super::{metaspec_with, repo, scratch};
use serde_json::Value;
use std::ffi::OsString;
use std::path::PathBuf;

fn nesting_packs() -> Vec<(String, [PathBuf; 4])> {
    let root = repo().join("fixtures/nests");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root.join("manifests")).unwrap().flatten() {
        let path = entry.path();
        let value: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let name = value["pack"].as_str().unwrap().to_string();
        let base = value["extends"].as_str().unwrap();
        out.push((
            name.clone(),
            [
                root.join(&name),
                path,
                repo().join(format!("fixtures/packs/{base}")),
                repo().join(format!("fixtures/manifests/{base}.yaml")),
            ],
        ));
    }
    out.sort();
    assert!(out.len() >= 2, "{out:?}");
    out
}

fn args(head: &[&str], [dir, manifest, base_dir, base_manifest]: &[PathBuf; 4]) -> Vec<OsString> {
    let mut args: Vec<OsString> = head.iter().map(OsString::from).collect();
    args.extend([
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        "--extends".into(),
        base_manifest.into(),
        "--base-pack".into(),
        base_dir.into(),
    ]);
    args
}

#[test]
fn a_digest_no_document_has_is_listed_on_its_page_and_left_out_of_the_rules_page() {
    for (name, paths) in nesting_packs() {
        let state = scratch(&format!("nests-adversary-state-{name}"));
        let out = scratch(&format!("nests-adversary-site-{name}"));
        let trust = metaspec_with(&state, &args(&["trust"], &paths));
        assert_eq!(trust.status.code(), Some(0), "{name}");
        let head = ["docs", "build", "--out", out.to_str().unwrap()];
        let run = metaspec_with(&state, &args(&head, &paths));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let pages = out.join(&name).join("pages");
        // The stray document's page lists the finding.
        let mut listed = 0;
        for class in std::fs::read_dir(&pages).unwrap().flatten() {
            if !class.path().is_dir() {
                continue;
            }
            for page in std::fs::read_dir(class.path()).unwrap().flatten() {
                let p = page.path();
                if p.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let text = std::fs::read_to_string(&p).unwrap();
                if text.contains("\"nest_unknown\"") {
                    listed += 1;
                }
            }
        }
        assert!(listed >= 1, "{name}: a document page lists nest_unknown");
        let rules: Value =
            serde_json::from_str(&std::fs::read_to_string(pages.join("rules.json")).unwrap())
                .unwrap();
        let text = rules.to_string();
        assert!(
            !text.contains("nest_unknown"),
            "{name}: the rules page counts metaspec's own note as a rule: {text}"
        );
    }
}
