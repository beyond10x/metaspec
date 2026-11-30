//! The pages of documents: per class an index, one page per `parts-links/1` document (its views
//! as drawings, its check, its parts and links as tables, its marked places), one page per
//! `records/1` document with the tables the manifest names, the rules page, and the pack page.

use crate::document::{
    DocumentPage, Focus, check_sentence, file_stem, page_id, page_names, state_word,
};
use crate::md::{cell, code, plural, text};
use crate::site::{Ctx, Item, Page, category, rel, route_of};
use metaspec_core::adapter::is_unread;
use metaspec_core::graph::Marker;
use metaspec_core::links::{self, Link};
use metaspec_core::manifest::{DocumentClass, FocusTable, Layout, Shape, Table};
use metaspec_core::pack::Document;
use metaspec_core::tool::{CheckState, Outcome};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// The pages of every document class and their sidebar items.
pub fn pages(ctx: &Ctx) -> (Vec<Page>, Vec<Item>) {
    let mut pages = Vec::new();
    let mut items = Vec::new();
    for ((class, documents), drawn) in ctx
        .pack
        .manifest
        .documents
        .iter()
        .zip(&ctx.pack.documents)
        .zip(&ctx.drawn.classes)
    {
        let dir = ctx.class_dir(&class.class);
        let mut class_pages = Vec::new();
        // The focus pages stay out of the sidebar: each document page links its own.
        let mut focus_pages = Vec::new();
        match class.shape {
            Shape::PartsLinks => {
                for d in &drawn.pages {
                    class_pages.push(document_page(ctx, class, d));
                    for f in &d.focus {
                        focus_pages.push(focus_page(ctx, class, d, f));
                    }
                }
            }
            Shape::Records => {
                let readable: Vec<&Document> =
                    documents.iter().filter(|d| d.value.is_some()).collect();
                let paths: Vec<&str> = readable.iter().map(|d| d.path.as_str()).collect();
                let names = page_names(&dir, &paths);
                for (d, id) in readable.into_iter().zip(names) {
                    class_pages.push(record_page(ctx, class, d, id));
                }
            }
        }
        let index = class_index(ctx, class, documents, &class_pages, &dir);
        items.push(category(
            class.title.clone(),
            Some(index.id.clone()),
            class_pages
                .iter()
                .map(|p| Item::Doc(p.id.clone()))
                .collect(),
        ));
        pages.push(index);
        pages.extend(class_pages);
        pages.extend(focus_pages);
    }
    (pages, items)
}

/// A scene of the document `d` or of one of its focus pages with each part's box linked to the
/// route of the part's focus page.
fn with_focus(
    ctx: &Ctx,
    d: &DocumentPage,
    scene: &metaspec_layout::scene::Scene,
) -> metaspec_layout::scene::Scene {
    let mut out = scene.clone();
    out.link_focus(&|id| {
        d.focus
            .iter()
            .find(|f| f.part == id)
            .map(|f| route_of(&ctx.base, &f.page.page))
    });
    out
}

