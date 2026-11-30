//! Wrap by width with the rows of labels and the gaps counted, attacked
//! (story:rows-wrap-width-labels, D560 to D569). On hand-written graphs of invented words (blocks
//! `zz_spire`, `zz_floor`, `zz_cellar` in the layers 3 `zz_up`, 2 `zz_mid` and 1 `zz_down`).

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest;
use metaspec_layout::scene::{Rect, Scene};
use metaspec_layout::{BlockStyle, Style, ViewSpec, layout};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const CLASS: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{ id: v, title: V, layout: rows }] }\n";

const MARGIN: f64 = 16.0;
const PITCH: f64 = 22.0;
/// Rounding of a scene's numbers (0.1 px).
const EPS: f64 = 0.05;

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
            (String::from("zz_spire"), layer(3, "zz_up")),
            (String::from("zz_floor"), layer(2, "zz_mid")),
            (String::from("zz_cellar"), layer(1, "zz_down")),
        ]),
        vocabulary: BTreeMap::new(),
    }
}

fn draw(parts: &Value, links: &[Value], wrap_width: Option<u32>) -> Scene {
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
    layout(&g, &v, &style(), &[])
}

fn long(k: usize) -> String {
    format!("zz_streamer_that_runs_along_the_whole_long_floor_{k}")
}

fn links(from: &str, to: &str, names: &[String]) -> Vec<Value> {
    names
        .iter()
        .map(|c| json!({ "from": from, "to": to, "carries": c }))
        .collect()
}

fn pill(s: &Scene, carries: &str) -> Rect {
    s.edges
        .iter()
        .find(|e| e.carries.as_deref() == Some(carries))
        .unwrap_or_else(|| panic!("no edge {carries}"))
        .label_at
}

fn pills_between(s: &Scene, from: f64, to: f64) -> Vec<Rect> {
    s.edges
        .iter()
        .map(|e| e.label_at)
        .filter(|r| r.y >= from && r.y + r.h <= to)
        .collect()
}

fn box_w(s: &Scene, id: &str) -> f64 {
    s.boxes
        .iter()
        .find(|b| b.id == id)
        .unwrap_or_else(|| panic!("no box {id}"))
        .w
}

/// D560: on a line, each pill is 10 px after the pill before it.
#[test]
fn wrap_width_adversary_pills_on_a_line_keep_ten_px_apart() {
    let parts = json!({ "zz_a": { "block": "zz_spire" }, "zz_b": { "block": "zz_cellar" } });
    let names: Vec<String> = (0..12).map(long).collect();
    let ls = links("zz_a", "zz_b", &names);
    let s = draw(&parts, &ls, Some(700));
    let (upper, lower) = (&s.rows[0], &s.rows[1]);
    let mut pills = pills_between(&s, upper.y + upper.h, lower.y);
    assert_eq!(pills.len(), 12);
    pills.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let mut pairs = 0;
    for w in pills.windows(2) {
        if w[0].y == w[1].y {
            pairs += 1;
            let space = w[1].x - (w[0].x + w[0].w);
            assert!(
                space >= 10.0 - EPS,
                "pills {:?} and {:?} are {space} px apart on one line, under 10",
                w[0],
                w[1]
            );
        }
    }
    assert!(pairs > 0, "some line holds two pills: {pills:?}");
}

