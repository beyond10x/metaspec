//! Adversarial cases of the layout `matrix`, on hand-written graphs of invented words.

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::Scene;
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::{Value, json};

fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn finding(subject: &str) -> Finding {
    Finding {
        rule: String::from("zz_rule"),
        gate: true,
        subject: subject.to_string(),
        message: String::from("m"),
        not_run: false,
        outcome: None,
        fields: Default::default(),
    }
}

fn view_of<'a>(views: &'a [ViewSpec], id: &str) -> &'a ViewSpec {
    views
        .iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("no view {id}"))
}

fn scene_of(view: &str, doc: &Value, findings: &[Finding]) -> (Scene, Vec<ViewSpec>, Graph) {
    let c = class(view);
    let g = graph::read(&c, "d/x.yaml", doc);
    let views = views_of(&c, &g);
    let s = layout(&g, view_of(&views, "v"), &Style::default(), findings);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    (s, views, g)
}

/// `zz_a` and `zz_b` call `zz_t` and a name no part has (`zz_ghost`).
fn with_ghost() -> Value {
    json!({
        "n": "x",
        "parts": {
            "zz_t": { "block": "zz_k" },
            "zz_a": { "block": "zz_l" },
            "zz_b": { "block": "zz_l" },
        },
        "links": [
            { "from": "zz_a", "to": "zz_t", "carries": "zz_op" },
            { "from": "zz_b", "to": "zz_t", "carries": "zz_op" },
            { "from": "zz_a", "to": "zz_ghost", "carries": "zz_op" },
        ],
    })
}

/// A finding on a name that links give and no part has (a tool may keep `part:<name>` for
/// it) is marked on its dashed box in a drawing; the matrix, which promises to hide nothing,
/// marks it nowhere, so the list of findings no longer counts the view among those that draw it.
#[test]
fn matrix_adv_finding_on_a_name_no_part_has_is_marked() {
    let findings = [finding("part:zz_ghost")];
    let (rows, _, _) = scene_of(
        "{ id: v, title: V, layout: rows }",
        &with_ghost(),
        &findings,
    );
    assert!(
        rows.marked().contains(&1),
        "precondition: a drawing marks the finding on the dashed box"
    );
    let (s, _, _) = scene_of(
        "{ id: v, title: V, layout: matrix, targets: { in_degree: 2 } }",
        &with_ghost(),
        &findings,
    );
    let m = s.matrix.as_ref().expect("a matrix");
    assert_eq!(
        m.links.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
        vec!["zz_a->zz_ghost:zz_op"],
        "precondition: the link to the name is listed"
    );
    assert!(
        s.marked().contains(&1),
        "the matrix marks the finding on the name no part has: marked {:?}, listed links {:?}",
        s.marked(),
        m.links
    );
}

/// The default `in_degree` is 3: a part with exactly 3 incoming links is a target, one with 2
/// is not. The implementor's case has only parts of 2 and 4 links, so a default of 4 passes it.
#[test]
fn matrix_adv_default_in_degree_takes_a_part_with_exactly_three_links() {
    let doc = json!({
        "n": "x",
        "parts": {
            "zz_three": { "block": "zz_k" },
            "zz_two": { "block": "zz_k" },
            "zz_a": { "block": "zz_l" },
            "zz_b": { "block": "zz_l" },
            "zz_c": { "block": "zz_l" },
        },
        "links": [
            { "from": "zz_a", "to": "zz_three", "carries": "zz_op" },
            { "from": "zz_b", "to": "zz_three", "carries": "zz_op" },
            { "from": "zz_c", "to": "zz_three", "carries": "zz_op" },
            { "from": "zz_a", "to": "zz_two", "carries": "zz_op" },
            { "from": "zz_b", "to": "zz_two", "carries": "zz_op" },
        ],
    });
    let (s, _, _) = scene_of("{ id: v, title: V, layout: matrix }", &doc, &[]);
    let m = s.matrix.unwrap();
    let ids: Vec<&str> = m.targets.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, vec!["zz_three"]);
}

/// A target that links to itself is a row and a column, its self link in its own cell, and it
/// is not listed as a part outside the matrix.
#[test]
fn matrix_adv_self_link_of_a_target() {
    let doc = json!({
        "n": "x",
        "parts": {
            "zz_t": { "block": "zz_k" },
            "zz_a": { "block": "zz_l" },
        },
        "links": [
            { "from": "zz_t", "to": "zz_t", "carries": "zz_self" },
            { "from": "zz_a", "to": "zz_t", "carries": "zz_op" },
        ],
    });
    let (s, _, _) = scene_of(
        "{ id: v, title: V, layout: matrix, targets: { in_degree: 2 } }",
        &doc,
        &[finding("link:zz_t->zz_t:zz_self")],
    );
    let m = s.matrix.unwrap();
    let callers: Vec<&str> = m.callers.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(callers, vec!["zz_t", "zz_a"]);
    let own = m
        .cells
        .iter()
        .find(|c| c.caller == "zz_t" && c.target == "zz_t")
        .expect("the self link's cell");
    assert_eq!(own.names, vec!["zz_self"]);
    assert_eq!(own.findings, vec![1]);
    assert!(m.parts.is_empty() && m.links.is_empty());
}

/// A matrix drops `hubs`, so a block in `hubs.blocks` and `collapse.groups` makes a group in a
/// matrix (the pack check's `view_group_hub` says its parts stay hubs and make no group; see
/// the core case `matrix_adv_group_hub_warning_matches_the_matrix`).
#[test]
fn matrix_adv_hub_block_in_groups_makes_a_group_in_a_matrix() {
    let doc = json!({
        "n": "x",
        "parts": {
            "zz_t": { "block": "zz_k" },
            "zz_a": { "block": "zz_l" },
            "zz_b": { "block": "zz_l" },
        },
        "links": [
            { "from": "zz_a", "to": "zz_t", "carries": "zz_op" },
            { "from": "zz_b", "to": "zz_t", "carries": "zz_op" },
        ],
    });
    let (s, _, _) = scene_of(
        "{ id: v, title: V, layout: matrix, targets: { parts: [zz_t] }, hubs: { blocks: [zz_l] }, collapse: { groups: [{ block: zz_l }] } }",
        &doc,
        &[],
    );
    let m = s.matrix.unwrap();
    let callers: Vec<&str> = m.callers.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(callers, vec!["zz_l"], "the parts of zz_l make one group");
    assert!(m.callers[0].collapsed.is_some());
}