/// The focus page of one part of a drawn document: the part, every part one link away and the
/// links among them in one drawing, the findings about them, and their tables.
fn focus_page(ctx: &Ctx, class: &DocumentClass, d: &DocumentPage, f: &Focus) -> Page {
    let fp = &f.page;
    let id = fp.page.clone();
    let mut p = Page::new(id.clone(), "focus");
    let near = fp.graph.parts.iter().filter(|x| x.id != f.part).count();
    let links = fp.graph.links.len();
    p.set("title", format!("Focus on {}", f.part));
    p.set(
        "description",
        format!(
            "{} of {}: {} one link away and {} among them.",
            f.part,
            d.name,
            plural(near, "part", "parts"),
            plural(links, "link", "links")
        ),
    );
    p.set("kicker", class.title.clone());
    ctx.source(&mut p, &d.document);
    let mut s = String::from(ctx.banner());
    // The first view that is neither lanes nor cards: a focus page draws in it (D248).
    let first = d
        .scenes
        .iter()
        .find(|x| Layout::draws_focus_named(&x.view.layout))
        .map_or("", |x| x.view.title.as_str());
    if fp.selector.is_some() {
        let _ = writeln!(
            s,
            "The part {} of [{}]({}), {} one link away from it in either direction, and {} among them: its callers left, the part in the middle, its callees right; a link between two of its neighbours is in the table of links only. The findings are those of the document's check about these parts and links, numbered as on the document's page.\n",
            code(&f.part),
            text(&d.name),
            rel(&id, &d.page),
            plural(near, "part", "parts"),
            plural(links, "link", "links")
        );
    } else {
        let _ = writeln!(
            s,
            "The part {} of [{}]({}), {} one link away from it in either direction, and {} among them, in the layout of the document's first view, {}. The findings are those of the document's check about these parts and links, numbered as on the document's page.\n",
            code(&f.part),
            text(&d.name),
            rel(&id, &d.page),
            plural(near, "part", "parts"),
            plural(links, "link", "links"),
            text(first)
        );
    }
    for (n, scene) in fp.scenes.iter().enumerate() {
        let _ = writeln!(s, "## {}\n", text(&scene.view.title));
        let meta = match &scene.matrix {
            Some(m) => matrix_sentence(m),
            None => scene_meta(scene),
        };
        let _ = writeln!(s, "{meta}\n");
        s.push_str(&p.component(
            "GraphView",
            &format!("scene-{}", n + 1),
            serde_json::to_value(with_focus(ctx, d, scene)).unwrap_or(Value::Null),
        ));
    }
    s.push_str("## Findings\n\n");
    if fp.findings.is_empty() {
        s.push_str("None.\n\n");
    } else {
        let views: Vec<Value> = fp
            .scenes
            .iter()
            .map(|sc| json!({"id": sc.view.id, "title": sc.view.title}))
            .collect();
        s.push_str(&p.component(
            "FindingsList",
            "findings",
            json!({"findings": fp.findings, "views": views}),
        ));
    }
    let mut parts = String::new();
    parts_section(
        ctx,
        &id,
        &fp.graph,
        &|part| {
            d.focus
                .iter()
                .find(|x| x.part == part)
                .map(|x| rel(&id, &x.page.page))
        },
        &mut parts,
    );
    let mut links = String::new();
    links_section(ctx, &fp.graph, &mut links);
    for (section, title, rows, table) in [
        (parts, "Parts", fp.graph.parts.len(), FocusTable::Parts),
        (links, "Links", fp.graph.links.len(), FocusTable::Links),
    ] {
        if class.focus_folds(table, rows) {
            folded(&mut s, &section, title, rows);
        } else {
            s.push_str(&section);
        }
    }
    if !fp.tables.is_empty() {
        p.components.insert("RecordTable");
        for (n, t) in fp.tables.iter().enumerate() {
            let rows = t["rows"].as_array().map_or(0, Vec::len);
            let _ = writeln!(
                s,
                "## {}\n\n{} at {}.\n\n<RecordTable data={{page.data.tables[{n}]}} presentation={{site.presentation}} />\n",
                text(t["title"].as_str().unwrap_or("")),
                plural(rows, "row", "rows"),
                code(t["at"].as_str().unwrap_or(""))
            );
        }
        p.data
            .insert(String::from("tables"), Value::Array(fp.tables.clone()));
    }
    // The selector of the layout `sides` ends the page (D229): the regions, then the parts of
    // this part's region, each a link to its focus page.
    if let Some(sel) = &fp.selector {
        let page_of = |part: &str| {
            d.focus
                .iter()
                .find(|x| x.part == part)
                .map(|x| rel(&id, &x.page.page))
        };
        let list = |s: &mut String, ids: &[String]| {
            if ids.is_empty() {
                s.push_str("None.\n\n");
                return;
            }
            for part in ids {
                match page_of(part) {
                    Some(target) => {
                        let _ = writeln!(s, "- [{}]({target})", code(part));
                    }
                    None => {
                        let _ = writeln!(s, "- {}", code(part));
                    }
                }
            }
            s.push('\n');
        };
        s.push_str("## Regions\n\n");
        list(&mut s, &sel.regions);
        match &sel.region {
            Some(r) => {
                let _ = writeln!(s, "### Parts in {}\n", code(r));
                list(&mut s, &sel.members);
            }
            None => s.push_str("### Parts of its region\n\nThe part is in no region.\n\n"),
        }
    }
    p.markdown = s;
    p
}

/// `section`, the `## <title>` section of a table, with the table inside a closed `<details>`
/// whose summary names the table and its `rows` (D262).
fn folded(s: &mut String, section: &str, title: &str, rows: usize) {
    let head = format!("## {title}\n\n");
    let body = section.strip_prefix(&head).unwrap_or(section);
    let _ = write!(
        s,
        "{head}<details>\n<summary>{title} · {}</summary>\n\n{body}</details>\n\n",
        plural(rows, "row", "rows")
    );
}

/// The way from any page of the pack on the docs site to the pack's output root (D376): the
/// pack's route base (`/<pack>`, the route of its pack page) and `/`. Every page of the pack
/// resolves a relative `href` of a link to the same target with it, whatever its route.
fn root_of(ctx: &Ctx) -> String {
    format!("{}/", ctx.base.trim_end_matches('/'))
}

/// The tag of `PageLinks` under the key `links` with the links of a page to pages outside the
/// pack (D327), each relative `href` from the pack's route base (D376); nothing without links,
/// so such a page stays as it was (D329).
fn outside(ctx: &Ctx, p: &mut Page, links: &[Link]) -> String {
    if links.is_empty() {
        return String::new();
    }
    let links = links::drawn_from(links, &root_of(ctx));
    p.component("PageLinks", "links", json!({ "links": links }))
}

/// The tag of `PageLinks` in the cell of the `k`-th document of a class's index, under the key
/// `links-<k + 1>`, each relative `href` from the pack's route base (D376); an empty cell without
/// links.
fn link_cell(ctx: &Ctx, p: &mut Page, k: usize, links: &[Link]) -> String {
    if links.is_empty() {
        return String::new();
    }
    let links = links::drawn_from(links, &root_of(ctx));
    p.component(
        "PageLinks",
        &format!("links-{}", k + 1),
        json!({ "links": links }),
    )
    .trim_end()
    .to_string()
}

fn title_of(p: &Page) -> String {
    p.front
        .iter()
        .find(|(k, _)| *k == "title")
        .and_then(|(_, v)| v.as_str())
        .unwrap_or(&p.id)
        .to_string()
}

