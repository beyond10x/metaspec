//! The layout `lanes`: one band per sequence of the document ([`Graph::sequences`]), its path
//! left to right.
//!
//! A lane is titled `<name> · <start> · <n> links · <m> findings`: `n` the steps that name a link
//! of the document, `m` the findings bound to the sequence (the view's
//! [`ViewSpec::bind`]). Its boxes stand in one row in the order of the path: the start, then for
//! each step the box of its `to`; a step whose `from` is not the box before it starts a new box
//! without a connector. A part is drawn as often as the path names it. Each step is one straight
//! edge of two points, labelled as [`link_label`] labels its link ([`Graph::steps_of`]); a step
//! that names no link is a `?` edge to a dashed box. A finding bound to the lane marks the first
//! box of its part there, and only there, with its reason as a line and in the hover text. With
//! `wrap: <n>` a lane is cut into rows of at most `n` boxes, and with `wrap_width: <px>` into rows
//! at most that wide (a box wider stands alone), each row titled `(k/m)` after the
//! lane's title; the edge across a row break runs from the bottom of a box to the top of the
//! next.
//!
//! The same input gives the same bytes. This module knows no pack: the words are the manifest's.

use crate::scene::{self, Band, Edge, Mark, Rect, Scene, SceneBox, SceneView};
use crate::{
    Card, LABEL_H, LINE_H, PAD, Style, ViewSpec, card, ghost_card, label_width, link_label,
    link_title, mark_width, scene_box, text,
};
use metaspec_core::graph::{Graph, Link, Part, Sequence, step_ends};
use metaspec_core::tool::Finding;
use std::collections::BTreeSet;

const MARGIN: f64 = 16.0;
/// The band's title above its boxes.
const TITLE_H: f64 = 20.0;
/// Between two bands.
const BAND_GAP: f64 = 8.0;
/// Between two boxes without a connector, and the least room of a connector.
const GAP: f64 = 32.0;
/// On each side of a connector's label.
const LABEL_PAD: f64 = 12.0;
/// Height of an edge label.
const EDGE_H: f64 = 18.0;
/// The most characters of a reason on a box; the hover text holds it whole.
const REASON_MAX: usize = 40;

/// The group of the dashed box of a step that names no link.
pub const STEP_GHOST_GROUP: &str = "a step that names no link";

/// One box of a lane.
struct Stop<'a> {
    id: String,
    part: Option<&'a Part>,
    card: Card,
    /// The end of a step that names no link: a dashed box, whatever the graph has.
    step_ghost: bool,
    /// The step that ends here: none for the first box and a box without a connector.
    into: Option<Into<'a>>,
    findings: Vec<usize>,
}

/// The step that ends at a box.
struct Into<'a> {
    /// The link's id, or the step as written when it names no link.
    id: String,
    link: Option<&'a Link>,
    label: String,
    title: String,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// The box of the name `name`: its part's card, or a dashed box for a name no part has.
fn stop<'a>(graph: &'a Graph, style: &Style, name: &str, into: Option<Into<'a>>) -> Stop<'a> {
    let part = graph.part(name);
    let card = match part {
        Some(p) => card(p, style, &[]),
        None => ghost_card(name),
    };
    Stop {
        id: name.to_string(),
        part,
        card,
        step_ghost: false,
        into,
        findings: Vec::new(),
    }
}

/// The dashed box at the end of a step that names no link.
fn step_ghost<'a>(name: &str, step: &str, sequence: &str, into: Into<'a>) -> Stop<'a> {
    let line = String::from("no link is this step");
    let w = (text::width(name, 13.0, true).max(text::width(&line, 11.0, false)) + 2.0 * PAD)
        .max(crate::MIN_W)
        .ceil();
    Stop {
        id: name.to_string(),
        part: None,
        card: Card {
            label: name.to_string(),
            title: format!("{name}: the step {step} of {sequence} names no link of the document"),
            lines: vec![line],
            w,
            h: PAD + LABEL_H + LINE_H + PAD - 4.0,
        },
        step_ghost: true,
        into: Some(into),
        findings: Vec::new(),
    }
}

