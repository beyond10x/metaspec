//! Adversarial cases of block groups: what the group cases do not say. On hand-written graphs of
//! invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_core::tool::Finding;
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::json;

fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in, per: per }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(class: &DocumentClass, parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(class, "d/x.yaml", &doc)
}

fn ids(views: &[ViewSpec]) -> Vec<&str> {
    views.iter().map(|v| v.id.as_str()).collect()
}

fn view_of<'a>(views: &'a [ViewSpec], id: &str) -> &'a ViewSpec {
    views
        .iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("no view {id} in {:?}", ids(views)))
}

fn finding(subject: &str) -> Finding {
    Finding {
        rule: String::from("q"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("m"),
        not_run: false,
        outcome: None,
        fields: Default::default(),
    }
}

/// A finding whose subject names no part of the document, by an id that is the id of a group's
/// box: the box is no part, so the finding is not drawn on it.
#[test]
fn group_adversary_finding_on_an_unknown_id_is_not_marked_on_a_box() {
    let c = class("{ id: v, title: V, layout: rows, collapse: { groups: [{ block: lima }] } }");
    let g = graph_of(
        &c,
        json!({
            "v1": { "block": "lima" },
            "v2": { "block": "lima" },
        }),
        json!([]),
    );
    let views = views_of(&c, &g);
    let s = layout(
        &g,
        view_of(&views, "v"),
        &Style::default(),
        &[finding("part:lima")],
    );
    let b = s
        .boxes
        .iter()
        .find(|b| b.collapsed.as_ref().is_some_and(|c| !c.members.is_empty()))
        .expect("the group box");
    // Decision 2 of the adversary pass: the id of a finding subject that no part has is taken,
    // so the box of the group takes `#2`.
    assert_eq!(b.id, "lima#2");
    assert!(b.collapsed.is_some());
    assert!(
        b.findings.is_empty() && s.marks.is_empty(),
        "a finding about a part `lima` that does not exist is drawn on the group box: findings {:?}, marks {}",
        b.findings,
        s.marks.len()
    );
}
