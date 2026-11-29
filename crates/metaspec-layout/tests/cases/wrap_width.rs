//! Wrap by width (story:view-wrap-width, D265): a view with `wrap_width: <px>` cuts a band of
//! layout `rows` or `cards`, or a lane of layout `lanes`, into rows by the accumulated width of
//! its boxes, in the order the band keeps without it, each row titled `(k/m)` as `wrap` titles
//! it. With `wrap` too the earlier cut wins; a box wider than the bound stands alone in its row;
//! without `wrap_width`, or with one no band reaches, the scene is the one without it. On
//! hand-written graphs of invented words (blocks `quill`, `inkwell`, `drawer`; links `blot`;
//! sequences `errands` of entries `{tag, clerk, route}`), and on every view of both fixture
//! packs.

use super::common::{drawn, schema_errors};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass, Layout};
use metaspec_layout::scene::{Band, Scene, SceneBox};
use metaspec_layout::{Style, ViewSpec, layout, views_of};
use serde_json::{Value, json};

/// A class with containment, sequences `errands` and the one view `view` (id `v`).
fn class(view: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {{ in: in }}, sequences: {{ at: errands, name: tag, start: clerk, steps: route }}, views: [{view}] }}\n"
    );
    manifest::parse(&text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .documents
        .remove(0)
}

/// The id of the `k`-th part: short ones, and every fourth one long, so the boxes differ in
/// width.
fn name(k: usize) -> String {
    if k % 4 == 3 {
        format!("quill_{k}_with_a_rather_long_long_long_name")
    } else {
        format!("q{k}")
    }
}

/// `n` parts of the block `quill`, `q0` to the last; an errand `e1` from the clerk `c0` through
/// all of them in order, each step a `blot` link, and a second errand `e2` of one step.
fn document(n: usize) -> Value {
    let mut parts = serde_json::Map::new();
    parts.insert(String::from("c0"), json!({"block": "inkwell"}));
    let mut links = Vec::new();
    let mut route = Vec::new();
    let mut prev = String::from("c0");
    for k in 0..n {
        let id = name(k);
        parts.insert(id.clone(), json!({"block": "quill"}));
        links.push(json!({"from": prev, "to": id, "carries": "blot"}));
        route.push(format!("{prev}->{id}"));
        prev = id;
    }
    json!({
        "n": "desk",
        "parts": parts,
        "links": links,
        "errands": [
            {"tag": "e1", "clerk": "c0", "route": route},
            {"tag": "e2", "clerk": "c0", "route": ["c0->q0"]},
        ],
    })
}

/// The scene of `view` on `doc` with `wrap` and `wrap_width` set on it, checked against the
/// scene schema.
fn draw(view: &str, doc: &Value, wrap: Option<usize>, wrap_width: Option<u32>) -> Scene {
    let c = class(view);
    let g: Graph = graph::read(&c, "d/x.yaml", doc);
    let views = views_of(&c, &g);
    let v = views.iter().find(|v| v.id == "v").expect("the view v");
    let v = ViewSpec {
        wrap,
        wrap_width,
        order: Vec::new(),
        ..v.clone()
    };
    let s = layout(&g, &v, &Style::default(), &[]);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-scene-1.schema.json", &value),
        Vec::<String>::new()
    );
    s
}

/// The top-level boxes whose top lies in `band`, left to right.
fn boxes_in<'a>(s: &'a Scene, band: &Band) -> Vec<&'a SceneBox> {
    let mut out: Vec<&SceneBox> = s
        .boxes
        .iter()
        .filter(|b| b.parent.is_none() && b.y >= band.y && b.y < band.y + band.h)
        .collect();
    out.sort_by(|a, b| a.x.total_cmp(&b.x));
    out
}

fn ids(boxes: &[&SceneBox]) -> Vec<String> {
    boxes.iter().map(|b| b.id.clone()).collect()
}

/// The widths of one row of a scene drawn without a cut, read off that scene: the room left of
/// the first box, between each two boxes and right of the last.
struct Room {
    ids: Vec<String>,
    w: Vec<f64>,
    gap: Vec<f64>,
    left: f64,
    right: f64,
}

impl Room {
    fn of(plain: &Scene, band: &Band) -> Room {
        let row = boxes_in(plain, band);
        let last = row.last().expect("a box");
        Room {
            ids: ids(&row),
            w: row.iter().map(|b| b.w).collect(),
            gap: row.windows(2).map(|p| p[1].x - (p[0].x + p[0].w)).collect(),
            left: row[0].x,
            right: plain.width - (last.x + last.w),
        }
    }

