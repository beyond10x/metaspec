//! The data of one drawn document, format `metaspec-document/1`: the graph, the check of the
//! pack's tool, the findings with the views they are drawn in, and the scenes. `metaspec render`
//! writes it into its HTML pages; `metaspec docs build` into its generated pages.

use metaspec_core::graph::{self, Graph};
use metaspec_core::links::{self, Link};
use metaspec_core::manifest::{FocusSides, Shape, Table, Visibility};
use metaspec_core::pack::Pack;
use metaspec_core::tool::{self, Check, CheckState, Finding, Subject};
use metaspec_layout::nests::{Nests, layout_nesting};
use metaspec_layout::scene::Scene;
use metaspec_layout::{Style, ViewSpec, layout, views_of_checked};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

/// The format of a document's data.
pub const FORMAT: &str = "metaspec-document/1";

/// One finding as a page lists it.
#[derive(Debug, Clone, Serialize)]
pub struct Row {
    /// Its number, from 1, as its marks show it.
    pub n: usize,
    pub rule: String,
    pub gate: bool,
    pub subject: String,
    pub message: String,
    /// The views whose scene has a mark of it.
    pub drawn_in: Vec<String>,
    /// The tool did not run the rule on the document: no break of it. Not written when false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub not_run: bool,
    /// The finding's outcome (D615): no break of the rule. Not written when none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<tool::Outcome>,
}

/// The data of one document's page.
#[derive(Debug, Clone, Serialize)]
pub struct DocumentPage {
    pub format: &'static str,
    pub pack: String,
    pub title: String,
    pub visibility: &'static str,
    pub class: String,
    pub class_title: String,
    pub document: String,
    pub name: String,
    /// The file of the page relative to the output directory, without its extension.
    pub page: String,
    pub check: Check,
    pub findings: Vec<Row>,
    pub graph: Graph,
    pub scenes: Vec<Scene>,
    /// On a focus page: one table per table of the class whose part field `at` holds a
    /// non-empty list of records on the page's part, `{title, at, key, columns, rows}`. Not
    /// written when empty, as on every document page.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<Value>,
    /// On a focus page drawn in the layout `sides`: the focus pages it ends with links to. Not
    /// written otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<Selector>,
    /// On a document page: the links of its class with the document put in (D327, D330). Not
    /// written when empty, as on every focus page.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    /// The focus pages of its parts, in the order of the parts; not part of its data.
    #[serde(skip)]
    pub focus: Vec<Focus>,
}

/// The focus page of one part of a document: the part, every part one link away in either
/// direction and the links among them, drawn in the layout `sides` when the class has `sides`,
/// else in the layout of the document's first view that is neither lanes nor cards.
#[derive(Debug, Clone)]
pub struct Focus {
    /// The part's id.
    pub part: String,
    /// The page's data, `metaspec-document/1`: the graph of the neighbourhood, its one scene
    /// (the view [`FOCUS_VIEW`]), and the findings that scene marks, numbered as on the
    /// document's page. Its `page` is `<document's page>/focus/<name>`.
    pub page: DocumentPage,
}

/// The links a focus page in the layout `sides` ends with (D229): the parts of the document that
/// hold other parts by `in` (its regions), then the parts held by this part's region (the part
/// itself when it holds parts, else the part that holds it), each in the document's order and
/// only when it has a focus page; `region` is that region, none for a part in no region.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Selector {
    pub regions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    pub members: Vec<String>,
}

/// The id of the one view of a focus page.
pub const FOCUS_VIEW: &str = "focus";

/// One document class with the pages of its drawn documents.
pub struct ClassIndex {
    pub class: String,
    pub title: String,
    pub shape: Shape,
    pub documents: usize,
    pub pages: Vec<DocumentPage>,
}

/// Every drawn document of a pack.
pub struct Drawn {
    pub classes: Vec<ClassIndex>,
}

/// The word of a pack's visibility.
pub fn visibility(pack: &Pack) -> &'static str {
    match pack.manifest.visibility {
        Visibility::Public => "public",
        Visibility::Private => "private",
    }
}