fn summary_of(value: Option<&Value>) -> Option<String> {
    value?
        .get("summary")
        .and_then(Value::as_str)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn class_index(
    ctx: &Ctx,
    class: &DocumentClass,
    documents: &[Document],
    pages: &[Page],
    dir: &str,
) -> Page {
    let id = format!("{dir}/index");
    let mut p = Page::new(id.clone(), "class");
    p.set("title", class.title.clone());
    p.set("sidebar_label", "Overview");
    p.set(
        "description",
        format!(
            "{} of {}: {}.",
            class.title,
            ctx.pack.manifest.title,
            plural(documents.len(), "document", "documents")
        ),
    );
    p.set("source", class.paths.join(", "));
    let mut s = String::from(ctx.banner());
    let globs = |list: &[String]| list.iter().map(|g| code(g)).collect::<Vec<_>>().join(", ");
    let except = if class.exclude.is_empty() {
        String::new()
    } else {
        format!(" except {}", globs(&class.exclude))
    };
    let formats = if class.formats.is_empty() {
        String::new()
    } else {
        format!(
            ", those whose `format` is one of {} or absent",
            globs(&class.formats)
        )
    };
    let _ = writeln!(
        s,
        "{} of the class {} ({}), read from {}{except}{formats}.\n",
        plural(documents.len(), "document", "documents"),
        code(&class.class),
        code(class.shape.as_str()),
        globs(&class.paths)
    );
    match class.shape {
        Shape::PartsLinks => {
            let drawn = ctx
                .drawn
                .classes
                .iter()
                .find(|c| c.class == class.class)
                .map(|c| c.pages.as_slice())
                .unwrap_or(&[]);
            s.push_str("Each page draws the document in the views of its class, with the findings of the pack's tool on the parts and links they name.\n\n");
            let linked = drawn.iter().any(|d| !d.links.is_empty());
            if linked {
                s.push_str("| document | parts | links | check | findings | outside the pack |\n|---|---|---|---|---|---|\n");
            } else {
                s.push_str(
                    "| document | parts | links | check | findings |\n|---|---|---|---|---|\n",
                );
            }
            for (k, d) in drawn.iter().enumerate() {
                let check = match (d.check.state, &d.check.result) {
                    (CheckState::Ran, Some(r)) if r.valid => String::from("valid"),
                    (CheckState::Ran, _) => String::from("not valid"),
                    (state, _) => format!("not checked ({})", state_word(state)),
                };
                let _ = write!(
                    s,
                    "| [{}]({}) | {} | {} | {check} | {} |",
                    text(&d.name),
                    rel(&id, &d.page),
                    d.graph.parts.len(),
                    // The links the document writes, not those its class's refs add (D215).
                    d.graph
                        .links
                        .iter()
                        .filter(|l| l.added_by.is_none())
                        .count(),
                    d.findings.len()
                );
                if linked {
                    let _ = write!(s, " {} |", link_cell(ctx, &mut p, k, &d.links));
                }
                s.push('\n');
            }
        }
        Shape::Records => {
            let mut header = String::from("| document |");
            let mut rule = String::from("|---|");
            for t in &class.tables {
                let _ = write!(header, " {} |", text(&t.title));
                rule.push_str("---|");
            }
            let linked = !class.links.is_empty() && !pages.is_empty();
            if linked {
                header.push_str(" outside the pack |");
                rule.push_str("---|");
            }
            let _ = writeln!(s, "{header}\n{rule}");
            for (k, page) in pages.iter().enumerate() {
                let mut row = format!("| [{}]({}) |", text(&title_of(page)), rel(&id, &page.id));
                if let Some(Value::Array(tables)) = page.data.get("tables") {
                    for t in tables {
                        let n = t["rows"].as_array().map_or(0, Vec::len);
                        let _ = write!(row, " {n} |");
                    }
                }
                if linked {
                    let source = page.front.iter().find(|(k, _)| *k == "source");
                    let path = source.and_then(|(_, v)| v.as_str()).unwrap_or_default();
                    let put = links::of_document(&class.links, path, page_id(&page.id));
                    let _ = write!(row, " {} |", link_cell(ctx, &mut p, k, &put));
                }
                let _ = writeln!(s, "{row}");
            }
        }
    }
    p.markdown = s;
    p
}

fn marked_rows(prefix: &str, markers: &[Marker], out: &mut Vec<(String, String, String)>) {
    for m in markers {
        let place = if prefix.is_empty() {
            m.path.clone()
        } else {
            format!("{prefix}.{}", m.path)
        };
        let vary = match &m.vary {
            Value::Object(r) if r.contains_key("min") || r.contains_key("max") => {
                let mut t = format!(
                    "{} to {}",
                    cell(r.get("min").unwrap_or(&Value::Null)),
                    cell(r.get("max").unwrap_or(&Value::Null))
                );
                if let Some(step) = r.get("step") {
                    let _ = write!(t, " by {}", cell(step));
                }
                t
            }
            other => cell(other),
        };
        out.push((place, cell(&m.value), vary));
    }
}

/// The section of the KPI values the pack's tool measured on a document: one row per KPI, in
/// the order of the KPI catalogue, then the KPIs the catalogue does not hold, by id.
fn kpi_values(ctx: &Ctx, id: &str, kpis: &BTreeMap<String, serde_json::Number>, s: &mut String) {
    s.push_str("## KPIs\n\n");
    if kpis.is_empty() {
        s.push_str("The pack's tool measured no KPI of this document.\n\n");
        return;
    }
    let _ = write!(
        s,
        "{} the pack's tool measured on the document as written",
        plural(kpis.len(), "KPI", "KPIs")
    );
    if ctx.pack.manifest.kpis.is_some() {
        let _ = write!(
            s,
            ", with what the [KPI catalogue]({}) says of each",
            rel(id, "kpis")
        );
    }
    s.push_str(".\n\n");
    s.push_str("| KPI | value | unit | what it measures |\n|---|---|---|---|\n");
    let known = ctx.kpis.iter().filter(|k| kpis.contains_key(&k.id));
    for k in known {
        let name = match ctx.block_target(&k.block) {
            Some((target, anchor)) => format!(
                "[{}]({}#{})",
                code(&k.id),
                rel(id, &target),
                anchor.unwrap_or_else(|| String::from("kpis"))
            ),
            None => code(&k.id),
        };
        let _ = writeln!(
            s,
            "| {name} | {} | {} | {} |",
            kpis[&k.id],
            if k.unit.is_empty() {
                String::from("–")
            } else {
                text(&k.unit)
            },
            if k.summary.is_empty() {
                String::from("–")
            } else {
                text(&k.summary)
            }
        );
    }
    for (kpi, value) in kpis {
        if !ctx.kpis.iter().any(|k| &k.id == kpi) {
            let _ = writeln!(
                s,
                "| {} | {value} | – | not in the KPI catalogue |",
                code(kpi)
            );
        }
    }
    s.push('\n');
}

/// What a view with hubs says of its badges: `links` links drawn as badges, to `hubs` hubs.
pub fn hub_sentence(links: usize, hubs: usize) -> String {
    format!(
        "{} {} {}, {}; {} a badge on its caller.",
        plural(links, "more link", "more links"),
        if links == 1 { "goes to" } else { "go to" },
        plural(hubs, "hub", "hubs"),
        if hubs == 1 {
            "drawn once"
        } else {
            "each hub drawn once"
        },
        if links == 1 {
            "the link is"
        } else {
            "each such link is"
        }
    )
}

/// What a view with collapsed regions says of them: `regions` regions drawn collapsed.
pub fn region_sentence(regions: usize) -> String {
    format!(
        "{} drawn collapsed: {} one box with the number of parts inside, the links across its border are rolled up by far end and name with a count, and the box links the view of the region and its parts.",
        plural(regions, "region", "regions"),
        if regions == 1 { "it is" } else { "each is" }
    )
}

/// What a view with groups says of them: `groups` groups of parts outside a region.
pub fn group_sentence(groups: usize) -> String {
    format!(
        "{} drawn as one box{}: {} the parts of one block that sit in no region (of one value of a field when the view splits the block by one) with their number, the links of its parts are rolled up by far end and name with a count, and the box links the view of its parts.",
        plural(groups, "group", "groups"),
        if groups == 1 { "" } else { " each" },
        if groups == 1 {
            "it holds"
        } else {
            "each holds"
        }
    )
}

/// What a matrix says of its heads that stand for a collapsed region or a group: `boxes` of them.
pub fn matrix_collapsed_sentence(boxes: usize) -> String {
    format!(
        "{} collapsed: {} one head that stands for its parts, its links are rolled up by far end and name with a count, and the head links the view of its parts.",
        plural(boxes, "region or group", "regions or groups"),
        if boxes == 1 { "it is" } else { "each is" }
    )
}

/// What a matrix with `cells: count` says of its cells: their counts and shades, the diagonal
/// cells and its `total`.
pub fn matrix_count_sentence(total: usize) -> String {
    format!(
        "Every cell counts the links it stands for and is shaded by that count in four steps up to the fullest cell; a collapsed region or group with links inside it is a row and a column, and its diagonal cell counts them. {} in total, in the cells and listed below.",
        plural(total, "link", "links")
    )
}

/// What a view of layout matrix says of what it shows.
fn matrix_sentence(m: &metaspec_layout::scene::Matrix) -> String {
    let heads = || m.targets.iter().chain(&m.callers).chain(&m.parts);
    let in_cells: usize = m.cells.iter().map(|c| c.links.len()).sum();
    let marks: usize = heads()
        .map(|h| h.findings.len())
        .chain(m.cells.iter().map(|c| c.findings.len()))
        .chain(m.links.iter().map(|l| l.findings.len()))
        .sum();
    let mut meta = format!(
        "Layout {}: {} as columns, {} as rows, {} in {}, {}. {} and {} outside the matrix are listed below it.",
        code("matrix"),
        plural(m.targets.len(), "target", "targets"),
        plural(m.callers.len(), "caller", "callers"),
        plural(in_cells, "link", "links"),
        plural(m.cells.len(), "cell", "cells"),
        plural(marks, "finding mark", "finding marks"),
        plural(m.parts.len(), "part", "parts"),
        plural(m.links.len(), "link", "links")
    );
    let collapsed = heads()
        .filter(|h| h.collapsed.is_some())
        .map(|h| &h.id)
        .collect::<BTreeSet<_>>()
        .len();
    if collapsed > 0 {
        let _ = write!(meta, " {}", matrix_collapsed_sentence(collapsed));
    }
    if let Some(total) = m.total {
        let _ = write!(meta, " {}", matrix_count_sentence(total));
    }
    meta
}

/// What a drawn view shows, in one paragraph: its layout, parts, links and finding marks,
/// and its dashed boxes, hubs, regions and groups.
fn scene_meta(scene: &metaspec_layout::scene::Scene) -> String {
    if let Some(sentence) = metaspec_layout::sides::sentence(scene) {
        return sentence;
    }
    // A part a lanes scene draws twice is one part, a dashed box of one name one box.
    let distinct = |ghost: bool| {
        scene
            .boxes
            .iter()
            .filter(|b| b.ghost == ghost)
            .map(|b| b.id.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    };
    let (boxes, ghosts) = (distinct(false), distinct(true));
    let mut meta = format!(
        "Layout {}: {}, {}, {}.",
        code(&scene.view.layout),
        plural(boxes, "part", "parts"),
        plural(scene.edges.len(), "link", "links"),
        plural(scene.marks.len(), "finding mark", "finding marks")
    );
    if ghosts > 0 {
        let _ = write!(
            meta,
            " {} for names that links give and no part has.",
            plural(ghosts, "dashed box", "dashed boxes")
        );
    }
    if scene.view.implicit {
        meta.push_str(
            " metaspec adds this view because the views of the class leave a part or link out.",
        );
    }
    if !scene.badges.is_empty() {
        let hubs = scene.boxes.iter().filter(|b| b.hub).count();
        let _ = write!(meta, " {}", hub_sentence(scene.badges.len(), hubs));
    }
    let groups = scene
        .boxes
        .iter()
        .filter(|b| b.collapsed.as_ref().is_some_and(|c| !c.members.is_empty()))
        .count();
    let regions = scene.boxes.iter().filter(|b| b.collapsed.is_some()).count() - groups;
    if regions > 0 {
        let _ = write!(meta, " {}", region_sentence(regions));
    }
    if groups > 0 {
        let _ = write!(meta, " {}", group_sentence(groups));
    }
    meta
}

/// A part's id in the table of parts: a link to `target` when it has one.
fn part_cell(id: &str, target: Option<String>) -> String {
    match target {
        Some(target) => format!("[{}]({target})", code(id)),
        None => code(id),
    }
}

/// The section of the parts of `graph` on the page `id`; `link` gives the page a part's id
/// links to, if any.
fn parts_section(
    ctx: &Ctx,
    id: &str,
    graph: &metaspec_core::graph::Graph,
    link: &dyn Fn(&str) -> Option<String>,
    s: &mut String,
) {
    s.push_str("## Parts\n\n");
    if graph.parts.is_empty() {
        s.push_str("None.\n\n");
    } else {
        s.push_str("| part | block | contained | fields |\n|---|---|---|---|\n");
        for part in &graph.parts {
            let block = match &part.block {
                Some(b) => match ctx.block_target(b) {
                    Some((target, anchor)) => format!(
                        "[{}]({}{})",
                        text(&ctx.style.word(b)),
                        rel(id, &target),
                        anchor.map(|a| format!("#{a}")).unwrap_or_default()
                    ),
                    None => format!("{} (no block of the pack)", code(b)),
                },
                None => String::from("–"),
            };
            let contained = match (&part.inside, &part.per) {
                (Some(i), Some(per)) => format!("in {}, per {}", code(i), code(per)),
                (Some(i), None) => format!("in {}", code(i)),
                (None, Some(per)) => format!("per {}", code(per)),
                (None, None) => String::from("–"),
            };
            let fields: Vec<String> = part
                .fields
                .iter()
                .map(|(k, v)| format!("{} {}", code(k), cell(v)))
                .collect();
            let _ = writeln!(
                s,
                "| {}{} | {block} | {contained} | {} |",
                part_cell(&part.id, link(&part.id)),
                if part.on_border {
                    " (on the border)"
                } else {
                    ""
                },
                if fields.is_empty() {
                    String::from("–")
                } else {
                    fields.join("; ")
                }
            );
        }
        s.push('\n');
    }
}

/// The section of the links of `graph`.
fn links_section(ctx: &Ctx, graph: &metaspec_core::graph::Graph, s: &mut String) {
    s.push_str("## Links\n\n");
    if graph.links.is_empty() {
        s.push_str("None.\n\n");
    } else {
        s.push_str("| from | carries | to | fields |\n|---|---|---|---|\n");
        for l in &graph.links {
            let name = |v: &Option<String>| v.as_deref().map_or(String::from("?"), code);
            let fields: Vec<String> = l
                .fields
                .iter()
                .map(|(k, v)| format!("{} {}", code(k), cell(v)))
                .collect();
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} |",
                name(&l.from),
                l.carries
                    .as_deref()
                    .map_or(String::from("?"), |c| code(&ctx.style.word(c))),
                name(&l.to),
                if fields.is_empty() {
                    String::from("–")
                } else {
                    fields.join("; ")
                }
            );
        }
        s.push('\n');
    }
}

