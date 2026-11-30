//! The layout `sides` of a focus page (D223 to D228): the part's callers left, the part in the
//! middle as a card, its callees right. A layout of focus pages only: no declared view names it,
//! and the class's `focus.sides` ([`FocusSides`]) says how it draws.
//!
//! A caller is a part with a link to the part, a callee a part the part links to; a part that is
//! both stands on both sides. A self link and a link between two neighbours are not drawn (the
//! page's table of links lists them). Each side is cut into sections, container boxes
//! `side:<side>:<value>`, one per value of the part field `by` (a part without a scalar in it in
//! `other`; without `by` one section `all`): the values of `order` first, the others in the
//! document's order. Each link between the part and a neighbour is one straight edge of two
//! points, labelled by the first entry of `label` the link holds a scalar in (`carries` reads the
//! link's name), else as [`link_label`] labels it; a box is tall enough that the labels of its
//! edges do not overlap. A side of more than `group_over` parts draws the parts that share their
//! `in` holder and their section, two or more, as one box in that section (named as
//! `name_groups` says, so box ids stay unique) that
//! lists them and carries the marks of their findings, with one edge labelled by the sorted
//! labels of its links and `×<k>`. The
//! middle box is the card: one line per field of `card` the part holds, the number of callers and
//! callees (distinct parts, before grouping), and one line per finding about the part with its
//! fields. With the focus view's `wrap_width` a scene wider than it has the card's finding lines
//! cut to the room the bound leaves, with `…`, never below the card's floor: its width without
//! findings or the width its finding marks need, whichever is larger (D317, D323, D378).
//!
//! The same input gives the same bytes. This module knows no pack: the words are the manifest's.

use crate::scene::{self, Edge, Rect, Scene, SceneBox, SceneView};
use crate::{
    Card, LABEL_H, LINE_H, MIN_W, PAD, Style, attach, card, label_width, link_findings, link_label,
    link_title, numbers, scene_box, text,
};
use metaspec_core::graph::{Graph, Link, Part};
use metaspec_core::manifest::FocusSides;
use metaspec_core::tool::{Finding, Subject};
use serde_json::Value;
use std::collections::BTreeMap;

/// The layout's name, as a scene's view says it.
pub const LAYOUT: &str = "sides";
/// The side of the callers, left.
pub const CALLERS: &str = "callers";
/// The side of the callees, right.
pub const CALLEES: &str = "callees";
/// The section of the parts without a scalar in `by`.
pub const OTHER: &str = "other";
/// The one section of a side without `by`.
pub const ALL: &str = "all";
/// What the colour of a section's box stands for: it stands for no block, and the legend leaves
/// it out.
pub const SECTION_GROUP: &str = "a section of a side";
/// The prefix of a group box's id.
pub const GROUP_PREFIX: &str = "group:";
/// The entry of `label` that reads a link's name, not one of its fields (D254).
pub const CARRIES: &str = "carries";

const MARGIN: f64 = 16.0;
/// Inside a section, around its boxes.
const SECTION_PAD: f64 = 8.0;
/// The title of a section above its boxes.
const SECTION_TITLE: f64 = 26.0;
/// Between two boxes of a section.
const BOX_GAP: f64 = 8.0;
/// Between two sections.
const SECTION_GAP: f64 = 12.0;
/// On each side of an edge's label.
const LABEL_PAD: f64 = 12.0;
/// The least room between a side and the card besides the labels.
const SLOPE: f64 = 48.0;
/// Height of an edge label.
const EDGE_H: f64 = 18.0;
/// The most characters of a finding's line on the card; the hover text holds it whole.
const LINE_MAX: usize = 72;

/// One box of a side: a part, or the parts of one holder.
struct Item<'a> {
    id: String,
    part: Option<&'a Part>,
    /// For a group: its holder and its parts.
    holder: Option<&'a str>,
    members: Vec<String>,
    /// The links between it and the part, in the document's order.
    links: Vec<&'a Link>,
    card: Card,
    value: String,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// A scalar as text: a text as it is, a number or a boolean as written; none for anything else.
