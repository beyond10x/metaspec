//! What metaspec does not read surfaces as a finding that does not gate (story:dropped-keys-
//! findings): a top-level key of a `parts-links/1` document outside the keys metaspec reads
//! (`unread_key`, D203, D204), and a top-level member of a check answer outside the adapter's
//! declared pointers (`unread_member`, D205). Neither changes the validity of a document (D206).
//! On documents and answers written here.

use super::common::{load_pack, packs, schema_errors};
use metaspec_core::adapter::{self, Exit, Mapped};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{CheckAdapter, DocumentClass, Shape, parse};
use metaspec_core::tool::Findings;
use serde_json::{Value, json};

const HEAD: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\n";

/// The one class of a manifest whose class line ends with `extra`.
fn class(extra: &str) -> DocumentClass {
    let text = format!(
        "{HEAD}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n{extra} }}\n"
    );
    parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0)
}

/// A document with every key metaspec reads, three keys it does not, one with a slash in its
/// name, and two that hold a marked place.
fn document() -> Value {
    json!({
        "format": 1,
        "n": "whole",
        "summary": "s",
        "zz_first": {"a": 1},
        "parts": {"p": {"block": "b", "zz_part_key": [1, 2]}},
        "links": [{"from": "p", "to": "q", "carries": "c"}],
        "border": ["p"],
        "zz/second": [1],
        "zz_marked": {"value": 2, "vary": [2, 3]},
        "zz_deep": {"x": [{"value": "a", "vary": ["a", "b"]}]},
        "zz_third": "t"
    })
}

