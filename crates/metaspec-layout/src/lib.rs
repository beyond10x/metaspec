//! metaspec-layout: a graph (`metaspec-graph/1`) and a view of its document class to a scene
//! (`metaspec-scene/1`), and a scene as SVG.
//!
//! The layouts:
//!
//! - `rows`: a part's row is the layer of its block, or its family's row. Rows are ordered by
//!   barycentre sweeps and placed by isotonic regression; an edge label sits in the gap between
//!   two rows with the room its text needs. A part that exists once per instance of another
//!   part (`per`) is drawn inside that part.
//! - `nested`: a part is drawn inside the part that contains it (`in` or `per`).
//! - `matrix`: no drawing but a table ([`matrix`]): the targets as columns, the parts that link
//!   to them as rows, the link names in the cells; every other part and link listed.
//! - `lanes`: one band per sequence of the document, its path left to right ([`lanes`]).
//! - `cards`: one card per collapsed region, group and other part, no edge, in bands by reach
//!   from the entries ([`cards`]).
//!
//! A view with `hubs` draws each hub once, apart, and each link to a hub from a part that is no
//! hub as a badge on its caller's box ([`Elision`]); [`views_of`] follows it with the view
//! `<id>/edges`, the same view with every link an edge.
//!
//! A view with `collapse` draws each collapsed region (a shown part a shown part sits `in`) as
//! one box with the number of parts inside, rolls the links across its border up by far end and
//! name with a count ([`Selection::collapsed`]), and [`views_of`] follows it with the view
//! `<id>/<region>` of the region and its parts. Its `groups` draw the parts of a block in no
//! region as one box per block, or per value of a part field; a group is a [`Region`] without a
//! part, rolled up by the same fold, and followed by the view `<id>/<box id>` of its members.
//!
//! The same input gives the same bytes: no hash order, no clock, coordinates rounded to one
//! decimal. This crate knows no pack: names, colours and icons come from the manifest.

pub mod cards;
pub mod diff;
pub mod icons;
pub mod lanes;
pub mod matrix;
pub mod nested;
pub mod nests;
pub mod palette;
pub mod rows;
pub mod scene;
pub mod sides;
pub mod svg;
pub mod text;

use metaspec_core::graph::{Graph, Part};
use metaspec_core::manifest::{
    self, Collapse, DocumentClass, Hubs, Layout, Route, RowsBy, Targets, View,
};
use metaspec_core::pack::Pack;
use metaspec_core::tool::{Finding, Subject};
use scene::{LegendEntry, Mark, Scene, SceneBox, SceneView};
use std::collections::{BTreeMap, BTreeSet};

/// How one block is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockStyle {
    /// A colour of metaspec's palette.
    pub colour: String,
    pub icon: Option<String>,
    /// What the colour stands for: the family, or the layer when the block is in no family.
    pub group: String,
    pub layer: Option<(u32, String)>,
    pub family: Option<String>,
    /// The lowest layer of the block's family, or the block's own layer.
    pub family_rank: Option<u32>,
}

/// The presentation of a pack: per block its colour, icon, group and layer, and the pack's
/// display words.
#[derive(Debug, Clone, Default)]
pub struct Style {
    pub blocks: BTreeMap<String, BlockStyle>,
    pub vocabulary: BTreeMap<String, String>,
}

impl Style {
    /// The presentation of a loaded pack. A block in no family takes the colour of its layer,
    /// from metaspec's palette in the order of the layers, never the colour of a block the pack does
    /// not have ([`palette::layer_colour`]). The contract blocks are drawn as the
    /// blocks are, in the layer the manifest gives them.
    pub fn of_pack(pack: &Pack) -> Style {
        // A layer is its number and its name: a contract layer on the number of a layer of the
        // blocks under another name is a layer of its own, with a colour of its own.
        let mut layers: Vec<(u32, &str)> = pack
            .blocks
            .iter()
            .chain(&pack.contracts)
            .filter_map(|b| b.layer.as_ref().map(|l| (l.number, l.name.as_str())))
            .collect();
        layers.sort_unstable();
        layers.dedup();
        let presentation = pack.manifest.presentation.clone().unwrap_or_default();
        let mut family_of: BTreeMap<&str, &str> = BTreeMap::new();
        for (name, family) in &presentation.families {
            for block in &family.blocks {
                family_of.entry(block.as_str()).or_insert(name.as_str());
            }
        }
        let layer_of: BTreeMap<&str, u32> = pack
            .blocks
            .iter()
            .chain(&pack.contracts)
            .filter_map(|b| b.layer.as_ref().map(|l| (b.name.as_str(), l.number)))
            .collect();
        let mut blocks = BTreeMap::new();
        for block in pack.blocks.iter().chain(&pack.contracts) {
            let layer = block.layer.as_ref().map(|l| (l.number, l.name.clone()));
            let family = family_of.get(block.name.as_str()).map(|f| f.to_string());
            let style = match &family {
                Some(name) => {
                    let spec = &presentation.families[name];
                    let rank = spec
                        .blocks
                        .iter()
                        .filter_map(|b| layer_of.get(b.as_str()).copied())
                        .min();
                    BlockStyle {
                        colour: spec.colour.clone(),
                        icon: Some(spec.icon.clone()),
                        group: name.clone(),
                        layer: layer.clone(),
                        family: family.clone(),
                        family_rank: rank,
                    }
                }
                None => {
                    let (colour, group) = match &layer {
                        Some((number, name)) => {
                            let index = layers
                                .iter()
                                .position(|l| *l == (*number, name.as_str()))
                                .unwrap_or(0);
                            (
                                palette::layer_colour(index).to_string(),
                                layer_title(*number, name),
                            )
                        }
                        None => (String::from(palette::UNKNOWN), String::from("no layer")),
                    };
                    BlockStyle {
                        colour,
                        icon: None,
                        group,
                        layer: layer.clone(),
                        family: None,
                        family_rank: layer.as_ref().map(|l| l.0),
                    }
                }
            };
            blocks.insert(block.name.clone(), style);
        }
        Style {
            blocks,
            vocabulary: presentation.vocabulary,
        }
    }

    /// How a block is drawn; a block the pack does not have is drawn in slate.
    pub fn block(&self, name: Option<&str>) -> BlockStyle {
        name.and_then(|n| self.blocks.get(n))
            .cloned()
            .unwrap_or_else(|| BlockStyle {
                colour: String::from(palette::UNKNOWN),
                icon: None,
                group: String::from(if name.is_some() {
                    "block the pack does not have"
                } else {
                    "no block"
                }),
                layer: None,
                family: None,
                family_rank: None,
            })
    }

    /// A block or link name in the pack's words for display.
    pub fn word(&self, name: &str) -> String {
        self.vocabulary
            .get(name)
            .cloned()
            .unwrap_or_else(|| name.to_string())
    }
}

/// The title of a layer row: its number and name.
pub fn layer_title(number: u32, name: &str) -> String {
    format!("{number} {name}")
}

/// The rows of a band of `n` boxes, in their order: a row ends after `wrap` boxes, or before
/// the box that would make it wider than `wrap_width`, `span(prev, first, last)` being the width
/// of a row of the boxes `first..=last` after the row that starts at `prev` (none for the first
/// row). A box that alone is wider stands alone; with both keys the
/// earlier cut wins. Without either, one row of every box; none for no box.
pub(crate) fn cut_rows(
    n: usize,
    wrap: Option<usize>,
    wrap_width: Option<u32>,
    span: impl Fn(Option<usize>, usize, usize) -> f64,
) -> Vec<std::ops::Range<usize>> {
    let per_row = wrap.filter(|&k| k > 0).unwrap_or(usize::MAX);
    let bound = wrap_width.filter(|&w| w > 0).map(f64::from);
    let mut rows = Vec::new();
    let mut start = 0;
    let mut prev = None;
    for i in 1..n {
        if i - start >= per_row || bound.is_some_and(|b| span(prev, start, i) > b) {
            rows.push(start..i);
            prev = Some(start);
            start = i;
        }
    }
    if n > start {
        rows.push(start..n);
    }
    rows
}

