//! The layout `matrix`: the targets (parts with at least `in_degree` incoming links shown, or
//! named) are the columns, the parts that link to one of them the rows, the link names in the
//! cells, and every other part and link listed. Selection comes first; collapsed regions and
//! groups are rows and columns with their rolled-up names; hubs and wrap do not apply. On
//! hand-written graphs of invented words.

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Cell, Head, Matrix, Scene};
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::json;

/// A class of an invented pack with `contain: { in: in }` and the views `views`.
fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

/// A region `hold` of block `kilo` holding `t1` and `t2`; `hub` with four incoming links;
/// callers of the blocks `lima` and `mike` in mixed order; a name no part has (`ghost`).
fn graph_of(class: &DocumentClass) -> Graph {
    let doc = json!({
        "n": "x",
        "parts": {
            "hold": { "block": "kilo" },
            "t1": { "block": "lima", "in": "hold" },
            "hub": { "block": "mike" },
            "t2": { "block": "lima", "in": "hold" },
            "c1": { "block": "lima", "zone": "east" },
            "c3": { "block": "mike", "zone": "west" },
            "c2": { "block": "lima", "zone": "east" },
            "loner": { "block": "lima" },
        },
        "links": [
            { "from": "c1", "to": "hub", "carries": "op.read" },
            { "from": "c1", "to": "hub", "carries": "op.write" },
            { "from": "c2", "to": "hub", "carries": "op.read" },
            { "from": "c3", "to": "hub", "carries": "ping" },
            { "from": "c1", "to": "t1", "carries": "op.read" },
            { "from": "c1", "to": "t2", "carries": "op.read" },
            { "from": "c2", "to": "t2", "carries": "op.read" },
            { "from": "c3", "to": "t1", "carries": "op.read" },
            { "from": "loner", "to": "c1", "carries": "ping" },
            { "from": "c1", "to": "ghost", "carries": "op.read" },
        ],
    });
    graph::read(class, "d/x.yaml", &doc)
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

fn view_of<'a>(views: &'a [ViewSpec], id: &str) -> &'a ViewSpec {
    views
        .iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("no view {id}"))
}

/// The scene of the view `m` of a class whose only view is `view`, with `findings`.
fn scene(view: &str, findings: &[Finding]) -> (Scene, Vec<ViewSpec>) {
    let c = class(view);
    let g = graph_of(&c);
    let views = views_of(&c, &g);
    let s = layout(&g, view_of(&views, "m"), &Style::default(), findings);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    (s, views)
}

fn ids(heads: &[Head]) -> Vec<&str> {
    heads.iter().map(|h| h.id.as_str()).collect()
}

fn cell<'a>(m: &'a Matrix, caller: &str, target: &str) -> &'a Cell {
    m.cells
        .iter()
        .find(|c| c.caller == caller && c.target == target)
        .unwrap_or_else(|| panic!("no cell {caller} {target}: {:?}", m.cells))
}

fn cells(m: &Matrix) -> Vec<(&str, &str, Vec<&str>)> {
    m.cells
        .iter()
        .map(|c| {
            (
                c.caller.as_str(),
                c.target.as_str(),
                c.names.iter().map(String::as_str).collect(),
            )
        })
        .collect()
}

fn listed(m: &Matrix) -> Vec<&str> {
    m.links.iter().map(|l| l.id.as_str()).collect()
}

#[test]
fn matrix_targets_by_in_degree_callers_cells_and_the_rest() {
    let (s, views) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 } }",
        &[finding("link:c1->hub:op.write"), finding("part:hub")],
    );
    assert_eq!(s.view.layout, "matrix");
    assert!(s.boxes.is_empty() && s.edges.is_empty() && s.rows.is_empty());
    assert!(s.marks.is_empty(), "a matrix has no coordinates");
    let m = s.matrix.as_ref().expect("a matrix");
    assert_eq!(
        ids(&m.targets),
        vec!["t1", "t2", "hub"],
        "every part with 2 incoming links or more, grouped by block in the document's order"
    );
    assert_eq!(
        ids(&m.callers),
        vec!["c1", "c2", "c3"],
        "every part that links to a target, grouped by block"
    );
    assert_eq!(
        cells(m),
        vec![
            ("c1", "t1", vec!["op.read"]),
            ("c1", "t2", vec!["op.read"]),
            ("c1", "hub", vec!["op.read", "op.write"]),
            ("c2", "t2", vec!["op.read"]),
            ("c2", "hub", vec!["op.read"]),
            ("c3", "t1", vec!["op.read"]),
            ("c3", "hub", vec!["ping"]),
        ],
        "row by row, the names of a cell sorted"
    );
    let hot = cell(m, "c1", "hub");
    assert_eq!(
        hot.findings,
        vec![1],
        "the finding on a link is marked in its cell"
    );
    assert_eq!(hot.links, vec!["c1->hub:op.read", "c1->hub:op.write"]);
    assert!(
        m.cells.iter().all(|c| c.count.is_none()),
        "no roll-up, no count"
    );
    assert_eq!(
        m.targets[2].findings,
        vec![2],
        "a finding on a target is marked on its head"
    );
    assert_eq!(
        listed(m),
        vec!["loner->c1:ping", "c1->ghost:op.read"],
        "every other link is listed"
    );
    assert_eq!(
        ids(&m.parts),
        vec!["hold", "loner"],
        "every other part is listed"
    );
    let text = serde_json::to_string(&s).unwrap();
    assert!(
        !text.contains("\"count\""),
        "count is written only when present"
    );
    assert!(
        !views.iter().any(|v| v.implicit),
        "the matrix shows every part and link"
    );
    let marked: Vec<usize> = s.marked().into_iter().collect();
    assert_eq!(marked, vec![1, 2], "the scene names the findings it marks");
}