fn document_page(ctx: &Ctx, class: &DocumentClass, d: &DocumentPage) -> Page {
    let id = d.page.clone();
    let mut p = Page::new(id.clone(), "document");
    p.set("title", d.name.clone());
    p.set("sidebar_label", d.name.clone());
    let value = ctx
        .pack
        .documents
        .iter()
        .flatten()
        .find(|x| x.path == d.document)
        .and_then(|x| x.value.as_ref());
    if let Some(summary) = summary_of(value) {
        p.set("description", summary.clone());
        p.set("lede", summary);
    }
    p.set("kicker", class.title.clone());
    ctx.source(&mut p, &d.document);
    let mut s = String::from(ctx.banner());
    s.push_str(&outside(ctx, &mut p, &d.links));

    let (sentence, _) = check_sentence(d);
    s.push_str("## Check\n\n");
    let _ = writeln!(s, "{}\n", text(&sentence));
    s.push_str("A finding is a numbered mark on the part or link it names (filled: gated; outlined: not gated) and a row of the list of findings.\n\n");

    let mut skip = BTreeSet::new();
    for (n, scene) in d.scenes.iter().enumerate() {
        if skip.contains(&n) {
            continue;
        }
        // A view with hubs and its view `<id>/edges` are one view with a switch: the scene the
        // layout made as its edges view (`edges_of`), not any scene whose id ends in `/edges`.
        let edges = d
            .scenes
            .get(n + 1)
            .filter(|e| e.view.edges_of.as_deref() == Some(scene.view.id.as_str()));
        let _ = writeln!(s, "## {}\n", text(&scene.view.title));
        if let Some(m) = &scene.matrix {
            let _ = writeln!(s, "{}\n", matrix_sentence(m));
            s.push_str(&p.component(
                "GraphView",
                &format!("scene-{}", n + 1),
                serde_json::to_value(with_focus(ctx, d, scene)).unwrap_or(Value::Null),
            ));
            continue;
        }
        let meta = scene_meta(scene);
        match edges {
            Some(edges) => {
                skip.insert(n + 1);
                let _ = writeln!(
                    s,
                    "{meta} The switch draws the same view with every link an edge.\n"
                );
                s.push_str(&p.component(
                    "GraphSwitch",
                    &format!("scene-{}", n + 1),
                    json!({ "views": [with_focus(ctx, d, scene), with_focus(ctx, d, edges)] }),
                ));
            }
            None => {
                let _ = writeln!(s, "{meta}\n");
                s.push_str(&p.component(
                    "GraphView",
                    &format!("scene-{}", n + 1),
                    serde_json::to_value(with_focus(ctx, d, scene)).unwrap_or(Value::Null),
                ));
            }
        }
    }

    s.push_str("## Findings\n\n");
    let views: Vec<Value> = d
        .scenes
        .iter()
        .map(|sc| json!({"id": sc.view.id, "title": sc.view.title}))
        .collect();
    if d.findings.is_empty() {
        s.push_str("None.\n\n");
    } else {
        s.push_str(&p.component(
            "FindingsList",
            "findings",
            json!({"findings": d.findings, "views": views}),
        ));
    }

    if let Some(kpis) = d.check.result.as_ref().and_then(|r| r.kpis.as_ref()) {
        kpi_values(ctx, &id, kpis, &mut s);
    }

    parts_section(
        ctx,
        &id,
        &d.graph,
        &|part| {
            d.focus
                .iter()
                .find(|f| f.part == part)
                .map(|f| rel(&id, &f.page.page))
        },
        &mut s,
    );

    links_section(ctx, &d.graph, &mut s);

    if !d.graph.border.is_empty() {
        s.push_str("## Border\n\n");
        let names: Vec<String> = d.graph.border.iter().map(|b| code(b)).collect();
        let _ = writeln!(
            s,
            "The parts on the border of the document: {}.\n",
            names.join(", ")
        );
    }

    s.push_str("## Marked places\n\n");
    let mut marked: Vec<(String, String, String)> = Vec::new();
    for part in &d.graph.parts {
        marked_rows(&format!("parts.{}", part.id), &part.markers, &mut marked);
    }
    for (i, l) in d.graph.links.iter().enumerate() {
        marked_rows(&format!("links.{i}"), &l.markers, &mut marked);
    }
    marked_rows("", &d.graph.markers, &mut marked);
    if marked.is_empty() {
        s.push_str("None: no value of this document is marked for a search.\n\n");
    } else {
        s.push_str("A marked place carries `vary`: the value as written and the values a search may try there.\n\n");
        s.push_str("| place | as written | a search may try |\n|---|---|---|\n");
        for (place, v, vary) in marked {
            let _ = writeln!(s, "| {} | {v} | {vary} |", code(&place));
        }
        s.push('\n');
    }

    let runs = ctx.pack.manifest.tool.as_ref().is_some_and(|t| {
        t.verbs
            .names()
            .iter()
            .any(|v| *v == "simulate" || *v == "search")
    });
    let result = ctx
        .results
        .iter()
        .find(|r| r["document"].as_str() == Some(d.document.as_str()));
    if runs || result.is_some() {
        s.push_str("## Run\n\n");
        let data = result.map_or(Value::Null, |r| result_data(ctx, d, r));
        s.push_str(&p.component("ResultSections", "result", data));
    }
    p.markdown = s;
    p
}