/// One view of a document class as the layout reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewSpec {
    pub id: String,
    pub title: String,
    pub layout: Layout,
    pub rows: RowsBy,
    /// The blocks the view shows; empty shows every block.
    pub blocks: Vec<String>,
    /// The link names the view shows, each exact or, ending in `*`, a prefix; empty shows every
    /// link.
    pub carries: Vec<String>,
    /// The values a part's field holds for the view to show it, per field; empty selects every
    /// part. The views made of a view (`<id>/edges`, `<id>/<region>`, `<id>/<box id>`) share it
    /// and `carries`: they select before collapse, roll-up and wrap, as the view does.
    pub r#where: BTreeMap<String, Vec<String>>,
    /// The parts drawn apart, each link to them a badge on its caller; none draws every link as
    /// an edge.
    pub hubs: Option<Hubs>,
    /// The regions drawn collapsed; none draws every part.
    pub collapse: Option<Collapse>,
    /// For the view of one collapsed region, `<view>/<region>`: the region, whose parts it shows.
    pub region: Option<String>,
    /// For the view of one group, `<view>/<box id>`: the ids of its members, the parts it shows.
    pub group: Option<Vec<String>>,
    /// For the view `<id>/edges` of a view with hubs and groups: that view's hubs, whose parts
    /// `hubs.parts` and `hubs.blocks` name stay out of a group here as they do there.
    pub apart: Option<Hubs>,
    /// The id of the declared view this view is made from (`<id>/edges`, `<id>/<region>`).
    pub of: Option<String>,
    /// For layout `rows`: the most boxes in one row; a band of more is cut into rows in the
    /// order of its boxes. None keeps every band one row. The views made of a view share it.
    pub wrap: Option<usize>,
    /// For layouts `rows`, `cards` and `lanes`: the widest row in px; a band (a lane) is cut
    /// into rows by the accumulated width of its boxes, in their order; a box wider than that
    /// stands alone. None cuts by `wrap` alone. The views made of a view share it.
    pub wrap_width: Option<u32>,
    /// For layout `rows`: the words of the bands drawn first, in this order; the others follow
    /// in the order of their layers. Empty keeps that order. The views made of a view share
    /// it; the focus view takes none.
    pub order: Vec<String>,
    /// For layout `rows`: how its edges are drawn, through rows of labels (`layered`) or as one
    /// curve each (`direct`). The views made of a view share it; the focus view takes
    /// `layered`.
    pub route: Route,
    /// For layout `matrix`: its columns; none takes the parts with at least
    /// [`manifest::MATRIX_IN_DEGREE`] incoming links shown. The views made of a view share it.
    pub targets: Option<Targets>,
    /// For layout `matrix`: `count` counts every cell and the links inside each collapsed
    /// region or group. The views made of a view share it.
    pub cells: Option<manifest::Cells>,
    pub implicit: bool,
    /// For layout `lanes`: how a finding binds to a sequence, the class's `sequences.findings`
    /// ([`views_of`] sets it); none binds no finding.
    pub bind: Option<manifest::SequenceFindings>,
    /// For layout `cards`: the view's `cards`, its summary field and entry blocks; none for
    /// every other layout.
    pub cards: Option<manifest::Cards>,
}

impl ViewSpec {
    /// For the view `<id>/edges` that [`views_of`] makes of a view with hubs: that view's id. A
    /// view made of a declared view (`of`) that is no region's and no group's is its edges view,
    /// whatever its id says: a group's id may end in `/edges`.
    pub fn edges_of(&self) -> Option<&str> {
        self.of
            .as_deref()
            .filter(|_| self.region.is_none() && self.group.is_none())
    }
}

impl From<&View> for ViewSpec {
    /// A view of layout `matrix` keeps no `hubs` and no `wrap`: a matrix draws no badge and no
    /// band, and `metaspec pack check` warns of them (`view_hubs_matrix`, `view_wrap_matrix`).
    /// A view of layout `lanes` keeps no selection, `hubs`, `collapse`, `targets` or `cells`: it
    /// draws the paths of the sequences, and nothing else. A view of layout `cards` keeps no
    /// `hubs`: it draws no edge and no badge. Only a view of layout `cards` keeps `cards`, and
    /// only a view of layout `rows` keeps `order` (`view_order_ignored`) and `route`
    /// (`view_route_ignored`).
    fn from(view: &View) -> ViewSpec {
        let matrix = view.layout == Layout::Matrix;
        let lanes = view.layout == Layout::Lanes;
        let cards = view.layout == Layout::Cards;
        let kept = |keep: bool| !lanes && keep;
        ViewSpec {
            id: view.id.clone(),
            title: view.title.clone(),
            layout: view.layout,
            rows: view.rows,
            blocks: view.blocks.clone().into_iter().filter(|_| !lanes).collect(),
            carries: view
                .carries
                .clone()
                .into_iter()
                .filter(|_| !lanes)
                .collect(),
            r#where: view
                .r#where
                .clone()
                .into_iter()
                .filter(|_| !lanes)
                .collect(),
            hubs: view.hubs.clone().filter(|_| kept(!matrix && !cards)),
            collapse: view.collapse.clone().filter(|_| kept(true)),
            region: None,
            group: None,
            apart: None,
            of: None,
            wrap: view.wrap.filter(|_| !matrix),
            wrap_width: view.wrap_width.filter(|_| !matrix),
            order: view
                .order
                .clone()
                .into_iter()
                .filter(|_| view.layout == Layout::Rows)
                .collect(),
            route: view
                .route
                .filter(|_| view.layout == Layout::Rows)
                .unwrap_or_default(),
            targets: view.targets.clone().filter(|_| kept(true)),
            cells: view.cells.filter(|_| kept(true)),
            implicit: false,
            bind: None,
            cards: view.cards.clone().filter(|_| view.layout == Layout::Cards),
        }
    }
}

/// The views a document of `class` is drawn in: the declared views, then a view of every part
/// and link when the declared views leave one out (or declare none). Nothing of a document is
/// hidden.
///
/// A view with `hubs` that elides a link of this document (draws it as a badge) is followed by
/// its view `<id>/edges`: the same parts and links with every link an edge. A static page has no
/// switch, so the two are two views; the docs site shows them as one view with a switch.
pub fn views_of(class: &DocumentClass, graph: &Graph) -> Vec<ViewSpec> {
    views_of_checked(class, graph, &[])
}

/// [`views_of`] for a document with the findings of its check: a group's box, and so its view
/// `<id>/<box id>`, takes no id that a finding names and no part has ([`layout`] names it the
/// same with the same findings).
pub fn views_of_checked(
    class: &DocumentClass,
    graph: &Graph,
    findings: &[Finding],
) -> Vec<ViewSpec> {
    let unknown = unknown_subjects(graph, findings);
    let mut views: Vec<ViewSpec> = Vec::new();
    for view in &class.views {
        // A lanes view draws the sequences of the document: none for a document without.
        if view.layout == Layout::Lanes {
            if !graph.sequences.is_empty() {
                views.push(ViewSpec {
                    bind: class.sequences.as_ref().and_then(|s| s.findings.clone()),
                    ..ViewSpec::from(view)
                });
            }
            continue;
        }
        let spec = ViewSpec::from(view);
        let shown = select_with(graph, &spec, &unknown);
        // Elision is decided on the links the view draws: after the roll-up, as `layout` does.
        let elides = if shown.collapsed.is_empty() {
            !elided(graph, &spec, &shown).is_empty()
        } else {
            let folded = fold(graph, &shown);
            !elided(&folded.graph, &spec, &folded.selection).is_empty()
        };
        let grouped = matches!(&spec.collapse, Some(Collapse::Blocks(c)) if !c.groups.is_empty());
        let edges = elides.then(|| ViewSpec {
            id: format!("{}/edges", spec.id),
            title: format!("{}, every link an edge", spec.title),
            hubs: None,
            apart: spec.hubs.clone().filter(|_| grouped),
            of: Some(spec.id.clone()),
            ..spec.clone()
        });
        // The view of each collapsed region, then of each group; a card opens its view, drawn in
        // rows with the links among its parts.
        let drill = if spec.layout == Layout::Cards {
            ViewSpec {
                layout: Layout::Rows,
                cards: None,
                ..spec.clone()
            }
        } else {
            spec.clone()
        };
        let regions: Vec<ViewSpec> = shown
            .collapsed
            .iter()
            .map(|r| match r.part {
                Some(_) => ViewSpec {
                    id: format!("{}/{}", spec.id, r.id),
                    title: format!("{}: region {}", spec.title, r.id),
                    hubs: None,
                    collapse: None,
                    region: Some(r.id.clone()),
                    of: Some(spec.id.clone()),
                    ..drill.clone()
                },
                None => ViewSpec {
                    id: format!("{}/{}", spec.id, r.id),
                    title: format!("{}: group {}", spec.title, r.title),
                    hubs: None,
                    collapse: None,
                    group: Some(
                        r.inside
                            .iter()
                            .map(|&i| graph.parts[i].id.clone())
                            .collect(),
                    ),
                    of: Some(spec.id.clone()),
                    ..drill.clone()
                },
            })
            .collect();
        views.push(spec);
        views.extend(edges);
        views.extend(regions);
    }
    // A lanes view shows no part or link the other views must not: it draws paths, not the
    // document. A cards view draws no link: the links between its cards are shown by no view of
    // it.
    let mut parts = BTreeSet::new();
    let mut links = BTreeSet::new();
    for view in views.iter().filter(|v| v.layout != Layout::Lanes) {
        let shown = select_with(graph, view, &unknown);
        parts.extend(shown.parts.iter().copied());
        if view.layout != Layout::Cards {
            links.extend(shown.links.iter().copied());
        }
    }
    let drawn = views.iter().any(|v| v.layout != Layout::Lanes);
    if !drawn || parts.len() < graph.parts.len() || links.len() < graph.links.len() {
        let mut id = String::from("all");
        let mut n = 1;
        while views.iter().any(|v| v.id == id) {
            n += 1;
            id = format!("all-{n}");
        }
        views.push(ViewSpec {
            id,
            title: String::from("All parts and links"),
            layout: Layout::Rows,
            rows: RowsBy::Layer,
            blocks: Vec::new(),
            carries: Vec::new(),
            r#where: BTreeMap::new(),
            hubs: None,
            collapse: None,
            region: None,
            group: None,
            apart: None,
            of: None,
            wrap: None,
            wrap_width: None,
            order: Vec::new(),
            route: Route::Layered,
            targets: None,
            cells: None,
            implicit: true,
            bind: None,
            cards: None,
        });
    }
    views
}

