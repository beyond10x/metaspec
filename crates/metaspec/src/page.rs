//! The HTML of the pages `metaspec render` writes: self-contained (CSS and SVG inline, no font,
//! no script, no request), both themes by `prefers-color-scheme`, readable without colour.

use crate::render::{DocumentPage, Focus, Rendered, state_word};
use metaspec_core::links::{self, Link};
use metaspec_core::manifest::{DocumentClass, FocusTable, Layout, Shape};
use metaspec_core::pack::Pack;
use metaspec_core::tool::CheckState;
use metaspec_docs::document::check_sentence;
use metaspec_layout::scene::{Head, LegendEntry, Matrix, Scene};
use metaspec_layout::text::{esc, value};
use metaspec_layout::{icons, palette, svg};
use serde_json::Value;
use std::fmt::Write as _;

const CSS: &str = "\
*{box-sizing:border-box}
html{background:var(--bg);color:var(--fg)}
body{margin:0 auto;max-width:1240px;padding:16px 20px 48px;font:15px/1.5 system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;overflow-wrap:break-word}
a{color:var(--link)}
h1{font-size:26px;margin:4px 0}
h2{font-size:19px;margin:28px 0 8px}
td code{overflow-wrap:anywhere}
code{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:13px}
.crumbs,.path,.meta,.note{color:var(--muted);margin:2px 0}
.private{display:inline-block;border:1.5px solid var(--finding);color:var(--fg);border-radius:4px;padding:0 6px;font-size:13px;font-weight:600}
.state{border-left:4px solid var(--line);padding:4px 10px;margin:6px 0}
.state.bad{border-left-color:var(--finding)}
nav ul{list-style:none;padding:0;margin:8px 0;display:flex;flex-wrap:wrap;gap:6px 16px}
figure.drawing{margin:8px 0;overflow-x:auto;border:1px solid var(--line);border-radius:8px;padding:4px}
ul.legend{list-style:none;padding:0;margin:6px 0;display:flex;flex-wrap:wrap;gap:4px 18px;font-size:13px}
ul.legend svg{vertical-align:middle;margin-right:6px}
.swatch{fill:var(--fill);stroke:var(--stroke);stroke-width:1.5}
.table-wrap{overflow-x:auto}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{text-align:left;vertical-align:top;padding:4px 8px;border-bottom:1px solid var(--line)}
th{font-weight:600}
.badge{display:inline-block;min-width:26px;text-align:center;border-radius:8px;padding:0 6px;font-size:12px;font-weight:700;background:var(--finding);color:var(--finding-fg)}
.badge.note{background:var(--bg);color:var(--fg);border:1.5px solid var(--finding)}
tr:target td{outline:2px solid var(--link)}
";

/// The CSS of a matrix, in the head of a page that has one only, so a page without stays as it
/// was. The wrapper scrolls both ways, so the column heads stick to its top and the row heads to
/// its left. The heads of the parts wrap, so a table with long part names narrows; the cells and
/// the heads of the blocks keep one line.
const MATRIX_CSS: &str = "\
.matrix-wrap{overflow:auto;max-height:80vh;border:1px solid var(--line);border-radius:8px;margin:8px 0}
table.matrix{width:auto;border-collapse:separate;border-spacing:0}
table.matrix caption{text-align:left;color:var(--muted);font-size:13px;padding:4px 8px}
table.matrix th,table.matrix td{border-bottom:1px solid var(--line);border-right:1px solid var(--line);background:var(--bg)}
table.matrix td,table.matrix th.block{white-space:nowrap}
table.matrix thead th,table.matrix thead td{position:sticky;z-index:2}
table.matrix thead tr:first-child>*{top:0;height:30px}
table.matrix thead tr+tr>*{top:30px}
table.matrix td.corner{left:0;z-index:3}
table.matrix tbody th{position:sticky;left:0;z-index:1}
table.matrix th.block{color:var(--muted);font-size:13px;border-top:3px solid var(--stroke)}
table.matrix .head{border-left:4px solid var(--stroke)}
table.matrix .marked{outline:2px solid var(--finding);outline-offset:-2px}
table.matrix .inside{color:var(--muted);font-size:12px;font-weight:400}
";

/// The CSS of the shades of a matrix with `cells: count`, after [`MATRIX_CSS`] in the head of a
/// page that has such a matrix only, so a page of a matrix without counts stays as it was. The
/// count is written in the cell, so the shade is not the only carrier of it.
const SHADE_CSS: &str = "\
table.matrix .count{font-size:15px}
table.matrix td.shade-1{background:color-mix(in srgb,var(--link) 8%,var(--bg))}
table.matrix td.shade-2{background:color-mix(in srgb,var(--link) 16%,var(--bg))}
table.matrix td.shade-3{background:color-mix(in srgb,var(--link) 26%,var(--bg))}
table.matrix td.shade-4{background:color-mix(in srgb,var(--link) 36%,var(--bg))}
";