/// The boxes of one sequence in the order of its path.
fn stops<'a>(graph: &'a Graph, style: &Style, sequence: &Sequence) -> Vec<Stop<'a>> {
    let mut out: Vec<Stop<'a>> = Vec::new();
    if let Some(start) = &sequence.start {
        out.push(stop(graph, style, start, None));
    }
    let resolved = graph.steps_of(sequence);
    for (k, (step, link)) in sequence.steps.iter().zip(resolved).enumerate() {
        let at = format!("step {} of {}", k + 1, sequence.name);
        let ends = match link {
            Some(l) => Some((
                l.from.as_deref().unwrap_or("?"),
                l.to.as_deref().unwrap_or("?"),
            )),
            None => step_ends(step),
        };
        if let Some((from, _)) = ends
            && out.last().map(|s| s.id.as_str()) != Some(from)
        {
            out.push(stop(graph, style, from, None));
        }
        match link {
            Some(l) => {
                let into = Into {
                    id: l.id.clone(),
                    link: Some(l),
                    label: link_label(l, style),
                    title: format!("{}\n{at}", link_title(l)),
                };
                let to = ends.map_or("?", |(_, to)| to);
                out.push(stop(graph, style, to, Some(into)));
            }
            None => {
                let to = ends.map_or(step.as_str(), |(_, to)| to);
                let into = Into {
                    id: step.clone(),
                    link: None,
                    label: String::from("?"),
                    title: format!("{step}: no link of the document is this step\n{at}"),
                };
                out.push(step_ghost(to, step, &sequence.name, into));
            }
        }
    }
    out
}

/// The text of a finding's field `name`, when the finding has it.
fn field<'f>(finding: &'f Finding, name: Option<&str>) -> Option<&'f str> {
    finding.fields.get(name?).map(String::as_str)
}

/// A reason as a line of a box: cut to [`REASON_MAX`] characters.
fn reason_line(reason: &str) -> String {
    if reason.chars().count() <= REASON_MAX {
        reason.to_string()
    } else {
        let cut: String = reason.chars().take(REASON_MAX - 1).collect();
        format!("{cut}…")
    }
}