/// The data of `ResultSections` for a search result of the document `d`: the result as given,
/// the unit of the catalogue row of each KPI it names (a row without a unit names none), and the
/// value as written of each marked place of the document, which an edit of a variant changes.
fn result_data(ctx: &Ctx, d: &DocumentPage, result: &Value) -> Value {
    let mut scores = vec![&result["baseline"]["score"]];
    scores.extend(
        result["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| &v["score"]),
    );
    let ids: BTreeSet<&str> = scores
        .iter()
        .flat_map(|s| s["kpis"].as_array().into_iter().flatten())
        .filter_map(|k| k["id"].as_str())
        .collect();
    let units: serde_json::Map<String, Value> = ctx
        .kpis
        .iter()
        .filter(|k| ids.contains(k.id.as_str()) && !k.unit.is_empty())
        .map(|k| (k.id.clone(), Value::from(k.unit.clone())))
        .collect();
    let place =
        |subject: String, m: &Marker| json!({"subject": subject, "path": m.path, "value": m.value});
    let mut written: Vec<Value> = Vec::new();
    for part in &d.graph.parts {
        written.extend(
            part.markers
                .iter()
                .map(|m| place(format!("part:{}", part.id), m)),
        );
    }
    for link in &d.graph.links {
        written.extend(
            link.markers
                .iter()
                .map(|m| place(format!("link:{}", link.id), m)),
        );
    }
    written.extend(
        d.graph
            .markers
            .iter()
            .map(|m| place(String::from("document"), m)),
    );
    json!({"result": result, "units": units, "written": written})
}

/// The rows of one table of a record: `at` is a list of mappings, or a mapping from a key to a
/// mapping (the key is the first column). `other` writes a cell that is no text.
fn table_rows(
    value: &Value,
    at: &str,
    key: Option<&str>,
    columns: &[String],
    other: &dyn Fn(&Value) -> String,
) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let cells = |item: &Value| -> Vec<String> {
        columns
            .iter()
            .map(|c| match item.get(c) {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(s)) => s.clone(),
                Some(v) => other(v),
            })
            .collect()
    };
    match value.get(at) {
        Some(Value::Array(items)) => {
            for item in items {
                let mut row = Vec::new();
                if let Some(k) = key {
                    row.push(crate::kpis::scalar(item.get(k)));
                }
                row.extend(cells(item));
                rows.push(row);
            }
        }
        Some(Value::Object(map)) => {
            for (k, item) in map {
                let mut row = Vec::new();
                if key.is_some() {
                    row.push(k.clone());
                }
                row.extend(cells(item));
                rows.push(row);
            }
        }
        _ => {}
    }
    rows
}