/// The CSS a page of `scenes` adds: [`MATRIX_CSS`] when one is a matrix, then [`SHADE_CSS`]
/// when one is a matrix with `cells: count`.
fn matrix_css(scenes: &[Scene]) -> String {
    let mut out = String::new();
    if scenes.iter().any(|s| s.matrix.is_some()) {
        out.push_str(MATRIX_CSS);
    }
    if scenes
        .iter()
        .any(|s| s.matrix.as_ref().is_some_and(|m| m.total.is_some()))
    {
        out.push_str(SHADE_CSS);
    }
    out
}

/// The head of every page: the title, the palette of both themes and the CSS, inline.
pub(crate) fn head(title: &str) -> String {
    head_with(title, "")
}

/// [`head`] with `extra` CSS after the page's own.
fn head_with(title: &str, extra: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>{}</title>\n<style>\n{}{}{}{extra}</style>\n</head>\n",
        esc(title),
        palette::css(),
        CSS,
        svg::CSS
    )
}

/// The number marks of the findings `ns` of a matrix, each a link to its row in the list.
fn matrix_marks(m: &Matrix, ns: &[usize]) -> String {
    let mut out = String::new();
    for &n in ns {
        let mark = m.marks.iter().find(|x| x.finding == n);
        let _ = write!(
            out,
            " <a class=\"badge{}\" href=\"#finding-{n}\" title=\"finding {n}: {}\">!{n}</a>",
            if mark.is_none_or(|x| x.gate) {
                ""
            } else {
                " note"
            },
            esc(mark.map_or("", |x| x.rule.as_str()))
        );
    }
    out
}

/// The text of a head of a matrix: its id, for a collapsed region or a group a link to the
/// view of its parts and their number, and its marks.
fn matrix_head(m: &Matrix, head: &Head) -> String {
    let id = format!("<code>{}</code>", esc(&head.id));
    let text = match &head.collapsed {
        Some(c) => {
            let mut inside = if c.members.is_empty() {
                format!("{} part(s) inside", c.parts)
            } else {
                format!("{} parts", c.parts)
            };
            if !c.findings.is_empty() {
                let _ = write!(inside, ", {} finding(s) inside", c.findings.len());
            }
            format!(
                "<a href=\"#view-{}\">{id}</a><br><span class=\"inside\">{}</span>",
                esc(&svg::view_key(&c.view)),
                esc(&inside)
            )
        }
        None => id,
    };
    format!("{text}{}", matrix_marks(m, &head.findings))
}

/// The heads in runs of one block: the first head of each run and its length.
fn block_runs(heads: &[Head]) -> Vec<(&Head, usize)> {
    let mut out: Vec<(&Head, usize)> = Vec::new();
    for h in heads {
        match out.last_mut() {
            Some((first, n)) if first.block == h.block => *n += 1,
            _ => out.push((h, 1)),
        }
    }
    out
}

/// The sentence that says what a matrix shows.
fn matrix_meta(m: &Matrix) -> String {
    let in_cells: usize = m.cells.iter().map(|c| c.links.len()).sum();
    let marks: usize = m
        .targets
        .iter()
        .chain(&m.callers)
        .chain(&m.parts)
        .map(|h| h.findings.len())
        .chain(m.cells.iter().map(|c| c.findings.len()))
        .chain(m.links.iter().map(|l| l.findings.len()))
        .sum();
    let mut meta = format!(
        "Layout matrix: {} target(s) as columns, {} caller(s) as rows, {in_cells} link(s) in {} cell(s), {marks} finding mark(s). {} part(s) and {} link(s) outside the matrix are listed below it.",
        m.targets.len(),
        m.callers.len(),
        m.cells.len(),
        m.parts.len(),
        m.links.len()
    );
    let collapsed = m
        .targets
        .iter()
        .chain(&m.callers)
        .chain(&m.parts)
        .filter(|h| h.collapsed.is_some())
        .map(|h| &h.id)
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    if collapsed > 0 {
        meta.push(' ');
        meta.push_str(&metaspec_docs::documents::matrix_collapsed_sentence(
            collapsed,
        ));
    }
    if let Some(total) = m.total {
        meta.push(' ');
        meta.push_str(&metaspec_docs::documents::matrix_count_sentence(total));
    }
    meta
}