/// What a view shows of a graph: indices of parts and links, and the names links give that no
/// part has.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub parts: Vec<usize>,
    pub links: Vec<usize>,
    pub ghosts: Vec<String>,
    /// The regions drawn collapsed, then the groups. `parts` holds each region and none of the
    /// parts inside it, and no member of a group; `links` holds no link between two parts of one
    /// region or two members of one group.
    pub collapsed: Vec<Region>,
}

pub use metaspec_core::manifest::REGION_EDGES;

/// One box of what a view shows that stands for several parts: a collapsed region, or a group
/// (the parts of one block in no region, per value of a field).
#[derive(Debug, Clone, Default)]
pub struct Region {
    /// The region, an index of the graph's parts; none for a group, which is no part.
    pub part: Option<usize>,
    /// The id of the box: the region's part id, or `<block>` or `<block>=<items>` of a group,
    /// its items as `group_id_text` writes them (`#<n>` after it when a part, a name no part has
    /// or another box has that id).
    pub id: String,
    /// The block of a group; none for a region.
    pub block: Option<String>,
    /// The path a group is split by and the value of its members, their items joined with `, `,
    /// empty for none.
    pub by: Option<(String, String)>,
    /// The first line of the box's title: `<block>=<value>` (`#<n>` as the id), `<block> (no
    /// <by>)`, or the id.
    pub title: String,
    /// The shown parts inside the region through `in`, at any depth, or the members of the
    /// group, in the graph's order.
    pub inside: Vec<usize>,
    /// The shown links between two of the box's parts or a part and the region.
    pub links: Vec<usize>,
}

impl Region {
    /// Whether the box is a group.
    pub fn is_group(&self) -> bool {
        self.part.is_none()
    }
}

/// For each of `shown` (indices of the graph's parts) that sits `in` another of them: that one.
fn in_parents(graph: &Graph, shown: &[usize]) -> BTreeMap<usize, usize> {
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for &i in shown {
        index.entry(graph.parts[i].id.as_str()).or_insert(i);
    }
    shown
        .iter()
        .filter_map(|&i| {
            let holder = *index.get(graph.parts[i].inside.as_deref()?)?;
            (holder != i).then_some((i, holder))
        })
        .collect()
}

/// The parts `i` sits in through `in`, nearest first; a cycle is cut where it closes.
fn ancestors(parents: &BTreeMap<usize, usize>, i: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut cur = parents.get(&i).copied();
    while let Some(p) = cur {
        if p == i || out.contains(&p) {
            break;
        }
        out.push(p);
        cur = parents.get(&p).copied();
    }
    out
}

/// The regions of `shown` that `collapse` collapses, each with the parts inside it. A region is
/// a shown part that a shown part sits `in`; a region inside a collapsed region is inside its
/// box and not a region of its own.
///
/// A part whose id is [`REGION_EDGES`] is not collapsed: its view would take the id of the view
/// `<id>/edges` of a view with hubs. `metaspec pack check` names it (`view_region_edges`).
///
/// `all` passes through a root ([`metaspec_core::graph::collapse_roots`]): a part that holds
/// every other shown part is not collapsed, and the regions in no region but the roots are.
fn regions(graph: &Graph, shown: &[usize], collapse: &Collapse) -> Vec<Region> {
    let parents = in_parents(graph, shown);
    let roots = match collapse {
        Collapse::Every(_) => metaspec_core::graph::collapse_roots(&parents, shown),
        _ => Vec::new(),
    };
    let holders: BTreeSet<usize> = parents.values().copied().collect();
    let named: BTreeSet<usize> = holders
        .iter()
        .copied()
        .filter(|&r| {
            let part = &graph.parts[r];
            if part.id == REGION_EDGES {
                return false;
            }
            match collapse {
                Collapse::Every(_) => {
                    !roots.contains(&r) && ancestors(&parents, r).iter().all(|a| roots.contains(a))
                }
                Collapse::Parts(ids) => ids.contains(&part.id),
                Collapse::Blocks(c) => part.block.as_ref().is_some_and(|b| c.blocks.contains(b)),
            }
        })
        .collect();
    let outer: Vec<usize> = named
        .iter()
        .copied()
        .filter(|&r| !ancestors(&parents, r).iter().any(|a| named.contains(a)))
        .collect();
    let mut out: Vec<Region> = outer
        .iter()
        .map(|&part| Region {
            part: Some(part),
            id: graph.parts[part].id.clone(),
            title: graph.parts[part].id.clone(),
            ..Region::default()
        })
        .collect();
    for &i in shown {
        if let Some(k) = ancestors(&parents, i)
            .iter()
            .find_map(|a| outer.iter().position(|r| r == a))
        {
            out[k].inside.push(i);
        }
    }
    out.sort_by_key(|r| r.part);
    out
}