fn scalar(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The label of a link's edge: the first entry of `label` that holds a scalar, else its name in
/// the pack's words. The entry `carries` reads the link's name as written (D254), every other
/// entry the link field of that name.
pub fn edge_label(link: &Link, spec: &FocusSides, style: &Style) -> String {
    spec.label
        .iter()
        .find_map(|f| match f.as_str() {
            CARRIES => link.carries.clone().filter(|c| !c.is_empty()),
            _ => scalar(link.fields.get(f)),
        })
        .unwrap_or_else(|| link_label(link, style))
}

/// A line of the card, cut to [`LINE_MAX`] characters.
fn cut(line: &str) -> String {
    if line.chars().count() <= LINE_MAX {
        line.to_string()
    } else {
        let cut: String = line.chars().take(LINE_MAX - 1).collect();
        format!("{cut}…")
    }
}

/// A line of the card cut to `px` px of text, ending in `…` when it was cut (D323).
fn fit(line: &str, px: f64) -> String {
    let wide = |s: &str| text::width(s, 11.0, false);
    if wide(line) <= px {
        return line.to_string();
    }
    let mut kept = String::new();
    for c in line.chars() {
        let next = format!("{kept}{c}…");
        if wide(&next) > px {
            break;
        }
        kept.push(c);
    }
    format!("{kept}…")
}

/// The text of a finding on the card: its rule, message and fields.
fn finding_line(f: &Finding) -> String {
    let mut line = format!("{}: {}", f.rule, f.message);
    for (k, v) in &f.fields {
        line.push_str(&format!(" · {k}: {v}"));
    }
    line
}

/// The card of the part `id` in the middle. With `room` each finding line is cut to that many
/// px of text as well (D323); the hover text holds it whole.
fn middle_card(
    part: Option<&Part>,
    id: &str,
    spec: &FocusSides,
    (callers, callees): (usize, usize),
    findings: &[Finding],
    style: &Style,
    room: Option<f64>,
) -> Card {
    let mut lines = Vec::new();
    if let Some(p) = part {
        for name in &spec.card {
            if let Some(v) = p.fields.get(name) {
                lines.push(cut(&format!("{name}: {}", text::value(v))));
            }
        }
    }
    lines.push(plural(callers, "caller", "callers"));
    lines.push(plural(callees, "callee", "callees"));
    let mut title = match part {
        Some(p) => card(p, style, &[]).title,
        None => id.to_string(),
    };
    for (i, f) in findings.iter().enumerate() {
        if f.subject() == Subject::Part(id) {
            let whole = finding_line(f);
            lines.push(match room {
                Some(px) => fit(&cut(&whole), px),
                None => cut(&whole),
            });
            title.push_str(&format!("\nfinding {}: {whole}", i + 1));
        }
    }
    let icon = part
        .and_then(|p| style.block(p.block.as_deref()).icon)
        .map_or(0.0, |_| crate::ICON + 6.0);
    let w = lines
        .iter()
        .map(|l| text::width(l, 11.0, false))
        .fold(text::width(id, 13.0, true) + icon, f64::max)
        + 2.0 * PAD;
    Card {
        label: id.to_string(),
        h: PAD + LABEL_H + LINE_H * lines.len() as f64 + PAD - 4.0,
        lines,
        title,
        w: w.max(MIN_W).ceil(),
    }
}

/// The width the finding marks of the part `id` need on its card: one mark per finding from the
/// top right corner (D255), and the card's left inset, so no mark starts left of the card (D378).
fn marks_room(id: &str, findings: &[Finding]) -> f64 {
    let (parts, _) = numbers(findings);
    parts.get(id).map_or(0.0, |ns| crate::marks_width(ns) + PAD)
}

/// The width below which a card cut to a bound does not narrow (D323, D378): the larger of the
/// card without findings and the width its finding marks need ([`marks_room`]).
fn card_floor(
    part: Option<&Part>,
    id: &str,
    spec: &FocusSides,
    counts: (usize, usize),
    findings: &[Finding],
    style: &Style,
) -> f64 {
    middle_card(part, id, spec, counts, &[], style, None)
        .w
        .max(marks_room(id, findings))
}

/// The card of a group: its id as its label, its holder and its parts.
fn group_card(id: &str, holder: &str, members: &[String]) -> Card {
    let label = id.to_string();
    let lines: Vec<String> = members.to_vec();
    let w = lines
        .iter()
        .map(|l| text::width(l, 11.0, false))
        .fold(text::width(&label, 13.0, true), f64::max)
        + 2.0 * PAD;
    Card {
        title: format!(
            "{} in {holder}: {}",
            plural(members.len(), "part", "parts"),
            members.join(", ")
        ),
        label,
        h: PAD + LABEL_H + LINE_H * lines.len() as f64 + PAD - 4.0,
        lines,
        w: w.max(MIN_W).ceil(),
    }
}

/// The boxes of one side, grouped when it holds more than `group_over` parts, each with its
/// section's value. `near` are the side's parts with their links to or from the part, in the
/// document's order.
fn items<'a>(
    graph: &'a Graph,
    near: Vec<(&'a Part, Vec<&'a Link>)>,
    spec: &FocusSides,
    style: &Style,
) -> Vec<Item<'a>> {
    let value_of = |p: &Part| match &spec.by {
        Some(by) => scalar(p.fields.get(by)).unwrap_or_else(|| String::from(OTHER)),
        None => String::from(ALL),
    };
    // A group is the parts that share their holder and their section's value (D253): it never
    // crosses a section, so every value of a side keeps its section.
    let mut shared: BTreeMap<(&str, String), usize> = BTreeMap::new();
    if near.len() > spec.group_over() {
        for (p, _) in &near {
            if let Some(h) = p.inside.as_deref() {
                *shared.entry((h, value_of(p))).or_default() += 1;
            }
        }
    }
    let mut out: Vec<Item<'a>> = Vec::new();
    for &(p, ref links) in &near {
        let value = value_of(p);
        let grouped = p
            .inside
            .as_deref()
            .filter(|h| shared.get(&(*h, value.clone())).copied().unwrap_or(0) >= 2);
        match grouped {
            Some(h) => {
                if let Some(item) = out
                    .iter_mut()
                    .find(|i| i.holder == Some(h) && i.value == value)
                {
                    item.members.push(p.id.clone());
                    item.links.extend(links.iter().copied());
                    continue;
                }
                out.push(Item {
                    id: format!("{GROUP_PREFIX}{h}"),
                    part: graph.part(h).or(Some(p)),
                    holder: Some(h),
                    members: vec![p.id.clone()],
                    links: links.clone(),
                    card: group_card(&format!("{GROUP_PREFIX}{h}"), h, &[]),
                    value: value_of(p),
                });
            }
            None => out.push(Item {
                id: p.id.clone(),
                part: Some(p),
                holder: None,
                members: Vec::new(),
                links: links.clone(),
                card: card(p, style, &[]),
                value: value_of(p),
            }),
        }
    }
    for item in &mut out {
        if let Some(h) = item.holder {
            item.card = group_card(&item.id, h, &item.members);
            item.links.sort_by_key(|l| {
                graph
                    .links
                    .iter()
                    .position(|x| std::ptr::eq(x, *l))
                    .unwrap_or(usize::MAX)
            });
        }
    }
    out
}

