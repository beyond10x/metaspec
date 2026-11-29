//! Adversarial case of `story:cloudspec-check-companions` on the docs site: a rule the tool
//! did not run (`not_run` of the check adapter) is no rule a document breaks.
//!
//! A copy of the first fixture pack's manifest, its tool replaced by a stub written by the test
//! into its scratch directory: every document is valid, and the stub names one rule it did not
//! run, `companion_rule`. No document breaks a rule, so the rules page of the docs site says
//! so; today it lists every document as breaking `companion_rule`.

use super::{manifest_of, metaspec_with, packs, scratch};
use serde_json::Value;
use std::ffi::OsString;

const STUB: &str = r#"#!/bin/sh
printf '{"ok": true, "problems": [], "skipped": ["companion_rule"]}\n'
exit 0
"#;

#[test]
fn check_companions_adversary_a_rule_not_run_is_listed_as_broken_by_no_document_on_the_rules_page()
{
    let dir = &packs()[0];
    let work = scratch("check-companions-adversary-rules");
    let stub = work.join("stub-not-run.sh");
    std::fs::write(&stub, STUB).unwrap();
    let mut manifest: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let pack = manifest["pack"].as_str().unwrap().to_string();
    let tool: serde_yaml_ng::Value = serde_yaml_ng::from_str(&format!(
        "run: [sh]\nverbs:\n  check:\n    args: [{stub}]\n    valid: {{ at: /ok }}\n    findings:\n      - at: /problems\n        rule: \"{{/rule}}\"\n        gate: true\n        message: \"{{/text}}\"\n        subject: document\n    not_run: {{ at: /skipped }}\n",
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
    let trust = on(&["trust"], &[]);
    assert_eq!(
        trust.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&trust.stderr)
    );
    let out = work.join("site");
    let built = on(&["docs", "build"], &["--out".into(), out.clone().into()]);
    assert_eq!(
        built.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let page: Value = serde_json::from_str(
        &std::fs::read_to_string(out.join(&pack).join("pages/rules.json")).unwrap(),
    )
    .unwrap();
    let markdown = page["markdown"].as_str().unwrap();
    assert!(
        markdown.contains("The pack's tool checked") && !markdown.contains("Not checked"),
        "the tool ran: {markdown}"
    );
    assert!(
        !markdown.contains("`companion_rule`"),
        "a rule no document breaks, only not run, is in no row of the documents that break it:\n{markdown}"
    );
}