pub fn layout(graph: &Graph, view: &ViewSpec, style: &Style, findings: &[Finding]) -> Scene {
    let bind = view.bind.as_ref();
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    let mut rows: Vec<Band> = Vec::new();
    let mut boxes: Vec<SceneBox> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut marks: Vec<Mark> = Vec::new();
    let mut width: f64 = 2.0 * MARGIN;
    let mut y = MARGIN + 4.0;
    for sequence in &graph.sequences {
        let mut lane = stops(graph, style, sequence);
        // The findings bound to the lane; each marks the first box of its part in the first lane
        // of its name, once.
        let bound: Vec<usize> = findings
            .iter()
            .enumerate()
            .filter(|(_, f)| field(f, bind.map(|b| b.by.as_str())) == Some(sequence.name.as_str()))
            .map(|(i, _)| i + 1)
            .collect();
        for &n in &bound {
            let f = &findings[n - 1];
            let Some(part) = field(f, bind.map(|b| b.part.as_str())) else {
                continue;
            };
            if taken.contains(&n) {
                continue;
            }
            let Some(s) = lane.iter_mut().find(|s| s.id == part) else {
                continue;
            };
            taken.insert(n);
            s.findings.push(n);
            if let Some(reason) = field(f, bind.map(|b| b.reason.as_str())) {
                let line = reason_line(reason);
                if !s.card.lines.contains(&line) {
                    s.card.w = s
                        .card
                        .w
                        .max((text::width(&line, 11.0, false) + 2.0 * PAD).ceil());
                    s.card.h += LINE_H;
                    s.card.lines.push(line);
                }
                s.card
                    .title
                    .push_str(&format!("\nfinding {n} ({}): {reason}", f.rule));
            }
        }
        let links = lane
            .iter()
            .filter(|s| s.into.as_ref().is_some_and(|i| i.link.is_some()))
            .count();
        let mut title = sequence.name.clone();
        if let Some(start) = &sequence.start {
            title.push_str(&format!(" · {start}"));
        }
        title.push_str(&format!(
            " · {} · {}",
            plural(links, "link", "links"),
            plural(bound.len(), "finding", "findings")
        ));
        // The room before the box `j` in a row it does not start: its connector, or a gap.
        let before = |j: usize| match &lane[j].into {
            Some(i) => GAP.max(label_width(&i.label, &[]) + 2.0 * LABEL_PAD),
            None => GAP,
        };
        // A row of the boxes `a..=b`: its margins, the boxes and the room between them.
        let span = |_: Option<usize>, a: usize, b: usize| {
            2.0 * (MARGIN + 4.0)
                + lane[a..=b].iter().map(|s| s.card.w).sum::<f64>()
                + (a + 1..=b).map(before).sum::<f64>()
        };
        let chunks: Vec<&[Stop<'_>]> = if lane.is_empty() {
            vec![&lane[..]]
        } else {
            crate::cut_rows(lane.len(), view.wrap, view.wrap_width, span)
                .into_iter()
                .map(|r| &lane[r])
                .collect()
        };
        let m = chunks.len();
        // The box drawn last, for the edge into the first box of the next row.
        let mut last: Option<SceneBox> = None;
        for (k, row) in chunks.iter().enumerate() {
            let row_title = if m == 1 {
                title.clone()
            } else {
                format!("{title} ({}/{m})", k + 1)
            };
            let top = y + TITLE_H;
            let tallest = row.iter().map(|s| s.card.h).fold(0.0, f64::max);
            let mut x = MARGIN + 4.0;
            for (j, s) in row.iter().enumerate() {
                let label_w = s
                    .into
                    .as_ref()
                    .map(|i| label_width(&i.label, &[]))
                    .unwrap_or(0.0);
                if j > 0 {
                    x += match &s.into {
                        Some(_) => GAP.max(label_w + 2.0 * LABEL_PAD),
                        None => GAP,
                    };
                }
                let mut b = scene_box(s.part, &s.id, &s.card, style, (x, top, s.card.w, s.card.h));
                if s.step_ghost {
                    b.ghost = true;
                    b.group = String::from(STEP_GHOST_GROUP);
                }
                b.findings = s.findings.clone();
                let mut right = b.x + b.w - 6.0;
                for &n in &s.findings {
                    let w = mark_width(n);
                    let f = &findings[n - 1];
                    marks.push(Mark {
                        finding: n,
                        rule: f.rule.clone(),
                        gate: f.gate,
                        subject: f.subject.clone(),
                        x: scene::round(right - w / 2.0),
                        y: scene::round(b.y),
                        w: scene::round(w),
                    });
                    right -= w + 3.0;
                }
                if let (Some(into), Some(prev)) = (&s.into, last.as_ref()) {
                    let points = if j == 0 {
                        [
                            [prev.x + prev.w / 2.0, prev.y + prev.h],
                            [b.x + b.w / 2.0, b.y],
                        ]
                    } else {
                        let level = top + PAD + LABEL_H / 2.0;
                        [[prev.x + prev.w, level], [b.x, level]]
                    };
                    let (cx, cy) = (
                        (points[0][0] + points[1][0]) / 2.0,
                        (points[0][1] + points[1][1]) / 2.0,
                    );
                    edges.push(Edge {
                        id: into.id.clone(),
                        from: prev.id.clone(),
                        to: b.id.clone(),
                        carries: into.link.and_then(|l| l.carries.clone()),
                        label: into.label.clone(),
                        points: points
                            .iter()
                            .map(|p| [scene::round(p[0]), scene::round(p[1])])
                            .collect(),
                        label_at: Rect {
                            x: scene::round(cx - label_w / 2.0),
                            y: scene::round(cy - EDGE_H / 2.0),
                            w: scene::round(label_w),
                            h: EDGE_H,
                        },
                        added_by: into.link.and_then(|l| l.added_by.clone()),
                        findings: Vec::new(),
                        title: into.title.clone(),
                        count: None,
                        links: Vec::new(),
                        weight: None,
                        bend: None,
                    });
                }
                x += s.card.w;
                last = Some(b.clone());
                boxes.push(b);
            }
            let h = TITLE_H + tallest;
            rows.push(Band {
                title: row_title.clone(),
                y: scene::round(y - 4.0),
                h: scene::round(h + 8.0),
            });
            let title_w = text::width(&row_title, 11.0, true) + 2.0 * MARGIN + 8.0;
            width = width.max(x + MARGIN + 4.0).max(title_w);
            y += h + 8.0 + BAND_GAP;
        }
    }
    marks.sort_by_key(|m| m.finding);
    let mut scene = Scene {
        format: String::new(),
        document: String::new(),
        view: SceneView {
            id: String::new(),
            title: String::new(),
            layout: String::new(),
            implicit: false,
            edges_of: None,
        },
        width: scene::round(width.ceil()),
        height: scene::round((y - BAND_GAP + MARGIN).ceil()),
        rows,
        boxes,
        edges,
        badges: Vec::new(),
        marks,
        legend: Vec::new(),
        matrix: None,
    };
    scene.legend = crate::legend_of(&scene, style);
    scene
}