/// The sections of a side in their order: the values of `order` that a box has, then the other
/// values in the order of the boxes, then `other`.
fn sections<'a>(items: Vec<Item<'a>>, spec: &FocusSides) -> Vec<(String, Vec<Item<'a>>)> {
    let mut values: Vec<String> = Vec::new();
    for v in &spec.order {
        if items.iter().any(|i| &i.value == v) && !values.contains(v) {
            values.push(v.clone());
        }
    }
    for i in &items {
        if i.value != OTHER && !values.contains(&i.value) {
            values.push(i.value.clone());
        }
    }
    if items.iter().any(|i| i.value == OTHER) && !values.iter().any(|v| v == OTHER) {
        values.push(String::from(OTHER));
    }
    let mut items: Vec<Option<Item<'a>>> = items.into_iter().map(Some).collect();
    values
        .into_iter()
        .map(|v| {
            let inside: Vec<Item<'a>> = items
                .iter_mut()
                .filter(|i| i.as_ref().is_some_and(|i| i.value == v))
                .filter_map(Option::take)
                .collect();
            (v, inside)
        })
        .collect()
}

/// The least room between the ends of two edges at one box, and between an end and the box's top
/// and bottom: an edge label and a gap, so the labels of one box's edges do not overlap (D256).
const SPACING: f64 = EDGE_H + 4.0;

/// The height a box needs for `edges` edges spaced evenly, [`SPACING`] apart.
fn room(edges: usize) -> f64 {
    (edges + 1) as f64 * SPACING
}

