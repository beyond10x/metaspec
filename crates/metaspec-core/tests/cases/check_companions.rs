//! What a check leaves out and what it reads beside a document (`story:cloudspec-check-companions`).
//!
//! A tool may name the rules it did not run on a document, because a file they read was not
//! given. The check adapter's `not_run` points at that list; each rule in it becomes a finding
//! that does not gate, about the document, so the page and the score say the rule was not run
//! instead of drawing the document as checked by it. And a document class may be checked with
//! arguments of its own (`classes` of the check adapter): a document that is only read against
//! another, such as a profile against the document it is for, names that document there.
//!
//! The tool is `sh fixtures/check/stub-check-companion.sh`, which implements no rule. Its pack is
//! a copy of a fixture pack with one class more, trusted in a state directory of the test's own.
//! No word of a pack is written here.

use super::common::{copy_dir, load_changed, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::adapter::{self, Exit, Mapped};
use metaspec_core::manifest::{CheckAdapter, DocumentClass, Shape, parse};
use metaspec_core::search::score;
use metaspec_core::tool::{self, CheckState, Findings};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn manifest_text(check: &str, documents: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\n{documents}tool:\n  run: [t]\n  verbs:\n    check:\n{}",
        check
            .lines()
            .map(|l| format!("      {l}\n"))
            .collect::<String>()
    )
}

fn adapter_of(check: &str) -> CheckAdapter {
    parse(&manifest_text(check, ""))
        .unwrap_or_else(|e| panic!("{e:?}"))
        .tool
        .unwrap()
        .verbs
        .check
        .unwrap()
}

fn exit(code: i32, answer: Value) -> Exit {
    Exit {
        code: Some(code),
        stdout: answer.to_string().into_bytes(),
        stderr: String::new(),
    }
}

fn findings(mapped: Mapped) -> Findings {
    match mapped {
        Mapped::Findings(f) => f,
        other => panic!("{other:?}"),
    }
}

const ADAPTER: &str = "valid: { at: /ok }\nfindings:\n  - at: /problems\n    rule: \"{/rule}\"\n    gate: { at: /hard }\n    message: \"{/text}\"\n    subject: document\n";