/// The data of one table of `value`, `{title, at, key, columns, rows}`: the key, when the
/// table names one, is the first column; `other` writes a cell that is no text.
pub(crate) fn table_data(t: &Table, value: &Value, other: &dyn Fn(&Value) -> String) -> Value {
    let mut columns: Vec<String> = Vec::new();
    if let Some(k) = &t.key {
        columns.push(k.clone());
    }
    columns.extend(t.columns.iter().cloned());
    json!({
        "title": t.title,
        "at": t.at,
        "key": t.key,
        "columns": columns,
        "rows": table_rows(value, &t.at, t.key.as_deref(), &t.columns, other),
    })
}

fn record_page(ctx: &Ctx, class: &DocumentClass, d: &Document, id: String) -> Page {
    let mut p = Page::new(id, "record");
    let value = d.value.as_ref().unwrap_or(&Value::Null);
    let name = value
        .get(&class.name)
        .and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .unwrap_or_else(|| file_stem(&d.path));
    p.set("title", name.clone());
    p.set("sidebar_label", name);
    if let Some(summary) = summary_of(Some(value)) {
        p.set("description", summary.clone());
        p.set("lede", summary);
    }
    p.set("kicker", class.title.clone());
    ctx.source(&mut p, &d.path);
    let mut s = String::from(ctx.banner());
    let put = links::of_document(&class.links, &d.path, page_id(&p.id));
    s.push_str(&outside(ctx, &mut p, &put));
    let mut tables = Vec::new();
    for (n, t) in class.tables.iter().enumerate() {
        let data = table_data(t, value, &|v| crate::kpis::scalar(Some(v)));
        let rows = data["rows"].as_array().map_or(0, Vec::len);
        let _ = writeln!(s, "## {}\n", text(&t.title));
        tables.push(data);
        if rows == 0 {
            let _ = writeln!(s, "The document has no rows at {}.\n", code(&t.at));
            continue;
        }
        let _ = writeln!(s, "{} at {}.\n", plural(rows, "row", "rows"), code(&t.at));
        p.components.insert("RecordTable");
        let _ = writeln!(
            s,
            "<RecordTable data={{page.data.tables[{n}]}} presentation={{site.presentation}} />\n"
        );
    }
    p.data.insert(String::from("tables"), Value::Array(tables));
    p.markdown = s;
    p
}