/// The file stem of a path, with every character but letters, digits, `-` and `_` as `-`.
pub fn file_stem(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    stem.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// The page names of the documents of one class: `<dir>/<stem>`, `-<n>` appended to a repeat.
pub fn page_names(dir: &str, paths: &[&str]) -> Vec<String> {
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for path in paths {
        let stem = file_stem(path);
        let mut name = format!("{dir}/{stem}");
        let mut n = 1;
        while taken.contains(&name) || stem == "index" && n == 1 {
            n += 1;
            name = format!("{dir}/{stem}-{n}");
        }
        taken.insert(name.clone());
        out.push(name);
    }
    out
}

/// The id of a document as its page path names it (D377): the last segment of its page name from
/// [`page_names`], without an extension.
pub fn page_id(page: &str) -> &str {
    let last = page.rsplit('/').next().unwrap_or(page);
    last.strip_suffix(".html").unwrap_or(last)
}

/// Reads every document of a `parts-links/1` class, runs the tool's check where the pack is
/// trusted, and lays out each view. `dir_of` names the directory of a class's pages.
pub fn build(
    pack: &Pack,
    state: Option<&Path>,
    deadline: Duration,
    dir_of: &dyn Fn(&str) -> String,
) -> Drawn {
    let style = Style::of_pack(pack);
    // The documents a part may nest, by digest: none for a pack without `nests` (D460).
    let nests = Nests::of_pack(pack);
    let mut classes = Vec::new();
    for (class, documents) in pack.manifest.documents.iter().zip(&pack.documents) {
        let mut pages = Vec::new();
        if class.shape == Shape::PartsLinks {
            let readable: Vec<_> = documents.iter().filter(|d| d.value.is_some()).collect();
            let paths: Vec<&str> = readable.iter().map(|d| d.path.as_str()).collect();
            let names = page_names(&dir_of(&class.class), &paths);
            for (document, page) in readable.into_iter().zip(names) {
                let Some(value) = &document.value else {
                    continue;
                };
                let blocks = pack.manifest.blocks();
                let graph = graph::read_with_aliases(
                    class,
                    &document.path,
                    value,
                    &blocks.fields(),
                    &blocks.aliases,
                );
                let mut check = tool::check(pack, &document.path, Some(&graph), state, deadline);
                // A digest no document has is metaspec's own finding, after the tool's (D464).
                if let Some(result) = check.result.as_mut() {
                    result.findings.extend(nests.findings(&graph));
                }
                let findings = check.findings().to_vec();
                let views = views_of_checked(class, &graph, &findings);
                let scenes: Vec<Scene> = views
                    .iter()
                    .map(|view| {
                        if nests.documents.is_empty() {
                            layout(&graph, view, &style, &findings)
                        } else {
                            let own = document.digest.as_deref();
                            layout_nesting(&graph, view, &style, &findings, &nests, own)
                        }
                    })
                    .collect();
                let rows = findings
                    .iter()
                    .enumerate()
                    .map(|(i, f)| Row {
                        n: i + 1,
                        rule: f.rule.clone(),
                        gate: f.gate,
                        subject: f.subject.clone(),
                        message: f.message.clone(),
                        drawn_in: scenes
                            .iter()
                            .filter(|s| match f.subject() {
                                Subject::Document => false,
                                _ => s.marked().contains(&(i + 1)),
                            })
                            .map(|s| s.view.id.clone())
                            .collect(),
                        not_run: f.not_run,
                        outcome: f.outcome,
                    })
                    .collect();
                let put = links::of_document(&class.links, &document.path, page_id(&page));
                let mut drawn = DocumentPage {
                    format: FORMAT,
                    pack: pack.manifest.pack.clone(),
                    title: pack.manifest.title.clone(),
                    visibility: visibility(pack),
                    class: class.class.clone(),
                    class_title: class.title.clone(),
                    document: document.path.clone(),
                    name: graph.name.clone(),
                    page,
                    check,
                    findings: rows,
                    graph,
                    scenes,
                    tables: Vec::new(),
                    selector: None,
                    links: put,
                    focus: Vec::new(),
                };
                // A focus page draws in the layout `sides` when the class says so (D223), else in
                // the first view that is neither lanes nor cards (D248): lanes draw paths and
                // cards no link, not a neighbourhood.
                let first = views.iter().find(|v| v.layout.draws_focus());
                let draw = match (class.focus_sides(), first) {
                    (Some(sides), _) => Some(Draw::Sides(
                        sides,
                        class.sides_bound_view().and_then(|v| v.wrap_width),
                    )),
                    (None, Some(first)) => Some(Draw::View(first)),
                    (None, None) => None,
                };
                if let (Some(min), Some(draw)) = (class.focus_min_links(), draw) {
                    drawn.focus = focus_pages(&drawn, draw, &style, &findings, min, &class.tables);
                }
                pages.push(drawn);
            }
        }
        classes.push(ClassIndex {
            class: class.class.clone(),
            title: class.title.clone(),
            shape: class.shape,
            documents: documents.len(),
            pages,
        });
    }
    Drawn { classes }
}

/// The most bytes of a focus page's file name before `-<n>`: far below the 255 of a file system.
pub const FOCUS_NAME_MAX: usize = 100;

/// The names the docs site takes for the index of a directory, in any case: `index`, `readme`,
/// and `focus`, the name of the directory the focus pages lie in.
const FOCUS_NAME_RESERVED: &[&str] = &["index", "readme", "focus"];

/// The file names of the focus pages of the parts `ids`, in their order: each id with every
/// character but letters, digits, `-` and `_` as `-`, a leading `_` as `-` (the docs site builds
/// no file whose name starts with `_`), cut to [`FOCUS_NAME_MAX`] bytes; `-<n>` appended to a
/// name another one has already (ignoring case, as some disks do) and to `index`, `readme` and
/// `focus` in any case (a page of that name would stand for its directory on the docs site).
pub fn focus_names(ids: &[&str]) -> Vec<String> {
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for id in ids {
        let mut stem: String = id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        // Every character is ASCII now, so a cut at a byte is a cut at a character.
        stem.truncate(FOCUS_NAME_MAX);
        if let Some(rest) = stem.strip_prefix('_') {
            stem = format!("-{rest}");
        }
        if stem.is_empty() {
            stem = String::from("-");
        }
        let reserved = FOCUS_NAME_RESERVED.contains(&stem.to_ascii_lowercase().as_str());
        let mut name = stem.clone();
        let mut n = 1;
        while taken.contains(&name.to_ascii_lowercase()) || reserved && n == 1 {
            n += 1;
            name = format!("{stem}-{n}");
        }
        taken.insert(name.to_ascii_lowercase());
        out.push(name);
    }
    out
}

/// The number of links of `graph` with the part `id` at one end.
pub fn links_of(graph: &Graph, id: &str) -> usize {
    graph
        .links
        .iter()
        .filter(|l| l.from.as_deref() == Some(id) || l.to.as_deref() == Some(id))
        .count()
}

/// The neighbourhood of the part `id`: the part, every part one link away in either direction,
/// and the links of `graph` between two of them, each in the document's order. A link to a name
/// no part has brings no part. The containment groups and the border keep what lies inside;
/// the marked places of the document stay on its page.
pub fn neighbourhood(graph: &Graph, id: &str) -> Graph {
    let parts: BTreeSet<&str> = graph.parts.iter().map(|p| p.id.as_str()).collect();
    let mut near: BTreeSet<&str> = BTreeSet::from([id]);
    for l in &graph.links {
        if let (Some(from), Some(to)) = (l.from.as_deref(), l.to.as_deref()) {
            if from == id && parts.contains(to) {
                near.insert(to);
            }
            if to == id && parts.contains(from) {
                near.insert(from);
            }
        }
    }
    let inside = |end: &Option<String>| end.as_deref().is_some_and(|n| near.contains(n));
    Graph {
        format: graph.format.clone(),
        document: graph.document.clone(),
        class: graph.class.clone(),
        name: graph.name.clone(),
        parts: graph
            .parts
            .iter()
            .filter(|p| near.contains(p.id.as_str()))
            .cloned()
            .collect(),
        links: graph
            .links
            .iter()
            .filter(|l| inside(&l.from) && inside(&l.to))
            .cloned()
            .collect(),
        groups: graph
            .groups
            .iter()
            .filter(|g| near.contains(g.id.as_str()))
            .map(|g| graph::Group {
                members: g
                    .members
                    .iter()
                    .filter(|m| near.contains(m.as_str()))
                    .cloned()
                    .collect(),
                ..g.clone()
            })
            .filter(|g| !g.members.is_empty())
            .collect(),
        border: graph
            .border
            .iter()
            .filter(|b| near.contains(b.as_str()))
            .cloned()
            .collect(),
        markers: Vec::new(),
        unread: Vec::new(),
        sequences: Vec::new(),
        nests_field: graph.nests_field.clone(),
    }
}

/// The view of a focus page: the layout of the document's first view that is neither lanes nor
/// cards ([`metaspec_core::manifest::Layout::draws_focus`]), `first` (its rows, wrap,
/// wrap_width, matrix targets and cells), with no selection, no hubs and no collapse, so it
/// draws every part and link of the neighbourhood, no band `order` and its edges `layered`.
pub fn focus_view(first: &ViewSpec, id: &str) -> ViewSpec {
    ViewSpec {
        id: String::from(FOCUS_VIEW),
        title: format!("Neighbourhood of {id}"),
        layout: first.layout,
        rows: first.rows,
        blocks: Vec::new(),
        carries: Vec::new(),
        r#where: Default::default(),
        hubs: None,
        collapse: None,
        region: None,
        group: None,
        apart: None,
        of: None,
        wrap: first.wrap,
        wrap_width: first.wrap_width,
        order: Vec::new(),
        route: metaspec_core::manifest::Route::Layered,
        targets: first.targets.clone(),
        cells: first.cells,
        implicit: false,
        bind: None,
        cards: None,
    }
}

/// The tables of the focus page of `part`: per table of the class whose part field `at` holds a
/// non-empty list of records (mappings), its data `{title, at, key, columns, rows}`, one row per
/// record, as a record page writes it; a cell that is no text is written as the Fields column of
/// the docs site writes it, `key value, ...` (D216).
pub fn part_tables(tables: &[Table], part: &graph::Part) -> Vec<Value> {
    let fields = Value::Object(part.fields.clone());
    tables
        .iter()
        .filter(|t| match part.fields.get(&t.at) {
            Some(Value::Array(items)) => !items.is_empty() && items.iter().all(Value::is_object),
            _ => false,
        })
        .map(|t| {
            crate::documents::table_data(t, &fields, &|v| {
                crate::md::cell_with(v, &|s| s.to_string())
            })
        })
        .collect()
}

/// How the focus pages of a class draw: in the layout `sides`, or in the layout of the
/// document's first view that is neither lanes nor cards (D248). `sides` keeps to that view's
/// `wrap_width` (D317).
#[derive(Clone, Copy)]
enum Draw<'a> {
    Sides(&'a FocusSides, Option<u32>),
    View(&'a ViewSpec),
}

/// The selector of the focus page of `id` among the parts `paged` (those with a focus page).
pub fn selector(graph: &Graph, id: &str, paged: &BTreeSet<&str>) -> Selector {
    let holds = |h: &str| graph.parts.iter().any(|p| p.inside.as_deref() == Some(h));
    let region = if holds(id) {
        Some(id.to_string())
    } else {
        graph.part(id).and_then(|p| p.inside.clone())
    };
    let listed = |keep: &dyn Fn(&graph::Part) -> bool| -> Vec<String> {
        graph
            .parts
            .iter()
            .filter(|p| keep(p) && paged.contains(p.id.as_str()))
            .map(|p| p.id.clone())
            .collect()
    };
    Selector {
        regions: listed(&|p| holds(&p.id)),
        members: listed(&|p| region.is_some() && p.inside == region),
        region,
    }
}

/// The focus pages of a drawn document: one per part that is an end of `min` links or more, in
/// the order of the parts, drawn as `draw` says. `findings` is the document's check's, `tables`
/// the class's.
fn focus_pages(
    doc: &DocumentPage,
    draw: Draw<'_>,
    style: &Style,
    findings: &[Finding],
    min: usize,
    tables: &[Table],
) -> Vec<Focus> {
    let parts: Vec<&str> = doc
        .graph
        .parts
        .iter()
        .map(|p| p.id.as_str())
        .filter(|id| links_of(&doc.graph, id) >= min)
        .collect();
    let names = focus_names(&parts);
    let paged: BTreeSet<&str> = parts.iter().copied().collect();
    parts
        .iter()
        .zip(names)
        .map(|(&id, name)| {
            let graph = neighbourhood(&doc.graph, id);
            let title = format!("Neighbourhood of {id}");
            let scene = match draw {
                Draw::Sides(sides, wrap_width) => metaspec_layout::sides::layout(
                    &doc.graph,
                    id,
                    (sides, wrap_width),
                    style,
                    findings,
                    FOCUS_VIEW,
                    &title,
                ),
                Draw::View(first) => layout(&graph, &focus_view(first, id), style, findings),
            };
            let marked = scene.marked();
            // In `sides` a link between two neighbours is not drawn (D227): the findings about
            // every part and link of the page are listed, each drawn where the scene marks it.
            let about = |r: &Row| match findings[r.n - 1].subject() {
                Subject::Document => false,
                Subject::Part(p) => graph.part(p).is_some(),
                Subject::Link(l) => graph.link(l).is_some(),
            };
            let rows = doc
                .findings
                .iter()
                .filter(|r| match draw {
                    Draw::Sides(..) => about(r),
                    Draw::View(_) => {
                        marked.contains(&r.n)
                            && !matches!(findings[r.n - 1].subject(), Subject::Document)
                    }
                })
                .map(|r| Row {
                    drawn_in: if marked.contains(&r.n) {
                        vec![String::from(FOCUS_VIEW)]
                    } else {
                        Vec::new()
                    },
                    ..r.clone()
                })
                .collect();
            let selector = match draw {
                Draw::Sides(..) => Some(selector(&doc.graph, id, &paged)),
                Draw::View(_) => None,
            };
            let tables = doc
                .graph
                .part(id)
                .map_or_else(Vec::new, |part| part_tables(tables, part));
            Focus {
                part: id.to_string(),
                page: DocumentPage {
                    page: format!("{}/focus/{name}", doc.page),
                    check: doc.check.clone(),
                    findings: rows,
                    graph,
                    scenes: vec![scene],
                    tables,
                    selector,
                    links: Vec::new(),
                    focus: Vec::new(),
                    pack: doc.pack.clone(),
                    title: doc.title.clone(),
                    class: doc.class.clone(),
                    class_title: doc.class_title.clone(),
                    document: doc.document.clone(),
                    name: doc.name.clone(),
                    format: doc.format,
                    visibility: doc.visibility,
                },
            }
        })
        .collect()
}

/// The state of a check in one word, as the terminal and the pages say it.
pub fn state_word(state: CheckState) -> &'static str {
    match state {
        CheckState::Ran => "ran",
        CheckState::NoTool => "no_tool",
        CheckState::NoCheck => "no_check",
        CheckState::NotTrusted => "not_trusted",
        CheckState::TimedOut => "timed_out",
        CheckState::Refused => "refused",
        CheckState::Failed => "failed",
    }
}

/// The check of a page in one sentence, and whether it is bad news.
pub fn check_sentence(p: &DocumentPage) -> (String, bool) {
    let gated = p.findings.iter().filter(|f| f.gate).count();
    let other = p.findings.len() - gated;
    match (p.check.state, &p.check.result) {
        (CheckState::Ran, Some(result)) if result.valid => (
            format!(
                "Valid. The pack's tool reports {} finding(s), {gated} gated, {other} not gated.",
                p.findings.len()
            ),
            false,
        ),
        (CheckState::Ran, _) => (
            format!(
                "Not valid. The pack's tool reports {} finding(s), {gated} gated, {other} not gated.",
                p.findings.len()
            ),
            true,
        ),
        (CheckState::TimedOut, _) => (
            format!(
                "Not checked: {}.",
                p.check.message.as_deref().unwrap_or("the check timed out")
            ),
            true,
        ),
        (state, _) => (
            format!(
                "Not checked ({}): {}.",
                state_word(state),
                p.check.message.as_deref().unwrap_or("")
            ),
            matches!(state, CheckState::Refused | CheckState::Failed),
        ),
    }
}