#[test]
fn check_companions_each_rule_the_tool_did_not_run_is_a_finding_that_does_not_gate() {
    let a = adapter_of(&format!(
        "{ADAPTER}not_run: {{ at: /skipped, message: not run without its companion }}\n"
    ));
    let answer = json!({
        "ok": true,
        "problems": [{"rule": "soft", "hard": false, "text": "a warning"}],
        "skipped": ["first", "second"]
    });
    let f = findings(adapter::check(&a, &exit(0, answer), None));
    let got: Vec<(&str, bool, &str, &str)> = f
        .findings
        .iter()
        .map(|f| {
            (
                f.rule.as_str(),
                f.gate,
                f.subject.as_str(),
                f.message.as_str(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("soft", false, "document", "a warning"),
            ("first", false, "document", "not run without its companion"),
            ("second", false, "document", "not run without its companion"),
        ],
        "the lists in their order, then each rule not run"
    );
    assert!(f.valid, "a rule not run does not make the document invalid");
    let marks: Vec<bool> = f.findings.iter().map(|f| f.not_run).collect();
    assert_eq!(marks, [false, true, true], "each rule not run is marked");
    let json = serde_json::to_value(&f).unwrap();
    assert_eq!(json["findings"][1]["not_run"], json!(true));
    assert!(
        json["findings"][0].get("not_run").is_none(),
        "a break writes no mark"
    );
    assert_eq!(
        schema_errors("metaspec-findings-1.schema.json", &json),
        Vec::<String>::new()
    );

    // Without `valid`, a document is valid when no finding is gated: a rule not run is none.
    let bare = adapter_of("not_run: { at: /skipped }\n");
    let f = findings(adapter::check(
        &bare,
        &exit(0, json!({"skipped": ["first"]})),
        None,
    ));
    assert!(f.valid);
    assert_eq!(f.findings.len(), 1);
    assert!(!f.findings[0].gate);
    assert!(
        !f.findings[0].message.is_empty(),
        "without a message of the manifest, metaspec's own"
    );

    // An answer without the list, or with null there, has no rule not run.
    for absent in [json!({}), json!({"skipped": null}), json!({"skipped": []})] {
        let f = findings(adapter::check(&bare, &exit(0, absent.clone()), None));
        assert!(f.findings.is_empty(), "{absent}");
    }
    // A list that is no list of rule ids is an answer the adapter cannot read.
    for wrong in [
        json!({"skipped": "first"}),
        json!({"skipped": [1]}),
        json!({"skipped": [""]}),
        json!({"skipped": [{"rule": "first"}]}),
    ] {
        assert!(
            matches!(
                adapter::check(&bare, &exit(0, wrong.clone()), None),
                Mapped::Failed(_)
            ),
            "{wrong}"
        );
    }
}

#[test]
fn check_companions_a_check_names_args_only_for_a_class_the_manifest_declares() {
    let documents = "documents:\n  - { class: profile, title: Profiles, paths: [p/*.yaml], shape: records/1, name: n }\n";
    let ok = parse(&manifest_text(
        "args: [check]\nat: /results/0\nclasses:\n  profile: { args: [check, --with, d/one.yaml], at: /0 }\n",
        documents,
    ))
    .unwrap_or_else(|e| panic!("{e:?}"));
    let check = ok.tool.unwrap().verbs.check.unwrap();
    let profile = check.for_class("profile");
    assert_eq!(profile.args, ["check", "--with", "d/one.yaml"]);
    assert_eq!(profile.at, "/0");
    let other = check.for_class("other");
    assert_eq!(other.args, ["check"], "any other class: args");
    assert_eq!(other.at, "/results/0", "any other class: at");

    let without_at = parse(&manifest_text(
        "args: [check]\nat: /results/0\nclasses:\n  profile: { args: [check, --with, d/one.yaml] }\n",
        documents,
    ))
    .unwrap_or_else(|e| panic!("{e:?}"));
    let check = without_at.tool.unwrap().verbs.check.unwrap();
    assert_eq!(
        check.for_class("profile").at,
        "/results/0",
        "an entry without at keeps the adapter's"
    );

    let refused = parse(&manifest_text(
        "args: [check]\nclasses:\n  elsewhere: { args: [check] }\n",
        documents,
    ))
    .expect_err("a class the manifest does not declare");
    assert!(
        refused.iter().any(|i| i.code == "manifest_invalid"
            && i.message.contains("/tool/verbs/check/classes/elsewhere")),
        "{refused:?}"
    );
    let extra_member = parse(&manifest_text(
        "classes:\n  profile: { args: [check], valid: { at: /ok } }\n",
        documents,
    ));
    assert!(extra_member.is_err(), "a class takes its args and at only");
    let no_pointer = parse(&manifest_text(
        "classes:\n  profile: { args: [check], at: \"0\" }\n",
        documents,
    ));
    assert!(no_pointer.is_err(), "at of a class is a JSON pointer");
}

// --- on a stub tool ---

fn stub() -> PathBuf {
    repo().join("fixtures/check/stub-check-companion.sh")
}

/// The class of profiles the copy of a fixture pack gets: one record per file.
const PROFILES: &str = "companion-profile";

/// A copy of the first fixture pack with one class more, `PROFILES` (`profiles/*.yaml`, one
/// file), and a check by the stub: `--against` the first drawn document for that class, nothing
/// more for any other. Returns the pack and that drawn document.
fn stub_pack(tag: &str, classes: bool) -> (Pack, String) {
    let (name, dir) = packs().into_iter().next().expect("a fixture pack");
    let copy = scratch(&format!("check-companions-{tag}")).join(&name);
    copy_dir(&dir, &copy);
    std::fs::create_dir_all(copy.join("profiles")).unwrap();
    std::fs::write(
        copy.join("profiles/evening.yaml"),
        "profile: evening\nrate: 4\n",
    )
    .unwrap();
    let (_, plain) = load_changed(&copy, |_| {});
    let plain = plain.expect("the copy loads");
    let drawn = plain
        .manifest
        .documents
        .iter()
        .zip(&plain.documents)
        .find(|(c, d)| c.shape == Shape::PartsLinks && !d.is_empty())
        .map(|(_, d)| d[0].path.clone())
        .expect("a drawn document");
    let mut check = json!({
        "args": [stub().to_string_lossy()],
        "exit": [0, 1],
        "error": "/error",
        "valid": { "at": "/ok" },
        "findings": [{
            "at": "/problems",
            "rule": "{/rule}",
            "gate": { "at": "/hard" },
            "message": "{/text}",
            "subject": "document"
        }],
        "not_run": { "at": "/skipped", "message": "not run without its companion" }
    });
    if classes {
        check["classes"] = json!({
            PROFILES: { "args": [stub().to_string_lossy(), "--against", &drawn], "at": "/0" }
        });
    }
    let check: CheckAdapter = serde_json::from_value(check).expect("a check adapter");
    let (report, pack) = load_changed(&copy, |m| {
        m.documents.push(DocumentClass {
            class: String::from(PROFILES),
            title: String::from("Profiles"),
            paths: vec![String::from("profiles/*.yaml")],
            exclude: Vec::new(),
            formats: Vec::new(),
            shape: Shape::Records,
            name: String::from("profile"),
            contain: None,
            views: Vec::new(),
            tables: Vec::new(),
            refs: Vec::new(),
            nests: None,
            focus: None,
            ignore: Vec::new(),
            sequences: None,
            links: Vec::new(),
            expect: None,
            describe: None,
        });
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs.check = Some(check);
    });
    assert!(report.valid, "{tag}: {:?}", report.errors);
    (pack.expect("the pack loads"), drawn)
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("check-companions-state-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

fn score_of(pack: &Pack, document: &str, state: &Path) -> score::Score {
    let s = score::score(pack, document, Some(state), tool::DEADLINE)
        .unwrap_or_else(|e| panic!("{document}: {e}"));
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &value),
        Vec::<String>::new(),
        "{document}"
    );
    s
}

#[test]
fn check_companions_a_stub_tools_rules_not_run_are_in_the_score_and_do_not_gate() {
    let (pack, drawn) = stub_pack("not-run", false);
    let state = trusted(&pack, "not-run");
    let s = score_of(&pack, &drawn, &state);
    assert_eq!(s.state, CheckState::Ran, "{:?}", s.message);
    assert_eq!(s.valid, Some(true), "a rule not run does not refuse it");
    assert_eq!(s.gated, Some(0));
    let found: Vec<(String, bool, String)> = s
        .findings
        .as_ref()
        .expect("findings")
        .findings
        .iter()
        .map(|f| (f.rule.clone(), f.gate, f.subject.clone()))
        .collect();
    assert_eq!(
        found,
        vec![
            (String::from("first_rule"), false, String::from("document")),
            (String::from("second_rule"), false, String::from("document")),
        ],
        "each rule the stub did not run, about the document, not gated"
    );
}

#[test]
fn check_companions_a_class_named_in_the_check_runs_with_its_own_args() {
    let (pack, drawn) = stub_pack("classes", true);
    let state = trusted(&pack, "classes");

    let s = score_of(&pack, "profiles/evening.yaml", &state);
    assert_eq!(s.state, CheckState::Ran, "{:?}", s.message);
    assert_eq!(s.valid, Some(false), "read against the drawn document");
    let f = &s.findings.as_ref().expect("findings").findings;
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].gate);
    assert_eq!(
        f[0].message,
        format!("profiles/evening.yaml read against {drawn}"),
        "the document's path follows the class's args"
    );

    let s = score_of(&pack, &drawn, &state);
    assert_eq!(s.valid, Some(true), "any other class: the adapter's args");
    assert_eq!(s.gated, Some(0));

    // A file no class holds is checked with the adapter's args.
    let check = tool::check_as(
        &pack,
        None,
        "profiles/evening.yaml",
        None,
        Some(&state),
        tool::DEADLINE,
    );
    assert_eq!(check.result.map(|r| r.valid), Some(true));

    // The args of a class are part of the tool's section, so its trust covers them.
    let (other, _) = stub_pack("classes-untrusted", false);
    assert_ne!(
        tool::digest(pack.manifest.tool.as_ref().unwrap()),
        tool::digest(other.manifest.tool.as_ref().unwrap())
    );
}