/// The table of a view of layout matrix and the parts and links outside it.
fn matrix(h: &mut String, title: &str, m: &Matrix) {
    if m.targets.is_empty() {
        h.push_str("<p class=\"note\">No part is a target in this view, so the matrix is empty; its parts and links are listed below.</p>\n");
    } else {
        let cell = if m.total.is_some() {
            "the number of the links from its row to its column, shaded by it, and their names"
        } else {
            "the names of the links from its row to its column"
        };
        let _ = write!(
            h,
            "<div class=\"matrix-wrap\" role=\"region\" aria-label=\"{}: matrix\" tabindex=\"0\"><table class=\"matrix\"><caption>Rows: the parts that link to a target; columns: the targets; a cell: {cell}.</caption>\n<thead><tr><td class=\"corner\" rowspan=\"2\"></td>",
            esc(title)
        );
        for (first, n) in block_runs(&m.targets) {
            let _ = write!(
                h,
                "<th scope=\"colgroup\" colspan=\"{n}\" class=\"block c-{}\">{}</th>",
                esc(&first.colour),
                esc(&first.block_label)
            );
        }
        h.push_str("</tr>\n<tr>");
        for t in &m.targets {
            let _ = write!(
                h,
                "<th scope=\"col\" class=\"head c-{}{}\" title=\"{}\">{}</th>",
                esc(&t.colour),
                if t.findings.is_empty() { "" } else { " marked" },
                esc(&t.title),
                matrix_head(m, t)
            );
        }
        h.push_str("</tr></thead>\n");
        let mut k = 0;
        for (first, n) in block_runs(&m.callers) {
            let _ = writeln!(
                h,
                "<tbody><tr class=\"block\"><th scope=\"rowgroup\" colspan=\"{}\" class=\"block c-{}\">{}</th></tr>",
                m.targets.len() + 1,
                esc(&first.colour),
                esc(&first.block_label)
            );
            for c in &m.callers[k..k + n] {
                let _ = write!(
                    h,
                    "<tr><th scope=\"row\" class=\"head c-{}{}\" title=\"{}\">{}</th>",
                    esc(&c.colour),
                    if c.findings.is_empty() { "" } else { " marked" },
                    esc(&c.title),
                    matrix_head(m, c)
                );
                for t in &m.targets {
                    match m
                        .cells
                        .iter()
                        .find(|x| x.caller == c.id && x.target == t.id)
                    {
                        Some(cell) => {
                            let names: Vec<String> = cell.names.iter().map(|n| esc(n)).collect();
                            // `cells: count`: the shade in the class, the count before the names.
                            let (shade, count) = match (cell.shade, cell.count) {
                                (Some(s), Some(n)) => (
                                    format!(" shade-{s}"),
                                    format!("<strong class=\"count\">{n}</strong><br>"),
                                ),
                                _ => (String::new(), String::new()),
                            };
                            let _ = write!(
                                h,
                                "<td class=\"cell{shade}{}\" title=\"{}\">{count}{}{}</td>",
                                if cell.findings.is_empty() {
                                    ""
                                } else {
                                    " marked"
                                },
                                esc(&cell.links.join("\n")),
                                names.join("<br>"),
                                matrix_marks(m, &cell.findings)
                            );
                        }
                        None => h.push_str("<td></td>"),
                    }
                }
                h.push_str("</tr>\n");
            }
            h.push_str("</tbody>\n");
            k += n;
        }
        h.push_str("</table></div>\n");
    }
    if !m.parts.is_empty() {
        h.push_str("<div class=\"table-wrap\"><table><caption>Parts outside the matrix</caption><thead><tr><th>Part</th><th>Block</th><th>Findings</th></tr></thead><tbody>\n");
        for p in &m.parts {
            let _ = writeln!(
                h,
                "<tr><td title=\"{}\">{}</td><td>{}</td><td>{}</td></tr>",
                esc(&p.title),
                matrix_head(
                    m,
                    &Head {
                        findings: Vec::new(),
                        ..p.clone()
                    }
                ),
                esc(&p.block_label),
                matrix_marks(m, &p.findings).trim_start()
            );
        }
        h.push_str("</tbody></table></div>\n");
    }
    if !m.links.is_empty() {
        h.push_str("<div class=\"table-wrap\"><table><caption>Links outside the matrix</caption><thead><tr><th>Link</th><th>From</th><th>To</th><th>Name</th><th>Findings</th></tr></thead><tbody>\n");
        for l in &m.links {
            let _ = writeln!(
                h,
                "<tr><td title=\"{}\"><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                esc(&l.title),
                esc(&l.id),
                esc(&l.from),
                esc(&l.to),
                esc(&l.label),
                matrix_marks(m, &l.findings).trim_start()
            );
        }
        h.push_str("</tbody></table></div>\n");
    }
}

