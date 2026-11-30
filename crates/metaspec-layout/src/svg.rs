//! A scene as one SVG element for a page. Colours are classes (`c-<name>`) and variables the
//! page's CSS sets per theme ([`crate::palette::css`]); the SVG has no colour value of its own.
//! Every box and edge has its identifiers on hover; a finding is a numbered mark that links to
//! its row in the page's list.

use crate::scene::Scene;
use crate::text::{esc, fit, px};
use crate::{ICON, LABEL_H, LINE_H, PAD, icons, mark_width};
use std::fmt::Write as _;

/// The CSS of a scene's elements; the palette's CSS sets the variables.
pub const CSS: &str = "\
svg.scene{display:block;max-width:none;font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif}
svg.scene .band{fill:var(--band);stroke:none}
svg.scene .band-title{fill:var(--muted);font-size:11px;font-weight:600}
svg.scene .box>rect.body{fill:var(--fill);stroke:var(--stroke);stroke-width:1.5}
svg.scene .box.container>rect.body{fill:var(--bg)}
svg.scene .box.ghost>rect.body{fill:var(--bg);stroke-dasharray:5 3}
svg.scene .box>rect.edge-of-border{fill:none;stroke:var(--stroke);stroke-width:1;stroke-dasharray:2 2}
svg.scene .box.marked>rect.body{stroke:var(--finding);stroke-width:2.5}
svg.scene .label{fill:var(--fg);font-size:13px;font-weight:600}
svg.scene .child .label{font-size:11px;font-weight:500}
svg.scene .line{fill:var(--fg);font-size:11px}
svg.scene .icon{fill:none;stroke:var(--stroke);stroke-width:1.4;stroke-linecap:round;stroke-linejoin:round}
svg.scene .monogram{fill:var(--stroke);font-size:10px;font-weight:700}
svg.scene .edge>path{fill:none;stroke:var(--line);stroke-width:1.4}
svg.scene .edge.added>path{stroke-dasharray:6 4}
svg.scene .edge.marked>path{stroke:var(--finding);stroke-width:2.4;stroke-dasharray:8 3}
svg.scene .arrowhead{fill:var(--line)}
svg.scene .pill{fill:var(--bg);stroke:var(--line);stroke-width:1}
svg.scene .edge.marked .pill{stroke:var(--finding);stroke-width:1.6}
svg.scene .edge-label{fill:var(--fg);font-size:11px}
svg.scene .mark rect{fill:var(--finding)}
svg.scene .mark text{fill:var(--finding-fg);font-size:10px;font-weight:700}
svg.scene .mark.note rect{fill:var(--bg);stroke:var(--finding);stroke-width:1.5}
svg.scene .mark.note text{fill:var(--fg)}
";

/// The CSS of hubs and badges, inside the SVG of a scene that has them, so a page without hubs
/// stays as it was.
pub const HUB_CSS: &str = "svg.scene .box.hub>rect.body{stroke-width:3}svg.scene .hublink.marked .pill{stroke:var(--finding);stroke-width:1.6}";

/// The CSS of collapsed regions, inside the SVG of a scene that has one, so a page without stays
/// as it was.
pub const REGION_CSS: &str = "svg.scene .box.collapsed>rect.body{stroke-width:3}svg.scene .box.collapsed.inside-marked>rect.body{stroke:var(--finding)}";

fn curve(points: &[[f64; 2]]) -> String {
    let mut d = String::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            let _ = write!(d, "M{} {}", px(p[0]), px(p[1]));
            continue;
        }
        let a = points[i - 1];
        if (a[0] - p[0]).abs() < 0.05 {
            let _ = write!(d, "L{} {}", px(p[0]), px(p[1]));
        } else {
            let my = (a[1] + p[1]) / 2.0;
            let _ = write!(
                d,
                "C{} {} {} {} {} {}",
                px(a[0]),
                px(my),
                px(p[0]),
                px(my),
                px(p[0]),
                px(p[1])
            );
        }
    }
    d
}

fn polyline(points: &[[f64; 2]]) -> String {
    let mut d = String::new();
    for (i, p) in points.iter().enumerate() {
        let _ = write!(
            d,
            "{}{} {}",
            if i == 0 { "M" } else { "L" },
            px(p[0]),
            px(p[1])
        );
    }
    d
}

