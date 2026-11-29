//! A top-level key of a document that metaspec does not read is a finding on the document's
//! page and in its score that does not gate (story:dropped-keys-findings, D203, D206): a copy
//! of each fixture pack whose drawn documents carry one key more draws the same pages as the
//! pack, with one `unread_key` finding each, the same validity and the same gated findings. No
//! word of a pack is written here.

use super::{files, metaspec_with, packs, page_data, render, scratch, trust};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::Path;

const KEY: &str = "zz_unread_key";

/// The document pages of a render, `<class>/<stem>.html`, each with its data.
fn pages(out: &Path) -> Vec<(String, Value)> {
    files(out)
        .into_iter()
        .filter(|f| f.ends_with(".html") && f.matches('/').count() == 1)
        .map(|f| {
            let data = page_data(&std::fs::read_to_string(out.join(&f)).unwrap());
            (f, data)
        })
        .collect()
}

/// The findings of a page that are not of `rule`, as `(rule, subject, gate)`.
fn others(data: &Value, rule: &str) -> Vec<Value> {
    data["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] != rule)
        .map(|f| json!([f["rule"], f["subject"], f["gate"]]))
        .collect()
}

fn score(state: &Path, dir: &Path, document: &str) -> Value {
    let manifest = super::manifest_of(dir);
    let args: Vec<OsString> = vec![
        "score".into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        document.into(),
        "--json".into(),
    ];
    let out = metaspec_with(state, &args);
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!("{e}: {}", String::from_utf8_lossy(&out.stderr));
    })
}

#[test]
fn a_key_metaspec_does_not_read_is_a_finding_of_the_page_and_the_score_that_does_not_gate() {
    let mut checked = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("unread-state-{name}"));
        let out = scratch(&format!("unread-pages-{name}"));
        assert_eq!(trust(&state, &dir).status.code(), Some(0), "{name}");
        assert_eq!(render(&state, &dir, &out, &[]).status.code(), Some(0));
        let originals = pages(&out);
        assert!(!originals.is_empty(), "{name}: a drawn document");

        let copy = scratch(&format!("unread-copy-{name}")).join(&name);
        super::copy(&dir, &copy);
        for (_, data) in &originals {
            let path = copy.join(data["document"].as_str().unwrap());
            let mut text = std::fs::read_to_string(&path).unwrap();
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&format!("{KEY}: 1\n"));
            std::fs::write(&path, text).unwrap();
        }
        let copy_state = scratch(&format!("unread-copy-state-{name}"));
        let copy_out = scratch(&format!("unread-copy-pages-{name}"));
        assert_eq!(trust(&copy_state, &copy).status.code(), Some(0), "{name}");
        let run = render(&copy_state, &copy, &copy_out, &[]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let copies = pages(&copy_out);
        assert_eq!(copies.len(), originals.len(), "{name}");

        for ((rel, original), (copy_rel, data)) in originals.iter().zip(&copies) {
            assert_eq!(rel, copy_rel);
            assert_eq!(data["check"]["state"], "ran", "{rel}");
            assert_eq!(data["graph"]["unread"], json!([format!("/{KEY}")]), "{rel}");
            assert!(original["graph"].get("unread").is_none(), "{rel}");
            let unread: Vec<&Value> = data["findings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|f| f["rule"] == "unread_key")
                .collect();
            assert_eq!(unread.len(), 1, "{rel}: {unread:?}");
            assert_eq!(unread[0]["gate"], false);
            assert_eq!(unread[0]["subject"], "document");
            assert!(
                unread[0]["message"].as_str().unwrap().contains(KEY),
                "{rel}"
            );
            assert_eq!(
                others(data, "unread_key"),
                others(original, "unread_key"),
                "{rel}"
            );
            assert_eq!(
                data["check"]["result"]["valid"], original["check"]["result"]["valid"],
                "{rel}"
            );

            let document = data["document"].as_str().unwrap();
            let before = score(&state, &dir, document);
            let after = score(&copy_state, &copy, document);
            assert_eq!(after["valid"], before["valid"], "{rel}");
            assert_eq!(after["gated"], before["gated"], "{rel}");
            assert_eq!(after["kpis"], before["kpis"], "{rel}");
            checked += 1;
        }
    }
    assert!(checked >= 3, "{checked}");
}
