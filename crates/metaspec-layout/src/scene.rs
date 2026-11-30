//! A laid-out view of a graph, format `metaspec-scene/1`: boxes, groups, edge paths, labels and
//! the marks of findings, in coordinates. The docs site and the studio draw the same scene.

pub use metaspec_core::diff::Change;
use serde::{Deserialize, Serialize};

/// The format name of a scene.
pub const FORMAT: &str = "metaspec-scene/1";

/// The schema of a scene.
pub const SCHEMA: &str = include_str!("../../../schema/metaspec-scene-1.schema.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub format: String,
    /// The path of the document relative to the pack.
    pub document: String,
    pub view: SceneView,
    pub width: f64,
    pub height: f64,
    /// The rows of the layout `rows`, top to bottom; none for `nested`.
    pub rows: Vec<Band>,
    /// Boxes in drawing order: a container before what it contains.
    pub boxes: Vec<SceneBox>,
    pub edges: Vec<Edge>,
    /// The links drawn as a badge on their caller instead of an edge: each link to a hub of the
    /// view (its `hubs`) from a part that is no hub.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<Badge>,
    /// One mark per finding attached to a box or an edge of this scene.
    pub marks: Vec<Mark>,
    /// What each colour and icon of the scene stands for.
    pub legend: Vec<LegendEntry>,
    /// For the layout `matrix`: the targets, callers and cells, and what lies outside them. A
    /// matrix has no coordinates: its width and height are 0 and it has no rows, boxes, edges,
    /// badges or marks. Absent for every other layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matrix: Option<Matrix>,
}

impl Scene {
    /// The numbers of the findings the scene marks: on a box, an edge or a badge, or in a
    /// matrix on a head, in a cell or on a listed link.
    pub fn marked(&self) -> std::collections::BTreeSet<usize> {
        let mut out: std::collections::BTreeSet<usize> =
            self.marks.iter().map(|m| m.finding).collect();
        if let Some(m) = &self.matrix {
            out.extend(m.marks.iter().map(|m| m.finding));
        }
        out
    }
}

/// A view of layout `matrix`: the targets as columns, the parts that link to one of them as
/// rows, the names of the links from a row to a column in its cell; the parts and links that
/// are in none of them listed, so the view hides nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Matrix {
    /// The columns: each shown part with at least `in_degree` incoming links shown, and each
    /// part `targets.parts` names; the heads of one block next to each other, the blocks in
    /// the order of their first part, the parts in the document's order.
    pub targets: Vec<Head>,
    /// The rows: each shown part that links to a target, ordered as the columns.
    pub callers: Vec<Head>,
    /// The cells that hold a link, row by row, each row in the order of the columns.
    pub cells: Vec<Cell>,
    /// The shown parts that are neither a target nor a caller, in the document's order.
    pub parts: Vec<Head>,
    /// The shown links in no cell, in the document's order: a link to a part that is no target,
    /// and a link from or to a name no part has.
    pub links: Vec<Listed>,
    /// One entry per finding the matrix marks, by its number: where it is marked is in the
    /// `findings` of the heads, cells and links.
    pub marks: Vec<MatrixMark>,
    /// For a view with `cells: count`: the links the matrix stands for, the counts of its cells
    /// plus the links listed below it (a rolled-up one by its count). Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
}

/// A finding a matrix marks: its number, readable without colour, its rule, gate and subject.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatrixMark {
    /// The number of the finding in the document's list, from 1.
    pub finding: usize,
    pub rule: String,
    pub gate: bool,
    /// `part:<id>` or `link:<id>`.
    pub subject: String,
    /// The finding's outcome (D639): its title reads it in place of "(not gated)". Not written
    /// when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<metaspec_core::tool::Outcome>,
}