/// The value of a part's field `cards.summary` names: a scalar as text, else the empty text (no
/// value: the field absent, a list, a mapping, or an empty text). A group's `by` is a path read
/// by [`manifest::group_by_value`] (D353).
fn group_value(value: Option<&serde_json::Value>) -> String {
    match value {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

/// The groups of `shown` that `collapse` names, each with its members, in the order of their
/// first member. A member is a shown part of the group's block that sits `in` no shown part,
/// that no shown part sits `in`, that has no shown `per` host and that `apart` (the view's hubs)
/// does not name by `parts` or `blocks`. A group of one part, and a group whose id is
/// [`REGION_EDGES`], is not made.
fn groups(
    graph: &Graph,
    shown: &[usize],
    collapse: &Collapse,
    apart: Option<&Hubs>,
) -> Vec<Region> {
    let Collapse::Blocks(c) = collapse else {
        return Vec::new();
    };
    if c.groups.is_empty() {
        return Vec::new();
    }
    let parents = in_parents(graph, shown);
    let holders: BTreeSet<usize> = parents.values().copied().collect();
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for &i in shown {
        index.entry(graph.parts[i].id.as_str()).or_insert(i);
    }
    let mut out: Vec<Region> = Vec::new();
    let mut keys: Vec<(String, Option<Vec<String>>)> = Vec::new();
    for &i in shown {
        let part = &graph.parts[i];
        let Some(block) = &part.block else { continue };
        let Some(group) = c.groups.iter().find(|g| &g.block == block) else {
            continue;
        };
        let hosted = part
            .per
            .as_deref()
            .and_then(|h| index.get(h))
            .is_some_and(|&h| h != i);
        let hub = apart.is_some_and(|h| h.parts.contains(&part.id) || h.blocks.contains(block));
        if parents.contains_key(&i) || holders.contains(&i) || hosted || hub {
            continue;
        }
        let items = group
            .by
            .as_ref()
            .map(|path| manifest::group_by_items(&part.fields, path).unwrap_or_default());
        // A group is its block and its item list (D359), not the text of its id.
        let key = (block.clone(), items.clone());
        match keys.iter().position(|k| *k == key) {
            Some(k) => out[k].inside.push(i),
            None => {
                let id = match &items {
                    None => block.clone(),
                    Some(items) => format!("{block}={}", group_id_text(items)),
                };
                let by = group
                    .by
                    .as_ref()
                    .zip(items.as_ref())
                    .map(|(path, items)| (path.clone(), items.join(", ")));
                keys.push(key);
                out.push(Region {
                    part: None,
                    id,
                    block: Some(block.clone()),
                    by,
                    inside: vec![i],
                    ..Region::default()
                });
            }
        }
    }
    out.retain(|r| r.inside.len() > 1 && r.id != REGION_EDGES);
    out
}

/// The part of a group's box id after `<block>=` for its items (D359): one item is its text, so a
/// scalar keeps the id it had; two or more are their texts, each with `\` and `,` escaped by a
/// `\`, joined with `,`, so two lists have one id only when they are the same list. An id that
/// an earlier box took takes a number ([`name_groups`]).
fn group_id_text(items: &[String]) -> String {
    match items {
        [one] => one.clone(),
        _ => items
            .iter()
            .map(|s| s.replace('\\', "\\\\").replace(',', "\\,"))
            .collect::<Vec<_>>()
            .join(","),
    }
}

/// Gives each group an id no part, name a link gives that no part has, part id a finding names
/// that no part has (`unknown`), or earlier box has (`#2`, `#3`, ... after it), and its title.
fn name_groups(graph: &Graph, ghosts: &[String], unknown: &[String], collapsed: &mut [Region]) {
    let mut taken: BTreeSet<String> = graph.parts.iter().map(|p| p.id.clone()).collect();
    taken.extend(ghosts.iter().cloned());
    taken.extend(unknown.iter().cloned());
    for r in collapsed.iter_mut() {
        if r.is_group() {
            let mut number = String::new();
            if taken.contains(&r.id) {
                let mut n = 2;
                while taken.contains(&format!("{}#{n}", r.id)) {
                    n += 1;
                }
                number = format!("#{n}");
                r.id = format!("{}{number}", r.id);
            }
            r.title = match (&r.by, &r.block) {
                (Some((field, value)), Some(block)) if value.is_empty() => {
                    format!("{block} (no {field})")
                }
                (Some((_, value)), Some(block)) => format!("{block}={value}{number}"),
                _ => r.id.clone(),
            };
        }
        taken.insert(r.id.clone());
    }
}

/// The parts of the view's blocks (every part when it names none) that its `where` selects, and
/// the links its `carries` selects (exact names and prefixes `<p>*`; every link when it names
/// none) whose ends are both shown or are no part at all. Selection comes first: regions,
/// groups, the roll-up and wrap see only what it selects. The view of a region shows the region
/// and the parts inside it, the view of a group its members; a view with `collapse` shows a
/// collapsed region without the parts inside it, and no member of a group, which
/// [`Selection::collapsed`] lists.
pub fn select(graph: &Graph, view: &ViewSpec) -> Selection {
    select_with(graph, view, &[])
}

/// The part ids the findings name that no part of the graph has: a group's box takes none of
/// them, so no such finding is drawn on it.
fn unknown_subjects(graph: &Graph, findings: &[Finding]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for f in findings {
        if let Subject::Part(id) = f.subject()
            && graph.part(id).is_none()
            && !out.iter().any(|o| o == id)
        {
            out.push(id.to_string());
        }
    }
    out
}

/// [`select`], with the part ids findings name that no part has (see [`unknown_subjects`]).
fn select_with(graph: &Graph, view: &ViewSpec, unknown: &[String]) -> Selection {
    let shows_part = |part: &Part| {
        (view.blocks.is_empty()
            || part
                .block
                .as_ref()
                .is_some_and(|b| view.blocks.iter().any(|v| v == b)))
            && manifest::where_selects(&view.r#where, &part.fields)
    };
    let mut parts: Vec<usize> = (0..graph.parts.len())
        .filter(|&i| shows_part(&graph.parts[i]))
        .collect();
    if let Some(region) = &view.region {
        let parents = in_parents(graph, &parts);
        let r = parts
            .iter()
            .copied()
            .find(|&i| &graph.parts[i].id == region);
        parts.retain(|&i| Some(i) == r || r.is_some_and(|r| ancestors(&parents, i).contains(&r)));
    }
    if let Some(members) = &view.group {
        parts.retain(|&i| members.contains(&graph.parts[i].id));
    }
    let mut collapsed = match &view.collapse {
        Some(collapse) => {
            let mut out = regions(graph, &parts, collapse);
            let apart = view.hubs.as_ref().or(view.apart.as_ref());
            out.extend(groups(graph, &parts, collapse, apart));
            out
        }
        None => Vec::new(),
    };
    let shown = |name: &str| parts.iter().any(|&i| graph.parts[i].id == name);
    let exists = |name: &str| graph.parts.iter().any(|p| p.id == name);
    let mut links = Vec::new();
    let mut ghosts: Vec<String> = Vec::new();
    for (i, link) in graph.links.iter().enumerate() {
        if !manifest::carries_selects(&view.carries, link.carries.as_deref()) {
            continue;
        }
        let ends = [link.from.as_deref(), link.to.as_deref()];
        let fine = ends.iter().all(|end| match end {
            Some(name) => shown(name) || !exists(name),
            None => true,
        });
        if !fine {
            continue;
        }
        let region_of = |end: Option<&str>| {
            collapsed.iter().position(|r| {
                end.is_some_and(|name| {
                    r.part.is_some_and(|p| graph.parts[p].id == name)
                        || r.inside.iter().any(|&k| graph.parts[k].id == name)
                })
            })
        };
        if let (Some(a), Some(b)) = (region_of(ends[0]), region_of(ends[1]))
            && a == b
        {
            collapsed[a].links.push(i);
            continue;
        }
        links.push(i);
        for end in ends {
            let name = end.unwrap_or("?");
            if !exists(name) && !ghosts.iter().any(|g| g == name) {
                ghosts.push(name.to_string());
            }
        }
    }
    name_groups(graph, &ghosts, unknown, &mut collapsed);
    let hidden: BTreeSet<usize> = collapsed
        .iter()
        .flat_map(|r| r.inside.iter().copied())
        .collect();
    parts.retain(|i| !hidden.contains(i));
    Selection {
        parts,
        links,
        ghosts,
        collapsed,
    }
}

/// Lays out one view of a graph. `findings` is the check result of the document; a finding's
/// number is its position in that list, from 1.
pub fn layout(graph: &Graph, view: &ViewSpec, style: &Style, findings: &[Finding]) -> Scene {
    layout_in(graph, view, style, findings, None)
}

/// [`layout`], with the documents the parts may nest and where in the nesting the graph is
/// drawn ([`nests::layout_nesting`]); none nests nothing.
pub(crate) fn layout_in(
    graph: &Graph,
    view: &ViewSpec,
    style: &Style,
    findings: &[Finding],
    within: Option<&nests::Within>,
) -> Scene {
    if view.layout == Layout::Lanes {
        let mut scene = lanes::layout(graph, view, style, findings);
        stamp(&mut scene, graph, view);
        return scene;
    }
    if view.layout == Layout::Cards {
        let mut scene = cards::layout(graph, view, style, findings);
        stamp(&mut scene, graph, view);
        return scene;
    }
    let selection = select_with(graph, view, &unknown_subjects(graph, findings));
    if selection.collapsed.is_empty() {
        return draw(graph, view, style, findings, &selection, None, within);
    }
    let folded = fold(graph, &selection);
    draw(
        &folded.graph,
        view,
        style,
        findings,
        &folded.selection,
        Some((&selection, &folded)),
        within,
    )
}

/// A graph and what a view shows of it with each collapsed region's border links rolled up.
struct Folded {
    /// The graph with one link more per rolled-up edge, after its own links.
    graph: Graph,
    /// What the view shows, with the rolled-up links in place of the links they stand for.
    selection: Selection,
    /// By the index of a rolled-up link: the links it stands for.
    rolled: BTreeMap<usize, Vec<usize>>,
}

/// The drawn ends of a link and its name: what a rolled-up edge is one per.
type Ends = (Option<String>, Option<String>, Option<String>);

/// Rolls up the links of what a view shows that end at a collapsed region, a part inside one or
/// a member of a group: such a link is drawn from or to the box, and the links with the same two
/// ends and name are one link, `<from>-><to>:<name>` of the ends drawn.
///
/// Each group box is a part of the folded graph, after the graph's own parts: its id, the
/// group's block and no fields. The folded selection lists it where its first member was, so
/// everything after the fold draws it as a part.
fn fold(graph: &Graph, sel: &Selection) -> Folded {
    let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
    for r in &sel.collapsed {
        if let Some(p) = r.part {
            owner.insert(graph.parts[p].id.as_str(), r.id.as_str());
        }
        for &i in &r.inside {
            owner.insert(graph.parts[i].id.as_str(), r.id.as_str());
        }
    }
    let mut out = graph.clone();
    let mut selection = sel.clone();
    selection.links.clear();
    // By the index of a group's first member: the index of its box in the folded graph.
    let mut boxes: BTreeMap<usize, usize> = BTreeMap::new();
    for r in sel.collapsed.iter().filter(|r| r.is_group()) {
        out.parts.push(Part {
            id: r.id.clone(),
            block: r.block.clone(),
            kind: None,
            fields: Default::default(),
            inside: None,
            per: None,
            on_border: false,
            markers: Vec::new(),
            nests: None,
        });
        boxes.insert(r.inside[0], out.parts.len() - 1);
    }
    if !boxes.is_empty() {
        let shown: BTreeSet<usize> = sel.parts.iter().copied().collect();
        selection.parts = (0..graph.parts.len())
            .flat_map(|i| [shown.contains(&i).then_some(i), boxes.get(&i).copied()])
            .flatten()
            .collect();
    }
    let mut rolled: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut groups: BTreeMap<Ends, usize> = BTreeMap::new();
    for &li in &sel.links {
        let link = &graph.links[li];
        let end = |name: &Option<String>| {
            let drawn = name.as_deref().and_then(|n| owner.get(n));
            (
                drawn.is_some(),
                drawn.map_or_else(|| name.clone(), |&r| Some(r.to_string())),
            )
        };
        let ((af, from), (at, to)) = (end(&link.from), end(&link.to));
        if !af && !at {
            selection.links.push(li);
            continue;
        }
        let key = (from.clone(), to.clone(), link.carries.clone());
        if let Some(&k) = groups.get(&key) {
            rolled.entry(k).or_default().push(li);
            continue;
        }
        let shown = |v: &Option<String>| v.clone().unwrap_or_else(|| String::from("?"));
        out.links.push(metaspec_core::graph::Link {
            id: format!("{}->{}:{}", shown(&from), shown(&to), shown(&link.carries)),
            from,
            to,
            carries: link.carries.clone(),
            fields: Default::default(),
            added_by: None,
            markers: Vec::new(),
        });
        let k = out.links.len() - 1;
        groups.insert(key, k);
        rolled.insert(k, vec![li]);
        selection.links.push(k);
    }
    // A rolled-up link keeps the `added_by` its links share, none when they differ (D213).
    for (&k, members) in &rolled {
        let first = &graph.links[members[0]].added_by;
        if members.iter().all(|&li| &graph.links[li].added_by == first) {
            out.links[k].added_by = first.clone();
        }
    }
    Folded {
        graph: out,
        selection,
        rolled,
    }
}

/// The text of a collapsed region's box: its parts inside, and its findings inside when it has.
fn region_lines(parts: usize, findings: usize) -> Vec<String> {
    let mut lines = vec![if parts == 1 {
        String::from("1 part inside")
    } else {
        format!("{parts} parts inside")
    }];
    if findings > 0 {
        lines.push(if findings == 1 {
            String::from("1 finding inside")
        } else {
            format!("{findings} findings inside")
        });
    }
    lines
}

/// The text of a group's box: its parts, and its findings inside when it has.
fn group_lines(parts: usize, findings: usize) -> Vec<String> {
    let mut lines = region_lines(parts, findings);
    lines[0] = format!("{parts} parts");
    lines
}

/// Lays out what a view shows. With `folded`, the selection before the fold and the fold: the
/// collapsed regions' boxes and the rolled-up edges say what they stand for.
fn draw(
    graph: &Graph,
    view: &ViewSpec,
    style: &Style,
    findings: &[Finding],
    selection: &Selection,
    folded: Option<(&Selection, &Folded)>,
    within: Option<&nests::Within>,
) -> Scene {
    let (by_part, by_link) = numbers(findings);
    let mut marked = by_link.clone();
    // Per collapsed region and group: the box, the lines of its text and its findings inside.
    let mut regions: Vec<(&Region, Vec<String>, Vec<usize>)> = Vec::new();
    if let Some((before, f)) = folded {
        for (&k, members) in &f.rolled {
            let mut ns: Vec<usize> = members
                .iter()
                .filter_map(|&li| by_link.get(graph.links[li].id.as_str()))
                .flatten()
                .copied()
                .collect();
            ns.sort_unstable();
            marked.insert(graph.links[k].id.as_str(), ns);
        }
        for r in &before.collapsed {
            let mut ns: Vec<usize> = r
                .inside
                .iter()
                .filter_map(|&i| by_part.get(graph.parts[i].id.as_str()))
                .chain(
                    r.links
                        .iter()
                        .filter_map(|&li| by_link.get(graph.links[li].id.as_str())),
                )
                .flatten()
                .copied()
                .collect();
            ns.sort_unstable();
            ns.dedup();
            let lines = if r.is_group() {
                group_lines(r.inside.len(), ns.len())
            } else {
                region_lines(r.inside.len(), ns.len())
            };
            regions.push((r, lines, ns));
        }
    }
    let base = view.of.as_deref().unwrap_or(&view.id);
    let mut scene = if view.layout == Layout::Matrix {
        let rolled = |id: &str| folded.and_then(|(_, f)| rolled_link(graph, f, &regions, id));
        matrix::layout(
            graph,
            view,
            style,
            findings,
            selection,
            (&marked, &rolled),
            (&regions, base),
        )
    } else {
        let counts: BTreeMap<usize, usize> = folded
            .map(|(_, f)| f.rolled.iter().map(|(&k, m)| (k, m.len())).collect())
            .unwrap_or_default();
        let (kept, mut elision) = elide(graph, view, selection, style, &marked, &counts);
        elision.counts = counts;
        if folded.is_some() {
            for (r, lines, _) in &regions {
                elision.lines.insert(r.id.clone(), lines.clone());
            }
        }
        // The drawings of the documents the shown parts nest, each in a room of its size.
        let inner = within.map_or_else(BTreeMap::new, |w| w.drawings(graph, &kept, style));
        for (id, (scene, name)) in &inner {
            elision
                .lines
                .entry(id.clone())
                .or_default()
                .push(format!("nests {name}"));
            elision
                .rooms
                .insert(id.clone(), (scene.width, scene.height));
        }
        let mut scene = match view.layout {
            Layout::Nested => nested::layout(graph, style, &kept, &marked, &elision),
            _ => rows::layout(graph, view, style, &kept, &marked, &elision),
        };
        place_badges(&mut scene, graph, style, &elision);
        if !inner.is_empty() {
            nests::place(&mut scene, graph, inner, &elision);
        }
        if let Some((_, f)) = folded {
            for b in scene.boxes.iter_mut().filter(|b| !b.ghost) {
                let Some((r, lines, ns)) = regions.iter().find(|(r, _, _)| r.id == b.id) else {
                    continue;
                };
                b.collapsed = Some(collapsed_box(graph, r, lines, ns, base, &mut b.title));
            }
            // A rolled-up link, drawn as an edge or as a badge, names the links it stands for.
            for e in &mut scene.edges {
                if let Some((n, ids, title)) = rolled_link(graph, f, &regions, &e.id) {
                    (e.count, e.links, e.title) = (Some(n), ids, title);
                    // A direct edge weighs the links it stands for.
                    if e.weight.is_some() {
                        e.weight = Some(n);
                    }
                }
            }
            for b in &mut scene.badges {
                if let Some((n, ids, title)) = rolled_link(graph, f, &regions, &b.id) {
                    (b.count, b.links, b.title) = (Some(n), ids, title);
                }
            }
        }
        attach(&mut scene, findings);
        scene.legend = legend(&scene, style);
        scene
    };
    stamp(&mut scene, graph, view);
    scene
}

/// Writes a scene's format, document and view.
fn stamp(scene: &mut Scene, graph: &Graph, view: &ViewSpec) {
    scene.format = scene::FORMAT.to_string();
    scene.document = graph.document.clone();
    scene.view = SceneView {
        id: view.id.clone(),
        title: view.title.clone(),
        layout: view.layout.as_str().to_string(),
        implicit: view.implicit,
        edges_of: view.edges_of().map(String::from),
    };
}

/// The legend of a scene: what each colour of its boxes stands for.
pub(crate) fn legend_of(scene: &Scene, style: &Style) -> Vec<LegendEntry> {
    legend(scene, style)
}

/// A collapsed region or group, as the layout reads it: the box, the lines of its text and the
/// numbers of its findings inside.
type Boxed<'a> = (&'a Region, Vec<String>, Vec<usize>);

/// What the box (or the head of a matrix) of a collapsed region or group holds; `title`, the
/// hover text of the part drawn for it, says what it stands for and which view draws its parts.
fn collapsed_box(
    graph: &Graph,
    r: &Region,
    lines: &[String],
    ns: &[usize],
    base: &str,
    title: &mut String,
) -> scene::Collapsed {
    let drill = format!("{base}/{}", r.id);
    let members: Vec<String> = if r.is_group() {
        r.inside
            .iter()
            .map(|&i| graph.parts[i].id.clone())
            .collect()
    } else {
        Vec::new()
    };
    if r.is_group() {
        // A group's box is no part: its title names the group and its members.
        *title = format!(
            "{}\n{}\n{}, drawn in the view {drill}",
            r.title,
            members.join("\n"),
            lines.join(", ")
        );
    } else {
        title.push_str(&format!(
            "\n{}, drawn in the view {drill}",
            lines.join(", ")
        ));
    }
    scene::Collapsed {
        parts: r.inside.len(),
        view: drill,
        findings: ns.to_vec(),
        members,
        by: r.by.as_ref().map(|(field, value)| scene::By {
            field: field.clone(),
            value: value.clone(),
        }),
        summary: None,
        sequences: Vec::new(),
    }
}

/// For the rolled-up link `id` of a fold: the number of links it stands for, their ids and its
/// hover text. None for a link that is not rolled up.
fn rolled_link(
    graph: &Graph,
    f: &Folded,
    regions: &[Boxed<'_>],
    id: &str,
) -> Option<(usize, Vec<String>, String)> {
    let region_box = |id: Option<&str>| {
        regions
            .iter()
            .any(|(r, _, _)| !r.is_group() && Some(r.id.as_str()) == id)
    };
    let (&k, members) = f.rolled.iter().find(|(k, _)| graph.links[**k].id == id)?;
    let ids: Vec<String> = members
        .iter()
        .map(|&li| graph.links[li].id.clone())
        .collect();
    let link = &graph.links[k];
    let what = if region_box(link.from.as_deref()) || region_box(link.to.as_deref()) {
        "across the border of a collapsed region"
    } else {
        "of the parts of a group"
    };
    let title = format!(
        "{} {what}:\n{}",
        if ids.len() == 1 {
            String::from("1 link")
        } else {
            format!("{} links", ids.len())
        },
        ids.join("\n")
    );
    Some((ids.len(), ids, title))
}

/// What a view's hubs and collapsed regions change in its drawing: the hubs, drawn once and
/// apart, and per caller the links to a hub drawn as badges on the caller's box; the number of
/// links a rolled-up edge stands for, and the lines of a collapsed region's box.
#[derive(Debug, Clone, Default)]
pub struct Elision {
    /// The hubs, indices of the graph's parts.
    pub hubs: BTreeSet<usize>,
    /// By the id of the caller's box (a part, or a name no part has): its badges, in the order
    /// of the links, each the link's index and the badge's widths.
    pub badges: BTreeMap<String, Vec<(usize, BadgeW)>>,
    /// By the index of a rolled-up link: the number of links it stands for.
    pub counts: BTreeMap<usize, usize>,
    /// By the id of a collapsed region's box: the lines its text adds.
    pub lines: BTreeMap<String, Vec<String>>,
    /// By the id of the box of a part that nests a document: the width and height of the room
    /// its box reserves for the nested drawing, below its text and badges (D461).
    pub rooms: BTreeMap<String, (f64, f64)>,
}

impl Elision {
    /// The label of the edge of link `li`: its name in the pack's words, and `×<n>` when it
    /// stands for n links, two or more.
    pub fn label(&self, li: usize, link: &metaspec_core::graph::Link, style: &Style) -> String {
        counted(link_label(link, style), self.counts.get(&li))
    }

    /// The lines a box's text adds: for a collapsed region, its parts and findings inside.
    pub fn lines(&self, id: &str) -> Vec<String> {
        self.lines.get(id).cloned().unwrap_or_default()
    }

    /// The widths of the badges on the box `id`.
    pub fn widths(&self, id: &str) -> Vec<BadgeW> {
        self.badges
            .get(id)
            .map(|b| b.iter().map(|&(_, w)| w).collect())
            .unwrap_or_default()
    }

    /// Makes the room of a nested drawing in the box `id`, after its badges ([`grow`]): the box
    /// is at least as wide as the room and as much taller as the room is high. Nothing for a
    /// box without one.
    pub fn reserve(&self, card: &mut Card, id: &str) {
        if let Some(&(w, h)) = self.rooms.get(id) {
            card.w = card.w.max(w).ceil();
            card.h += h;
        }
    }
}

/// The widths of a badge: `w` with its whole label and the marks of its findings, and `min`, the
/// least it is cut to: its marks, its padding and `…` ([`badge_min`], D325).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BadgeW {
    pub w: f64,
    pub min: f64,
}

/// Height of a badge, as of an edge label.
pub const BADGE_H: f64 = 18.0;
/// Space between two badges, across and down.
pub const BADGE_GAP: f64 = 4.0;

/// The hubs of a view in what it shows: each shown part with at least `in_degree` incoming
/// links the view shows, each part `parts` names and each part of a block `blocks` names.
pub fn hubs_of(graph: &Graph, view: &ViewSpec, sel: &Selection) -> BTreeSet<usize> {
    let Some(hubs) = &view.hubs else {
        return BTreeSet::new();
    };
    let mut degree: BTreeMap<&str, usize> = BTreeMap::new();
    for &li in &sel.links {
        if let Some(to) = graph.links[li].to.as_deref() {
            *degree.entry(to).or_default() += 1;
        }
    }
    sel.parts
        .iter()
        .copied()
        .filter(|&i| {
            let part = &graph.parts[i];
            hubs.in_degree
                .is_some_and(|n| degree.get(part.id.as_str()).copied().unwrap_or(0) >= n)
                || hubs.parts.contains(&part.id)
                || part.block.as_ref().is_some_and(|b| hubs.blocks.contains(b))
        })
        .collect()
}

/// The text of the badge of a link: the hub it goes to and its name in the pack's words.
pub fn badge_label(link: &metaspec_core::graph::Link, style: &Style) -> String {
    format!(
        "→ {} · {}",
        link.to.as_deref().unwrap_or("?"),
        link_label(link, style)
    )
}

/// A label with `×<n>` when it stands for n links, two or more.
fn counted(label: String, count: Option<&usize>) -> String {
    match count {
        Some(&n) if n > 1 => format!("{label} ×{n}"),
        _ => label,
    }
}

/// The links of what a view shows that it draws as badges: every link to a hub from a part that
/// is no hub (or from a name no part has). None without hubs.
pub fn elided(graph: &Graph, view: &ViewSpec, sel: &Selection) -> Vec<usize> {
    let hubs = hubs_of(graph, view, sel);
    let is_hub =
        |name: Option<&str>| name.is_some_and(|n| hubs.iter().any(|&i| graph.parts[i].id == n));
    sel.links
        .iter()
        .copied()
        .filter(|&li| {
            let link = &graph.links[li];
            is_hub(link.to.as_deref()) && !is_hub(link.from.as_deref())
        })
        .collect()
}

/// Splits what a view shows into the links drawn as edges and the elision: every link
/// [`elided`] names is a badge on its caller. Without hubs every link is an edge.
fn elide(
    graph: &Graph,
    view: &ViewSpec,
    sel: &Selection,
    style: &Style,
    marked: &BySubject<'_>,
    counts: &BTreeMap<usize, usize>,
) -> (Selection, Elision) {
    let hubs = hubs_of(graph, view, sel);
    if hubs.is_empty() {
        return (sel.clone(), Elision::default());
    }
    let elided = elided(graph, view, sel);
    let mut kept = sel.clone();
    kept.links.clear();
    let mut badges: BTreeMap<String, Vec<(usize, BadgeW)>> = BTreeMap::new();
    for &li in &sel.links {
        let link = &graph.links[li];
        if elided.contains(&li) {
            let empty = Vec::new();
            let marks = marked.get(link.id.as_str()).unwrap_or(&empty);
            let label = counted(badge_label(link, style), counts.get(&li));
            let w = BadgeW {
                w: label_width(&label, marks).ceil(),
                min: badge_min(marks),
            };
            badges
                .entry(link.from.clone().unwrap_or_else(|| String::from("?")))
                .or_default()
                .push((li, w));
        } else {
            kept.links.push(li);
        }
    }
    (
        kept,
        Elision {
            hubs,
            badges,
            ..Elision::default()
        },
    )
}

/// Rows of badges of `widths` left to right in `room`, wrapped before it is full; a badge
/// wider than `room` is cut ([`badge_w`]) and takes a row of its own.
pub fn badge_rows(widths: &[BadgeW], room: f64) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = 0.0;
    for (i, &w) in widths.iter().enumerate() {
        let w = badge_w(w, room);
        match rows.last_mut() {
            Some(row) if used + BADGE_GAP + w <= room => {
                row.push(i);
                used += BADGE_GAP + w;
            }
            _ => {
                rows.push(vec![i]);
                used = w;
            }
        }
    }
    rows
}

/// The height the badges of `widths` take in a box of width `w`.
pub fn badges_h(widths: &[BadgeW], w: f64) -> f64 {
    badge_rows(widths, w - 2.0 * PAD).len() as f64 * (BADGE_H + BADGE_GAP)
}

/// The least width of a badge with the marks of the findings `marks`: the marks, the padding of
/// a label and `…` (D325).
pub fn badge_min(marks: &[usize]) -> f64 {
    label_width("…", marks).ceil()
}

/// The width a badge takes in `room`: its whole width when it fits (D313), else cut to the room,
/// never below its least width (D325). A badge cut draws its label with `…` ([`svg`]).
pub fn badge_w(w: BadgeW, room: f64) -> f64 {
    w.w.min(room.max(w.min))
}

/// The least width of a box that holds badges of `widths` with `inset` on each side: the widest
/// least width of a badge (D325); a badge's whole label never widens a box (D313).
pub fn badges_least_w(widths: &[BadgeW], inset: f64) -> f64 {
    widths
        .iter()
        .map(|b| (b.min + 2.0 * inset).ceil())
        .fold(0.0, f64::max)
}

/// Makes room in a box's text for its badges: one row of badges more per row they take below
/// the text, in the box's width. A badge never widens its box with its label (D313); a box
/// narrower than a badge's marks, padding and `…` grows to hold them (D325).
pub fn grow(card: &mut Card, widths: &[BadgeW]) {
    if widths.is_empty() {
        return;
    }
    card.w = card.w.max(badges_least_w(widths, PAD));
    card.h += badges_h(widths, card.w);
}

/// Height of a box's text without its badges: the label and its lines, or the one line of a
/// part drawn inside its host by the layout `rows`.
fn text_h(b: &scene::SceneBox) -> f64 {
    if b.parent.is_some() && b.lines.is_empty() {
        rows::CHILD_H
    } else {
        PAD + LABEL_H + LINE_H * b.lines.len() as f64 + PAD - 4.0
    }
}

/// Puts each badge into its caller's box, below the box's text, and marks the hubs' boxes.
fn place_badges(scene: &mut Scene, graph: &Graph, style: &Style, elision: &Elision) {
    let mut placed: Vec<(usize, scene::Badge)> = Vec::new();
    for (caller, links) in &elision.badges {
        let Some(b) = scene.boxes.iter().find(|b| &b.id == caller) else {
            continue;
        };
        let widths: Vec<BadgeW> = links.iter().map(|&(_, w)| w).collect();
        let top = b.y + text_h(b) - 2.0;
        let room = b.w - 2.0 * PAD;
        for (r, row) in badge_rows(&widths, room).iter().enumerate() {
            let mut x = b.x + PAD;
            for &k in row {
                let (li, w) = links[k];
                let w = badge_w(w, room);
                let link = &graph.links[li];
                placed.push((
                    li,
                    scene::Badge {
                        id: link.id.clone(),
                        from: caller.clone(),
                        to: link.to.clone().unwrap_or_else(|| String::from("?")),
                        carries: link.carries.clone(),
                        label: counted(badge_label(link, style), elision.counts.get(&li)),
                        at: scene::Rect {
                            x: scene::round(x),
                            y: scene::round(top + r as f64 * (BADGE_H + BADGE_GAP)),
                            w: scene::round(w),
                            h: BADGE_H,
                        },
                        added_by: link.added_by.clone(),
                        findings: Vec::new(),
                        title: link_title(link),
                        count: None,
                        links: Vec::new(),
                        change: None,
                    },
                ));
                x += w + BADGE_GAP;
            }
        }
    }
    placed.sort_by_key(|(li, _)| *li);
    scene.badges = placed.into_iter().map(|(_, b)| b).collect();
    for b in &mut scene.boxes {
        b.hub = !b.ghost && elision.hubs.iter().any(|&i| graph.parts[i].id == b.id);
    }
}

/// Width of the mark of finding `n`.
pub fn mark_width(n: usize) -> f64 {
    text::width(&format!("!{n}"), 10.0, true) + 10.0
}

/// Space between a box's right edge and the right end of its first mark (D255).
const MARK_INSET: f64 = 6.0;
/// Space between two marks of one box.
const MARK_GAP: f64 = 3.0;

/// The width the marks of the findings `ns` take on a box, from its right edge to the left end
/// of its last mark: one mark per finding, placed from the top right corner (D255, [`attach`]).
pub fn marks_width(ns: &[usize]) -> f64 {
    if ns.is_empty() {
        return 0.0;
    }
    MARK_INSET + ns.iter().map(|&n| mark_width(n)).sum::<f64>() + MARK_GAP * (ns.len() - 1) as f64
}

/// The marks of the findings `ns` on a box whose right edge is at `right_edge` and whose top is
/// at `y`, right to left from its top right corner (D255).
pub(crate) fn box_marks(ns: &[usize], findings: &[Finding], right_edge: f64, y: f64) -> Vec<Mark> {
    let mut right = right_edge - MARK_INSET;
    let mut marks = Vec::new();
    for &n in ns {
        let w = mark_width(n);
        let f = &findings[n - 1];
        marks.push(Mark {
            finding: n,
            rule: f.rule.clone(),
            gate: f.gate,
            subject: f.subject.clone(),
            outcome: f.outcome,
            x: scene::round(right - w / 2.0),
            y: scene::round(y),
            w: scene::round(w),
        });
        right -= w + MARK_GAP;
    }
    marks
}

/// Numbers of findings by the id of their subject.
pub type BySubject<'a> = BTreeMap<&'a str, Vec<usize>>;

/// The findings of a part, a link and a ghost, by subject.
pub fn numbers(findings: &[Finding]) -> (BySubject<'_>, BySubject<'_>) {
    let mut parts: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut links: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, finding) in findings.iter().enumerate() {
        match finding.subject() {
            Subject::Part(id) => parts.entry(id).or_default().push(i + 1),
            Subject::Link(id) => links.entry(id).or_default().push(i + 1),
            Subject::Document => {}
        }
    }
    (parts, links)
}

