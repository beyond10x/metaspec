//! A drawn finding with an outcome (`story:finding-outcome`, D639): its mark on the graph and on
//! a matrix carries the outcome, and the mark's title reads it in place of "(not gated)", as the
//! gate cell of the list does (D615). A mark without an outcome writes no key and reads as
//! before. On hand-written graphs of invented words.

use super::common::schema_errors;
use metaspec_core::graph;
use metaspec_core::manifest;
use metaspec_core::tool::{Finding, Outcome};
use metaspec_layout::scene::Scene;
use metaspec_layout::{Style, layout, svg, views_of};
use serde_json::json;

fn finding(subject: &str, gate: bool, outcome: Option<Outcome>) -> Finding {
    Finding {
        rule: String::from("zz_rule"),
        gate,
        subject: subject.to_string(),
        message: String::from("m"),
        not_run: false,
        outcome,
        fields: Default::default(),
    }
}

fn scene(layout_name: &str, findings: &[Finding]) -> Scene {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: {layout_name} }}] }}\n"
    );
    let class = manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents[0]
        .clone();
    let doc = json!({
        "n": "x",
        "parts": { "zz_a": { "block": "zz_k" }, "zz_b": { "block": "zz_l" }, "zz_c": { "block": "zz_l" } },
        "links": [
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op" },
            { "from": "zz_c", "to": "zz_b", "carries": "zz_op" },
        ],
    });
    let g = graph::read(&class, "d/x.yaml", &doc);
    let views = views_of(&class, &g);
    let view = views.iter().find(|v| v.id == "v").expect("the view");
    let s = layout(&g, view, &Style::default(), findings);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    s
}

fn findings() -> Vec<Finding> {
    vec![
        finding("part:zz_a", true, None),
        finding("part:zz_b", false, None),
        finding("part:zz_c", false, Some(Outcome::Unknown)),
        finding("part:zz_a", false, Some(Outcome::Excepted)),
    ]
}

#[test]
fn finding_outcome_a_graph_mark_carries_the_outcome_and_its_title_reads_it() {
    let s = scene("rows", &findings());
    let got: Vec<(usize, Option<Outcome>)> =
        s.marks.iter().map(|m| (m.finding, m.outcome)).collect();
    assert_eq!(
        got,
        vec![
            (1, None),
            (2, None),
            (3, Some(Outcome::Unknown)),
            (4, Some(Outcome::Excepted))
        ]
    );
    let value = serde_json::to_value(&s).unwrap();
    for m in value["marks"].as_array().unwrap() {
        let n = m["finding"].as_u64().unwrap();
        assert_eq!(m.get("outcome").is_some(), n >= 3, "{m}");
    }
    let drawn = svg::svg(&s, "v");
    for (n, tail) in [
        (1, "</title>"),
        (2, " (not gated)</title>"),
        (3, " (unknown)</title>"),
        (4, " (excepted)</title>"),
    ] {
        let title = drawn
            .split("<title>")
            .find(|t| t.starts_with(&format!("finding {n}: ")))
            .unwrap_or_else(|| panic!("no title of finding {n}: {drawn}"));
        let title = &title[..title.find("</title>").unwrap() + "</title>".len()];
        assert!(
            title.ends_with(&format!(
                "on part:{}{tail}",
                ["zz_a", "zz_b", "zz_c", "zz_a"][n - 1]
            )),
            "{title}"
        );
    }
}

#[test]
fn finding_outcome_a_matrix_mark_carries_the_outcome() {
    let s = scene("matrix", &findings());
    let matrix = s.matrix.as_ref().expect("a matrix");
    let got: Vec<(usize, Option<Outcome>)> = matrix
        .marks
        .iter()
        .map(|m| (m.finding, m.outcome))
        .collect();
    assert_eq!(
        got,
        vec![
            (1, None),
            (2, None),
            (3, Some(Outcome::Unknown)),
            (4, Some(Outcome::Excepted))
        ]
    );
    let value = serde_json::to_value(&s).unwrap();
    for m in value["matrix"]["marks"].as_array().unwrap() {
        let n = m["finding"].as_u64().unwrap();
        assert_eq!(m.get("outcome").is_some(), n >= 3, "{m}");
    }
}