/// A part of a matrix: a column's or a row's head, or a part listed below it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Head {
    /// The part's id, or the id of a collapsed region's or a group's box.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<String>,
    /// The block in the pack's words, `no block` for none: the heads are grouped by it.
    pub block_label: String,
    /// A colour of metaspec's palette.
    pub colour: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// What the colour stands for in words: the family or the layer.
    pub group: String,
    /// The numbers of the findings about this part.
    pub findings: Vec<usize>,
    /// The text shown on hover: the identifiers and the fields.
    pub title: String,
    /// A collapsed region or a group, as on a box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapsed: Option<Collapsed>,
}

/// The links from one caller to one target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    /// The id of the row's head.
    pub caller: String,
    /// The id of the column's head.
    pub target: String,
    /// The link names in the pack's words, sorted, each once; a rolled-up link's name ends
    /// `×<n>` when it stands for n links, two or more.
    pub names: Vec<String>,
    /// The ids of the document's links the cell stands for.
    pub links: Vec<String>,
    /// The numbers of the findings about these links.
    pub findings: Vec<usize>,
    /// The number of the document's links the cell stands for: in every cell of a view with
    /// `cells: count`, else when one of its links is rolled up (from or to a collapsed region
    /// or a group). Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// For a view with `cells: count`: 1 to 4, `ceil(4 * count / max)` with `max` the largest
    /// count of the matrix's cells. Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shade: Option<usize>,
}

/// A link of a matrix in no cell, listed below it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Listed {
    /// The link's id.
    pub id: String,
    pub from: String,
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<String>,
    /// The link's name in the pack's words, `×<n>` after it for a rolled-up link of n links.
    pub label: String,
    /// The numbers of the findings about this link.
    pub findings: Vec<usize>,
    /// The text shown on hover.
    pub title: String,
    /// For a rolled-up link: the number of links it stands for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// For a rolled-up link: the ids of the links it stands for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneView {
    pub id: String,
    pub title: String,
    /// `rows`, `nested` or `matrix`.
    pub layout: String,
    /// Whether metaspec added the view because the declared views leave a part or link out.
    pub implicit: bool,
    /// For the view `<id>/edges` the layout made of a view with hubs: that view's id. Never
    /// written: the docs site reads it to draw the two as one view with a switch.
    #[serde(skip)]
    pub edges_of: Option<String>,
}

/// One row of the layout `rows`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub title: String,
    pub y: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneBox {
    /// The part's id; for a ghost, the name a link gives that no part has.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<String>,
    /// The first line, the part's id.
    pub label: String,
    /// The lines below it: the block (in the pack's words) and kind, marked places, border.
    pub lines: Vec<String>,
    /// A colour of metaspec's palette.
    pub colour: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// What the colour stands for in words: the family or the layer.
    pub group: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// The box this box is drawn inside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Whether boxes are drawn inside it.
    pub container: bool,
    pub on_border: bool,
    /// A name a link gives that no part of the document has.
    pub ghost: bool,
    /// A hub of the view: drawn once, apart, and each link to it is a badge on its caller.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hub: bool,
    /// A collapsed region: one box for the region and the parts inside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collapsed: Option<Collapsed>,
    /// The address of the part's focus page as the page that draws the scene links it: on a page
    /// of `metaspec render` a path relative to that page, on the docs site the route of the
    /// focus page. A page writer sets it; absent for a part without a focus page, a ghost, a
    /// collapsed region or a group, and in a scene as the layout makes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
    /// For a group box of the layout `sides`, `group:<holder>`: the ids of the parts it stands
    /// for, in the document's order. Absent for every other box.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
    /// The numbers of the findings about this part.
    pub findings: Vec<usize>,
    /// The text shown on hover: the identifiers and the fields.
    pub title: String,
    /// For the box of a part that nests a document (D460): the drawing of that document in the
    /// room the box reserves for it. Absent for every other box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nested: Option<Nested>,
    /// Set by `metaspec diff` only (D495): how the part differs between two variants of the
    /// document. Absent in every scene without a diff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<Change>,
}

