//! Adversarial cases of `story:dropped-keys-findings` on the docs site: a finding `unread_key`
//! or `unread_member` is metaspec's own note that it did not read something, not a rule of the
//! pack's tool that a document breaks (D206: it never gates; design: "A rules page: every rule
//! id the tool reports across all documents, with the documents that break it").
//!
//! A copy of the first fixture pack, its tool replaced by a stub written by the test into its
//! scratch directory: every document is valid and the tool reports no problem, but its answer
//! carries one member the adapter does not read (`zz_echo`), and each drawn document one key
//! metaspec does not read (`zz_unread_key`). No document breaks a rule of the tool, so the rules
//! page says "No document breaks a rule."; with the change it lists every document as breaking
//! `unread_key` and `unread_member`.

use super::{copy, files, manifest_of, metaspec_with, packs, page_data, render_with, scratch};
use serde_json::Value;
use std::ffi::OsString;

const STUB: &str = r#"#!/bin/sh
printf '{"ok": true, "problems": [], "zz_echo": "e"}\n'
exit 0
"#;

#[test]
fn unread_adversary_a_pack_whose_tool_reports_no_problem_has_no_rule_broken_on_the_rules_page() {
    let original = &packs()[0];
    let work = scratch("unread-adversary-rules");
    let stub = work.join("stub-echo.sh");
    std::fs::write(&stub, STUB).unwrap();
    let mut manifest: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(original)).unwrap()).unwrap();
    let pack = manifest["pack"].as_str().unwrap().to_string();
    let tool: serde_yaml_ng::Value = serde_yaml_ng::from_str(&format!(
        "run: [sh]\nverbs:\n  check:\n    args: [{stub}]\n    valid: {{ at: /ok }}\n    findings:\n      - at: /problems\n        rule: \"{{/rule}}\"\n        gate: true\n        message: \"{{/text}}\"\n        subject: document\n",
        stub = stub.display()
    ))
    .unwrap();
    manifest["tool"] = tool;
    let file = work.join("manifest.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = work.join("state");
    std::fs::create_dir_all(&state).unwrap();

    // The pack's documents, each with one top-level key more.
    let dir = work.join("pack");
    copy(original, &dir);
    let trust = metaspec_with(
        &state,
        &[
            OsString::from("trust"),
            "--manifest".into(),
            file.clone().into(),
            "--pack".into(),
            dir.clone().into(),
        ],
    );
    assert_eq!(
        trust.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&trust.stderr)
    );
    let drawn = work.join("drawn");
    let run = render_with(&state, &dir, &file, &drawn, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let mut documents = 0;
    for rel in files(&drawn) {
        if !rel.ends_with(".html") || rel.matches('/').count() != 1 {
            continue;
        }
        let data = page_data(&std::fs::read_to_string(drawn.join(&rel)).unwrap());
        let Some(document) = data["document"].as_str() else {
            continue;
        };
        let path = dir.join(document);
        let mut text = std::fs::read_to_string(&path).unwrap();
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str("zz_unread_key: 1\n");
        std::fs::write(&path, text).unwrap();
        documents += 1;
    }
    assert!(documents > 0, "a drawn document of the fixture pack");

    let out = work.join("site");
    let built = metaspec_with(
        &state,
        &[
            OsString::from("docs"),
            "build".into(),
            "--manifest".into(),
            file.clone().into(),
            "--pack".into(),
            dir.clone().into(),
            "--out".into(),
            out.clone().into(),
        ],
    );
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
        markdown.contains("No document breaks a rule."),
        "the pack's tool reported no problem, so no document breaks a rule; metaspec's own unread findings are no rule of the tool:\n{markdown}"
    );
}