/// D562: a pill keeps 10 px clear of each gap (8 px wide) that crosses its row.
#[test]
fn wrap_width_adversary_pills_keep_ten_px_clear_of_a_gap() {
    let parts = json!({
        "zz_a": { "block": "zz_spire" },
        "zz_m": { "block": "zz_floor" },
        "zz_b": { "block": "zz_cellar" },
    });
    let mut ls: Vec<Value> = (0..24)
        .map(|k| json!({ "from": "zz_m", "to": "zz_b", "carries": format!("zz_rib_{k}") }))
        .collect();
    ls.insert(
        12,
        json!({ "from": "zz_a", "to": "zz_b", "carries": "zz_long_way" }),
    );
    let s = draw(&parts, &ls, Some(640));
    let (mid, low) = (&s.rows[1], &s.rows[2]);
    let pills = pills_between(&s, mid.y + mid.h, low.y);
    assert_eq!(pills.len(), 24);
    let (first, last) = (
        pills.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
        pills.iter().map(|p| p.y + p.h).fold(0.0, f64::max),
    );
    let way = s
        .edges
        .iter()
        .find(|e| e.carries.as_deref() == Some("zz_long_way"))
        .expect("the long link");
    let gap = way
        .points
        .windows(2)
        .find(|p| {
            p[0][0] == p[1][0] && p[0][1].min(p[1][1]) <= first && p[0][1].max(p[1][1]) >= last
        })
        .map(|p| p[0][0])
        .unwrap_or_else(|| panic!("no gap through the row: {:?}", way.points));
    for p in &pills {
        assert!(
            p.x + p.w <= gap - 4.0 - 10.0 + EPS || p.x >= gap + 4.0 + 10.0 - EPS,
            "pill {p:?} is within 10 px of the gap at x {gap} (8 px wide)"
        );
    }
}

/// D560: each pill goes on the first line where it fits, not the last one opened.
#[test]
fn wrap_width_adversary_a_short_pill_goes_back_to_the_first_line() {
    let parts = json!({ "zz_a": { "block": "zz_spire" }, "zz_b": { "block": "zz_cellar" } });
    let (a, b, c) = (long(0), long(1), String::from("zz_c"));
    let ls = links("zz_a", "zz_b", &[a.clone(), b.clone(), c.clone()]);
    let plain = draw(&parts, &ls, None);
    let (wa, wb, wc) = (pill(&plain, &a).w, pill(&plain, &b).w, pill(&plain, &c).w);
    assert_eq!(wa, wb);
    // Line 0 holds `a` and then `c` with 1 px to spare; `b` fits no line but a new one.
    let right = MARGIN + wa.ceil() + 10.0 + wc.ceil() + 1.0;
    let bound = (right + MARGIN) as u32;
    assert!(plain.width > f64::from(bound), "{} px without", plain.width);
    let s = draw(&parts, &ls, Some(bound));
    let (pa, pb, pc) = (pill(&s, &a), pill(&s, &b), pill(&s, &c));
    assert_eq!(pb.y, pa.y + PITCH, "b on the second line: {pa:?} {pb:?}");
    assert_eq!(
        pc.y, pa.y,
        "c fits the first line after a ({pa:?}), and is on {pc:?}"
    );
    assert_eq!(s.height, plain.height + PITCH, "two lines");
    assert!(s.width <= f64::from(bound), "{} px", s.width);
}

/// D563/D568: a cut of the second pass into rows of one box would move the second box into a
/// row that the links of the first box to the band below then cross, gaps the cut made itself;
/// that row with its gaps is wider than the band was on the first pass (its row of two boxes
/// with the gaps that crossed it, at the most room each can take). The band keeps the first
/// pass's cut, and the second pass does not widen the scene.
#[test]
fn wrap_width_adversary_the_second_pass_does_not_widen_the_scene() {
    let parts = json!({
        "zz_t": { "block": "zz_spire" },
        "zz_p": { "block": "zz_floor" },
        "zz_q": { "block": "zz_floor" },
        "zz_k": { "block": "zz_cellar" },
    });
    let through: Vec<String> = (0..3).map(|k| format!("zz_t{k}")).collect();
    let down: Vec<String> = (0..20).map(|k| format!("zz_p{k}")).collect();
    let mut ls = links("zz_t", "zz_k", &through);
    ls.extend(links("zz_p", "zz_k", &down));
    let plain = draw(&parts, &ls, None);
    let boxes = 2.0 * MARGIN + box_w(&plain, "zz_p") + box_w(&plain, "zz_q") + 32.0;
    let bound = boxes.ceil() as u32 + 4;
    // The first pass: zz_p and zz_q in one row (their boxes fit), the three links zz_t -> zz_k
    // crossing it, at most 8 + 10 px each and 2 x 8 px beside the boxes.
    let first_pass_at_most = boxes + 18.0 * 3.0 + 16.0;
    let s = draw(&parts, &ls, Some(bound));
    let titles: Vec<&String> = s.rows.iter().map(|r| &r.title).collect();
    assert!(
        s.width <= first_pass_at_most,
        "the scene is {} px wide with wrap_width {bound}; the first pass is at most \
         {first_pass_at_most} px; rows {titles:?}",
        s.width
    );
}