fn swatch(colour: &str, icon: Option<&str>) -> String {
    let mut out = format!(
        "<svg width=\"22\" height=\"18\" viewBox=\"0 0 22 18\" aria-hidden=\"true\" class=\"c-{}\"><rect class=\"swatch\" x=\"1\" y=\"1\" width=\"20\" height=\"16\" rx=\"4\"/>",
        esc(colour)
    );
    if let Some(name) = icon {
        match icons::path(name) {
            Some(d) => {
                let _ = write!(
                    out,
                    "<path style=\"fill:none;stroke:var(--stroke);stroke-width:1.4\" transform=\"translate(4 2)\" d=\"{d}\"/>"
                );
            }
            None => {
                let letter = name.chars().take(1).collect::<String>().to_uppercase();
                let _ = write!(
                    out,
                    "<text x=\"11\" y=\"13\" text-anchor=\"middle\" style=\"fill:var(--stroke);font-size:10px;font-weight:700\">{}</text>",
                    esc(&letter)
                );
            }
        }
    }
    out.push_str("</svg>");
    out
}

/// The legend of a view, then the end of its section.
fn legend(h: &mut String, legend: &[LegendEntry]) {
    h.push_str("<ul class=\"legend\" aria-label=\"Legend\">");
    for entry in legend {
        let _ = write!(
            h,
            "<li>{}<strong>{}</strong>{}</li>",
            swatch(&entry.colour, entry.icon.as_deref()),
            esc(&entry.label),
            if entry.blocks.is_empty() {
                String::new()
            } else {
                format!(": {}", esc(&entry.blocks.join(", ")))
            }
        );
    }
    h.push_str("</ul>\n</section>\n");
}