/// Puts the numbers of the findings on the boxes, edges and badges they are about, and one mark
/// per finding on each: at the top right corner of a box, at the left of an edge's label or a
/// badge. An edge label and a badge have room for their marks ([`label_width`]).
fn attach(scene: &mut Scene, findings: &[Finding]) {
    let (parts, links) = numbers(findings);
    let mut marks = Vec::new();
    for b in &mut scene.boxes {
        let Some(ns) = parts.get(b.id.as_str()) else {
            continue;
        };
        b.findings = ns.clone();
        marks.extend(box_marks(ns, findings, b.x + b.w, b.y));
    }
    for e in &mut scene.edges {
        let ns = link_findings(&links, &e.id, &e.links);
        if ns.is_empty() {
            continue;
        }
        e.findings = ns.clone();
        let mut left = e.label_at.x + 3.0;
        for &n in &ns {
            let w = mark_width(n);
            marks.push(Mark {
                finding: n,
                rule: findings[n - 1].rule.clone(),
                gate: findings[n - 1].gate,
                subject: findings[n - 1].subject.clone(),
                outcome: findings[n - 1].outcome,
                x: scene::round(left + w / 2.0),
                y: scene::round(e.label_at.y + e.label_at.h / 2.0),
                w: scene::round(w),
            });
            left += w + 3.0;
        }
    }
    for badge in &mut scene.badges {
        let ns = link_findings(&links, &badge.id, &badge.links);
        if ns.is_empty() {
            continue;
        }
        badge.findings = ns.clone();
        let mut left = badge.at.x + 3.0;
        for &n in &ns {
            let w = mark_width(n);
            marks.push(Mark {
                finding: n,
                rule: findings[n - 1].rule.clone(),
                gate: findings[n - 1].gate,
                subject: findings[n - 1].subject.clone(),
                outcome: findings[n - 1].outcome,
                x: scene::round(left + w / 2.0),
                y: scene::round(badge.at.y + badge.at.h / 2.0),
                w: scene::round(w),
            });
            left += w + 3.0;
        }
    }
    marks.sort_by_key(|m| m.finding);
    scene.marks = marks;
}