    /// The width of a row of the boxes `a..=b`.
    fn span(&self, a: usize, b: usize) -> f64 {
        self.left
            + self.w[a..=b].iter().sum::<f64>()
            + self.gap[a..b].iter().sum::<f64>()
            + self.right
    }
}

/// The rows a band of `title` was cut into: the boxes of each, in order, with the `(k/m)` titles
/// checked.
fn cut(s: &Scene, title: &str) -> Vec<Vec<String>> {
    let rows: Vec<&Band> = s
        .rows
        .iter()
        .filter(|b| b.title == title || b.title.starts_with(&format!("{title} (")))
        .collect();
    let m = rows.len();
    for (k, band) in rows.iter().enumerate() {
        let want = if m == 1 {
            title.to_string()
        } else {
            format!("{title} ({}/{m})", k + 1)
        };
        assert_eq!(band.title, want);
    }
    rows.iter().map(|band| ids(&boxes_in(s, band))).collect()
}

/// The rows `rows` keep the boxes of `room` in order, each within `bound` unless it holds one
/// box, each ends at the earlier of `wrap` boxes and the box that would make it wider than
/// `bound`.
fn assert_cut(room: &Room, rows: &[Vec<String>], wrap: Option<usize>, bound: f64) {
    assert_eq!(
        rows.concat(),
        room.ids,
        "the boxes in the order without a cut"
    );
    let mut a = 0;
    for (k, row) in rows.iter().enumerate() {
        let b = a + row.len() - 1;
        assert!(
            row.len() == 1 || room.span(a, b) <= bound,
            "row {k} {row:?} is {} px wide, over {bound}",
            room.span(a, b)
        );
        assert!(wrap.is_none_or(|n| row.len() <= n), "row {k} {row:?}");
        if k + 1 < rows.len() {
            let full = wrap.is_some_and(|n| row.len() == n);
            assert!(
                full || room.span(a, b + 1) > bound,
                "row {k} {row:?} ends before the bound: {} px with the next box",
                room.span(a, b + 1)
            );
        }
        a = b + 1;
    }
}

const ROWS: &str = "{ id: v, title: Desk, layout: rows, blocks: [quill] }";
const CARDS: &str = "{ id: v, title: Desk, layout: cards, blocks: [quill] }";
const LANES: &str = "{ id: v, title: Desk, layout: lanes }";

/// The plain scene of `view`, the title of its band of quills and that band's room.
fn plain(view: &str, doc: &Value) -> (Scene, String, Room) {
    let s = draw(view, doc, None, None);
    let band = s
        .rows
        .iter()
        .max_by_key(|b| boxes_in(&s, b).len())
        .expect("a band")
        .clone();
    let room = Room::of(&s, &band);
    (s, band.title, room)
}

#[test]
fn wrap_width_cuts_a_band_by_the_width_of_its_boxes() {
    let doc = document(14);
    for view in [ROWS, CARDS, LANES] {
        let (plain, title, room) = plain(view, &doc);
        // The widest box alone fits each bound.
        let lone = (0..room.w.len())
            .map(|k| room.span(k, k))
            .fold(0.0, f64::max)
            .ceil() as u32;
        assert!(
            plain.width > f64::from(lone + 400),
            "{view}: {} px",
            plain.width
        );
        for bound in [lone, lone + 100, lone + 250] {
            let s = draw(view, &doc, None, Some(bound));
            let rows = cut(&s, &title);
            assert!(rows.len() > 1, "{view} {bound}: one row");
            assert_cut(&room, &rows, None, f64::from(bound));
            assert!(
                s.width <= f64::from(bound),
                "{view} {bound}: the scene is {} px wide",
                s.width
            );
            let mut got: Vec<&str> = s.boxes.iter().map(|b| b.id.as_str()).collect();
            let mut want: Vec<&str> = plain.boxes.iter().map(|b| b.id.as_str()).collect();
            got.sort_unstable();
            want.sort_unstable();
            assert_eq!(got, want, "{view} {bound}: no box lost or added");
            assert_eq!(s.edges.len(), plain.edges.len(), "{view} {bound}");
        }
    }
}