/// A view id as it stands in an HTML id, a fragment, an `aria-labelledby` token or an SVG prefix
/// of a page: each byte outside `[A-Za-z0-9_/-]` is `~` and two lowercase hex digits (`~` is
/// `~7e`), so the key is injective, holds no whitespace and no `.`, and an id made only of those
/// characters keeps its bytes. A view id is the raw text everywhere it is read.
pub fn view_key(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for b in id.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'/' | b'-') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("~{b:02x}"));
        }
    }
    out
}

/// The SVG prefix of a view on a page: `v-` and its [`view_key`] with `/` as `.`, which no key
/// holds, so the views `<id>/edges` and `<id>/<box>` meet no declared view's ids.
pub fn view_prefix(id: &str) -> String {
    format!("v-{}", view_key(id).replace('/', "."))
}

/// The SVG of a scene. `prefix` makes its element ids unique in a page that holds several
/// scenes: a box is `<prefix>-b<n>`, an edge `<prefix>-e<n>`, in the order of the scene.
pub fn svg(scene: &Scene, prefix: &str) -> String {
    let mut out = String::new();
    let (w, h) = (px(scene.width), px(scene.height));
    // An svg that draws a link (a box with a focus page, a collapsed region's box, a finding
    // mark) is a group: an element of role img holds no interactive element (D594).
    let links = !scene.marks.is_empty()
        || scene
            .boxes
            .iter()
            .any(|b| b.focus.is_some() || b.collapsed.is_some());
    let role = if links { "group" } else { "img" };
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"scene\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"{role}\" aria-labelledby=\"{p}-t {p}-d\">",
        p = esc(prefix)
    );
    let badges = if scene.badges.is_empty() {
        String::new()
    } else {
        format!(
            "; {} links to a hub, each a badge on its caller's box",
            scene.badges.len()
        )
    };
    let collapsed = scene.boxes.iter().filter(|b| b.collapsed.is_some()).count();
    let groups = scene
        .boxes
        .iter()
        .filter(|b| b.collapsed.as_ref().is_some_and(|c| !c.members.is_empty()))
        .count();
    let regions = collapsed - groups;
    let badges = if regions == 0 {
        badges
    } else {
        format!(
            "{badges}; {regions} collapsed regions, each one box that links the view of its parts"
        )
    };
    let badges = match groups {
        0 => badges,
        1 => format!(
            "{badges}; 1 group of parts outside a region, one box that links the view of its parts"
        ),
        n => format!(
            "{badges}; {n} groups of parts outside a region, each one box that links the view of its parts"
        ),
    };
    // A cards scene draws no edge: it says how many cards and bands it has. A direct scene (its
    // edges have a weight) draws no label on an edge without a finding: its title names it.
    let direct = scene.edges.iter().any(|e| e.weight.is_some());
    let drawn = if scene.view.layout == "cards" {
        format!(
            "{} cards in {} bands, no edges",
            scene.boxes.len(),
            scene.rows.len()
        )
    } else if direct {
        format!(
            "{} boxes and {} edges, each one curve whose title names what it carries",
            scene.boxes.len(),
            scene.edges.len()
        )
    } else {
        format!(
            "{} boxes and {} edges, each edge labelled by what it carries",
            scene.boxes.len(),
            scene.edges.len()
        )
    };
    let _ = write!(
        out,
        "<title id=\"{p}-t\">{} of {}</title><desc id=\"{p}-d\">{drawn}{badges}; {} findings marked with their number. The tables below the drawing list the same parts, links and findings as text.</desc>",
        esc(&scene.view.title),
        esc(&scene.document),
        scene.marks.len(),
        p = esc(prefix)
    );
    // A direct scene sizes its arrowhead in px, so a heavy line keeps a small head, and draws
    // its edges behind the boxes (D363, D364).
    let size = if direct {
        "markerUnits=\"userSpaceOnUse\" markerWidth=\"10\" markerHeight=\"10\""
    } else {
        "markerWidth=\"7\" markerHeight=\"7\""
    };
    let _ = write!(
        out,
        "<defs><marker id=\"{}-arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" {size} orient=\"auto-start-reverse\"><path d=\"M0 0L10 5L0 10z\" class=\"arrowhead\"/></marker></defs>",
        esc(prefix)
    );
    if !scene.badges.is_empty() || scene.boxes.iter().any(|b| b.hub) {
        out.push_str("<style>");
        out.push_str(HUB_CSS);
        out.push_str("</style>");
    }
    if collapsed > 0 {
        out.push_str("<style>");
        out.push_str(REGION_CSS);
        out.push_str("</style>");
    }

    if !scene.rows.is_empty() {
        out.push_str("<g class=\"bands\">");
        for band in &scene.rows {
            let _ = write!(
                out,
                "<rect class=\"band\" x=\"4\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\"/><text class=\"band-title\" x=\"12\" y=\"{}\">{}</text>",
                px(band.y),
                px(scene.width - 8.0),
                px(band.h),
                px(band.y + 16.0),
                esc(&band.title)
            );
        }
        out.push_str("</g>");
    }

    if direct {
        out.push_str(&edges(scene, prefix));
    }

    out.push_str("<g class=\"boxes\">");
    for (i, b) in scene.boxes.iter().enumerate() {
        let mut class = format!("box c-{}", b.colour);
        for (on, name) in [
            (b.ghost, "ghost"),
            (b.container, "container"),
            (b.parent.is_some() && b.lines.is_empty(), "child"),
            (!b.findings.is_empty(), "marked"),
            (b.hub, "hub"),
            (b.collapsed.is_some(), "collapsed"),
            (
                b.collapsed.as_ref().is_some_and(|c| !c.findings.is_empty()),
                "inside-marked",
            ),
        ] {
            if on {
                class.push(' ');
                class.push_str(name);
            }
        }
        if let Some(c) = &b.collapsed {
            let _ = write!(out, "<a href=\"#view-{}\">", esc(&view_key(&c.view)));
        } else if let Some(focus) = &b.focus {
            // A part's box opens the part's focus page.
            let _ = write!(out, "<a href=\"{}\">", esc(focus));
        }
        let _ = write!(
            out,
            "<g class=\"{class}\" id=\"{}-b{i}\" data-id=\"{}\"><title>{}</title>",
            esc(prefix),
            esc(&b.id),
            esc(&b.title)
        );
        if b.on_border {
            let _ = write!(
                out,
                "<rect class=\"edge-of-border\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\"/>",
                px(b.x - 3.0),
                px(b.y - 3.0),
                px(b.w + 6.0),
                px(b.h + 6.0)
            );
        }
        let _ = write!(
            out,
            "<rect class=\"body\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\"/>",
            px(b.x),
            px(b.y),
            px(b.w),
            px(b.h)
        );
        if b.parent.is_some() && b.lines.is_empty() {
            let _ = write!(
                out,
                "<text class=\"label\" x=\"{}\" y=\"{}\">{}</text>",
                px(b.x + 8.0),
                px(b.y + 16.0),
                esc(&b.label)
            );
        } else {
            let mut lx = b.x + PAD;
            if let Some(icon) = &b.icon {
                let (ix, iy) = (b.x + PAD, b.y + PAD);
                match icons::path(icon) {
                    Some(d) => {
                        let _ = write!(
                            out,
                            "<path class=\"icon\" transform=\"translate({} {}) scale({})\" d=\"{d}\"><title>{}</title></path>",
                            px(ix),
                            px(iy),
                            ICON / 14.0,
                            esc(icon)
                        );
                    }
                    None => {
                        let letter: String =
                            icon.chars().take(1).collect::<String>().to_uppercase();
                        let _ = write!(
                            out,
                            "<g><title>{}</title><circle class=\"icon\" cx=\"{}\" cy=\"{}\" r=\"7.5\"/><text class=\"monogram\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g>",
                            esc(icon),
                            px(ix + 8.0),
                            px(iy + 8.0),
                            px(ix + 8.0),
                            px(iy + 11.5),
                            esc(&letter)
                        );
                    }
                }
                lx += ICON + 6.0;
            }
            let _ = write!(
                out,
                "<text class=\"label\" x=\"{}\" y=\"{}\">{}</text>",
                px(lx),
                px(b.y + PAD + 13.0),
                esc(&b.label)
            );
            for (k, line) in b.lines.iter().enumerate() {
                let _ = write!(
                    out,
                    "<text class=\"line\" x=\"{}\" y=\"{}\">{}</text>",
                    px(b.x + PAD),
                    px(b.y + PAD + LABEL_H + 11.0 + k as f64 * LINE_H),
                    esc(line)
                );
            }
        }
        out.push_str("</g>");
        if b.collapsed.is_some() || b.focus.is_some() {
            out.push_str("</a>");
        }
    }
    out.push_str("</g>");

    if !scene.badges.is_empty() {
        out.push_str("<g class=\"hublinks\">");
        for (i, b) in scene.badges.iter().enumerate() {
            let marks: f64 = b.findings.iter().map(|&n| mark_width(n) + 3.0).sum();
            let r = &b.at;
            // A badge cut to its caller's box (D313) draws its label with an ellipsis, and its
            // title begins with the whole label; its pill holds its marks and `…` (D325).
            let label = fit(&b.label, (r.w - marks - 14.0).max(0.0), 11.0, false);
            let title = if label == b.label {
                b.title.clone()
            } else {
                format!("{}\n{}", b.label, b.title)
            };
            let _ = write!(
                out,
                "<g class=\"hublink{}\" id=\"{}-h{i}\" data-id=\"{}\"><title>{}</title><rect class=\"pill\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\"/><text class=\"edge-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g>",
                if b.findings.is_empty() { "" } else { " marked" },
                esc(prefix),
                esc(&b.id),
                esc(&title),
                px(r.x),
                px(r.y),
                px(r.w),
                px(r.h),
                px(r.x + marks + (r.w - marks) / 2.0),
                px(r.y + 13.0),
                esc(&label)
            );
        }
        out.push_str("</g>");
    }

    if !direct {
        out.push_str(&edges(scene, prefix));
    }

    out.push_str("<g class=\"marks\">");
    if direct {
        out.push_str(&direct_pills(scene));
    }
    for m in &scene.marks {
        let class = if m.gate { "mark" } else { "mark note" };
        let text = format!("!{}", m.finding);
        let _ = write!(
            out,
            "<a href=\"#finding-{n}\"><g class=\"{class}\"><title>finding {n}: {} on {}{}</title><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g></a>",
            esc(&m.rule),
            esc(&m.subject),
            mark_note(m.gate, m.outcome),
            px(m.x - m.w / 2.0),
            px(m.y - 8.0),
            px(m.w),
            px(m.x),
            px(m.y + 3.5),
            esc(&text),
            n = m.finding
        );
    }
    out.push_str("</g></svg>");
    out
}