/// The drawing of the document a part nests, inside the part's box (D461): the room is reserved
/// in the outer layout, below the box's text and badges, whether the drawing is shown or not;
/// a viewer shows or hides the boxes and edges in place, and no other box moves. Coordinates are
/// those of the outer scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nested {
    /// The digest the part names, `sha256:<hex>`.
    pub digest: String,
    /// The path of the nested document relative to the pack.
    pub document: String,
    /// The id of the nested document's view drawn here, and its layout (`nested` or `rows`).
    pub view: String,
    pub layout: String,
    /// The reserved room: at least the size of the nested drawing alone.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// The rows of a drawing of layout `rows`, top to bottom, as the scene of that view alone
    /// has them (D469 d): each band across the room. Absent for a drawing of layout `nested`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Band>,
    /// The nested document's boxes, a container before what it contains; a box of a part that
    /// nests a document in turn has `nested` too, to the depth cap (D465).
    pub boxes: Vec<SceneBox>,
    pub edges: Vec<Edge>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<Badge>,
}

impl Nested {
    /// The drawing of `scene`, moved by `(dx, dy)`, in a room of its size at its new place.
    pub fn of(scene: Scene, digest: &str, (dx, dy): (f64, f64)) -> Nested {
        let mv = |x: f64, d: f64| round(x + d);
        let rect = |r: Rect| Rect {
            x: mv(r.x, dx),
            y: mv(r.y, dy),
            w: r.w,
            h: r.h,
        };
        fn moved(b: &mut SceneBox, dx: f64, dy: f64) {
            b.x = round(b.x + dx);
            b.y = round(b.y + dy);
            if let Some(n) = &mut b.nested {
                n.x = round(n.x + dx);
                n.y = round(n.y + dy);
                for r in &mut n.rows {
                    r.y = round(r.y + dy);
                }
                for c in &mut n.boxes {
                    moved(c, dx, dy);
                }
                for e in &mut n.edges {
                    for p in &mut e.points {
                        *p = [round(p[0] + dx), round(p[1] + dy)];
                    }
                    e.label_at.x = round(e.label_at.x + dx);
                    e.label_at.y = round(e.label_at.y + dy);
                }
                for h in &mut n.badges {
                    h.at.x = round(h.at.x + dx);
                    h.at.y = round(h.at.y + dy);
                }
            }
        }
        let mut boxes = scene.boxes;
        for b in &mut boxes {
            moved(b, dx, dy);
        }
        Nested {
            digest: digest.to_string(),
            document: scene.document,
            view: scene.view.id,
            layout: scene.view.layout,
            x: round(dx),
            y: round(dy),
            w: scene.width,
            h: scene.height,
            rows: scene
                .rows
                .into_iter()
                .map(|mut r| {
                    r.y = mv(r.y, dy);
                    r
                })
                .collect(),
            boxes,
            edges: scene
                .edges
                .into_iter()
                .map(|mut e| {
                    for p in &mut e.points {
                        *p = [mv(p[0], dx), mv(p[1], dy)];
                    }
                    e.label_at = rect(e.label_at);
                    e
                })
                .collect(),
            badges: scene
                .badges
                .into_iter()
                .map(|mut h| {
                    h.at = rect(h.at);
                    h
                })
                .collect(),
        }
    }
}