// --- a search ---

/// The lines a search stub appended to its starts file, none when it never started.
fn starts(file: &Path) -> Vec<String> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn check_companions_a_search_checks_each_candidate_with_the_args_of_its_class_in_no_batch() {
    for (name, dir) in packs() {
        let space: Value = serde_json::from_str(
            &std::fs::read_to_string(repo().join(format!("fixtures/expected/space/{name}.json")))
                .unwrap(),
        )
        .unwrap();
        let document = space["document"].as_str().unwrap().to_string();
        let counted = scratch(&format!("check-companions-starts-{name}"));
        let stub = repo()
            .join(format!("fixtures/search/stub-check-{name}.sh"))
            .to_string_lossy()
            .into_owned();
        let with_starts = |file: &str, args: &[String]| {
            let mut all = vec![
                stub.clone(),
                String::from("--starts"),
                counted.join(file).to_string_lossy().into_owned(),
            ];
            all.extend(args.iter().cloned());
            all
        };
        let batch: metaspec_core::manifest::Batch = serde_yaml_ng::from_str(
            &std::fs::read_to_string(
                repo().join(format!("fixtures/search/batch-check-{name}.yaml")),
            )
            .unwrap(),
        )
        .unwrap();
        let (_, plain) = load_changed(&dir, |_| {});
        let class = plain
            .expect("the pack loads")
            .class_of(&document)
            .expect("a class holds the marked document")
            .to_string();
        let (report, pack) = load_changed(&dir, |m| {
            let tool = m.tool.as_mut().expect("a tool");
            tool.run = vec![String::from("sh")];
            let check = tool.verbs.check.as_mut().expect("a check adapter");
            let own = check.args.clone();
            check.args = with_starts("args", &own);
            let mut b = batch.clone();
            b.args = with_starts("args", &b.args);
            check.batch = Some(b);
            check.classes.insert(
                class.clone(),
                metaspec_core::manifest::ClassCheck {
                    args: with_starts("class", &own),
                    at: None,
                },
            );
        });
        assert!(report.valid, "{name}: {:?}", report.errors);
        let pack = pack.expect("the pack loads");
        let state = trusted(&pack, &format!("search-{name}"));
        let found = metaspec_core::search::run::enumerate(
            &pack,
            &document,
            Some(&state),
            &metaspec_core::search::run::Options::default(),
        )
        .unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(found.baseline.score.state, CheckState::Ran, "{name}");
        assert!(!found.variants.is_empty(), "{name}: a candidate");
        let runs = usize::try_from(found.runs).unwrap();
        assert_eq!(
            starts(&counted.join("class")),
            vec![String::from("single"); runs],
            "{name}: the baseline and every candidate, one run each, with the args of the class"
        );
        assert!(
            starts(&counted.join("args")).is_empty(),
            "{name}: neither the adapter's args nor its batch"
        );
    }
}