/// The findings of the link `id`, or, for a rolled-up link, of the links `members` it stands for.
fn link_findings(links: &BySubject<'_>, id: &str, members: &[String]) -> Vec<usize> {
    if members.is_empty() {
        return links.get(id).cloned().unwrap_or_default();
    }
    let mut all: Vec<usize> = members
        .iter()
        .filter_map(|l| links.get(l.as_str()))
        .flatten()
        .copied()
        .collect();
    all.sort_unstable();
    all
}

/// The width of an edge label with room for the marks of its findings.
pub fn label_width(label: &str, marks: &[usize]) -> f64 {
    text::width(label, 11.0, false) + 14.0 + marks.iter().map(|&n| mark_width(n) + 3.0).sum::<f64>()
}

/// What each colour of the scene stands for, in the order the boxes first show it.
fn legend(scene: &Scene, style: &Style) -> Vec<LegendEntry> {
    let mut out: Vec<LegendEntry> = Vec::new();
    for b in &scene.boxes {
        let block = match (&b.block, b.ghost) {
            (_, true) => None,
            (Some(block), _) => Some(style.word(block)),
            (None, _) => Some(String::from("no block")),
        };
        match out.iter_mut().find(|e| e.label == b.group) {
            Some(entry) => {
                if let Some(block) = block
                    && !entry.blocks.contains(&block)
                {
                    entry.blocks.push(block);
                }
            }
            None => out.push(LegendEntry {
                label: b.group.clone(),
                colour: b.colour.clone(),
                icon: b.icon.clone(),
                blocks: block.into_iter().collect(),
            }),
        }
    }
    out
}

