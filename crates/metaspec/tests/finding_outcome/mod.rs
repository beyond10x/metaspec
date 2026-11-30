//! The pages of findings with an outcome (`story:finding-outcome`, D610 to D619): the rules page
//! counts a finding with an outcome among the documents a rule was not run on, never among those
//! that break it; the pack page leaves it out of the rules broken; a document's rows carry it and
//! its page's data follows `metaspec-document/1`; the rendered page reads it in the gate cell.
//!
//! A copy of the first fixture pack's manifest, its tool replaced by a stub written by the test
//! into its scratch directory. On the document it names, the stub breaks `zz_mixed` (gated); on
//! every other document it answers `zz_mixed` undecided. On every document it answers
//! `zz_undecided` undecided and `zz_accepted` excepted, and did not run `zz_skipped`. No word of
//! a pack is written here.
//!
//! The rules page labels each count of its "not run on" column and of the list below the table
//! with the outcome (D640), and its sentence says "or answered unknown or excepted" only when a
//! rule of that list has one: the same stub without the manifest's `outcome` writes the page as
//! before.

use super::{manifest_of, metaspec_with, packs, page_data, render_with, schema, scratch};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `stub <breaking document> <document>`.
const STUB: &str = r#"#!/bin/sh
if [ "$1" = "$2" ]; then
  printf '{"ok": false, "skipped": ["zz_skipped"], "problems": [{"rule": "zz_mixed", "hard": true, "text": "broken"}, {"rule": "zz_undecided", "hard": false, "text": "open", "state": "zz_open"}, {"rule": "zz_accepted", "hard": false, "text": "waived", "state": "zz_waived"}]}\n'
  exit 1
fi
printf '{"ok": true, "skipped": ["zz_skipped"], "problems": [{"rule": "zz_mixed", "hard": false, "text": "open", "state": "zz_open"}, {"rule": "zz_undecided", "hard": false, "text": "open", "state": "zz_open"}, {"rule": "zz_accepted", "hard": false, "text": "waived", "state": "zz_waived"}]}\n'
exit 0
"#;

/// A docs site built of the first fixture pack with the stub; `outcome` maps the outcome.
struct Built {
    work: PathBuf,
    dir: PathBuf,
    file: PathBuf,
    state: PathBuf,
    out: PathBuf,
    pack: String,
    breaking: String,
}

impl Built {
    fn read(&self, rel: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.out.join(&self.pack).join(rel)).unwrap())
            .unwrap()
    }

    /// The ids of the document pages.
    fn documents(&self) -> Vec<String> {
        self.read("site.json")["pages"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["kind"] == "document")
            .map(|p| p["id"].as_str().unwrap().to_string())
            .collect()
    }

    fn rules(&self) -> String {
        self.read("pages/rules.json")["markdown"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

fn build(name: &str, outcome: bool) -> Built {
    let packs = packs();
    let dir: &Path = &packs[0];
    let work = scratch(name);
    let stub = work.join("stub-outcome.sh");
    std::fs::write(&stub, STUB).unwrap();
    let mut manifest: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(dir)).unwrap()).unwrap();
    let pack = manifest["pack"].as_str().unwrap().to_string();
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
    let outcome_line = if outcome {
        "        outcome: { at: /state, map: { zz_open: unknown, zz_waived: excepted } }\n"
    } else {
        ""
    };
    let tool: serde_yaml_ng::Value = serde_yaml_ng::from_str(&format!(
        "run: [sh]\nverbs:\n  check:\n    args: [{stub}, {breaking}]\n    exit: [0, 1]\n    valid: {{ at: /ok }}\n    not_run: {{ at: /skipped }}\n    findings:\n      - at: /problems\n        rule: \"{{/rule}}\"\n        gate: {{ at: /hard }}\n        message: \"{{/text}}\"\n        subject: document\n{outcome_line}",
        stub = stub.display(),
        outcome_line = outcome_line
    ))
    .unwrap();
    manifest["tool"] = tool;
    let file = work.join("manifest.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = work.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let built = Built {
        out: work.join("site"),
        work,
        dir: dir.to_path_buf(),
        file,
        state,
        pack,
        breaking,
    };
    assert_eq!(built.on(&["trust"], &[]).status.code(), Some(0));
    let run = built.on(
        &["docs", "build"],
        &["--out".into(), built.out.clone().into()],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    built
}

impl Built {
    fn on(&self, head: &[&str], tail: &[OsString]) -> std::process::Output {
        let mut args: Vec<OsString> = head.iter().map(OsString::from).collect();
        args.extend([
            "--manifest".into(),
            self.file.clone().into(),
            "--pack".into(),
            self.dir.clone().into(),
        ]);
        args.extend(tail.iter().cloned());
        metaspec_with(&self.state, &args)
    }
}

fn documents_text(n: usize) -> String {
    if n == 1 {
        String::from("1 document")
    } else {
        format!("{n} documents")
    }
}

/// The cells of the rows of the rules table, by rule.
fn rows(markdown: &str) -> std::collections::BTreeMap<String, Vec<String>> {
    markdown
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let cells: Vec<String> = l
                .trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect();
            (cells[0].trim_matches('`').to_string(), cells)
        })
        .collect()
}