/// Five bands of one box each, `zz_r0` at the top to `zz_r4` at the bottom.
fn five_bands() -> Style {
    let layer = |number: u32, name: &str| BlockStyle {
        colour: String::from("slate"),
        icon: None,
        group: metaspec_layout::layer_title(number, name),
        layer: Some((number, name.to_string())),
        family: None,
        family_rank: Some(number),
    };
    Style {
        blocks: (0..5u32)
            .map(|k| (format!("zz_b{k}"), layer(5 - k, &format!("zz_l{k}"))))
            .collect(),
        vocabulary: BTreeMap::new(),
    }
}

/// The x of each vertical segment of the edges of `s` that lies between the tops `top` and
/// `bottom`: the gaps of a row.
fn verticals_within(s: &Scene, top: f64, bottom: f64) -> Vec<f64> {
    s.edges
        .iter()
        .flat_map(|e| e.points.windows(2))
        .filter(|p| {
            p[0][0] == p[1][0] && p[0][1].min(p[1][1]) >= top && p[0][1].max(p[1][1]) <= bottom
        })
        .map(|p| p[0][0])
        .collect()
}

/// D569 (listed in D564): a row of labels between two rows of one box holds the gaps of the
/// links that cross the row above it and of those that cross the row below it (links that span
/// three bands or more); each row of boxes holds half of them and fits, the row of labels does
/// not, and no cut of one band narrows it. The scene passes the bound by that row alone, its
/// gaps at their tightest (8 px each, 10 px apart, from the left margin): no drawing of the
/// view is narrower, so no second pass widened it. Every row of boxes keeps within the bound.
#[test]
fn wrap_width_adversary_a_row_of_labels_with_more_gaps_than_either_row_of_boxes() {
    let class = manifest::parse(CLASS)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0);
    let mut parts = serde_json::Map::new();
    for k in 0..5 {
        parts.insert(format!("zz_r{k}"), json!({ "block": format!("zz_b{k}") }));
    }
    // 12 links zz_r0 -> zz_r2 cross the row of zz_r1, 12 links zz_r1 -> zz_r4 cross the rows
    // of zz_r2 and zz_r3; both pass the row of labels between zz_r1 and zz_r2, which also holds
    // the label of zz_r1 -> zz_r2.
    let mut ls: Vec<Value> = Vec::new();
    for k in 0..12 {
        ls.push(json!({ "from": "zz_r0", "to": "zz_r2", "carries": format!("zz_u{k}") }));
        ls.push(json!({ "from": "zz_r1", "to": "zz_r4", "carries": format!("zz_d{k}") }));
    }
    ls.push(json!({ "from": "zz_r1", "to": "zz_r2", "carries": "zz_next" }));
    let doc = json!({ "n": "x", "parts": parts, "links": ls });
    let g: Graph = graph::read(&class, "d/x.yaml", &doc);
    let bound: u32 = 400;
    let v = ViewSpec {
        wrap_width: Some(bound),
        ..ViewSpec::from(&class.views[0])
    };
    let s = layout(&g, &v, &five_bands(), &[]);
    assert_eq!(s.rows.len(), 5, "no band is cut");
    let widest_box = s.boxes.iter().map(|b| b.w).fold(0.0, f64::max);
    // Each row of boxes: one box and 12 gaps, 8 px each, 10 px apart, 18 px beside the box.
    let row_of_boxes = 2.0 * MARGIN + widest_box + 18.0 + 12.0 * 8.0 + 11.0 * 10.0;
    assert!(
        row_of_boxes <= f64::from(bound),
        "each row of boxes fits with its gaps: {row_of_boxes}"
    );
    let b = f64::from(bound);
    // Each row of boxes, its box and its gaps (12 each: zz_r0 -> zz_r2 in the row of zz_r1,
    // zz_r1 -> zz_r4 in those of zz_r2 and zz_r3), within the bound.
    for (k, r) in s.rows.iter().enumerate() {
        let gaps = verticals_within(&s, r.y, r.y + r.h);
        assert_eq!(
            gaps.len(),
            if (1..=3).contains(&k) { 12 } else { 0 },
            "the gaps of the row {}: {gaps:?}",
            r.title
        );
        let right = s
            .boxes
            .iter()
            .filter(|x| x.y >= r.y && x.y < r.y + r.h)
            .map(|x| x.x + x.w)
            .chain(gaps.into_iter().map(|x| x + 4.0))
            .fold(0.0, f64::max);
        assert!(
            right + MARGIN <= b + EPS,
            "the row {} ends at {right}, past the bound {bound}",
            r.title
        );
    }
    // The row of labels between zz_r1 and zz_r2 holds the 24 gaps of both; at their tightest
    // they pass the bound.
    let (top, bottom) = (s.rows[1].y + s.rows[1].h, s.rows[2].y);
    let gaps = verticals_within(&s, top, bottom);
    assert_eq!(
        gaps.len(),
        24,
        "the gaps through the row of labels: {gaps:?}"
    );
    let tightest = 2.0 * MARGIN + 24.0 * 8.0 + 23.0 * 10.0;
    assert!(tightest > b, "the gaps alone pass the bound: {tightest}");
    let widest_gap = gaps.iter().copied().fold(0.0, f64::max);
    assert!(
        (widest_gap + 4.0 + MARGIN - tightest).abs() < EPS,
        "the last gap ends at {} with the margin, not at {tightest}",
        widest_gap + 4.0 + MARGIN
    );
    // That row alone passes the bound: every other gap and every pill keeps within it.
    let past: Vec<f64> = verticals_within(&s, 0.0, s.height)
        .into_iter()
        .filter(|x| x + 4.0 + MARGIN > b + EPS)
        .collect();
    let in_that_row = verticals_within(&s, top, bottom)
        .into_iter()
        .filter(|x| x + 4.0 + MARGIN > b + EPS)
        .count();
    assert_eq!(
        past.len(),
        in_that_row,
        "gaps past the bound elsewhere: {past:?}"
    );
    for e in &s.edges {
        let p = e.label_at;
        assert!(
            p.w == 0.0 || p.x + p.w + MARGIN <= b + EPS,
            "pill {p:?} passes the bound {bound}"
        );
    }
    // No drawing of the view is narrower than that row: the scene is exactly as wide.
    assert_eq!(
        s.width,
        tightest.ceil(),
        "the scene is as wide as that row of labels, its gaps at their tightest"
    );
}