/// The text of a part's box: its label, lines and hover text, and its width and height.
pub struct Card {
    pub label: String,
    pub lines: Vec<String>,
    pub title: String,
    pub w: f64,
    pub h: f64,
}

pub const PAD: f64 = 10.0;
pub const LABEL_H: f64 = 18.0;
pub const LINE_H: f64 = 15.0;
pub const ICON: f64 = 16.0;
pub const MIN_W: f64 = 112.0;

/// The box text of a part. `noted` adds a line per containment the layout does not draw.
pub fn card(part: &Part, style: &Style, noted: &[String]) -> Card {
    let block = style.block(part.block.as_deref());
    let mut first = match &part.block {
        Some(name) => style.word(name),
        None => String::from("no block"),
    };
    if let Some(kind) = &part.kind {
        first.push_str(" · ");
        first.push_str(kind);
    }
    let mut lines = vec![first];
    lines.extend(noted.iter().cloned());
    if !part.markers.is_empty() {
        let names: Vec<&str> = part.markers.iter().map(|m| m.path.as_str()).collect();
        lines.push(format!("varies: {}", names.join(", ")));
    }
    if part.on_border {
        lines.push(String::from("on the border"));
    }
    let mut title = format!(
        "{} (block {})",
        part.id,
        part.block.as_deref().unwrap_or("none")
    );
    title.push_str(&format!(", {}", block.group));
    for (key, value) in &part.fields {
        title.push_str(&format!("\n{key}: {}", text::value(value)));
    }
    for marker in &part.markers {
        title.push_str(&format!(
            "\nvaries {}: {} over {}",
            marker.path,
            text::value(&marker.value),
            text::value(&marker.vary)
        ));
    }
    let icon = if block.icon.is_some() {
        ICON + 6.0
    } else {
        0.0
    };
    let w = lines
        .iter()
        .map(|l| text::width(l, 11.0, false))
        .fold(text::width(&part.id, 13.0, true) + icon, f64::max)
        + 2.0 * PAD;
    let h = PAD + LABEL_H + LINE_H * lines.len() as f64 + PAD - 4.0;
    Card {
        label: part.id.clone(),
        lines,
        title,
        w: w.max(MIN_W).ceil(),
        h,
    }
}

