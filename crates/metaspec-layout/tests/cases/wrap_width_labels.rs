//! Wrap by width counts the rows of labels and the gaps of a `rows` view
//! (story:rows-wrap-width-labels, D560 to D569): with `wrap_width: <px>` a row of labels the cut
//! cannot narrow stacks its pills on lines within the bound, each pill off the gaps that cross
//! the row, and a band whose row of boxes passes the bound with its gaps is cut once more with
//! the gaps counted. A scene within the bound is the one without the key. On hand-written graphs
//! of invented words (blocks `zz_tower`, `zz_deck`, `zz_keel` in the layers 3 `zz_top`, 2
//! `zz_mid` and 1 `zz_low`).

use super::common::schema_errors;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest;
use metaspec_layout::scene::{Edge, Rect, Scene};
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const CLASS: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{ id: v, title: V, layout: rows }] }\n";

/// The margin of a scene and the step from one line of stacked pills to the next (D561).
const MARGIN: f64 = 16.0;
const PITCH: f64 = 22.0;

fn style() -> Style {
    let layer = |number: u32, name: &str| BlockStyle {
        colour: String::from("slate"),
        icon: None,
        group: metaspec_layout::layer_title(number, name),
        layer: Some((number, name.to_string())),
        family: None,
        family_rank: Some(number),
    };
    Style {
        blocks: BTreeMap::from([
            (String::from("zz_tower"), layer(3, "zz_top")),
            (String::from("zz_deck"), layer(2, "zz_mid")),
            (String::from("zz_keel"), layer(1, "zz_low")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

/// The scene of the view `v` on `parts` and `links` with `wrap_width`, checked against the scene
/// schema.
fn draw(parts: &Value, links: &Value, wrap_width: Option<u32>) -> Scene {
    let class = manifest::parse(CLASS)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0);
    let doc = json!({ "n": "x", "parts": parts, "links": links });
    let g: Graph = graph::read(&class, "d/x.yaml", &doc);
    let v = ViewSpec {
        wrap_width,
        ..ViewSpec::from(&class.views[0])
    };
    let s = layout(&g, &v, &style(), &[]);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    s
}

/// A long link name, the `k`-th.
fn ribbon(k: usize) -> String {
    format!("zz_ribbon_that_runs_along_the_whole_long_deck_{k}")
}

/// `n` links from `from` to `to`, each of its own long name.
fn ribbons(from: &str, to: &str, n: usize, first: usize) -> Vec<Value> {
    (first..first + n)
        .map(|k| json!({ "from": from, "to": to, "carries": ribbon(k) }))
        .collect()
}

/// The labels of the edges whose pill lies between the top `from` and `to`.
fn pills_between(s: &Scene, from: f64, to: f64) -> Vec<Rect> {
    s.edges
        .iter()
        .map(|e| e.label_at)
        .filter(|r| r.y >= from && r.y + r.h <= to)
        .collect()
}

/// The distinct tops of `pills`: its lines.
fn lines(pills: &[Rect]) -> Vec<f64> {
    let mut ys: Vec<f64> = pills.iter().map(|r| r.y).collect();
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    ys
}

/// Each pill within `bound` with the scene's margin, and no two pills overlapping.
fn assert_stacked(pills: &[Rect], bound: f64) {
    for (i, a) in pills.iter().enumerate() {
        assert!(
            a.x >= MARGIN && a.x + a.w + MARGIN <= bound,
            "pill {a:?} passes the bound {bound}"
        );
        for b in &pills[i + 1..] {
            let apart =
                a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(apart, "pills {a:?} and {b:?} overlap");
        }
    }
}

/// The boxes of a scene by id, with their widths and heights.
fn sizes(s: &Scene) -> Vec<(String, f64, f64)> {
    let mut out: Vec<(String, f64, f64)> =
        s.boxes.iter().map(|b| (b.id.clone(), b.w, b.h)).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// A band of one box above a band of one box, `n` links between them: one row of `n` labels the
/// cut cannot narrow (a band of one box is not cut).
fn one_box_bands(n: usize) -> (Value, Value) {
    (
        json!({ "zz_a": { "block": "zz_tower" }, "zz_b": { "block": "zz_keel" } }),
        Value::Array(ribbons("zz_a", "zz_b", n, 0)),
    )
}

#[test]
fn wrap_width_stacks_a_row_of_labels_above_a_band_of_one_box() {
    let (parts, links) = one_box_bands(12);
    let plain = draw(&parts, &links, None);
    let bound: u32 = 700;
    assert!(plain.width > f64::from(bound), "{} px without", plain.width);
    let s = draw(&parts, &links, Some(bound));
    assert!(
        s.width <= f64::from(bound),
        "the scene is {} px wide, over {bound}",
        s.width
    );
    let (upper, lower) = (&s.rows[0], &s.rows[1]);
    let pills = pills_between(&s, upper.y + upper.h, lower.y);
    assert_eq!(pills.len(), 12, "every label lies in the one row of labels");
    assert_stacked(&pills, f64::from(bound));
    let n = lines(&pills).len();
    assert!(n > 1, "the labels are stacked: {pills:?}");
    for (k, y) in lines(&pills).iter().enumerate() {
        assert_eq!(*y, lines(&pills)[0] + PITCH * k as f64, "line {k}");
    }
    assert_eq!(
        s.height,
        plain.height + PITCH * (n - 1) as f64,
        "the height grows by the stacked lines alone"
    );
    assert_eq!(
        sizes(&s),
        sizes(&plain),
        "the boxes are those without the key"
    );
    assert_eq!(s.rows.len(), plain.rows.len(), "no band is cut");
}

#[test]
fn wrap_width_keeps_the_stacked_pills_off_a_gap_that_crosses_their_row() {
    // `zz_a` over `zz_m` over `zz_b`: the short labels of the links `zz_m -> zz_b` fill the row
    // of labels above `zz_b`, and the link `zz_a -> zz_b` crosses that row in a gap (its label
    // lies in the row above `zz_m`).
    let parts = json!({
        "zz_a": { "block": "zz_tower" },
        "zz_m": { "block": "zz_deck" },
        "zz_b": { "block": "zz_keel" },
    });
    let mut links: Vec<Value> = (0..24)
        .map(|k| json!({ "from": "zz_m", "to": "zz_b", "carries": format!("zz_rib_{k}") }))
        .collect();
    links.insert(
        12,
        json!({ "from": "zz_a", "to": "zz_b", "carries": "zz_long_way" }),
    );
    let links = Value::Array(links);
    let plain = draw(&parts, &links, None);
    let bound: u32 = 640;
    assert!(plain.width > f64::from(bound), "{} px without", plain.width);
    let s = draw(&parts, &links, Some(bound));
    assert!(s.width <= f64::from(bound), "{} px", s.width);
    let (mid, low) = (&s.rows[1], &s.rows[2]);
    let (top, bottom) = (mid.y + mid.h, low.y);
    let pills = pills_between(&s, top, bottom);
    assert_eq!(pills.len(), 24, "{pills:?}");
    assert!(lines(&pills).len() > 1, "the labels are stacked: {pills:?}");
    assert_stacked(&pills, f64::from(bound));
    let long: &Edge = s
        .edges
        .iter()
        .find(|e| e.carries.as_deref() == Some("zz_long_way"))
        .expect("the long link");
    // Its gap: two points of one x that span every line of pills.
    let (first, last) = (
        pills.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
        pills.iter().map(|p| p.y + p.h).fold(0.0, f64::max),
    );
    let gap = long
        .points
        .windows(2)
        .find(|p| {
            p[0][0] == p[1][0] && p[0][1].min(p[1][1]) <= first && p[0][1].max(p[1][1]) >= last
        })
        .map(|p| p[0][0])
        .unwrap_or_else(|| panic!("no gap through the row of labels: {:?}", long.points));
    for p in &pills {
        assert!(
            p.x + p.w <= gap - 4.0 || p.x >= gap + 4.0,
            "pill {p:?} lies on the gap at x {gap}"
        );
    }
    assert_eq!(sizes(&s), sizes(&plain));
}

#[test]
fn wrap_width_exactly_met_by_a_row_of_labels_draws_it_as_without() {
    let (parts, links) = one_box_bands(3);
    let plain = draw(&parts, &links, None);
    let met = plain.width as u32;
    assert_eq!(f64::from(met), plain.width, "a scene is whole pixels wide");
    assert_eq!(
        draw(&parts, &links, Some(met)),
        plain,
        "the bound exactly met"
    );
    let s = draw(&parts, &links, Some(met - 1));
    assert!(s.width < plain.width, "one px less: {} px", s.width);
    let (upper, lower) = (&s.rows[0], &s.rows[1]);
    let pills = pills_between(&s, upper.y + upper.h, lower.y);
    assert_stacked(&pills, f64::from(met - 1));
    assert_eq!(lines(&pills).len(), 2, "{pills:?}");
    assert_eq!(s.height, plain.height + PITCH);
}

#[test]
fn wrap_width_cuts_a_band_again_when_its_gaps_pass_the_bound() {
    // Four boxes in the middle band fit the bound by their widths alone; the twelve links from
    // the box above to the box below cross their row, each in a gap, and make it wider.
    let mut parts = json!({ "zz_a": { "block": "zz_tower" }, "zz_b": { "block": "zz_keel" } });
    for k in 0..4 {
        parts[format!("zz_m{k}")] = json!({ "block": "zz_deck" });
    }
    let links = Value::Array(ribbons("zz_a", "zz_b", 12, 0));
    let plain = draw(&parts, &links, None);
    let middle = plain
        .rows
        .iter()
        .find(|r| r.title.contains("zz_mid"))
        .expect("the middle band");
    let row: Vec<_> = plain
        .boxes
        .iter()
        .filter(|b| b.y >= middle.y && b.y < middle.y + middle.h)
        .collect();
    assert_eq!(row.len(), 4);
    let boxes = 2.0 * MARGIN + row.iter().map(|b| b.w).sum::<f64>() + 32.0 * 3.0;
    let bound = boxes.ceil() as u32 + 4;
    let with_gaps = 2.0 * MARGIN + 12.0 * 8.0 + 11.0 * 10.0 + 2.0 * 18.0 + boxes - 2.0 * MARGIN;
    assert!(
        with_gaps > f64::from(bound),
        "the gaps pass the bound: {with_gaps} px against {bound}"
    );
    let s = draw(&parts, &links, Some(bound));
    assert!(
        s.width <= f64::from(bound),
        "the scene is {} px wide, over {bound}; rows {:?}",
        s.width,
        s.rows.iter().map(|r| &r.title).collect::<Vec<_>>()
    );
    let cut: Vec<&String> = s
        .rows
        .iter()
        .map(|r| &r.title)
        .filter(|t| t.contains("zz_mid"))
        .collect();
    assert!(cut.len() > 1, "the middle band is cut again: {cut:?}");
    assert_eq!(sizes(&s), sizes(&plain), "no box lost");
    assert_eq!(s.edges.len(), plain.edges.len());
    // Deterministic: the same input draws the same scene.
    assert_eq!(draw(&parts, &links, Some(bound)), s);
}

#[test]
fn wrap_width_counts_two_gaps_at_the_ends_of_a_row_at_eight_px_more_each() {
    // D563: the most room of two gaps is 8 px more each, one beside a box at each end (18 + 8
    // px, not 10 + 8). `zz_m` above pulls `zz_p`, `zz_q`, `zz_r` together; `zz_t1 -> zz_k1` and
    // `zz_t2 -> zz_k2` cross their row in a gap left of `zz_p` and one right of `zz_r`.
    let parts = json!({
        "zz_t1": { "block": "zz_tower" },
        "zz_m": { "block": "zz_tower" },
        "zz_t2": { "block": "zz_tower" },
        "zz_p": { "block": "zz_deck" },
        "zz_q": { "block": "zz_deck" },
        "zz_r": { "block": "zz_deck" },
        "zz_k1": { "block": "zz_keel" },
        "zz_k2": { "block": "zz_keel" },
    });
    let links = json!([
        { "from": "zz_t1", "to": "zz_k1", "carries": "zz_g1" },
        { "from": "zz_m", "to": "zz_p", "carries": "zz_x1" },
        { "from": "zz_m", "to": "zz_q", "carries": "zz_x2" },
        { "from": "zz_m", "to": "zz_r", "carries": "zz_x3" },
        { "from": "zz_t2", "to": "zz_k2", "carries": "zz_g2" },
    ]);
    let plain = draw(&parts, &links, None);
    let middle = plain
        .rows
        .iter()
        .find(|r| r.title.contains("zz_mid"))
        .expect("the middle band");
    let row: Vec<_> = plain
        .boxes
        .iter()
        .filter(|b| b.y >= middle.y && b.y < middle.y + middle.h)
        .collect();
    assert_eq!(row.len(), 3);
    let (first, last) = (
        row.iter().map(|b| b.x).fold(f64::INFINITY, f64::min),
        row.iter().map(|b| b.x + b.w).fold(0.0, f64::max),
    );
    let gaps: Vec<f64> = plain
        .edges
        .iter()
        .flat_map(|e| e.points.windows(2))
        .filter(|p| {
            p[0][0] == p[1][0]
                && p[0][1].min(p[1][1]) >= middle.y
                && p[0][1].max(p[1][1]) <= middle.y + middle.h
        })
        .map(|p| p[0][0])
        .collect();
    assert_eq!(gaps.len(), 2, "two gaps cross the row: {gaps:?}");
    assert!(
        gaps.iter().any(|&g| g + 4.0 + 18.0 <= first)
            && gaps.iter().any(|&g| g - 4.0 - 18.0 >= last),
        "a gap at each end of the row ({first} to {last}): {gaps:?}"
    );
    let boxes = 2.0 * MARGIN + row.iter().map(|b| b.w).sum::<f64>() + 32.0 * 2.0;
    // The row with its gaps at the ends: 2 x (18 + 8) px more than its boxes. The bound is 4 px
    // less; a count of 8 px more for one gap or none (2 x 18 - 8 or 2 x 18) keeps the three
    // boxes in one row, which then passes it.
    let bound = boxes.ceil() as u32 + 2 * 26 - 4;
    assert!(boxes + 2.0 * 18.0 + 8.0 <= f64::from(bound));
    let s = draw(&parts, &links, Some(bound));
    let cut: Vec<&String> = s
        .rows
        .iter()
        .map(|r| &r.title)
        .filter(|t| t.contains("zz_mid"))
        .collect();
    assert_eq!(cut.len(), 2, "the middle band is cut again: {cut:?}");
    assert!(
        s.width <= f64::from(bound),
        "the scene is {} px wide, over {bound}; rows {cut:?}",
        s.width
    );
    assert_eq!(sizes(&s), sizes(&plain), "no box lost");
}