/// `zz_a` over `zz_m` over `zz_b`, one box each: `pills` links `zz_m -> zz_b` of long names,
/// then `gaps` links `zz_a -> zz_b` crossing the row of labels above `zz_b` (their labels lie
/// above `zz_m`). The gaps come after the pills in the row's order.
fn pills_then_gaps(pills: usize, gaps: usize) -> (Value, Vec<Value>) {
    let parts = json!({
        "zz_a": { "block": "zz_spire" },
        "zz_m": { "block": "zz_floor" },
        "zz_b": { "block": "zz_cellar" },
    });
    let mut ls: Vec<Value> = (0..pills)
        .map(|k| json!({ "from": "zz_m", "to": "zz_b", "carries": long(k) }))
        .collect();
    ls.extend(
        (0..gaps).map(|k| json!({ "from": "zz_a", "to": "zz_b", "carries": format!("zz_g{k}") })),
    );
    (parts, ls)
}

/// The x of each gap through the row of labels between the tops `top` and `bottom`: the
/// vertical segments of the links `zz_a -> zz_b` that span it.
fn gaps_through(s: &Scene, top: f64, bottom: f64) -> Vec<f64> {
    s.edges
        .iter()
        .filter(|e| e.from == "zz_a" && e.to == "zz_b")
        .filter_map(|e| {
            e.points
                .windows(2)
                .find(|p| {
                    p[0][0] == p[1][0]
                        && p[0][1].min(p[1][1]) <= top
                        && p[0][1].max(p[1][1]) >= bottom
                })
                .map(|p| p[0][0])
        })
        .collect()
}

