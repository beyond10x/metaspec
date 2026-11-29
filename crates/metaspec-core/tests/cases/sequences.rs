//! Sequences of a document (story:journey-lanes, D217 to D221): a `parts-links/1` class names
//! where a document lists its sequences (`sequences: { at, name, start, steps, findings }`), the
//! reader keeps them in the graph, each step a link reference resolved by `Graph::steps_of`; a
//! finding list keeps named fields of an entry (`fields`); `pack check` warns of a declaration
//! that reads nothing. Invented words only: blocks `lock` and `rider`, a key `trips` of entries
//! `{label, rider, route}`, link names `flow` and `drain`, finding fields `trip`, `stop`, `why`.

use super::common::{compiled, copy_dir, manifest_of, packs, schema_errors, scratch};
use metaspec_core::adapter::{self, Exit, Mapped};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{DocumentClass, parse};
use metaspec_core::tool::Findings;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const HEAD: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\n";

/// The declaration of the trips of a document, with its binding to findings.
const TRIPS: &str = "sequences: { at: trips, name: label, start: rider, steps: route, findings: { by: trip, part: stop, reason: why } }";

/// A check adapter whose one finding list maps the fields `fields` (YAML of a mapping).
fn tool(fields: &str) -> String {
    format!(
        "tool:\n  run: [t]\n  verbs:\n    check:\n      findings:\n        - {{ at: /items, rule: \"{{/r}}\", gate: false, message: \"{{/m}}\", subject: {{ id: \"{{/s}}\" }}{fields} }}\n"
    )
}

/// A manifest of one `shape` class with `extra` after its `name`, and `tail` after the class.
fn manifest(shape: &str, extra: &str, tail: &str) -> String {
    format!(
        "{HEAD}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: {shape}, name: n{extra} }}\n{tail}"
    )
}

fn class(extra: &str) -> DocumentClass {
    parse(&manifest("parts-links/1", extra, ""))
        .unwrap_or_else(|e| panic!("{extra}: {e:?}"))
        .documents
        .remove(0)
}

/// Locks `l1`, `b1`, `l2`, a rider `r1`; links `r1 -> l1` (flow), `l1 -> b1` (flow), `b1 -> l2`
/// (drain) and `l1 -> b1` (drain).
fn document(trips: Value) -> Value {
    json!({
        "n": "canal",
        "parts": {
            "r1": {"block": "rider"},
            "l1": {"block": "lock"},
            "b1": {"block": "lock"},
            "l2": {"block": "lock"},
        },
        "links": [
            {"from": "r1", "to": "l1", "carries": "flow"},
            {"from": "l1", "to": "b1", "carries": "flow"},
            {"from": "b1", "to": "l2", "carries": "drain"},
            {"from": "l1", "to": "b1", "carries": "drain"},
        ],
        "zz_other": 1,
        "trips": trips,
    })
}

fn read(c: &DocumentClass, doc: &Value) -> Graph {
    graph::read(c, "d/x.yaml", doc)
}