fn adapter_of(yaml: &str) -> CheckAdapter {
    let text = format!(
        "{HEAD}tool:\n  run: [t]\n  verbs:\n    check:\n{}",
        yaml.lines()
            .map(|l| format!("      {l}\n"))
            .collect::<String>()
    );
    parse(&text)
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

/// `(rule, gate, subject, message)` of each finding of `rule`.
fn of_rule(f: &Findings, rule: &str) -> Vec<(bool, String, String)> {
    f.findings
        .iter()
        .filter(|f| f.rule == rule)
        .map(|f| (f.gate, f.subject.clone(), f.message.clone()))
        .collect()
}

#[test]
fn unread_lists_each_top_level_key_metaspec_does_not_read_by_its_pointer() {
    let g = graph::read(&class(""), "d/x.yaml", &document());
    assert_eq!(g.unread, vec!["/zz_first", "/zz~1second", "/zz_third"]);
    let value = serde_json::to_value(&g).unwrap();
    assert_eq!(
        schema_errors("metaspec-graph-1.schema.json", &value),
        Vec::<String>::new()
    );
    assert_eq!(
        value["unread"],
        json!(["/zz_first", "/zz~1second", "/zz_third"])
    );
    assert!(
        g.part("p").unwrap().fields.contains_key("zz_part_key"),
        "a part's key is read into its fields"
    );
}

#[test]
fn a_graph_without_unread_keys_writes_no_unread_and_a_graph_without_it_reads() {
    let doc =
        json!({"n": "whole", "format": 1, "summary": "s", "parts": {}, "links": [], "border": []});
    let g = graph::read(&class(""), "d/x.yaml", &doc);
    assert!(g.unread.is_empty());
    let mut value = serde_json::to_value(&g).unwrap();
    assert!(value.get("unread").is_none(), "{value}");
    value.as_object_mut().unwrap().remove("unread");
    let back: Graph = serde_json::from_value(value).expect("a graph of an older writer reads");
    assert!(back.unread.is_empty());
}

#[test]
fn ignore_of_the_class_leaves_a_key_unread_on_purpose() {
    let c = class(", ignore: [zz_first, zz/second]");
    assert_eq!(c.ignore, vec!["zz_first", "zz/second"]);
    let g = graph::read(&c, "d/x.yaml", &document());
    assert_eq!(g.unread, vec!["/zz_third"]);
    let all = class(", ignore: [zz_first, zz/second, zz_third]");
    assert!(graph::read(&all, "d/x.yaml", &document()).unread.is_empty());
}

#[test]
fn ignore_of_a_class_is_a_list_of_keys_and_no_records_class_takes_it() {
    for wrong in [", ignore: zz_first", ", ignore: ['']", ", ignore: [zz, zz]"] {
        let text = format!(
            "{HEAD}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n{wrong} }}\n"
        );
        assert!(parse(&text).is_err(), "{wrong}");
    }
    let records = format!(
        "{HEAD}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: records/1, name: n, ignore: [zz] }}\n"
    );
    assert!(
        parse(&records).is_err(),
        "a records class reads no parts and links"
    );
}

#[test]
fn the_check_turns_each_unread_key_into_a_finding_that_does_not_gate() {
    let g = graph::read(&class(""), "d/x.yaml", &document());
    for a in [
        adapter_of(
            "findings:\n  - { at: /items, rule: \"{/r}\", gate: true, message: m, subject: document }\n",
        ),
        adapter_of(
            "valid: { at: /ok }\nfindings:\n  - { at: /items, rule: \"{/r}\", gate: true, message: m, subject: document }\n",
        ),
    ] {
        let answer = json!({"ok": true, "items": []});
        let f = findings(adapter::check(&a, &exit(0, answer), Some(&g)));
        let unread = of_rule(&f, "unread_key");
        assert_eq!(unread.len(), 3, "{unread:?}");
        for ((gate, subject, message), pointer) in
            unread.iter().zip(["/zz_first", "/zz~1second", "/zz_third"])
        {
            assert!(!gate);
            assert_eq!(subject, "document");
            assert!(message.contains(pointer), "{message}");
        }
        assert!(f.valid, "an unread key does not make a document invalid");
        let json = serde_json::to_value(&f).unwrap();
        assert_eq!(
            schema_errors("metaspec-findings-1.schema.json", &json),
            Vec::<String>::new()
        );
    }
    let a = adapter_of("valid: { at: /ok }\n");
    let f = findings(adapter::check(&a, &exit(0, json!({"ok": false})), Some(&g)));
    assert!(!f.valid, "the tool's word stays the validity");
    let f = findings(adapter::check(&a, &exit(0, json!({"ok": true})), None));
    assert!(
        of_rule(&f, "unread_key").is_empty(),
        "no graph, no unread key"
    );
}

#[test]
fn a_refused_or_failed_check_has_no_unread_finding() {
    let g = graph::read(&class(""), "d/x.yaml", &document());
    let a = adapter_of("error: /error\n");
    assert!(matches!(
        adapter::check(&a, &exit(0, json!({"error": "no"})), Some(&g)),
        Mapped::Refused(_)
    ));
    assert!(matches!(
        adapter::check(&a, &exit(5, json!({})), Some(&g)),
        Mapped::Failed(_)
    ));
}

const DECLARED: &str = "at: /0\nerror: /error\nvalid: { at: /ok }\ncounts: /tally\nkpis: /values/all\nnot_run: { at: /skipped }\nfindings:\n  - { at: /items, rule: \"{/r}\", gate: false, message: m, subject: document }\n  - { at: /more/list, rule: \"{/r}\", gate: false, message: m, subject: document }\n";

#[test]
fn each_member_of_the_answer_outside_the_declared_pointers_is_a_finding_that_does_not_gate() {
    let answer = json!([{
        "ok": true, "error": null, "tally": {}, "values": {"all": {}, "zz_inner": 1}, "skipped": [],
        "items": [{"r": "x", "zz_entry": 1}], "more": {"list": []},
        "zz_echo": "e", "zz/slash": 1, "zz_extra": {"a": 1}
    }]);
    let a = adapter_of(DECLARED);
    let f = findings(adapter::check(&a, &exit(0, answer.clone()), None));
    let members = of_rule(&f, "unread_member");
    assert_eq!(members.len(), 3, "{members:?}");
    for ((gate, subject, message), name) in
        members.iter().zip(["/zz_echo", "/zz~1slash", "/zz_extra"])
    {
        assert!(!gate);
        assert_eq!(subject, "document");
        assert!(message.contains(name), "{message}");
    }
    assert!(f.valid);
    assert_eq!(f.findings[0].rule, "x", "the tool's findings come first");

    let ignored = adapter_of(&format!("{DECLARED}ignore: [zz_echo, zz/slash]\n"));
    assert_eq!(ignored.ignore, vec!["zz_echo", "zz/slash"]);
    let f = findings(adapter::check(&ignored, &exit(0, answer.clone()), None));
    let members = of_rule(&f, "unread_member");
    assert_eq!(members.len(), 1, "{members:?}");
    assert!(members[0].2.contains("zz_extra"));

    let whole = adapter_of(&format!(
        "{DECLARED}ignore: [zz_echo, zz/slash, zz_extra]\n"
    ));
    let f = findings(adapter::check(&whole, &exit(0, answer), None));
    assert!(of_rule(&f, "unread_member").is_empty());
}

#[test]
fn a_pointer_to_the_whole_result_reads_every_member() {
    let a = adapter_of("counts: \"\"\n");
    let f = findings(adapter::check(&a, &exit(0, json!({"a": 1, "b": 2})), None));
    assert!(of_rule(&f, "unread_member").is_empty(), "{:?}", f.findings);
    let a = adapter_of("kpis: /m\n");
    let f = findings(adapter::check(&a, &exit(0, json!([1, 2])), None));
    assert!(
        of_rule(&f, "unread_member").is_empty(),
        "a result that is no mapping has no members"
    );
}

#[test]
fn a_member_named_with_an_escape_in_a_pointer_is_read() {
    let a = adapter_of("counts: /zz~1a~0b/x\n");
    let f = findings(adapter::check(
        &a,
        &exit(0, json!({"zz/a~b": {"x": {}}, "zz_other": 1})),
        None,
    ));
    let members = of_rule(&f, "unread_member");
    assert_eq!(members.len(), 1, "{members:?}");
    assert!(members[0].2.contains("zz_other"));
}

#[test]
fn ignore_of_the_check_adapter_is_a_list_of_names() {
    for wrong in ["ignore: zz\n", "ignore: ['']\n", "ignore: [zz, zz]\n"] {
        let text = format!("{HEAD}tool:\n  run: [t]\n  verbs:\n    check:\n      {wrong}");
        assert!(parse(&text).is_err(), "{wrong}");
    }
}

#[test]
fn a_batch_reads_unread_keys_and_members_per_document() {
    let a = adapter_of(&format!(
        "{DECLARED}batch: {{ args: [b], limit: 4, at: /all }}\n"
    ));
    let batch = a.batch.clone().unwrap();
    let g = graph::read(&class(""), "d/x.yaml", &document());
    let answer = json!({"all": [
        {"ok": true, "zz_echo": 1},
        {"ok": true}
    ]});
    let mapped = adapter::check_batch(&a, &batch, &exit(0, answer), &[Some(&g), None]).unwrap();
    let first = findings(mapped[0].clone());
    assert_eq!(of_rule(&first, "unread_key").len(), 3);
    assert_eq!(of_rule(&first, "unread_member").len(), 1);
    let second = findings(mapped[1].clone());
    assert!(second.findings.is_empty(), "{:?}", second.findings);
}

#[test]
fn the_fixture_packs_read_every_key_of_their_documents() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        for (class, documents) in pack.manifest.documents.iter().zip(&pack.documents) {
            if class.shape != Shape::PartsLinks {
                continue;
            }
            for document in documents {
                let g = graph::read(class, &document.path, document.value.as_ref().unwrap());
                assert!(
                    g.unread.is_empty(),
                    "{name} {}: {:?}",
                    document.path,
                    g.unread
                );
            }
        }
    }
}