/// D560: the gaps of a stacked row are pulled in alone. Gaps that the sweeps leave after six
/// long pills end past the bound until they are; the scene is then within it.
#[test]
fn wrap_width_adversary_the_gaps_of_a_stacked_row_are_pulled_within_the_bound() {
    let (parts, ls) = pills_then_gaps(6, 6);
    let bound: u32 = 640;
    let s = draw(&parts, &ls, Some(bound));
    let (mid, low) = (&s.rows[1], &s.rows[2]);
    let pills = pills_between(&s, mid.y + mid.h, low.y);
    assert_eq!(pills.len(), 6);
    let (first, last) = (
        pills.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
        pills.iter().map(|p| p.y + p.h).fold(0.0, f64::max),
    );
    let gaps = gaps_through(&s, first, last);
    assert_eq!(gaps.len(), 6, "every gap passes the stacked row");
    for g in &gaps {
        assert!(
            g + 4.0 + MARGIN <= f64::from(bound),
            "the gap at x {g} passes the bound {bound}"
        );
    }
    assert!(s.width <= f64::from(bound), "{} px, over {bound}", s.width);
}

/// D562: a pill that fits a new line only over a gap is drawn at the left margin over it,
/// within the bound. Twenty gaps leave no room clear of them for a long pill.
#[test]
fn wrap_width_adversary_a_pill_that_fits_only_over_a_gap_stays_within_the_bound() {
    let (parts, ls) = pills_then_gaps(3, 20);
    let bound: u32 = 640;
    let s = draw(&parts, &ls, Some(bound));
    let (mid, low) = (&s.rows[1], &s.rows[2]);
    let pills = pills_between(&s, mid.y + mid.h, low.y);
    assert_eq!(pills.len(), 3);
    let (first, last) = (
        pills.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
        pills.iter().map(|p| p.y + p.h).fold(0.0, f64::max),
    );
    let gaps = gaps_through(&s, first, last);
    assert_eq!(gaps.len(), 20);
    let over_a_gap = pills
        .iter()
        .filter(|p| gaps.iter().any(|g| p.x < g + 14.0 && p.x + p.w > g - 14.0))
        .count();
    assert!(
        over_a_gap > 0,
        "some pill lies over a gap: {pills:?} {gaps:?}"
    );
    for p in &pills {
        assert!(
            p.x + p.w + MARGIN <= f64::from(bound) + EPS,
            "pill {p:?} passes the bound {bound}"
        );
    }
    assert!(s.width <= f64::from(bound), "{} px, over {bound}", s.width);
}

/// D563: a row of two boxes that one gap puts past the bound by less than the margin is cut
/// again; each box then fits alone with the gap.
#[test]
fn wrap_width_adversary_a_row_of_boxes_just_past_the_bound_is_cut_again() {
    let parts = json!({
        "zz_t": { "block": "zz_spire" },
        "zz_p": { "block": "zz_floor" },
        "zz_q": { "block": "zz_floor" },
        "zz_k": { "block": "zz_cellar" },
    });
    let ls = vec![json!({ "from": "zz_t", "to": "zz_k", "carries": "zz_through" })];
    let plain = draw(&parts, &ls, None);
    let boxes = 2.0 * MARGIN + box_w(&plain, "zz_p") + box_w(&plain, "zz_q") + 32.0;
    // One gap in the row: between the boxes 18 + 8 + 18 for 32, 12 px more; at an end 18 + 8,
    // 26 px more. Either way the row ends 2 or 16 px past a bound 10 px over its boxes.
    let bound = boxes.ceil() as u32 + 10;
    let s = draw(&parts, &ls, Some(bound));
    let titles: Vec<&String> = s.rows.iter().map(|r| &r.title).collect();
    assert!(
        s.width <= f64::from(bound),
        "the scene is {} px wide, over {bound}; rows {titles:?}",
        s.width
    );
}

