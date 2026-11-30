//! Adversarial cases of band wrap: what the wrap cases do not say. On hand-written graphs of
//! invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, Layout, RowsBy};
use metaspec_layout::{Style, ViewSpec, layout};
use serde_json::json;

fn graph_of(parts: serde_json::Value, links: serde_json::Value) -> Graph {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: { in: in, per: per } }\n";
    let m = manifest::parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    graph::read(&m.documents[0], "d/x.yaml", &doc)
}

fn view(wrap: Option<usize>) -> ViewSpec {
    ViewSpec {
        id: String::from("v"),
        title: String::from("V"),
        layout: Layout::Rows,
        rows: RowsBy::Layer,
        blocks: Vec::new(),
        carries: Vec::new(),
        r#where: Default::default(),
        hubs: None,
        collapse: None,
        region: None,
        group: None,
        apart: None,
        of: None,
        wrap,
        wrap_width: None,
        order: Vec::new(),
        route: metaspec_core::manifest::Route::Layered,
        targets: None,
        cells: None,
        implicit: false,
        bind: None,
        cards: None,
    }
}

/// `ViewSpec::wrap` is public and the schema's minimum does not reach a `ViewSpec` built in
/// Rust: `Some(0)` draws as no wrap (the story's claim), not a division by zero. No other case
/// builds `Some(0)`, so dropping the guard `filter(|&n| n > 0)` in `rows.rs` left the suite green.
#[test]
fn wrap_adversary_zero_draws_as_no_wrap() {
    let g = graph_of(
        json!({
            "a": { "block": "kilo" },
            "b": { "block": "kilo" },
            "c": { "block": "kilo" },
        }),
        json!([{ "from": "a", "to": "c", "carries": "x" }]),
    );
    let style = Style::default();
    let zero = layout(&g, &view(Some(0)), &style, &[]);
    assert_eq!(zero, layout(&g, &view(None), &style, &[]));
    assert_eq!(zero.rows.len(), 1, "{:?}", zero.rows);
}