/// The rules page: every rule id the tool reports across the drawn documents, with the documents
/// that break it.
/// A rule on the rules page: whether a finding of it is gated, and each document (name, page,
/// number of findings) that breaks it.
type RuleUse = (bool, Vec<(String, String, usize)>);

pub fn rules_page(ctx: &Ctx) -> Page {
    let id = "rules";
    let mut p = Page::new(id, "rules");
    p.set("title", "Rules");
    p.set("sidebar_label", "Rules");
    p.set(
        "description",
        format!(
            "Every rule the tool of {} reports across its documents, with the documents that break it.",
            ctx.pack.manifest.title
        ),
    );
    let mut s = String::from(ctx.banner());
    let mut rules: BTreeMap<String, RuleUse> = BTreeMap::new();
    // Per rule, the number of documents the tool did not run it on, or answered it with an
    // outcome, by that outcome (none: not run) (D640).
    let mut not_run_on: BTreeMap<String, BTreeMap<Option<Outcome>, usize>> = BTreeMap::new();
    let mut ran = 0usize;
    let mut not_ran: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut total = 0usize;
    for class in &ctx.drawn.classes {
        for d in &class.pages {
            total += 1;
            if d.check.state == CheckState::Ran {
                ran += 1;
            } else {
                *not_ran.entry(state_word(d.check.state)).or_insert(0) += 1;
            }
            // A rule the tool did not run on the document is no break of it: it goes to the
            // documents a rule was not run on, never to those that break it, and not into `gate`.
            let mut counts: BTreeMap<&str, (bool, usize)> = BTreeMap::new();
            let mut skipped: BTreeSet<(&str, Option<Outcome>)> = BTreeSet::new();
            for f in &d.findings {
                // metaspec's own note of what it does not read is no rule of the tool: the
                // document's page lists it, the rules page does not.
                if is_unread(&f.rule) {
                    continue;
                }
                // A finding with an outcome (unknown, excepted) is no break either (D614); it is
                // counted under its outcome, a rule not run with one too (D616, D640).
                if f.not_run || f.outcome.is_some() {
                    skipped.insert((f.rule.as_str(), f.outcome));
                    continue;
                }
                let e = counts.entry(f.rule.as_str()).or_insert((false, 0));
                e.0 |= f.gate;
                e.1 += 1;
            }
            for (rule, (gate, n)) in counts {
                let e = rules.entry(rule.to_string()).or_insert((false, Vec::new()));
                e.0 |= gate;
                e.1.push((d.name.clone(), d.page.clone(), n));
            }
            for (rule, outcome) in skipped {
                *not_run_on
                    .entry(rule.to_string())
                    .or_default()
                    .entry(outcome)
                    .or_default() += 1;
            }
        }
    }
    let _ = write!(
        s,
        "The pack's tool checked {} of {}.",
        ran,
        plural(total, "drawn document", "drawn documents")
    );
    if !not_ran.is_empty() {
        let list: Vec<String> = not_ran
            .iter()
            .map(|(state, n)| format!("{n} {state}"))
            .collect();
        let _ = write!(s, " Not checked: {}.", list.join(", "));
    }
    s.push_str(
        " A rule appears here once a document breaks it; a pack with a broken example per rule shows that each rule can refuse.\n\n",
    );
    // The column of the documents a rule was not run on is written only when the tool left a
    // rule out somewhere, so a page without such a finding is as before.
    let skipped = !not_run_on.is_empty();
    // A count of documents answered with an outcome carries it after it (D640): "1 document
    // (unknown)"; one of documents not run is a bare count, as before the outcome existed.
    let not_run_cell = |rule: &str| {
        not_run_on.get(rule).map_or(String::new(), |by| {
            by.iter()
                .map(|(outcome, n)| match outcome {
                    None => plural(*n, "document", "documents"),
                    Some(o) => format!("{} ({})", plural(*n, "document", "documents"), o.word()),
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
    };
    if rules.is_empty() {
        s.push_str("No document breaks a rule.\n");
    } else {
        if skipped {
            s.push_str(
                "| rule | gate | documents that break it | not run on |\n|---|---|---|---|\n",
            );
        } else {
            s.push_str("| rule | gate | documents that break it |\n|---|---|---|\n");
        }
        for (rule, (gate, docs)) in &rules {
            let list: Vec<String> = docs
                .iter()
                .map(|(name, page, n)| format!("[{}]({}) ({n})", text(name), rel(id, page)))
                .collect();
            let _ = write!(
                s,
                "| {} | {} | {} |",
                code(rule),
                if *gate { "gate" } else { "not gated" },
                list.join(", ")
            );
            if skipped {
                let _ = write!(s, " {} |", not_run_cell(rule));
            }
            s.push('\n');
        }
    }
    // A rule only ever not run is broken by no document, so it has no row above.
    // Each is named with how often it was not run and how often answered with each outcome:
    // "zz (not run on 2 documents)", "zz (unknown on 1 document)" (D640).
    let only: Vec<(&String, &BTreeMap<Option<Outcome>, usize>)> = not_run_on
        .iter()
        .filter(|(rule, _)| !rules.contains_key(*rule))
        .collect();
    if !only.is_empty() {
        let answered = only.iter().any(|(_, by)| by.keys().any(Option::is_some));
        let named: Vec<String> = only
            .iter()
            .map(|(rule, by)| {
                let counts: Vec<String> = by
                    .iter()
                    .map(|(outcome, n)| {
                        format!(
                            "{} on {}",
                            outcome.map_or("not run", Outcome::word),
                            plural(*n, "document", "documents")
                        )
                    })
                    .collect();
                format!("{} ({})", text(rule), counts.join(", "))
            })
            .collect();
        let _ = writeln!(
            s,
            "\nThe tool did not run these rules on some documents{}, and no document breaks them: {}.",
            if answered {
                ", or answered unknown or excepted"
            } else {
                ""
            },
            named.join(", ")
        );
    }
    p.markdown = s;
    p
}

/// The pack page: what the pack is, its counts, and where each part of the site is.
pub fn pack_page(ctx: &Ctx, pages: &[Page]) -> Page {
    let id = "index";
    let m = &ctx.pack.manifest;
    let mut p = Page::new(id, "pack");
    p.set("title", m.title.clone());
    p.set("sidebar_label", "Overview");
    if let Some(summary) = &m.summary {
        p.set("description", summary.clone());
        p.set("lede", summary.clone());
    }
    p.flag("hide_table_of_contents", true);
    let mut s = String::from(ctx.banner());
    s.push_str(&outside(ctx, &mut p, &m.links));
    let layers = ctx
        .pack
        .blocks
        .iter()
        .filter_map(|b| b.layer.as_ref().map(|l| l.number))
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    s.push_str("| part of the pack | count |\n|---|---|\n");
    let _ = writeln!(
        s,
        "| [Building blocks]({}) | {} in {} |",
        rel(id, "blocks/index"),
        plural(ctx.pack.blocks.len(), "block", "blocks"),
        plural(layers, "layer", "layers")
    );
    let _ = writeln!(
        s,
        "| [Planned blocks]({}) | {} |",
        rel(id, "blocks/planned"),
        ctx.planned.len()
    );
    if m.kpis.is_some() {
        let _ = writeln!(
            s,
            "| [KPI catalogue]({}) | {} |",
            rel(id, "kpis"),
            plural(ctx.kpis.len(), "KPI", "KPIs")
        );
    }
    for (class, documents) in m.documents.iter().zip(&ctx.pack.documents) {
        let _ = writeln!(
            s,
            "| [{}]({}) | {} |",
            text(&class.title),
            rel(id, &format!("{}/index", ctx.class_dir(&class.class))),
            plural(documents.len(), "document", "documents")
        );
    }
    if pages.iter().any(|x| x.kind == "rules") {
        let rules = ctx
            .drawn
            .classes
            .iter()
            .flat_map(|c| c.pages.iter())
            .flat_map(|d| {
                d.findings
                    .iter()
                    .filter(|f| !f.not_run && f.outcome.is_none() && !is_unread(&f.rule))
                    .map(|f| f.rule.as_str())
            })
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let _ = writeln!(
            s,
            "| [Rules]({}) | {} broken in the documents |",
            rel(id, "rules"),
            plural(rules, "rule", "rules")
        );
    }
    s.push('\n');
    let tool = match &m.tool {
        None => {
            String::from("The pack names no tool: metaspec draws its documents and checks none.")
        }
        Some(t) => {
            let verbs = t.verbs.names();
            format!(
                "The pack's tool answers {}; the findings on these pages are its answers.",
                verbs.iter().map(|v| code(v)).collect::<Vec<_>>().join(", ")
            )
        }
    };
    let _ = writeln!(s, "Level of adoption: {}. {tool}\n", code(m.level()));
    if let Some(url) = &m.source_url {
        let _ = writeln!(s, "Source: [{}]({url}).", text(url));
    }
    p.markdown = s;
    p
}
