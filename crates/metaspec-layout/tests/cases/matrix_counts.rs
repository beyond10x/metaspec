//! `cells: count` of the layout `matrix` (story:region-matrix-counts, D236): every cell carries
//! the number of links it stands for and a shade of 1 to 4, `ceil(4 * count / max)`; a
//! collapsed region or group with links inside it is a row and a column, and its diagonal cell
//! counts them; the matrix carries `total`, the cell counts plus the links listed below it. A
//! view without `cells` draws as before. On hand-written graphs of invented words.

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_core::tool::Finding;
use metaspec_layout::scene::{Cell, Matrix, Scene};
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::{Value, json};

fn class(views: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, views: [{views}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

/// `n` links from `from` to `to`, named `op.k01` to `op.k<n>`.
fn many(from: &str, to: &str, n: usize) -> Vec<Value> {
    (1..=n)
        .map(|k| json!({ "from": from, "to": to, "carries": format!("op.k{k:02}") }))
        .collect()
}

/// A region `hold` (block `kilo`) holding `t1` and `t2`, with three links inside it; `hub` with
/// 12, 3, 9 and 1 links in from `a`, `b`, `d` and `c`; two links from `a` into the region; one
/// link `a -> b`; and links to names no part has (`ghost`, `void`), two of them from inside the
/// region.
fn graph_of(class: &DocumentClass) -> Graph {
    let mut links: Vec<Value> = Vec::new();
    links.extend(many("a", "hub", 12));
    links.extend(many("b", "hub", 3));
    links.extend(many("d", "hub", 9));
    links.push(json!({ "from": "c", "to": "hub", "carries": "ping" }));
    links.push(json!({ "from": "t1", "to": "t2", "carries": "op.k01" }));
    links.push(json!({ "from": "t2", "to": "t1", "carries": "op.k02" }));
    links.push(json!({ "from": "hold", "to": "t1", "carries": "op.k03" }));
    links.push(json!({ "from": "a", "to": "t1", "carries": "op.k01" }));
    links.push(json!({ "from": "a", "to": "t2", "carries": "op.k01" }));
    links.push(json!({ "from": "a", "to": "b", "carries": "op.k01" }));
    links.push(json!({ "from": "c", "to": "ghost", "carries": "ping" }));
    links.push(json!({ "from": "t1", "to": "void", "carries": "ping" }));
    links.push(json!({ "from": "t2", "to": "void", "carries": "ping" }));
    let doc = json!({
        "n": "x",
        "parts": {
            "hold": { "block": "kilo" },
            "t1": { "block": "lima", "in": "hold" },
            "t2": { "block": "lima", "in": "hold" },
            "hub": { "block": "mike" },
            "a": { "block": "lima" },
            "b": { "block": "lima" },
            "c": { "block": "mike" },
            "d": { "block": "mike" },
        },
        "links": links,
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

/// The scene of the view `id` of a class whose only declared view is `view`, with `findings`;
/// the scene is checked against the scene schema.
fn scene_of(view: &str, id: &str, findings: &[Finding]) -> (Scene, Graph) {
    let c = class(view);
    let g = graph_of(&c);
    let views: Vec<ViewSpec> = views_of(&c, &g);
    let spec = views
        .iter()
        .find(|v| v.id == id)
        .unwrap_or_else(|| panic!("no view {id}"));
    let s = layout(&g, spec, &Style::default(), findings);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    (s, g)
}

fn cell<'a>(m: &'a Matrix, caller: &str, target: &str) -> &'a Cell {
    m.cells
        .iter()
        .find(|c| c.caller == caller && c.target == target)
        .unwrap_or_else(|| panic!("no cell {caller} {target}: {:?}", m.cells))
}

fn ids(heads: &[metaspec_layout::scene::Head]) -> Vec<&str> {
    heads.iter().map(|h| h.id.as_str()).collect()
}

/// The links the listed entries stand for: a rolled-up one its count, any other one.
fn listed_links(m: &Matrix) -> usize {
    m.links.iter().map(|l| l.count.unwrap_or(1)).sum()
}

const COUNTED: &str =
    "{ id: m, title: M, layout: matrix, collapse: all, targets: { in_degree: 1 }, cells: count }";

#[test]
fn matrix_counts_every_cell_carries_its_count() {
    let (s, _) = scene_of(COUNTED, "m", &[]);
    let m = s.matrix.as_ref().expect("a matrix");
    assert!(!m.cells.is_empty());
    for c in &m.cells {
        assert_eq!(
            c.count,
            Some(c.links.len()),
            "{} -> {}: every cell counts the links it stands for",
            c.caller,
            c.target
        );
    }
    assert_eq!(cell(m, "a", "hub").count, Some(12));
    assert_eq!(cell(m, "b", "hub").count, Some(3));
    assert_eq!(
        cell(m, "c", "hub").count,
        Some(1),
        "a cell of one plain link"
    );
    assert_eq!(cell(m, "a", "hold").count, Some(2), "a rolled-up cell");
    assert_eq!(cell(m, "a", "b").count, Some(1));
}

#[test]
fn matrix_counts_region_diagonal_counts_its_links_inside() {
    let (s, _) = scene_of(COUNTED, "m", &[finding("link:t1->t2:op.k01")]);
    let m = s.matrix.as_ref().unwrap();
    assert!(ids(&m.targets).contains(&"hold"), "the region is a column");
    assert!(ids(&m.callers).contains(&"hold"), "the region is a row");
    let diagonal = cell(m, "hold", "hold");
    assert_eq!(diagonal.count, Some(3), "the three links inside the region");
    assert_eq!(
        diagonal.links,
        vec!["t1->t2:op.k01", "t2->t1:op.k02", "hold->t1:op.k03"]
    );
    assert_eq!(diagonal.names, vec!["op.k01", "op.k02", "op.k03"]);
    assert_eq!(
        diagonal.findings,
        vec![1],
        "a finding on a link inside the region is marked in the diagonal cell"
    );
    assert!(s.marked().contains(&1));
}

#[test]
fn matrix_counts_shade_is_four_steps_of_the_largest_cell() {
    let (s, _) = scene_of(COUNTED, "m", &[]);
    let m = s.matrix.as_ref().unwrap();
    let max = m.cells.iter().filter_map(|c| c.count).max().unwrap();
    assert_eq!(max, 12);
    let shade = |caller: &str| cell(m, caller, "hub").shade;
    assert_eq!(shade("c"), Some(1), "1 of 12");
    assert_eq!(shade("b"), Some(1), "3 of 12");
    assert_eq!(shade("d"), Some(3), "9 of 12");
    assert_eq!(shade("a"), Some(4), "12 of 12");
    for c in &m.cells {
        let n = c.count.unwrap();
        assert_eq!(c.shade, Some((4 * n).div_ceil(max)), "{c:?}");
    }
}

#[test]
fn matrix_counts_total_holds_the_listed_links_with_a_ghost_end() {
    let (s, g) = scene_of(COUNTED, "m", &[]);
    let m = s.matrix.as_ref().unwrap();
    let in_cells: usize = m.cells.iter().filter_map(|c| c.count).sum();
    assert_eq!(
        listed_links(m),
        3,
        "c -> ghost, and t1 and t2 -> void rolled up"
    );
    assert_eq!(m.total, Some(in_cells + listed_links(m)));
    assert_eq!(
        m.total,
        Some(g.links.len()),
        "every link of the document, the ones inside the region too"
    );
    assert_eq!(m.total, Some(34));
}

#[test]
fn matrix_counts_group_diagonal_and_the_region_view() {
    let (s, g) = scene_of(
        "{ id: m, title: M, layout: matrix, targets: { in_degree: 1 }, cells: count, collapse: { blocks: [kilo], groups: [{ block: lima }] } }",
        "m",
        &[],
    );
    let m = s.matrix.as_ref().unwrap();
    let diagonal = cell(m, "lima", "lima");
    assert_eq!(
        diagonal.links,
        vec!["a->b:op.k01"],
        "the link inside the group"
    );
    assert_eq!(diagonal.count, Some(1));
    assert_eq!(cell(m, "hold", "hold").count, Some(3));
    assert_eq!(m.total, Some(g.links.len()));

    let (s, _) = scene_of(COUNTED, "m/hold", &[]);
    let m = s.matrix.as_ref().expect("the region's view is a matrix");
    assert!(!m.cells.is_empty());
    assert!(m.cells.iter().all(|c| c.count == Some(c.links.len())));
    assert!(m.cells.iter().all(|c| c.shade.is_some()));
    let in_cells: usize = m.cells.iter().filter_map(|c| c.count).sum();
    assert_eq!(m.total, Some(in_cells + listed_links(m)));
    assert_eq!(m.total, Some(5), "three links inside, two to void");
}

#[test]
fn matrix_counts_without_cells_draws_as_before() {
    let plain = "{ id: m, title: M, layout: matrix, collapse: all, targets: { in_degree: 1 } }";
    let (s, _) = scene_of(plain, "m", &[]);
    let m = s.matrix.as_ref().unwrap();
    assert!(
        !m.cells.iter().any(|c| c.caller == c.target),
        "no diagonal cell for the links inside a region"
    );
    assert!(!ids(&m.callers).contains(&"hold"));
    assert_eq!(m.total, None);
    assert!(m.cells.iter().all(|c| c.shade.is_none()));
    assert_eq!(
        cell(m, "a", "hold").count,
        Some(2),
        "a rolled-up cell keeps its count"
    );
    assert_eq!(cell(m, "a", "hub").count, None, "a plain cell has none");
    let text = serde_json::to_string(&s).unwrap();
    assert!(!text.contains("\"shade\"") && !text.contains("\"total\""));

    let (counted, _) = scene_of(COUNTED, "m", &[]);
    let mut stripped = counted.matrix.clone().unwrap();
    stripped.cells.retain(|c| c.caller != c.target);
    for c in &mut stripped.cells {
        c.shade = None;
        if !c.names.iter().any(|n| n.contains('×')) {
            c.count = None;
        }
    }
    stripped.total = None;
    stripped.callers.retain(|h| h.id != "hold");
    assert_eq!(
        &stripped, m,
        "cells only adds the counts, the shades, the total and the diagonal"
    );
}