impl Scene {
    /// Sets each box's [`SceneBox::focus`] to `address(<box id>)`: the boxes of parts only, not
    /// a ghost, a collapsed region or a group.
    pub fn link_focus(&mut self, address: &dyn Fn(&str) -> Option<String>) {
        for b in &mut self.boxes {
            if !b.ghost && b.collapsed.is_none() {
                b.focus = address(&b.id);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    /// The link's id.
    pub id: String,
    /// The id of the box the edge starts at.
    pub from: String,
    /// The id of the box the edge ends at.
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<String>,
    /// What the label shows: the link's name in the pack's words.
    pub label: String,
    /// The path from `from` to `to`; the layout `rows` draws it as a curve through the points,
    /// `nested` as straight segments.
    pub points: Vec<[f64; 2]>,
    /// Where the label is drawn, its marks included.
    pub label_at: Rect,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by: Option<String>,
    /// The numbers of the findings about this link.
    pub findings: Vec<usize>,
    /// The text shown on hover.
    pub title: String,
    /// For an edge across the border of a collapsed region: the number of links it stands for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// For an edge across the border of a collapsed region: the ids of the links it stands for,
    /// each from or to a part inside the region, with one far end and one name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    /// For an edge of a view with `route: direct`: the number of links it stands for, its
    /// `count` or 1. Absent for every other edge, so a scene with it is drawn direct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<usize>,
    /// For a direct edge between two boxes of one row (or a box and itself): the height of both
    /// control points of its curve, an arc over the row (above its ends) or under it (below
    /// them). Absent for every other edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bend: Option<f64>,
    /// Set by `metaspec diff` only (D495): how the link differs between two variants of the
    /// document, `inside` for an edge across a collapsed region's border whose links differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<Change>,
}

/// What a collapsed region's box holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Collapsed {
    /// The number of parts inside the region that its box stands for.
    pub parts: usize,
    /// The id of the view that draws the region and its parts, `<view>/<region>`.
    pub view: String,
    /// The numbers of the findings about a part inside the region or a link between two of its
    /// parts; they are drawn in the region's view.
    pub findings: Vec<usize>,
    /// For the box of a group: the ids of its parts, in the document's order. Absent for a
    /// region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
    /// For the box of a group split by a part field: the field and the value of its parts, the
    /// empty text for the parts without a value. Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<By>,
    /// For the card of a region in the layout `cards`: the text of the view's summary field of
    /// the region's part. Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// For the card of a region in the layout `cards`: the names of the document's sequences
    /// with a step from or to the region or a part inside it, in the document's order. Absent
    /// when none, and in every other layout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sequences: Vec<String>,
}

/// The field a group is split by and the value of its parts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct By {
    pub field: String,
    pub value: String,
}

/// A link to a hub drawn on its caller's box: the hub's name and the link's name in a pill.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Badge {
    /// The link's id.
    pub id: String,
    /// The id of the box the badge is drawn on, the link's caller.
    pub from: String,
    /// The id of the hub's box.
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<String>,
    /// What the badge shows: the hub and the link's name in the pack's words.
    pub label: String,
    /// Where the badge is drawn, its marks included; inside the caller's box.
    pub at: Rect,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_by: Option<String>,
    /// The numbers of the findings about this link.
    pub findings: Vec<usize>,
    /// The text shown on hover.
    pub title: String,
    /// For a badge of a link across the border of a collapsed region: the number of links it
    /// stands for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// For a badge of a link across the border of a collapsed region: the ids of the links it
    /// stands for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    /// Set by `metaspec diff` only (D495), as on an edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<Change>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The mark of one finding on a box or an edge: its number, readable without colour.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    /// The number of the finding in the document's list, from 1.
    pub finding: usize,
    pub rule: String,
    pub gate: bool,
    /// `part:<id>` or `link:<id>`.
    pub subject: String,
    /// The finding's outcome (D639): its title reads it in place of "(not gated)". Not written
    /// when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<metaspec_core::tool::Outcome>,
    /// The centre of the mark.
    pub x: f64,
    pub y: f64,
    pub w: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegendEntry {
    pub label: String,
    pub colour: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The blocks of the scene with this colour, in the pack's words.
    pub blocks: Vec<String>,
}

/// A coordinate with at most one decimal, so that the same layout prints the same bytes.
pub fn round(v: f64) -> f64 {
    let r = (v * 10.0).round() / 10.0;
    if r == 0.0 { 0.0 } else { r }
}