fn exit(answer: Value) -> Exit {
    Exit {
        code: Some(0),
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

fn refused(text: &str) -> Vec<String> {
    match parse(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(issues) => issues
            .into_iter()
            .map(|i| format!("{} {}", i.code, i.message))
            .collect(),
    }
}

#[test]
fn lane_manifest_takes_fields_and_sequences() {
    let text = manifest(
        "parts-links/1",
        &format!(", {TRIPS}, views: [{{ id: v, title: V, layout: lanes, wrap: 4 }}]"),
        &tool(", fields: { trip: /trip, stop: /stop, why: /why }"),
    );
    let m = parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    let s = m.documents[0].sequences.as_ref().expect("the sequences");
    assert_eq!(
        (
            s.at.as_str(),
            s.name.as_str(),
            s.start.as_deref(),
            s.steps.as_str()
        ),
        ("trips", "label", Some("rider"), "route")
    );
    let bind = s.findings.as_ref().expect("the binding");
    assert_eq!(
        (bind.by.as_str(), bind.part.as_str(), bind.reason.as_str()),
        ("trip", "stop", "why")
    );
    assert_eq!(m.documents[0].views[0].layout.as_str(), "lanes");
    let list = &m
        .tool
        .as_ref()
        .unwrap()
        .verbs
        .check
        .as_ref()
        .unwrap()
        .findings[0];
    assert_eq!(
        list.fields,
        BTreeMap::from([
            (String::from("stop"), String::from("/stop")),
            (String::from("trip"), String::from("/trip")),
            (String::from("why"), String::from("/why")),
        ])
    );
    let value: Value = serde_yaml_ng::from_str(&text).unwrap();
    assert_eq!(
        schema_errors("metaspec-pack-1.schema.json", &value),
        Vec::<String>::new()
    );
    // `start` and `findings` may be left out, and a manifest without either keeps its shape.
    let bare = class(", sequences: { at: trips, name: label, steps: route }");
    let s = bare.sequences.unwrap();
    assert!(s.start.is_none() && s.findings.is_none());
    let plain = parse(&manifest("parts-links/1", "", &tool(""))).unwrap();
    let written = serde_json::to_value(&plain).unwrap();
    assert!(written["documents"][0].get("sequences").is_none());
    assert!(
        written["tool"]["verbs"]["check"]["findings"][0]
            .get("fields")
            .is_none()
    );
}

#[test]
fn lane_manifest_refuses_a_binding_to_a_field_no_finding_list_maps() {
    for (fields, missing) in [
        ("", "trip"),
        (", fields: { stop: /stop, why: /why }", "trip"),
        (", fields: { trip: /trip, why: /why }", "stop"),
        (", fields: { trip: /trip, stop: /stop }", "why"),
    ] {
        let text = manifest("parts-links/1", &format!(", {TRIPS}"), &tool(fields));
        let issues = refused(&text);
        assert!(
            issues
                .iter()
                .any(|i| i.starts_with("manifest_invalid") && i.contains(missing)),
            "{fields}: {issues:?}"
        );
    }
    // A manifest without a check maps no field either.
    let issues = refused(&manifest("parts-links/1", &format!(", {TRIPS}"), ""));
    assert!(
        issues.iter().any(|i| i.starts_with("manifest_invalid")),
        "{issues:?}"
    );
}

#[test]
fn lane_manifest_refuses_ignore_of_the_sequence_key_and_sequences_on_records() {
    let issues = refused(&manifest(
        "parts-links/1",
        ", sequences: { at: trips, name: label, steps: route }, ignore: [zz_other, trips]",
        "",
    ));
    assert!(
        issues
            .iter()
            .any(|i| i.starts_with("manifest_invalid") && i.contains("trips")),
        "{issues:?}"
    );
    let issues = refused(&manifest(
        "records/1",
        ", sequences: { at: trips, name: label, steps: route }",
        "",
    ));
    assert!(
        issues.iter().all(|i| i.starts_with("manifest_invalid")),
        "{issues:?}"
    );
    // Each name is a key, and `at`, `name` and `steps` are needed.
    for wrong in [
        ", sequences: { at: /trips, name: label, steps: route }",
        ", sequences: { name: label, steps: route }",
        ", sequences: { at: trips, steps: route }",
        ", sequences: { at: trips, name: label }",
        ", sequences: { at: trips, name: label, steps: route, extra: x }",
    ] {
        let issues = refused(&manifest("parts-links/1", wrong, ""));
        assert!(
            issues.iter().all(|i| i.starts_with("manifest_invalid")),
            "{wrong}: {issues:?}"
        );
    }
}

#[test]
fn lane_adapter_keeps_mapped_fields() {
    let text = manifest(
        "parts-links/1",
        "",
        &tool(", fields: { trip: /trip, stop: /stop, why: /why, count: /n }"),
    );
    let m = parse(&text).unwrap();
    let a = m.tool.unwrap().verbs.check.unwrap();
    let answer = json!({"items": [
        {"r": "q", "m": "low water", "s": "b1", "trip": "t1", "stop": "b1", "why": "low water", "n": 3},
        {"r": "q", "m": "no trip", "s": "l1", "stop": null, "why": ["a list"]},
    ]});
    let f = findings(adapter::check(&a, &exit(answer), None));
    assert_eq!(
        f.findings[0].fields,
        BTreeMap::from([
            (String::from("count"), String::from("3")),
            (String::from("stop"), String::from("b1")),
            (String::from("trip"), String::from("t1")),
            (String::from("why"), String::from("low water")),
        ])
    );
    assert!(
        f.findings[1].fields.is_empty(),
        "a pointer the entry lacks, null or a list leaves the field out: {:?}",
        f.findings[1].fields
    );
    let value = serde_json::to_value(&f).unwrap();
    assert_eq!(value["findings"][0]["fields"]["trip"], "t1");
    assert!(value["findings"][1].get("fields").is_none());
    assert_eq!(
        schema_errors("metaspec-findings-1.schema.json", &value),
        Vec::<String>::new()
    );
}

#[test]
fn lane_adapter_without_fields_gives_the_findings_of_today() {
    let plain = parse(&manifest("parts-links/1", "", &tool("")))
        .unwrap()
        .tool
        .unwrap()
        .verbs
        .check
        .unwrap();
    let answer = json!({"items": [{"r": "q", "m": "m", "s": "b1", "trip": "t1"}]});
    let f = findings(adapter::check(&plain, &exit(answer), None));
    assert!(f.findings[0].fields.is_empty());
    let value = serde_json::to_value(&f).unwrap();
    assert_eq!(
        value["findings"][0],
        json!({"rule": "q", "gate": false, "subject": "part:b1", "message": "m"})
    );
    assert_eq!(
        schema_errors("metaspec-findings-1.schema.json", &value),
        Vec::<String>::new()
    );
    // A result written before `fields` reads.
    let back: Findings = serde_json::from_value(value).expect("an older result reads");
    assert!(back.findings[0].fields.is_empty());
}

#[test]
fn lane_graph_reads_sequences_in_order() {
    let c = class(", sequences: { at: trips, name: label, start: rider, steps: route }");
    let doc = document(json!([
        {"label": "t1", "rider": "r1", "route": ["r1->l1:flow", "l1->b1", "b1->l2", "x9->y9"]},
        {"label": "t2", "route": ["l1->b1:drain"]},
    ]));
    let g = read(&c, &doc);
    assert_eq!(g.sequences.len(), 2);
    let t1 = &g.sequences[0];
    assert_eq!(t1.name, "t1");
    assert_eq!(t1.start.as_deref(), Some("r1"));
    assert_eq!(t1.steps, ["r1->l1:flow", "l1->b1", "b1->l2", "x9->y9"]);
    assert_eq!(g.sequences[1].start, None);
    let value = serde_json::to_value(&g).unwrap();
    assert_eq!(
        schema_errors("metaspec-graph-1.schema.json", &value),
        Vec::<String>::new()
    );
    assert_eq!(value["sequences"][0]["steps"][3], "x9->y9");
}

#[test]
fn lane_graph_steps_of_resolves_an_id_then_the_one_link_of_its_ends() {
    let c = class(
        ", sequences: { at: trips, name: label, start: rider, steps: route }, refs: [{ field: also }]",
    );
    // Two links run from l1 to b1, one from b1 to l2 (D244: exactly one link, or none).
    let mut doc = document(json!([
        {"label": "t1", "rider": "r1", "route": ["l1->b1:drain", "l1->b1", "b1->l2:other", "b1->l2", "l2->l1", "x9->y9", "plain"]},
    ]));
    // A link the reader adds from `refs` is no step's link.
    doc["parts"]["l2"]["also"] = json!("l1");
    let g = read(&c, &doc);
    assert!(
        g.links
            .iter()
            .any(|l| l.added_by.is_some() && l.id == "l2->l1:?")
    );
    let resolved: Vec<Option<&str>> = g
        .steps_of(&g.sequences[0])
        .into_iter()
        .map(|l| l.map(|l| l.id.as_str()))
        .collect();
    assert_eq!(
        resolved,
        [
            Some("l1->b1:drain"),
            None,
            None,
            Some("b1->l2:drain"),
            None,
            None,
            None
        ]
    );
}

#[test]
fn lane_graph_without_the_key_is_unchanged_and_the_key_is_read() {
    let declared = class(", sequences: { at: trips, name: label, start: rider, steps: route }");
    let plain = class("");
    let mut doc = document(json!([]));
    doc.as_object_mut().unwrap().remove("trips");
    let g = read(&declared, &doc);
    assert!(g.sequences.is_empty());
    assert_eq!(
        serde_json::to_value(&g).unwrap(),
        serde_json::to_value(read(&plain, &doc)).unwrap(),
        "a document without the key reads as without the declaration"
    );
    assert!(serde_json::to_value(&g).unwrap().get("sequences").is_none());
    // The key `at` names is read; every other unread key stays unread.
    let with = document(json!([{"label": "t1", "route": []}]));
    assert_eq!(read(&declared, &with).unread, ["/zz_other"]);
    assert_eq!(read(&plain, &with).unread, ["/zz_other", "/trips"]);
}

/// A scratch copy of the first fixture pack with a class `c` of documents `lanes/*.yaml`
/// declared by `class_extra`, the documents `docs` written there; its pack check warnings.
fn pack_check(name: &str, class_extra: &str, docs: &[(&str, Value)]) -> Vec<(String, String)> {
    let (_, fixture) = packs().into_iter().next().expect("a fixture pack");
    let dir = scratch(name);
    copy_dir(&fixture, &dir);
    std::fs::create_dir_all(dir.join("lanes")).unwrap();
    for (file, doc) in docs {
        std::fs::write(
            dir.join("lanes").join(file),
            serde_yaml_ng::to_string(doc).unwrap(),
        )
        .unwrap();
    }
    let mut m = metaspec_core::pack::read_manifest(&manifest_of(&fixture)).expect("the manifest");
    let text = format!(
        "{HEAD}documents:\n  - {{ class: zz_lanes, title: L, paths: [lanes/*.yaml], shape: parts-links/1, name: n{class_extra} }}\n"
    );
    m.documents.push(
        parse(&text)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .documents
            .remove(0),
    );
    let (report, _) = metaspec_core::pack::load_with(&dir, m, &compiled);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    report
        .warnings
        .iter()
        .filter(|w| w.code.starts_with("sequence_") || w.code.starts_with("view_lanes"))
        .map(|w| (w.code.clone(), w.subject.clone()))
        .collect()
}

#[test]
fn lane_pack_check_names_empty_and_unknown() {
    let seq = ", sequences: { at: trips, name: label, start: rider, steps: route }";
    // `l1->b1:flow` is one link; `l1->b1` names two links, `x9->y9` none (D244).
    let trips = json!([{"label": "t1", "rider": "r1", "route": ["r1->l1:flow", "l1->b1:flow", "l1->b1", "x9->y9"]}]);
    let mut without = document(json!([]));
    without.as_object_mut().unwrap().remove("trips");
    let warned = pack_check(
        "lane-pack-check-unknown",
        seq,
        &[("a.yaml", document(trips)), ("b.yaml", without.clone())],
    );
    let unknown = (
        String::from("sequence_unknown_step"),
        String::from("document:lanes/a.yaml"),
    );
    assert_eq!(warned, [unknown.clone(), unknown]);
    let warned = pack_check("lane-pack-check-empty", seq, &[("b.yaml", without)]);
    assert_eq!(
        warned,
        [(
            String::from("sequence_empty"),
            String::from("class:zz_lanes")
        )]
    );
}

#[test]
fn lane_pack_check_names_a_lanes_view_of_a_class_without_sequences() {
    let warned = pack_check(
        "lane-pack-check-view",
        ", views: [{ id: v, title: V, layout: lanes }]",
        &[("a.yaml", document(json!([])))],
    );
    assert_eq!(
        warned,
        [(
            String::from("view_lanes_no_sequences"),
            String::from("view:zz_lanes/v")
        )]
    );
}