#[test]
fn finding_outcome_without_an_outcome_the_rules_page_reads_as_before() {
    // D640: no finding with an outcome, so the column and the sentence are written as before
    // the outcome existed: a bare count of documents, and "did not run these rules".
    let b = build("finding-outcome-none", false);
    let drawn = b.documents().len();
    assert!(drawn >= 2, "two drawn documents at least: {drawn}");
    let markdown = b.rules();
    assert!(
        markdown.contains("| rule | gate | documents that break it | not run on |"),
        "{markdown}"
    );
    let rows = rows(&markdown);
    assert_eq!(
        rows.keys().cloned().collect::<Vec<_>>(),
        ["zz_accepted", "zz_mixed", "zz_undecided"],
        "{markdown}"
    );
    for cells in rows.values() {
        assert_eq!(cells.len(), 4, "{markdown}");
        assert_eq!(cells[3], "", "{markdown}");
    }
    assert!(
        markdown.ends_with(&format!(
            "\nThe tool did not run these rules on some documents, and no document breaks them: zz\\_skipped (not run on {}).\n",
            documents_text(drawn)
        )),
        "{markdown}"
    );
    assert!(!markdown.contains("unknown"), "{markdown}");
    assert!(!markdown.contains("excepted"), "{markdown}");
}

#[test]
fn finding_outcome_the_rules_page_counts_an_outcome_as_not_run_and_the_pages_show_it() {
    let b = build("finding-outcome", true);
    let (work, dir, file, state, breaking) = (&b.work, &b.dir, &b.file, &b.state, &b.breaking);
    let read = |rel: &str| b.read(rel);
    let documents = b.documents();
    let drawn = documents.len();
    assert!(drawn >= 2, "two drawn documents at least: {drawn}");

    let markdown = b.rules();
    assert!(
        markdown.contains("| rule | gate | documents that break it | not run on |"),
        "{markdown}"
    );
    let rows = rows(&markdown);
    assert_eq!(rows.len(), 1, "one rule broken, zz_mixed: {markdown}");
    let cells = &rows["zz_mixed"];
    assert_eq!(cells[1], "gate", "{markdown}");
    assert_eq!(
        cells[2].matches("](").count(),
        1,
        "the breaking document alone"
    );
    // D640: the count of the column carries the outcome after it.
    assert_eq!(
        cells[3],
        format!("{} (unknown)", documents_text(drawn - 1)),
        "{markdown}"
    );
    // D640: the list below the table names each rule with its outcome, and its sentence says
    // that the tool answered unknown or excepted.
    let all = documents_text(drawn);
    assert!(
        markdown.ends_with(&format!(
            "\nThe tool did not run these rules on some documents, or answered unknown or excepted, and no document breaks them: zz\\_accepted (excepted on {all}), zz\\_skipped (not run on {all}), zz\\_undecided (unknown on {all}).\n"
        )),
        "{markdown}"
    );

    let index = read("pages/index.json");
    assert!(
        index["markdown"]
            .as_str()
            .unwrap()
            .contains("| 1 rule broken in the documents |"),
        "{}",
        index["markdown"]
    );

    // A document page's rows carry the outcome; one without it writes none.
    let mut outcomes = std::collections::BTreeMap::new();
    for id in &documents {
        let page = read(&format!("pages/{id}.json"));
        for row in page["data"]["findings"]["findings"].as_array().unwrap() {
            let rule = row["rule"].as_str().unwrap().to_string();
            let outcome = row
                .get("outcome")
                .and_then(Value::as_str)
                .unwrap_or("-")
                .to_string();
            outcomes
                .entry((rule, row["gate"].as_bool().unwrap(), outcome))
                .and_modify(|n| *n += 1)
                .or_insert(1usize);
        }
    }
    let want: std::collections::BTreeMap<(String, bool, String), usize> = [
        (("zz_mixed".into(), true, "-".into()), 1),
        (("zz_mixed".into(), false, "unknown".into()), drawn - 1),
        (("zz_undecided".into(), false, "unknown".into()), drawn),
        (("zz_accepted".into(), false, "excepted".into()), drawn),
        (("zz_skipped".into(), false, "-".into()), drawn),
    ]
    .into_iter()
    .collect();
    assert_eq!(outcomes, want);

    // The rendered page's data follows metaspec-document/1 and its gate cell reads the outcome.
    let pages = work.join("pages");
    let run = render_with(state, dir, file, &pages, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stem = breaking
        .rsplit('/')
        .next()
        .unwrap()
        .trim_end_matches(".yaml");
    let html = std::fs::read_dir(&pages)
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.path().join(format!("{stem}.html")))
        .find(|p| p.exists())
        .expect("the breaking document's page");
    let html = std::fs::read_to_string(html).unwrap();
    let data = page_data(&html);
    assert_eq!(
        schema("metaspec-document-1.schema.json", &data),
        Vec::<String>::new()
    );
    assert_eq!(
        schema("metaspec-findings-1.schema.json", &data["check"]["result"]),
        Vec::<String>::new()
    );
    assert_eq!(data["findings"][1]["outcome"], "unknown");
    assert!(data["findings"][0].get("outcome").is_none());
    for word in ["unknown", "excepted"] {
        assert!(
            html.contains(&format!("</code></td><td>{word}</td>")),
            "the gate cell reads {word}"
        );
    }
}