/// A band of four boxes `zz_p`, `zz_q`, `zz_r`, `zz_s` between `zz_t` above and `zz_k` below,
/// ten links `zz_t -> zz_k` through it, and `extra` more links; the bound fits the four boxes
/// with 24 px to spare. The first pass puts the four in one row, past the bound with the ten
/// gaps; the second pass cuts the band with the gaps counted.
fn band_of_four(extra: &[Value]) -> (Value, Vec<Value>, u32, f64) {
    let parts = json!({
        "zz_t": { "block": "zz_spire" },
        "zz_p": { "block": "zz_floor" },
        "zz_q": { "block": "zz_floor" },
        "zz_r": { "block": "zz_floor" },
        "zz_s": { "block": "zz_floor" },
        "zz_k": { "block": "zz_cellar" },
    });
    let through: Vec<String> = (0..10).map(|k| format!("zz_t{k}")).collect();
    let mut ls = links("zz_t", "zz_k", &through);
    ls.extend(extra.iter().cloned());
    let plain = draw(&parts, &ls, None);
    let w = box_w(&plain, "zz_p");
    for id in ["zz_q", "zz_r", "zz_s"] {
        assert_eq!(
            box_w(&plain, id),
            w,
            "the boxes of the band are equally wide"
        );
    }
    let bound = (4.0 * w + 2.0 * MARGIN + 3.0 * 32.0 + 24.0).ceil() as u32;
    (parts, ls, bound, w)
}

/// The most room of `n` gaps in a row of boxes (D563).
fn room(n: usize) -> f64 {
    18.0 * n as f64 + 16.0
}

/// D563: in each row the cut counts the links from a row above it to a row below it, the rows
/// of its own band cut before it included. Nine links from `zz_p`, cut into the first row, to
/// `zz_k` cross every row of the band after it.
#[test]
fn wrap_width_adversary_the_cut_counts_links_from_an_earlier_row_of_the_band() {
    let down: Vec<String> = (0..9).map(|k| format!("zz_p{k}")).collect();
    let (parts, ls, bound, w) = band_of_four(&links("zz_p", "zz_k", &down));
    let b = f64::from(bound);
    // Two boxes and the ten gaps fit; three do not: the first row is zz_p, zz_q.
    assert!(2.0 * w + 64.0 + room(10) <= b && 3.0 * w + 96.0 + room(10) > b);
    // zz_r, zz_s with the 19 gaps that cross them pass the bound; each alone fits.
    assert!(2.0 * w + 64.0 + 18.0 * 19.0 - 6.0 > b);
    assert!(2.0 * MARGIN + w + 18.0 + 18.0 * 19.0 - 10.0 <= b);
    let s = draw(&parts, &ls, Some(bound));
    let titles: Vec<&String> = s.rows.iter().map(|r| &r.title).collect();
    assert!(
        s.width <= b,
        "the scene is {} px wide, over {bound}; rows {titles:?}",
        s.width
    );
}

/// D563: in each row the cut counts the links from a row above it to a row below it, the rows
/// of its own band still to come included. One link from `zz_t` to each of `zz_p`, `zz_q` and
/// `zz_r` (so the band keeps that order), then nine to `zz_s`, the last box of the band: they
/// cross every row before the one of their box. Short names keep the row of labels above the
/// band within the bound.
#[test]
fn wrap_width_adversary_the_cut_counts_links_to_a_later_row_of_the_band() {
    let mut into = links("zz_t", "zz_p", &[String::from("zp")]);
    into.extend(links("zz_t", "zz_q", &[String::from("zq")]));
    into.extend(links("zz_t", "zz_r", &[String::from("zr")]));
    let to_s: Vec<String> = (0..9).map(|k| format!("s{k}")).collect();
    into.extend(links("zz_t", "zz_s", &to_s));
    let (parts, ls, bound, w) = band_of_four(&into);
    let b = f64::from(bound);
    assert!(2.0 * w + 64.0 + room(10) <= b && 3.0 * w + 96.0 + room(10) > b);
    // zz_p, zz_q with the 20 gaps that cross them (10, zz_r's and zz_s's) pass the bound; each
    // box alone fits its gaps (at most 21).
    assert!(2.0 * w + 64.0 + 18.0 * 20.0 - 6.0 > b);
    assert!(2.0 * MARGIN + w + 18.0 + 18.0 * 21.0 - 10.0 <= b);
    let s = draw(&parts, &ls, Some(bound));
    let titles: Vec<&String> = s.rows.iter().map(|r| &r.title).collect();
    assert!(
        s.width <= b,
        "the scene is {} px wide, over {bound}; rows {titles:?}",
        s.width
    );
}
