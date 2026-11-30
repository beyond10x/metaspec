//! Wrap by width, attacked (story:view-wrap-width, D265): with `wrap_width: <px>` a scene whose
//! boxes each fit the bound is no wider than the bound. On hand-written graphs of invented words
//! (blocks `quill`, `inkwell`; links named by a long `carries`; sequences `errands`).

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_layout::scene::Scene;
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::{Value, json};

fn class(view: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, sequences: {{ at: errands, name: tag, start: clerk, steps: route }}, views: [{view}] }}\n"
    );
    manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0)
}

/// `n` short parts `q0..` of block `quill` in a chain from the clerk `c0`, each link carrying
/// `carries`, and an errand through all of them.
fn document(n: usize, carries: &str) -> Value {
    let mut parts = serde_json::Map::new();
    parts.insert(String::from("c0"), json!({"block": "inkwell"}));
    let mut links = Vec::new();
    let mut route = Vec::new();
    let mut prev = String::from("c0");
    for k in 0..n {
        let id = format!("q{k}");
        parts.insert(id.clone(), json!({"block": "quill"}));
        links.push(json!({"from": prev, "to": id, "carries": carries}));
        route.push(format!("{prev}->{id}"));
        prev = id;
    }
    json!({
        "n": "desk",
        "parts": parts,
        "links": links,
        "errands": [{"tag": "e1", "clerk": "c0", "route": route}],
    })
}

fn draw(view: &str, doc: &Value, wrap_width: Option<u32>) -> Scene {
    let c = class(view);
    let g: Graph = graph::read(&c, "d/x.yaml", doc);
    let views = views_of(&c, &g);
    let v = views.iter().find(|v| v.id == "v").expect("the view v");
    let v = ViewSpec {
        wrap_width,
        order: Vec::new(),
        ..v.clone()
    };
    layout(&g, &v, &Style::default(), &[])
}

/// The widest box of the scene plus the 2 x 20 px margins of a row: no box needs more.
fn widest_lone(s: &Scene) -> f64 {
    s.boxes
        .iter()
        .filter(|b| b.parent.is_none())
        .map(|b| b.w + 40.0)
        .fold(0.0, f64::max)
}

/// Layout `rows`: the boxes are short, every box fits the bound with room to spare, and the
/// links between boxes of one band carry a long name. The cut counts the boxes and their gaps,
/// not the row of labels above them, so the scene stays wider than the bound.
#[test]
fn wrap_width_rows_a_row_of_long_labels_stays_within_the_bound() {
    let carries = "blot_that_runs_along_the_whole_long_desk_drawer";
    let doc = document(14, carries);
    let view = "{ id: v, title: Desk, layout: rows, blocks: [quill] }";
    let plain = draw(view, &doc, None);
    let bound: u32 = 700;
    assert!(
        widest_lone(&plain) < f64::from(bound) / 2.0,
        "every box fits the bound twice: {}",
        widest_lone(&plain)
    );
    assert!(plain.width > f64::from(bound), "{} px without", plain.width);
    let s = draw(view, &doc, Some(bound));
    assert!(s.rows.len() > 1, "the band is cut: {:?}", s.rows);
    let widest_label = s
        .edges
        .iter()
        .map(|e| e.label_at.x + e.label_at.w)
        .fold(0.0, f64::max);
    assert!(
        s.width <= f64::from(bound),
        "rows with wrap_width: {bound}: the scene is {} px wide (labels reach {widest_label} px), \
         no box is wider than {} px",
        s.width,
        widest_lone(&s)
    );
}

/// Layout `lanes`, a bound every box fits alone: the title of a cut lane, `(k/m)` added, is wider
/// than the bound, and the scene with it.
#[test]
fn wrap_width_lanes_title_of_a_cut_lane_stays_within_the_bound() {
    let doc = document(6, "blot");
    let view = "{ id: v, title: Desk, layout: lanes }";
    let plain = draw(view, &doc, None);
    let bound = widest_lone(&plain).ceil() as u32 + 20;
    let s = draw(view, &doc, Some(bound));
    assert!(s.rows.len() > 1, "the lane is cut: {:?}", s.rows);
    // D296: a title wider than the bound is D290's exception; the scene is no wider than the
    // bound, the widest box with its margins and the widest band title with its `(k/m)`.
    let allowed = f64::from(bound)
        .max(widest_lone(&s))
        .max(widest_title(&s))
        .ceil();
    assert!(
        s.width <= allowed,
        "lanes with wrap_width: {bound}: the scene is {} px wide, at most {allowed}; titles {:?}",
        s.width,
        s.rows.iter().map(|r| &r.title).collect::<Vec<_>>()
    );
}

/// The widest band title of the scene with its margins (bold 11 px, 2 x 16 + 8 px).
fn widest_title(s: &Scene) -> f64 {
    s.rows
        .iter()
        .map(|r| metaspec_layout::text::width(&r.title, 11.0, true) + 40.0)
        .fold(0.0, f64::max)
}

/// Layout `lanes`, a bound every box and every band title fits (D296): the cut lane stays
/// within it.
#[test]
fn wrap_width_lanes_cut_lane_with_titles_that_fit_stays_within_the_bound() {
    let doc = document(6, "blot");
    let view = "{ id: v, title: Desk, layout: lanes }";
    let plain = draw(view, &doc, None);
    let bound: u32 = 260;
    assert!(
        widest_lone(&plain) < f64::from(bound),
        "{}",
        widest_lone(&plain)
    );
    assert!(plain.width > f64::from(bound), "{} px without", plain.width);
    let s = draw(view, &doc, Some(bound));
    assert!(s.rows.len() > 1, "the lane is cut: {:?}", s.rows);
    assert!(
        widest_title(&s) <= f64::from(bound),
        "every title fits: {}",
        widest_title(&s)
    );
    assert!(
        s.width <= f64::from(bound),
        "lanes with wrap_width: {bound}: the scene is {} px wide; titles {:?}",
        s.width,
        s.rows.iter().map(|r| &r.title).collect::<Vec<_>>()
    );
}