/// The box text of a ghost: a name a link gives that no part has.
pub fn ghost_card(name: &str) -> Card {
    let lines = vec![String::from("no part has this name")];
    let w = (text::width(name, 13.0, true).max(text::width(&lines[0], 11.0, false)) + 2.0 * PAD)
        .max(MIN_W)
        .ceil();
    Card {
        label: name.to_string(),
        title: format!("{name}: a link names it, and no part of the document has this name"),
        lines,
        w,
        h: PAD + LABEL_H + LINE_H + PAD - 4.0,
    }
}

/// A box of a scene at `(x, y)` with the text of `card`.
pub fn scene_box(
    part: Option<&Part>,
    id: &str,
    card: &Card,
    style: &Style,
    at: (f64, f64, f64, f64),
) -> SceneBox {
    let block = part.and_then(|p| p.block.clone());
    let (colour, icon, group, ghost) = match part {
        Some(p) => {
            let s = style.block(p.block.as_deref());
            (s.colour, s.icon, s.group, false)
        }
        None => (
            String::from("slate"),
            None,
            String::from("a name no part has"),
            true,
        ),
    };
    SceneBox {
        id: id.to_string(),
        block,
        label: card.label.clone(),
        lines: card.lines.clone(),
        colour,
        icon,
        group,
        x: scene::round(at.0),
        y: scene::round(at.1),
        w: scene::round(at.2),
        h: scene::round(at.3),
        parent: None,
        container: false,
        on_border: part.is_some_and(|p| p.on_border),
        ghost,
        hub: false,
        collapsed: None,
        focus: None,
        members: Vec::new(),
        findings: Vec::new(),
        title: card.title.clone(),
        nested: None,
        change: None,
    }
}

/// The hover text of a link.
pub fn link_title(link: &metaspec_core::graph::Link) -> String {
    let mut title = link.id.clone();
    if let Some(by) = &link.added_by {
        title.push_str(&format!("\nadded by {by}"));
    }
    for (key, value) in &link.fields {
        title.push_str(&format!("\n{key}: {}", text::value(value)));
    }
    for marker in &link.markers {
        title.push_str(&format!(
            "\nvaries {}: {} over {}",
            marker.path,
            text::value(&marker.value),
            text::value(&marker.vary)
        ));
    }
    title
}

/// The label of a link: its name in the pack's words, `?` when it names none.
pub fn link_label(link: &metaspec_core::graph::Link, style: &Style) -> String {
    match &link.carries {
        Some(c) => style.word(c),
        None => String::from("?"),
    }
}