/// The height of an item's box: its card, and room for the label of each of its edges.
fn item_h(item: &Item<'_>, edges: usize) -> f64 {
    item.card.h.max(room(edges))
}

/// The number of edges an item has: one per link, one for a group.
fn edges_of(item: &Item<'_>) -> usize {
    if item.holder.is_some() {
        1
    } else {
        item.links.len()
    }
}

/// One drawn side: its section boxes and the boxes inside them, at `x`, from `top`.
struct Drawn<'a> {
    boxes: Vec<SceneBox>,
    /// Per item: its box's index in `boxes` and the item.
    items: Vec<(usize, Item<'a>)>,
    w: f64,
    h: f64,
}

/// The width of a side's section boxes: its widest box or section title, and the padding.
fn side_width(sections: &[(String, Vec<Item<'_>>)]) -> f64 {
    let inner = sections
        .iter()
        .flat_map(|(v, items)| {
            items
                .iter()
                .map(|i| i.card.w)
                .chain(std::iter::once(text::width(v, 13.0, true) + 2.0 * PAD))
        })
        .fold(MIN_W, f64::max)
        .ceil();
    inner + 2.0 * SECTION_PAD
}

fn draw_side<'a>(
    side: &str,
    sections: Vec<(String, Vec<Item<'a>>)>,
    graph: &Graph,
    part: &str,
    style: &Style,
    (x, top): (f64, f64),
) -> Drawn<'a> {
    let w = side_width(&sections);
    let mut boxes = Vec::new();
    let mut drawn = Vec::new();
    let mut y = top;
    for (value, items) in sections {
        let id = format!("side:{side}:{value}");
        let h = SECTION_TITLE
            + items.iter().map(|i| item_h(i, edges_of(i))).sum::<f64>()
            + BOX_GAP * (items.len().saturating_sub(1)) as f64
            + SECTION_PAD;
        let section = Card {
            label: value.clone(),
            lines: Vec::new(),
            title: format!(
                "{} of {part}: {}",
                side,
                items
                    .iter()
                    .map(|i| i.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            w,
            h,
        };
        let mut b = scene_box(graph.part(part), &id, &section, style, (x, y, w, h));
        b.block = None;
        b.colour = String::from(crate::palette::UNKNOWN);
        b.icon = None;
        b.group = String::from(SECTION_GROUP);
        b.container = true;
        b.on_border = false;
        b.ghost = false;
        boxes.push(b);
        let mut iy = y + SECTION_TITLE;
        for item in items {
            let ih = item_h(&item, edges_of(&item));
            let mut b = scene_box(
                item.part,
                &item.id,
                &item.card,
                style,
                (x + SECTION_PAD, iy, item.card.w, ih),
            );
            b.parent = Some(id.clone());
            if item.holder.is_some() {
                b.members = item.members.clone();
                b.on_border = false;
            }
            boxes.push(b);
            drawn.push((boxes.len() - 1, item));
            iy += ih + BOX_GAP;
        }
        y += h + SECTION_GAP;
    }
    let h = if boxes.is_empty() {
        0.0
    } else {
        y - SECTION_GAP - top
    };
    Drawn {
        boxes,
        items: drawn,
        w,
        h,
    }
}

/// The edges of one item: one per link, or one for a group, with each one's label and its marks.
struct Planned {
    id: String,
    label: String,
    carries: Option<String>,
    added_by: Option<String>,
    title: String,
    links: Vec<String>,
    count: Option<usize>,
    marks: Vec<usize>,
}

fn planned(
    item: &Item<'_>,
    spec: &FocusSides,
    style: &Style,
    by_link: &crate::BySubject<'_>,
    part: &str,
    left: bool,
) -> Vec<Planned> {
    match item.holder {
        Some(_) => {
            let mut labels: Vec<String> = item
                .links
                .iter()
                .map(|l| edge_label(l, spec, style))
                .collect();
            labels.sort();
            labels.dedup();
            let ids: Vec<String> = item.links.iter().map(|l| l.id.clone()).collect();
            let k = ids.len();
            let id = if left {
                format!("{}->{part}", item.id)
            } else {
                format!("{part}->{}", item.id)
            };
            let first = &item.links[0].added_by;
            vec![Planned {
                title: format!("{id}: {}\n{}", plural(k, "link", "links"), ids.join("\n")),
                marks: link_findings(by_link, &id, &ids),
                id,
                label: format!("{} ×{k}", labels.join(", ")),
                carries: None,
                added_by: item
                    .links
                    .iter()
                    .all(|l| &l.added_by == first)
                    .then(|| first.clone())
                    .flatten(),
                links: ids,
                count: Some(k),
            }]
        }
        None => item
            .links
            .iter()
            .map(|l| Planned {
                id: l.id.clone(),
                label: edge_label(l, spec, style),
                carries: l.carries.clone(),
                added_by: l.added_by.clone(),
                title: link_title(l),
                links: Vec::new(),
                count: None,
                marks: link_findings(by_link, &l.id, &[]),
            })
            .collect(),
    }
}

/// Names the group boxes of a page so that box ids stay unique (D257): `group:<holder>` when the
/// holder has one group on the page, else `group:<holder>:<value>` by its section's value, and
/// `group:<holder>:<side>:<value>` for a value the holder has a group in on both sides.
fn name_groups<'a>(
    callers: &mut [(String, Vec<Item<'a>>)],
    callees: &mut [(String, Vec<Item<'a>>)],
) {
    let mut per_holder: BTreeMap<&str, Vec<(&str, String)>> = BTreeMap::new();
    for (side, sections) in [(CALLERS, &*callers), (CALLEES, &*callees)] {
        for item in sections.iter().flat_map(|(_, items)| items.iter()) {
            if let Some(h) = item.holder {
                per_holder
                    .entry(h)
                    .or_default()
                    .push((side, item.value.clone()));
            }
        }
    }
    for (side, sections) in [(CALLERS, callers), (CALLEES, callees)] {
        for item in sections.iter_mut().flat_map(|(_, items)| items.iter_mut()) {
            let Some(h) = item.holder else { continue };
            let groups = &per_holder[h];
            if groups.len() < 2 {
                continue;
            }
            let both = groups.iter().filter(|(_, v)| *v == item.value).count() > 1;
            item.id = if both {
                format!("{GROUP_PREFIX}{h}:{side}:{}", item.value)
            } else {
                format!("{GROUP_PREFIX}{h}:{}", item.value)
            };
            item.card = group_card(&item.id, h, &item.members);
        }
    }
}

/// The parts of a side in the document's order, each with its links to or from the part.
fn side_parts<'a>(
    graph: &'a Graph,
    side: &BTreeMap<&str, Vec<&'a Link>>,
) -> Vec<(&'a Part, Vec<&'a Link>)> {
    graph
        .parts
        .iter()
        .filter_map(|p| side.get(p.id.as_str()).map(|ls| (p, ls.clone())))
        .collect()
}

/// Lays out the focus page of the part `part` of `graph` in the layout `sides`, as the view `id`
/// titled `title`. `findings` is the check result of the document. `wrap_width`, beside the
/// class's `sides`, is the focus view's, its class's first view's that draws focus (D317): a
/// scene wider has its card's finding lines cut to the room it leaves (D323); without it, or one
/// the scene does not reach, the scene is as before.
pub fn layout(
    graph: &Graph,
    part: &str,
    (spec, wrap_width): (&FocusSides, Option<u32>),
    style: &Style,
    findings: &[Finding],
    id: &str,
    title: &str,
) -> Scene {
    let (_, by_link) = numbers(findings);
    // The links between the part and a neighbour, in the document's order, per side.
    let mut near: [BTreeMap<&str, Vec<&Link>>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for l in &graph.links {
        let (Some(from), Some(to)) = (l.from.as_deref(), l.to.as_deref()) else {
            continue;
        };
        if from == to || graph.part(from).is_none() || graph.part(to).is_none() {
            continue;
        }
        if to == part {
            near[0].entry(from).or_default().push(l);
        } else if from == part {
            near[1].entry(to).or_default().push(l);
        }
    }
    // Distinct parts per side, before grouping.
    let counts = (near[0].len(), near[1].len());
    let me = graph.part(part);
    let middle = middle_card(me, part, spec, counts, findings, style, None);
    let mut callers = sections(items(graph, side_parts(graph, &near[0]), spec, style), spec);
    let mut callees = sections(items(graph, side_parts(graph, &near[1]), spec, style), spec);
    name_groups(&mut callers, &mut callees);

    let top = MARGIN;
    // The room between a side and the card: its widest label, and room for the lines to slope.
    let gap = |sections: &[(String, Vec<Item<'_>>)], left: bool| {
        let widest = sections
            .iter()
            .flat_map(|(_, items)| items.iter())
            .flat_map(|i| planned(i, spec, style, &by_link, part, left))
            .map(|p| label_width(&p.label, &p.marks))
            .fold(0.0, f64::max);
        (widest + 2.0 * LABEL_PAD + SLOPE).ceil()
    };
    let (gap_l, gap_r) = (gap(&callers, true), gap(&callees, false));
    // The focus view's `wrap_width` (D317, D323): a scene over the bound cuts the card's finding
    // lines to the room the bound leaves, never below the card's floor ([`card_floor`], D378),
    // and never widens it. The sides, the labels' room, the lines and the heights stay.
    let middle = match wrap_width.filter(|&b| b > 0).map(f64::from) {
        Some(bound) => {
            let left = if callers.is_empty() {
                0.0
            } else {
                side_width(&callers) + gap_l
            };
            let right = if callees.is_empty() {
                0.0
            } else {
                gap_r + side_width(&callees)
            };
            let over = MARGIN + left + middle.w + right + MARGIN - bound;
            let w = (middle.w - over).max(card_floor(me, part, spec, counts, findings, style));
            if over > 0.0 && w < middle.w {
                let mut cut =
                    middle_card(me, part, spec, counts, findings, style, Some(w - 2.0 * PAD));
                cut.w = cut.w.max(marks_room(part, findings).ceil());
                cut
            } else {
                middle
            }
        }
        None => middle,
    };
    // The card is tall enough for the ends of each side's edges, [`SPACING`] apart (D256).
    let ends = |sections: &[(String, Vec<Item<'_>>)]| -> usize {
        sections
            .iter()
            .flat_map(|(_, items)| items.iter())
            .map(edges_of)
            .sum()
    };
    let mut middle = middle;
    middle.h = middle.h.max(room(ends(&callers).max(ends(&callees))));
    let has_left = !callers.is_empty();
    let left = draw_side(CALLERS, callers, graph, part, style, (MARGIN, top));
    let mid_x = if has_left {
        MARGIN + left.w + gap_l
    } else {
        MARGIN
    };
    let right_x = mid_x + middle.w + gap_r;
    let right = draw_side(CALLEES, callees, graph, part, style, (right_x, top));
    let total = left.h.max(right.h).max(middle.h);
    let mid_y = top + (total - middle.h) / 2.0;
    let mid_box = match me {
        Some(p) => scene_box(
            Some(p),
            part,
            &middle,
            style,
            (mid_x, mid_y, middle.w, middle.h),
        ),
        None => scene_box(
            None,
            part,
            &middle,
            style,
            (mid_x, mid_y, middle.w, middle.h),
        ),
    };

    let mut edges = Vec::new();
    for (drawn, left_side) in [(&left, true), (&right, false)] {
        let plans: Vec<(usize, Vec<Planned>)> = drawn
            .items
            .iter()
            .map(|(k, item)| (*k, planned(item, spec, style, &by_link, part, left_side)))
            .collect();
        let n: usize = plans.iter().map(|(_, p)| p.len()).sum();
        let mut j = 0;
        for (k, ps) in plans {
            let b = &drawn.boxes[k];
            let m = ps.len();
            for (i, p) in ps.into_iter().enumerate() {
                j += 1;
                let near_y = b.y + b.h * (i + 1) as f64 / (m + 1) as f64;
                let mid_end_y = mid_box.y + mid_box.h * j as f64 / (n + 1) as f64;
                let (start, end) = if left_side {
                    ([b.x + b.w, near_y], [mid_box.x, mid_end_y])
                } else {
                    ([mid_box.x + mid_box.w, mid_end_y], [b.x, near_y])
                };
                let w = label_width(&p.label, &p.marks);
                // The label sits beside the neighbour's end, on the line.
                let cx = if left_side {
                    start[0] + LABEL_PAD + w / 2.0
                } else {
                    end[0] - LABEL_PAD - w / 2.0
                };
                let t = (cx - start[0]) / (end[0] - start[0]);
                let cy = start[1] + t * (end[1] - start[1]);
                let (from, to) = if left_side {
                    (b.id.clone(), part.to_string())
                } else {
                    (part.to_string(), b.id.clone())
                };
                edges.push(Edge {
                    id: p.id,
                    from,
                    to,
                    carries: p.carries,
                    label: p.label,
                    points: vec![
                        [scene::round(start[0]), scene::round(start[1])],
                        [scene::round(end[0]), scene::round(end[1])],
                    ],
                    label_at: Rect {
                        x: scene::round(cx - w / 2.0),
                        y: scene::round(cy - EDGE_H / 2.0),
                        w: scene::round(w),
                        h: EDGE_H,
                    },
                    added_by: p.added_by,
                    findings: Vec::new(),
                    title: p.title,
                    count: p.count,
                    links: p.links,
                    weight: None,
                    bend: None,
                    change: None,
                });
            }
        }
    }
    let width = if right.boxes.is_empty() {
        mid_x + middle.w + MARGIN
    } else {
        right_x + right.w + MARGIN
    };
    let mut boxes = left.boxes;
    boxes.push(mid_box);
    boxes.extend(right.boxes);
    let mut scene = Scene {
        format: scene::FORMAT.to_string(),
        document: graph.document.clone(),
        view: SceneView {
            id: id.to_string(),
            title: title.to_string(),
            layout: LAYOUT.to_string(),
            implicit: false,
            edges_of: None,
        },
        width: scene::round(width.ceil()),
        height: scene::round((top + total + MARGIN).ceil()),
        rows: Vec::new(),
        boxes,
        edges,
        badges: Vec::new(),
        marks: Vec::new(),
        legend: Vec::new(),
        matrix: None,
    };
    attach(&mut scene, findings);
    mark_groups(&mut scene, findings);
    scene.legend = crate::legend_of(&scene, style)
        .into_iter()
        .filter(|e| e.label != SECTION_GROUP)
        .collect();
    scene
}

/// Puts the findings about the parts of each group on the group's box, one mark each at its top
/// right corner, as on a part's box (D255): a grouped part's finding stays drawn.
fn mark_groups(scene: &mut Scene, findings: &[Finding]) {
    let (parts, _) = numbers(findings);
    let mut marks = Vec::new();
    for b in scene.boxes.iter_mut().filter(|b| !b.members.is_empty()) {
        let mut ns: Vec<usize> = b
            .members
            .iter()
            .filter_map(|m| parts.get(m.as_str()))
            .flatten()
            .copied()
            .collect();
        ns.sort_unstable();
        ns.dedup();
        marks.extend(crate::box_marks(&ns, findings, b.x + b.w, b.y));
        b.findings = ns;
    }
    scene.marks.extend(marks);
    scene.marks.sort_by_key(|m| m.finding);
}

/// What a scene of the layout `sides` draws, in one sentence; none for another layout. A part
/// counts once per side, a group by its parts.
pub fn sentence(scene: &Scene) -> Option<String> {
    if scene.view.layout != LAYOUT {
        return None;
    }
    let on = |side: &str| {
        let prefix = format!("side:{side}:");
        let mut parts: Vec<&str> = Vec::new();
        for b in scene
            .boxes
            .iter()
            .filter(|b| b.parent.as_deref().is_some_and(|p| p.starts_with(&prefix)))
        {
            if b.members.is_empty() {
                parts.push(&b.id);
            } else {
                parts.extend(b.members.iter().map(String::as_str));
            }
        }
        parts.sort_unstable();
        parts.dedup();
        parts.len()
    };
    let sections = scene
        .boxes
        .iter()
        .filter(|b| b.container && b.id.starts_with("side:"))
        .count();
    let groups = scene.boxes.iter().filter(|b| !b.members.is_empty()).count();
    let mut out = format!(
        "Layout {LAYOUT}: {} left, {} right, in {}; {}, {}.",
        plural(on(CALLERS), "caller", "callers"),
        plural(on(CALLEES), "callee", "callees"),
        plural(sections, "section", "sections"),
        plural(scene.edges.len(), "edge", "edges"),
        plural(scene.marks.len(), "finding mark", "finding marks")
    );
    if groups > 0 {
        out.push_str(&format!(
            " {} for the parts that share a holder on a side of many parts.",
            plural(groups, "box stands", "boxes stand")
        ));
    }
    Some(out)
}