/// The section of one view: its title, what it shows, the drawing or matrix, the legend.
fn view(h: &mut String, s: &Scene) {
    let _ = writeln!(
        h,
        "<section class=\"view\" id=\"view-{id}\" aria-labelledby=\"view-{id}-h\"><h2 id=\"view-{id}-h\">{}</h2>",
        esc(&s.view.title),
        id = esc(&svg::view_key(&s.view.id))
    );
    if let Some(m) = &s.matrix {
        let _ = writeln!(h, "<p class=\"meta\">{}</p>", esc(&matrix_meta(m)));
        matrix(h, &s.view.title, m);
        legend(h, &s.legend);
        return;
    }
    let edges = s.edges.len();
    // A part a lanes scene draws twice is one part, a dashed box of one name one box.
    let distinct = |ghost: bool| {
        s.boxes
            .iter()
            .filter(|b| b.ghost == ghost)
            .map(|b| b.id.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    let (boxes, ghosts) = (distinct(false), distinct(true));
    let mut meta = format!(
        "Layout {}: {boxes} part(s), {edges} link(s), {} finding mark(s).",
        s.view.layout,
        s.marks.len()
    );
    if ghosts > 0 {
        meta.push_str(&format!(
            " {ghosts} dashed box(es) for names that links give and no part has."
        ));
    }
    if s.view.implicit {
        meta.push_str(
            " metaspec adds this view because the views of the class leave a part or link out.",
        );
    }
    if !s.badges.is_empty() {
        let hubs = s.boxes.iter().filter(|b| b.hub).count();
        meta.push_str(&format!(
            " {} more link(s) go to {hubs} hub(s), each hub drawn once; each such link is drawn as a badge on its caller, and the view {}/edges draws it as an edge.",
            s.badges.len(),
            s.view.id
        ));
    }
    let groups = s
        .boxes
        .iter()
        .filter(|b| b.collapsed.as_ref().is_some_and(|c| !c.members.is_empty()))
        .count();
    let regions = s.boxes.iter().filter(|b| b.collapsed.is_some()).count() - groups;
    if regions > 0 {
        meta.push(' ');
        meta.push_str(&metaspec_docs::documents::region_sentence(regions));
    }
    if groups > 0 {
        meta.push(' ');
        meta.push_str(&metaspec_docs::documents::group_sentence(groups));
    }
    let meta = metaspec_layout::sides::sentence(s).unwrap_or(meta);
    let _ = writeln!(h, "<p class=\"meta\">{}</p>", esc(&meta));
    // The SVG prefix is the view's key (`svg::view_key`: every byte outside `[A-Za-z0-9_/-]`
    // escaped as `~xx`, so no two views share it and it holds no whitespace) with `/` as `.`,
    // which no key holds: the ids of `<id>/edges` and `<id>/<box>` meet no declared view's.
    let _ = writeln!(
        h,
        "<figure class=\"drawing\">{}</figure>",
        svg::svg(s, &svg::view_prefix(&s.view.id))
    );
    legend(h, &s.legend);
}

/// The list of findings, each with the views that mark it.
fn findings(h: &mut String, p: &DocumentPage) {
    h.push_str("<section id=\"findings\" aria-labelledby=\"findings-h\"><h2 id=\"findings-h\">Findings</h2>\n");
    if p.findings.is_empty() {
        h.push_str("<p>None.</p>\n");
    } else {
        h.push_str("<div class=\"table-wrap\"><table><thead><tr><th>#</th><th>Rule</th><th>Gate</th><th>Subject</th><th>Message</th><th>Drawn in</th></tr></thead><tbody>\n");
        for f in &p.findings {
            let drawn = if f.drawn_in.is_empty() {
                if f.subject == "document" {
                    String::from("the whole document")
                } else {
                    String::from("not drawn: no part or link of this id")
                }
            } else {
                f.drawn_in
                    .iter()
                    .map(|v| {
                        let title = p
                            .scenes
                            .iter()
                            .find(|s| &s.view.id == v)
                            .map_or(v.as_str(), |s| s.view.title.as_str());
                        format!(
                            "<a href=\"#view-{}\">{}</a>",
                            esc(&svg::view_key(v)),
                            esc(title)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let _ = writeln!(
                h,
                "<tr id=\"finding-{n}\"><td><span class=\"badge{}\">!{n}</span></td><td><code>{}</code></td><td>{}</td><td><code>{}</code></td><td>{}</td><td>{drawn}</td></tr>",
                if f.gate { "" } else { " note" },
                esc(&f.rule),
                match (f.gate, f.outcome) {
                    (true, _) => "gate",
                    (false, Some(outcome)) => outcome.word(),
                    (false, None) => "not gated",
                },
                esc(&f.subject),
                esc(&f.message),
                n = f.n
            );
        }
        h.push_str("</tbody></table></div>\n");
    }
    h.push_str("</section>\n");
}

/// A part's id in the table of parts: a link to `href` when it has one.
fn part_id(id: &str, href: Option<&str>) -> String {
    match href {
        Some(href) => format!("<a href=\"{}\"><code>{}</code></a>", esc(href), esc(id)),
        None => format!("<code>{}</code>", esc(id)),
    }
}

/// The start of the section `id` with the heading `title` up to its table; folded (D262), the
/// table follows a closed `<details>` whose summary names the table and its `rows`.
fn table_section(h: &mut String, id: &str, title: &str, rows: usize, fold: bool) {
    let _ = write!(
        h,
        "<section id=\"{id}\" aria-labelledby=\"{id}-h\"><h2 id=\"{id}-h\">{title}</h2>"
    );
    if fold {
        let _ = write!(
            h,
            "<details><summary>{title} · {rows} {}</summary>",
            if rows == 1 { "row" } else { "rows" }
        );
    }
}

/// The end of a section [`table_section`] started.
fn table_section_end(h: &mut String, fold: bool) {
    h.push_str("</tbody></table></div>");
    if fold {
        h.push_str("</details>");
    }
    h.push_str("</section>\n");
}

/// The table of parts; `link` gives the page a part's id links to, if any; `fold` writes it
/// folded.
fn parts(h: &mut String, p: &DocumentPage, link: &dyn Fn(&str) -> Option<String>, fold: bool) {
    table_section(h, "parts", "Parts", p.graph.parts.len(), fold);
    h.push_str("<div class=\"table-wrap\"><table><thead><tr><th>Part</th><th>Block</th><th>Contained</th><th>Fields</th></tr></thead><tbody>\n");
    for part in &p.graph.parts {
        let contained = match (&part.inside, &part.per) {
            (Some(i), Some(per)) => format!("in {i}, per {per}"),
            (Some(i), None) => format!("in {i}"),
            (None, Some(per)) => format!("per {per}"),
            (None, None) => String::new(),
        };
        let fields: Vec<String> = part
            .fields
            .iter()
            .map(|(k, v)| format!("{k}: {}", value(v)))
            .collect();
        let _ = writeln!(
            h,
            "<tr><td>{}{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            part_id(&part.id, link(&part.id).as_deref()),
            if part.on_border {
                " (on the border)"
            } else {
                ""
            },
            esc(part.block.as_deref().unwrap_or("")),
            esc(&contained),
            esc(&fields.join("; "))
        );
    }
    table_section_end(h, fold);
}

/// The table of links; `fold` writes it folded.
fn links(h: &mut String, p: &DocumentPage, fold: bool) {
    table_section(h, "links", "Links", p.graph.links.len(), fold);
    h.push_str("<div class=\"table-wrap\"><table><thead><tr><th>Link</th><th>From</th><th>To</th><th>Carries</th><th>Fields</th></tr></thead><tbody>\n");
    for link in &p.graph.links {
        let fields: Vec<String> = link
            .fields
            .iter()
            .map(|(k, v)| format!("{k}: {}", value(v)))
            .collect();
        let _ = writeln!(
            h,
            "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc(&link.id),
            esc(link.from.as_deref().unwrap_or("")),
            esc(link.to.as_deref().unwrap_or("")),
            esc(link.carries.as_deref().unwrap_or("")),
            esc(&fields.join("; "))
        );
    }
    table_section_end(h, fold);
}

/// The end of a page: its data element and the closing tags.
fn end(h: &mut String, p: &DocumentPage) {
    h.push_str("</main>\n");
    let data = serde_json::to_string(p)
        .unwrap_or_default()
        .replace('<', "\\u003c");
    let _ = writeln!(
        h,
        "<script type=\"application/json\" id=\"metaspec-data\">{data}</script>"
    );
    h.push_str("</body>\n</html>\n");
}

/// The page of one document.
pub fn document(p: &DocumentPage) -> String {
    let mut h = head_with(
        &format!("{} · {} · {}", p.name, p.class_title, p.title),
        &matrix_css(&p.scenes),
    );
    h.push_str("<body>\n<header>\n");
    let _ = writeln!(
        h,
        "<p class=\"crumbs\"><a href=\"../index.html\">{}</a> / {}</p>",
        esc(&p.title),
        esc(&p.class_title)
    );
    if p.visibility == "private" {
        h.push_str("<p><span class=\"private\">private pack: not for publication</span></p>\n");
    }
    let _ = writeln!(
        h,
        "<h1>{}</h1>\n<p class=\"path\"><code>{}</code></p>",
        esc(&p.name),
        esc(&p.document)
    );
    // A relative href is relative to the output root (D376): one `../` per directory of the page.
    let up = "../".repeat(p.page.matches('/').count());
    outside(&mut h, &links::drawn_from(&p.links, &up));
    h.push_str("</header>\n<main>\n");

    let (sentence, bad) = check_sentence(p);
    let _ = writeln!(
        h,
        "<section id=\"check\" aria-labelledby=\"check-h\"><h2 id=\"check-h\">Check</h2><p class=\"state{}\">{}</p><p class=\"note\">A finding is a numbered mark on the part or link it names (filled: gated; outlined: not gated) and a row of the list below.</p></section>",
        if bad { " bad" } else { "" },
        esc(&sentence)
    );

    h.push_str("<nav aria-label=\"Views\"><ul>");
    for s in &p.scenes {
        let _ = write!(
            h,
            "<li><a href=\"#view-{}\">{}</a></li>",
            esc(&svg::view_key(&s.view.id)),
            esc(&s.view.title)
        );
    }
    h.push_str("<li><a href=\"#findings\">Findings</a></li><li><a href=\"#parts\">Parts</a></li><li><a href=\"#links\">Links</a></li></ul></nav>\n");

    for s in &p.scenes {
        view(&mut h, s);
    }

    findings(&mut h, p);

    parts(
        &mut h,
        p,
        &|id| {
            p.focus
                .iter()
                .find(|f| f.part == id)
                .map(|f| rel_file(&p.page, &f.page.page))
        },
        false,
    );

    links(&mut h, p, false);

    let mut marked: Vec<(String, String, String)> = Vec::new();
    for part in &p.graph.parts {
        for m in &part.markers {
            marked.push((
                format!("part {} {}", part.id, m.path),
                value(&m.value),
                value(&m.vary),
            ));
        }
    }
    for link in &p.graph.links {
        for m in &link.markers {
            marked.push((
                format!("link {} {}", link.id, m.path),
                value(&m.value),
                value(&m.vary),
            ));
        }
    }
    for m in &p.graph.markers {
        marked.push((m.path.clone(), value(&m.value), value(&m.vary)));
    }
    if !marked.is_empty() {
        h.push_str("<section id=\"marked\" aria-labelledby=\"marked-h\"><h2 id=\"marked-h\">Marked places</h2><div class=\"table-wrap\"><table><thead><tr><th>Place</th><th>Value</th><th>Varies over</th></tr></thead><tbody>\n");
        for (place, v, vary) in &marked {
            let _ = writeln!(
                h,
                "<tr><td><code>{}</code></td><td>{}</td><td>{}</td></tr>",
                esc(place),
                esc(v),
                esc(vary)
            );
        }
        h.push_str("</tbody></table></div></section>\n");
    }

    end(&mut h, p);
    h
}

/// One link to a page outside the pack, opened with `rel="noopener"`, its title escaped (D328).
fn anchor(l: &Link) -> String {
    format!(
        "<a href=\"{}\" rel=\"noopener\">{}</a>",
        esc(&l.href),
        esc(&l.title)
    )
}

/// The links of a header to pages outside the pack; nothing without links, so such a page stays
/// as it was (D329).
fn outside(h: &mut String, links: &[Link]) {
    if links.is_empty() {
        return;
    }
    h.push_str("<nav aria-label=\"Outside the pack\"><ul>");
    for l in links {
        let _ = write!(h, "<li>{}</li>", anchor(l));
    }
    h.push_str("</ul></nav>\n");
}

/// The path from the page file `from` to the page file `to`, both relative to the output
/// directory.
pub(crate) fn rel_file(from: &str, to: &str) -> String {
    let mut dir: Vec<&str> = from.split('/').collect();
    dir.pop();
    let to: Vec<&str> = to.split('/').collect();
    let common = dir
        .iter()
        .zip(&to[..to.len() - 1])
        .take_while(|(a, b)| a == b)
        .count();
    format!(
        "{}{}",
        "../".repeat(dir.len() - common),
        to[common..].join("/")
    )
}

/// The focus page `f` of a part of the document `doc`: the part, every part one link away and
/// the links among them in one drawing, the findings about them, and their tables; each part
/// with a focus page links it. The tables of parts and links are folded as the class says (D262).
pub fn focus(doc: &DocumentPage, f: &Focus, class: Option<&DocumentClass>) -> String {
    let folds = |t: FocusTable, rows: usize| class.is_some_and(|c| c.focus_folds(t, rows));
    let p = &f.page;
    let mut h = head_with(
        &format!("{} · {} · {} · {}", f.part, p.name, p.class_title, p.title),
        &matrix_css(&p.scenes),
    );
    h.push_str("<body>\n<header>\n");
    let _ = writeln!(
        h,
        "<p class=\"crumbs\"><a href=\"{}\">{}</a> / {} / <a href=\"{}\">{}</a></p>",
        esc(&rel_file(&p.page, "index.html")),
        esc(&p.title),
        esc(&p.class_title),
        esc(&rel_file(&p.page, &doc.page)),
        esc(&p.name)
    );
    if p.visibility == "private" {
        h.push_str("<p><span class=\"private\">private pack: not for publication</span></p>\n");
    }
    let _ = writeln!(
        h,
        "<h1>Focus on <code>{}</code></h1>\n<p class=\"path\"><code>{}</code></p>\n</header>\n<main>",
        esc(&f.part),
        esc(&p.document)
    );
    let near = p.graph.parts.iter().filter(|x| x.id != f.part).count();
    // The first view that is neither lanes nor cards: a focus page draws in it (D248).
    let first = doc
        .scenes
        .iter()
        .find(|s| Layout::draws_focus_named(&s.view.layout))
        .map_or("", |s| s.view.title.as_str());
    let note = if p.selector.is_some() {
        format!(
            "The part {}, the {near} part(s) one link away from it in either direction, and the {} link(s) among them: its callers left, the part in the middle, its callees right; a link between two of its neighbours is in the table of links only. The findings are those of the document's check about these parts and links, numbered as on the document's page.",
            f.part,
            p.graph.links.len()
        )
    } else {
        format!(
            "The part {}, the {near} part(s) one link away from it in either direction, and the {} link(s) among them, in the layout of the document's first view, {first}. The findings are those of the document's check about these parts and links, numbered as on the document's page.",
            f.part,
            p.graph.links.len()
        )
    };
    let _ = writeln!(h, "<p class=\"note\">{}</p>", esc(&note));
    for s in &p.scenes {
        view(&mut h, s);
    }
    findings(&mut h, p);
    let page_of = |id: &str| {
        doc.focus
            .iter()
            .find(|x| x.part == id)
            .map(|x| rel_file(&p.page, &x.page.page))
    };
    parts(
        &mut h,
        p,
        &page_of,
        folds(FocusTable::Parts, p.graph.parts.len()),
    );
    links(&mut h, p, folds(FocusTable::Links, p.graph.links.len()));
    tables(&mut h, p);
    if let Some(s) = &p.selector {
        selector(&mut h, s, &page_of);
    }
    end(&mut h, p);
    h
}

/// The selector a focus page in the layout `sides` ends with (D229): a list of the regions of the
/// document, then a list of the parts of this part's region, each a link to its focus page.
fn selector(
    h: &mut String,
    s: &metaspec_docs::document::Selector,
    page_of: &dyn Fn(&str) -> Option<String>,
) {
    h.push_str("<section id=\"selector\" aria-labelledby=\"selector-h\"><h2 id=\"selector-h\">Regions</h2>\n");
    let list = |h: &mut String, ids: &[String]| {
        if ids.is_empty() {
            h.push_str("<p>None.</p>\n");
            return;
        }
        h.push_str("<ul>");
        for id in ids {
            let _ = write!(h, "<li>{}</li>", part_id(id, page_of(id).as_deref()));
        }
        h.push_str("</ul>\n");
    };
    list(h, &s.regions);
    match &s.region {
        Some(r) => {
            let _ = writeln!(h, "<h3>Parts in <code>{}</code></h3>", esc(r));
            list(h, &s.members);
        }
        None => h.push_str("<h3>Parts of its region</h3>\n<p>The part is in no region.</p>\n"),
    }
    h.push_str("</section>\n");
}

/// The tables of a focus page, `{title, at, key, columns, rows}` each; none when it has none.
fn tables(h: &mut String, p: &DocumentPage) {
    for (n, t) in p.tables.iter().enumerate() {
        let cells = |v: &Value| -> Vec<String> {
            v.as_array()
                .map(|a| {
                    a.iter()
                        .map(|c| c.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default()
        };
        let _ = write!(
            h,
            "<section id=\"table-{n}\" aria-labelledby=\"table-{n}-h\"><h2 id=\"table-{n}-h\">{}</h2><div class=\"table-wrap\"><table><thead><tr>",
            esc(t["title"].as_str().unwrap_or(""))
        );
        for c in cells(&t["columns"]) {
            let _ = write!(h, "<th>{}</th>", esc(&c));
        }
        h.push_str("</tr></thead><tbody>\n");
        for row in t["rows"].as_array().into_iter().flatten() {
            h.push_str("<tr>");
            for c in cells(row) {
                let _ = write!(h, "<td>{}</td>", esc(&c));
            }
            h.push_str("</tr>\n");
        }
        h.push_str("</tbody></table></div></section>\n");
    }
}

/// The index page: every class, and for a drawn class every document with its check. With
/// `quality`, the file of the quality page, one line more links it; without, the index is the
/// same as before the quality page existed.
pub fn index(pack: &Pack, rendered: &Rendered, quality: Option<&str>) -> String {
    let title = &pack.manifest.title;
    let mut h = head(title);
    h.push_str("<body>\n<header>\n");
    if pack.manifest.visibility == metaspec_core::manifest::Visibility::Private {
        h.push_str("<p><span class=\"private\">private pack: not for publication</span></p>\n");
    }
    let _ = writeln!(h, "<h1>{}</h1>", esc(title));
    if let Some(summary) = &pack.manifest.summary {
        let _ = writeln!(h, "<p>{}</p>", esc(summary));
    }
    outside(&mut h, &pack.manifest.links);
    h.push_str("</header>\n<main>\n");
    if let Some(file) = quality {
        let _ = writeln!(
            h,
            "<nav aria-label=\"Pages\"><ul><li><a href=\"{}\">Quality</a></li></ul></nav>",
            esc(file)
        );
    }
    for class in &rendered.classes {
        let _ = writeln!(
            h,
            "<section id=\"class-{id}\" aria-labelledby=\"class-{id}-h\"><h2 id=\"class-{id}-h\">{}</h2>",
            esc(&class.title),
            id = esc(&class.class)
        );
        if class.shape != Shape::PartsLinks {
            let _ = writeln!(
                h,
                "<p class=\"note\">{} document(s) of shape {}; these pages draw only parts-links/1 documents.</p></section>",
                class.documents,
                class.shape.as_str()
            );
            continue;
        }
        let linked = class.pages.iter().any(|p| !p.links.is_empty());
        h.push_str("<div class=\"table-wrap\"><table><thead><tr><th>Document</th><th>Check</th><th>Findings</th><th>Views</th>");
        if linked {
            h.push_str("<th>Outside the pack</th>");
        }
        h.push_str("</tr></thead><tbody>\n");
        for p in &class.pages {
            let gated = p.findings.iter().filter(|f| f.gate).count();
            let check = match (&p.check.state, &p.check.result) {
                (CheckState::Ran, Some(r)) if r.valid => String::from("valid"),
                (CheckState::Ran, _) => String::from("not valid"),
                (state, _) => format!("not checked ({})", state_word(*state)),
            };
            let _ = write!(
                h,
                "<tr><td><a href=\"{}\">{}</a><br><code>{}</code></td><td>{}</td><td>{} ({gated} gated)</td><td>{}</td>",
                esc(&p.page),
                esc(&p.name),
                esc(&p.document),
                esc(&check),
                p.findings.len(),
                p.scenes.len()
            );
            if linked {
                // The index is the output root: each href as put in (D376).
                let anchors: Vec<String> = p.links.iter().map(anchor).collect();
                let _ = write!(h, "<td>{}</td>", anchors.join("<br>"));
            }
            h.push_str("</tr>\n");
        }
        h.push_str("</tbody></table></div></section>\n");
    }
    h.push_str("</main>\n</body>\n</html>\n");
    h
}
