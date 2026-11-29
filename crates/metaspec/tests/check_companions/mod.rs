//! The rules page of the docs site with rules the tool did not run (`story:cloudspec-check-companions`):
//! a rule one document breaks and the tool did not run on the others has one row, the breaking
//! document alone among "documents that break it", and the others counted in the column
//! "not run on".
//!
//! A copy of the first fixture pack's manifest, its tool replaced by a stub written by the test
//! into its scratch directory: the document it names breaks the rule `companion_rule` (gated),
//! every other document is valid with that rule not run. No word of a pack is written here.

use super::{manifest_of, metaspec_with, packs, scratch};
use serde_json::Value;
use std::ffi::OsString;

/// `stub <breaking document> <document>`.
const STUB: &str = r#"#!/bin/sh
if [ "$1" = "$2" ]; then
  printf '{"ok": false, "problems": [{"rule": "companion_rule", "hard": true, "text": "broken"}], "skipped": []}\n'
  exit 1
fi
printf '{"ok": true, "problems": [], "skipped": ["companion_rule"]}\n'
exit 0
"#;

#[test]
fn check_companions_the_rules_page_counts_a_rule_not_run_apart_from_the_documents_that_break_it() {
    let dir = &packs()[0];
    let work = scratch("check-companions-rules");
    let stub = work.join("stub-break-one.sh");
    std::fs::write(&stub, STUB).unwrap();
    let mut manifest: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let pack = manifest["pack"].as_str().unwrap().to_string();
    // The first document of the first parts-links class, by its glob, in name order.
    let class = manifest["documents"]
        .as_sequence()
        .unwrap()
        .iter()
        .find(|c| c["shape"].as_str() == Some("parts-links/1"))
        .expect("a drawn class")
        .clone();
    let glob = class["paths"][0].as_str().unwrap().to_string();
    let (folder, _) = glob.rsplit_once('/').expect("a glob in a folder");
    let mut files: Vec<String> = std::fs::read_dir(dir.join(folder))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".yaml"))
        .collect();
    files.sort();
    let breaking = format!("{folder}/{}", files[0]);
    let tool: serde_yaml_ng::Value = serde_yaml_ng::from_str(&format!(
        "run: [sh]\nverbs:\n  check:\n    args: [{stub}, {breaking}]\n    exit: [0, 1]\n    valid: {{ at: /ok }}\n    findings:\n      - at: /problems\n        rule: \"{{/rule}}\"\n        gate: {{ at: /hard }}\n        message: \"{{/text}}\"\n        subject: document\n    not_run: {{ at: /skipped }}\n",
        stub = stub.display()
    ))
    .unwrap();
    manifest["tool"] = tool;
    let file = work.join("manifest.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = work.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let on = |head: &[&str], tail: &[OsString]| {
        let mut args: Vec<OsString> = head.iter().map(OsString::from).collect();
        args.extend([
            "--manifest".into(),
            file.clone().into(),
            "--pack".into(),
            dir.into(),
        ]);
        args.extend(tail.iter().cloned());
        metaspec_with(&state, &args)
    };
    assert_eq!(on(&["trust"], &[]).status.code(), Some(0));
    let out = work.join("site");
    let built = on(&["docs", "build"], &["--out".into(), out.clone().into()]);
    assert_eq!(
        built.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let site: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join(&pack).join("site.json")).unwrap())
            .unwrap();
    let drawn = site["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["kind"] == "document")
        .count();
    assert!(drawn >= 2, "two drawn documents at least: {drawn}");
    let page: Value = serde_json::from_str(
        &std::fs::read_to_string(out.join(&pack).join("pages/rules.json")).unwrap(),
    )
    .unwrap();
    let markdown = page["markdown"].as_str().unwrap();
    assert!(
        markdown.contains("| rule | gate | documents that break it | not run on |"),
        "{markdown}"
    );
    let row = markdown
        .lines()
        .find(|l| l.starts_with("| `companion_rule` |"))
        .unwrap_or_else(|| panic!("a row of the rule: {markdown}"));
    let cells: Vec<&str> = row.trim_matches('|').split(" | ").map(str::trim).collect();
    assert_eq!(cells.len(), 4, "{row}");
    assert_eq!(cells[1], "gate", "the one break is gated: {row}");
    assert_eq!(
        cells[2].matches("](").count(),
        1,
        "the breaking document alone: {row}"
    );
    assert_eq!(
        cells[3],
        format!("{} documents", drawn - 1),
        "every other drawn document: {row}"
    );
}