#[test]
fn matrix_default_in_degree_is_three_and_named_parts_are_targets() {
    let targets = |t: &str| {
        let (s, _) = scene(&format!("{{ id: m, title: M, layout: matrix{t} }}"), &[]);
        let m = s.matrix.unwrap();
        ids(&m.targets)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(targets(""), vec!["hub"], "in_degree 3 without targets");
    assert_eq!(targets(", targets: { parts: [t2] }"), vec!["t2"]);
    assert_eq!(
        targets(", targets: { in_degree: 3, parts: [t2] }"),
        vec!["hub", "t2"],
        "hub's block comes first in the document"
    );
    assert_eq!(
        targets(", targets: { parts: [no_such_part] }"),
        Vec::<String>::new(),
        "a name no part has is no target"
    );
}

#[test]
fn matrix_selection_comes_first() {
    let (s, _) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 }, carries: ['op.*'] }",
        &[],
    );
    let m = s.matrix.unwrap();
    assert_eq!(ids(&m.targets), vec!["t1", "t2", "hub"]);
    assert_eq!(
        cell(&m, "c3", "t1").names,
        vec!["op.read"],
        "c3 calls hub by ping only, which carries leaves out"
    );
    assert!(!m.cells.iter().any(|c| c.names.iter().any(|n| n == "ping")));
    assert_eq!(
        listed(&m),
        vec!["c1->ghost:op.read"],
        "a link carries leaves out is neither in a cell nor listed"
    );
    let (s, _) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 }, where: { zone: [east] } }",
        &[],
    );
    let m = s.matrix.unwrap();
    assert!(
        m.targets.is_empty(),
        "where selects c1 and c2 only: no part has two incoming links shown"
    );
    assert_eq!(ids(&m.parts), vec!["c1", "c2"]);
    assert_eq!(listed(&m), vec!["c1->ghost:op.read"]);
}

#[test]
fn matrix_collapsed_region_is_a_column_with_its_rolled_up_names_and_count() {
    let (s, views) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 }, collapse: all }",
        &[],
    );
    let m = s.matrix.as_ref().unwrap();
    assert_eq!(
        ids(&m.targets),
        vec!["hold", "hub"],
        "the region's box has three rolled-up links in"
    );
    let head = &m.targets[0];
    let collapsed = head.collapsed.as_ref().expect("the region's box");
    assert_eq!((collapsed.parts, collapsed.view.as_str()), (2, "m/hold"));
    let rolled = cell(m, "c1", "hold");
    assert_eq!(rolled.names, vec!["op.read ×2"]);
    assert_eq!(rolled.count, Some(2));
    assert_eq!(rolled.links, vec!["c1->t1:op.read", "c1->t2:op.read"]);
    assert_eq!(cell(m, "c2", "hold").count, Some(1));
    assert_eq!(cell(m, "c1", "hub").count, None, "a cell without a roll-up");
    assert_eq!(ids(&m.parts), vec!["loner"]);
    let text = serde_json::to_string(&s).unwrap();
    assert!(text.contains("\"count\":2"));
    let region = view_of(&views, "m/hold");
    assert_eq!(
        region.layout,
        Layout::Matrix,
        "the region's view is a matrix"
    );
}

#[test]
fn matrix_group_box_is_a_row_with_its_rolled_up_names() {
    let (s, views) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 }, collapse: { groups: [{ block: lima, by: zone }] } }",
        &[finding("link:c1->hub:op.write")],
    );
    let m = s.matrix.as_ref().unwrap();
    assert_eq!(ids(&m.targets), vec!["t1", "hub"]);
    assert_eq!(ids(&m.callers), vec!["lima=east", "c3"]);
    let group = cell(m, "lima=east", "hub");
    assert_eq!(group.names, vec!["op.read ×2", "op.write"]);
    assert_eq!(group.count, Some(3));
    assert_eq!(group.findings, vec![1], "the finding of a rolled-up link");
    let head = &m.callers[0];
    assert_eq!(
        head.collapsed.as_ref().unwrap().members,
        vec!["c1", "c2"],
        "the group's head names its members"
    );
    assert_eq!(
        listed(m),
        vec![
            "lima=east->t2:op.read",
            "loner->lima=east:ping",
            "lima=east->ghost:op.read"
        ]
    );
    let t2 = m.links.iter().find(|l| l.to == "t2").unwrap();
    assert_eq!((t2.label.as_str(), t2.count), ("op.read ×2", Some(2)));
    assert_eq!(ids(&m.parts), vec!["hold", "t2", "loner"]);
    assert_eq!(view_of(&views, "m/lima=east").layout, Layout::Matrix);
}

#[test]
fn matrix_hubs_and_wrap_do_not_apply() {
    let (with, views) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 }, hubs: { in_degree: 2 }, wrap: 3 }",
        &[],
    );
    assert!(
        !views.iter().any(|v| v.id == "m/edges"),
        "no view of every link an edge: a matrix draws no badge"
    );
    let (plain, _) = scene(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 2 } }",
        &[],
    );
    assert_eq!(with, plain);
}