/// What the title of a finding's mark says after its subject: nothing for a gated finding, else
/// its outcome (D639), else "(not gated)".
pub fn mark_note(gate: bool, outcome: Option<metaspec_core::tool::Outcome>) -> &'static str {
    match (gate, outcome) {
        (true, _) => "",
        (false, Some(metaspec_core::tool::Outcome::Unknown)) => " (unknown)",
        (false, Some(metaspec_core::tool::Outcome::Excepted)) => " (excepted)",
        (false, None) => " (not gated)",
    }
}

/// The stroke width of a direct edge of `weight` links (D363): 1.4 px for one, wider by 0.8 px
/// per doubling, at most 6 px.
pub fn stroke_width(weight: usize) -> f64 {
    let w = 1.4 + 0.8 * (weight.max(1) as f64).log2();
    (w.min(6.0) * 100.0).round() / 100.0
}

/// The stroke of an edge with a finding, by the CSS (`.edge.marked>path`).
pub const MARKED_STROKE: f64 = 2.4;

/// The stroke width a direct edge of `weight` links is drawn with (D367): [`stroke_width`], and
/// for an edge with a finding at least [`MARKED_STROKE`], so a marked edge of more links is
/// never thinner than a marked edge of one.
pub fn direct_stroke(weight: usize, marked: bool) -> f64 {
    let w = stroke_width(weight);
    if marked { w.max(MARKED_STROKE) } else { w }
}