#[test]
fn wrap_width_with_wrap_ends_a_row_at_the_earlier_cut() {
    let doc = document(14);
    for view in [ROWS, CARDS, LANES] {
        let (_, title, room) = plain(view, &doc);
        // The count cuts first: wide rows, two boxes each.
        let s = draw(view, &doc, Some(2), Some(5000));
        let rows = cut(&s, &title);
        assert!(rows.iter().all(|r| r.len() <= 2), "{view}: {rows:?}");
        assert_eq!(
            rows,
            cut(&draw(view, &doc, Some(2), None), &title),
            "{view}"
        );
        // The width cuts first: a count no row reaches.
        let narrow = room.span(0, 2).ceil() as u32;
        let s = draw(view, &doc, Some(10), Some(narrow));
        let rows = cut(&s, &title);
        assert_cut(&room, &rows, Some(10), f64::from(narrow));
        assert_eq!(
            rows,
            cut(&draw(view, &doc, None, Some(narrow)), &title),
            "{view}"
        );
        // Both cut, each somewhere: the first three short boxes fill a row of three, the long
        // box after them is too wide for a row with the next.
        let s = draw(view, &doc, Some(3), Some(narrow));
        let rows = cut(&s, &title);
        assert_cut(&room, &rows, Some(3), f64::from(narrow));
        let by_count = rows.iter().any(|r| r.len() == 3);
        let by_width = rows
            .iter()
            .any(|r| r.len() < 3 && r != rows.last().unwrap());
        assert!(by_count && by_width, "{view}: {rows:?}");
    }
}

#[test]
fn wrap_width_puts_a_box_wider_than_the_bound_alone_in_its_row() {
    let doc = document(9);
    for view in [ROWS, CARDS, LANES] {
        let (_, title, room) = plain(view, &doc);
        // Two short boxes fit the bound; a long box alone does not.
        let bound = room.span(0, 1).ceil() as u32;
        let ids = &room.ids;
        assert!(
            (0..ids.len())
                .filter(|&k| ids[k].contains("long"))
                .all(|k| room.span(k, k) > f64::from(bound)),
            "{view}: {:?} {bound}",
            room.w
        );
        let s = draw(view, &doc, None, Some(bound));
        let rows = cut(&s, &title);
        assert_cut(&room, &rows, None, f64::from(bound));
        assert!(rows.iter().any(|r| r.len() == 2), "{view}: {rows:?}");
        for long in (0..9).filter(|k| k % 4 == 3).map(name) {
            let row = rows
                .iter()
                .find(|r| r.contains(&long))
                .unwrap_or_else(|| panic!("{view}: no row holds {long}"));
            assert_eq!(row, &vec![long.clone()], "{view}: {long} stands alone");
        }
        assert!(
            s.width > f64::from(bound),
            "{view}: the lone box is drawn whole"
        );
    }
}

#[test]
fn wrap_width_no_band_reaches_draws_the_scene_without_it() {
    let doc = document(14);
    for view in [ROWS, CARDS, LANES] {
        let plain = draw(view, &doc, None, None);
        assert_eq!(
            draw(view, &doc, None, Some(100_000)),
            plain,
            "{view}: a bound no band reaches"
        );
        assert_eq!(
            draw(view, &doc, Some(3), Some(100_000)),
            draw(view, &doc, Some(3), None),
            "{view}: with wrap, a bound no row reaches"
        );
    }
    // Every view of both fixture packs, with a bound no band reaches, as declared.
    let mut n = 0;
    for d in drawn() {
        for v in &d.views {
            let declared = layout(&d.graph, v, &d.style, &d.findings);
            let wide = ViewSpec {
                wrap_width: Some(1_000_000),
                ..v.clone()
            };
            assert_eq!(
                declared,
                layout(&d.graph, &wide, &d.style, &d.findings),
                "{} {}",
                d.graph.document,
                v.id
            );
            n += 1;
        }
    }
    assert!(n >= 20, "{n} scenes");
}

#[test]
fn wrap_width_is_dropped_on_a_matrix_and_kept_on_the_views_made_of_a_view() {
    let c = class("{ id: v, title: Desk, layout: matrix, wrap_width: 400 }");
    let g: Graph = graph::read(&c, "d/x.yaml", &document(3));
    let views = views_of(&c, &g);
    assert_eq!(views[0].layout, Layout::Matrix);
    assert_eq!(views[0].wrap_width, None, "a matrix keeps no wrap_width");
    let c = class(
        "{ id: v, title: Desk, layout: rows, wrap_width: 400, hubs: { parts: [q0] }, collapse: { blocks: [drawer] } }",
    );
    let mut doc = document(3);
    doc["parts"]["l1"] = json!({"block": "drawer"});
    doc["parts"]["q1"]["in"] = json!("l1");
    let g: Graph = graph::read(&c, "d/x.yaml", &doc);
    let views = views_of(&c, &g);
    assert!(
        views.len() > 1,
        "{:?}",
        views.iter().map(|v| &v.id).collect::<Vec<_>>()
    );
    for v in &views {
        if v.implicit {
            continue;
        }
        assert_eq!(v.wrap_width, Some(400), "{}", v.id);
    }
}