/// D211: an answer read through an entry of `classes` is about another document (the one the
/// entry's arguments name), so its members name nothing of the document checked: no
/// `unread_member`. The verb's own answer keeps them, and the keys of the document stay.
#[test]
fn an_answer_read_through_a_class_entry_has_no_unread_member() {
    let a: CheckAdapter = serde_json::from_value(json!({
        "args": ["own"],
        "valid": { "at": "/ok" },
        "classes": { "zz_other": { "args": ["other"], "at": "/0" } }
    }))
    .unwrap();
    let g = graph::read(&class(""), "d/x.yaml", &document());
    let own = findings(adapter::check(
        &a,
        &exit(0, json!({"ok": true, "zz_echo": 1})),
        Some(&g),
    ));
    assert_eq!(
        of_rule(&own, "unread_member").len(),
        1,
        "{:?}",
        own.findings
    );
    let classed = a.for_class("zz_other");
    let other = findings(adapter::check(
        &classed,
        &exit(0, json!([{"ok": true, "zz_echo": 1}])),
        Some(&g),
    ));
    assert!(
        of_rule(&other, "unread_member").is_empty(),
        "{:?}",
        other.findings
    );
    assert_eq!(of_rule(&other, "unread_key").len(), 3);
    let same = a.for_class("zz_no_entry");
    let f = findings(adapter::check(
        &same,
        &exit(0, json!({"ok": true, "zz_echo": 1})),
        None,
    ));
    assert_eq!(
        of_rule(&f, "unread_member").len(),
        1,
        "a class without an entry is the verb's own answer"
    );
    let written = serde_json::to_value(&classed).unwrap();
    assert!(
        written.get("classed").is_none(),
        "the mark is no field of the manifest, so it enters no trust digest: {written}"
    );
}

fn tool_with(check: &CheckAdapter) -> metaspec_core::manifest::Tool {
    let mut tool: metaspec_core::manifest::Tool =
        serde_json::from_value(json!({"run": ["t"], "verbs": {}})).unwrap();
    tool.verbs.check = Some(check.clone());
    tool
}

/// D210: the adapter's `ignore` lies inside `tool`, so the trust digest covers it: a manifest
/// that gains an `ignore` list is trusted again.
#[test]
fn the_ignore_list_of_the_check_adapter_enters_the_trust_digest() {
    let plain = adapter_of("valid: { at: /ok }\n");
    let ignoring = adapter_of("valid: { at: /ok }\nignore: [zz_echo]\n");
    assert_ne!(
        metaspec_core::tool::digest(&tool_with(&plain)),
        metaspec_core::tool::digest(&tool_with(&ignoring))
    );
}