/// The path of a direct edge: one curve between its two points; an edge inside one row an arc
/// whose control points lie at its `bend`, over the row or under it (D361, D368).
fn direct_curve(e: &crate::scene::Edge) -> String {
    match (e.points.as_slice(), e.bend) {
        ([a, b], Some(y)) => format!(
            "M{} {}C{} {} {} {} {} {}",
            px(a[0]),
            px(a[1]),
            px(a[0]),
            px(y),
            px(b[0]),
            px(y),
            px(b[0]),
            px(b[1])
        ),
        _ => curve(&e.points),
    }
}

/// The pills of a scene's direct edges with a finding (D366): drawn over the boxes, just below
/// the marks they hold, each in a group of the edge's classes and title.
fn direct_pills(scene: &Scene) -> String {
    let mut out = String::new();
    for e in scene
        .edges
        .iter()
        .filter(|e| e.weight.is_some() && !e.findings.is_empty())
    {
        let marks: f64 = e.findings.iter().map(|&n| mark_width(n) + 3.0).sum();
        let r = &e.label_at;
        let _ = write!(
            out,
            "<g class=\"edge{} marked\" data-id=\"{}\"><title>{}</title><rect class=\"pill\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\"/><text class=\"edge-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g>",
            if e.added_by.is_some() { " added" } else { "" },
            esc(&e.id),
            esc(&e.title),
            px(r.x),
            px(r.y),
            px(r.w),
            px(r.h),
            px(r.x + marks + (r.w - marks) / 2.0),
            px(r.y + 13.0),
            esc(&e.label)
        );
    }
    out
}

/// The edges of a scene. A direct edge (one with a `weight`) draws its line by its weight and a
/// pill only when it has a finding; its label stays in its title.
fn edges(scene: &Scene, prefix: &str) -> String {
    let mut out = String::new();
    let curved = scene.view.layout == "rows";
    out.push_str("<g class=\"edges\">");
    for (i, e) in scene.edges.iter().enumerate() {
        if let Some(weight) = e.weight {
            let mut class = String::from("edge");
            if e.added_by.is_some() {
                class.push_str(" added");
            }
            let marked = !e.findings.is_empty();
            if marked {
                class.push_str(" marked");
            }
            // The CSS draws an edge 1.4 px and a marked edge 2.4 px; a heavier one says so.
            let width = direct_stroke(weight, marked);
            let stroke = if width > if marked { MARKED_STROKE } else { 1.4 } {
                format!(" style=\"stroke-width:{width}\"")
            } else {
                String::new()
            };
            let _ = write!(
                out,
                "<g class=\"{class}\" id=\"{}-e{i}\" data-id=\"{}\"><title>{}</title><path d=\"{}\" marker-end=\"url(#{}-arrow)\"{stroke}/></g>",
                esc(prefix),
                esc(&e.id),
                esc(&e.title),
                direct_curve(e),
                esc(prefix),
            );
            continue;
        }
        let mut class = String::from("edge");
        if e.added_by.is_some() {
            class.push_str(" added");
        }
        if !e.findings.is_empty() {
            class.push_str(" marked");
        }
        let d = if curved {
            curve(&e.points)
        } else {
            polyline(&e.points)
        };
        let marks: f64 = e.findings.iter().map(|&n| mark_width(n) + 3.0).sum();
        let r = &e.label_at;
        let _ = write!(
            out,
            "<g class=\"{class}\" id=\"{}-e{i}\" data-id=\"{}\"><title>{}</title><path d=\"{d}\" marker-end=\"url(#{}-arrow)\"/><rect class=\"pill\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\"/><text class=\"edge-label\" x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text></g>",
            esc(prefix),
            esc(&e.id),
            esc(&e.title),
            esc(prefix),
            px(r.x),
            px(r.y),
            px(r.w),
            px(r.h),
            px(r.x + marks + (r.w - marks) / 2.0),
            px(r.y + 13.0),
            esc(&e.label)
        );
    }
    out.push_str("</g>");
    out
}
