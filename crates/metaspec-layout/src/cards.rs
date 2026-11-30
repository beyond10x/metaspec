//! The layout `cards`: one card per collapsed region, per group and per other shown part, no
//! edge and no badge, in bands derived from how a region is reached.
//!
//! The cards are what a view with `collapse` shows ([`crate::select`]): a region (an outermost
//! part a shown part sits `in`) is one card with the lines of a collapsed region (`<n> parts
//! inside`, `<m> findings inside`), the text of the view's `cards.summary` field of the
//! region's part, and the names of the document's sequences with a step from or to the region
//! or a part inside it ([`Graph::steps_of`]); a group is one card with its members' ids, the
//! first [`MEMBERS`], then `+<k> more`; every other shown part is a card of its own. A card of a
//! region or group opens the view `<id>/<box id>` of its parts, as the box of a collapsed region
//! does. Under `collapse: all` a root (a part that holds every other shown part,
//! [`metaspec_core::graph::collapse_roots`]) is no region: it is a plain card, and the outermost
//! regions inside it are region cards (D284).
//!
//! Bands from the top: [`ENTRIES`] (the parts outside regions of the blocks `cards.entries`
//! names, and their groups), [`REACHED`] (the regions a link from an entry part reaches: to the
//! region or a part inside it), [`REGIONS`] (the other regions, also one nothing links to),
//! [`GROUPS`] (in the order of their block's layer) and [`REST`]. An empty band is not drawn.
//! With `wrap: <n>` a band is cut into rows of at most `n` cards, and with `wrap_width: <px>` into
//! rows at most that wide (a card wider stands alone), each titled `<title> (<k>/<m>)`.
//!
//! The same input gives the same bytes. This module knows no pack: the words are the manifest's.

use crate::scene::{self, Band, Scene, SceneBox, SceneView};
use crate::{LABEL_H, LINE_H, PAD, Region, Style, ViewSpec, card, scene_box, text};
use metaspec_core::graph::{Graph, Part, step_ends};
use metaspec_core::tool::Finding;
use std::collections::{BTreeMap, BTreeSet};

const MARGIN: f64 = 16.0;
/// The band's title above its cards.
const TITLE_H: f64 = 20.0;
/// Between two bands.
const BAND_GAP: f64 = 8.0;
/// Between two cards of a band.
const GAP: f64 = 16.0;
/// The most characters of a line of a summary or of the sequences; a longer text is folded at
/// its spaces.
const LINE_MAX: usize = 40;
/// The members a group's card names; the rest are counted.
pub const MEMBERS: usize = 6;

/// The title of the band of the entries.
pub const ENTRIES: &str = "entries";
/// The title of the band of the regions an entry reaches.
pub const REACHED: &str = "reached from an entry";
/// The title of the band of the other regions.
pub const REGIONS: &str = "other regions";
/// The title of the band of the groups.
pub const GROUPS: &str = "groups";
/// The title of the band of the other parts.
pub const REST: &str = "other parts";

/// A text folded at its spaces into lines of at most [`LINE_MAX`] characters; a word longer
/// than that is a line of its own.
fn fold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= LINE_MAX => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// The names of the graph's sequences with a step from or to one of `ids`: the ends of the link
/// the step names, else the ends the step writes. Each name once, in the document's order.
fn sequences_through(graph: &Graph, ids: &BTreeSet<&str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for sequence in &graph.sequences {
        let touches = sequence
            .steps
            .iter()
            .zip(graph.steps_of(sequence))
            .any(|(step, link)| {
                let ends = match link {
                    Some(l) => [l.from.as_deref(), l.to.as_deref()],
                    None => step_ends(step).map_or([None, None], |(f, t)| [Some(f), Some(t)]),
                };
                ends.iter().flatten().any(|end| ids.contains(end))
            });
        if touches && !out.contains(&sequence.name) {
            out.push(sequence.name.clone());
        }
    }
    out
}

/// A card's box with `lines` after the lines of its part's card; the box grows to hold them.
fn boxed(part: &Part, id: &str, lines: Vec<String>, style: &Style) -> SceneBox {
    let mut c = card(part, style, &[]);
    c.lines.extend(lines);
    let widest = c
        .lines
        .iter()
        .map(|l| text::width(l, 11.0, false) + 2.0 * PAD)
        .fold(c.w, f64::max);
    c.w = widest.ceil();
    c.h = PAD + LABEL_H + LINE_H * c.lines.len() as f64 + PAD - 4.0;
    scene_box(Some(part), id, &c, style, (0.0, 0.0, c.w, c.h))
}

/// The numbers of the findings inside a region or group: about a part inside it or a link
/// between two of its parts.
fn inside(
    graph: &Graph,
    r: &Region,
    by_part: &crate::BySubject<'_>,
    by_link: &crate::BySubject<'_>,
) -> Vec<usize> {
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
    ns
}

pub fn layout(graph: &Graph, view: &ViewSpec, style: &Style, findings: &[Finding]) -> Scene {
    let spec = view.cards.clone().unwrap_or_default();
    let sel = crate::select_with(graph, view, &crate::unknown_subjects(graph, findings));
    let (by_part, by_link) = crate::numbers(findings);
    let base = view.of.as_deref().unwrap_or(&view.id);
    let entry_block = |block: Option<&String>| block.is_some_and(|b| spec.entries.contains(b));

    // The parts of the entries: shown parts outside regions of an entry block, and the members
    // of a group of one.
    let regions: Vec<&Region> = sel.collapsed.iter().filter(|r| !r.is_group()).collect();
    let region_parts: BTreeSet<usize> = regions.iter().filter_map(|r| r.part).collect();
    let mut entries: BTreeSet<&str> = BTreeSet::new();
    for &i in sel.parts.iter().filter(|i| !region_parts.contains(i)) {
        if entry_block(graph.parts[i].block.as_ref()) {
            entries.insert(graph.parts[i].id.as_str());
        }
    }
    for r in sel.collapsed.iter().filter(|r| r.is_group()) {
        if entry_block(r.block.as_ref()) {
            entries.extend(r.inside.iter().map(|&i| graph.parts[i].id.as_str()));
        }
    }
    // By a part id: the region whose card stands for it.
    let mut owner: BTreeMap<&str, usize> = BTreeMap::new();
    for (k, r) in regions.iter().enumerate() {
        for &i in r.part.iter().chain(&r.inside) {
            owner.insert(graph.parts[i].id.as_str(), k);
        }
    }
    let reached: BTreeSet<usize> = sel
        .links
        .iter()
        .map(|&li| &graph.links[li])
        .filter(|l| l.from.as_deref().is_some_and(|f| entries.contains(f)))
        .filter_map(|l| owner.get(l.to.as_deref()?).copied())
        .collect();

    // The cards, each with its band.
    let mut bands: [Vec<SceneBox>; 5] = Default::default();
    let mut groups: Vec<(Option<u32>, SceneBox)> = Vec::new();
    for &i in &sel.parts {
        let part = &graph.parts[i];
        if let Some(k) = regions.iter().position(|r| r.part == Some(i)) {
            let r = regions[k];
            let ns = inside(graph, r, &by_part, &by_link);
            let mut lines = crate::region_lines(r.inside.len(), ns.len());
            let summary = spec
                .summary
                .as_ref()
                .map(|f| crate::group_value(part.fields.get(f)))
                .filter(|s| !s.trim().is_empty());
            let ids: BTreeSet<&str> = r
                .part
                .iter()
                .chain(&r.inside)
                .map(|&j| graph.parts[j].id.as_str())
                .collect();
            let sequences = sequences_through(graph, &ids);
            let region = lines.clone();
            if let Some(s) = &summary {
                lines.extend(fold(s));
            }
            if !sequences.is_empty() {
                lines.extend(fold(&format!("sequences: {}", sequences.join(", "))));
            }
            let mut b = boxed(part, &r.id, lines, style);
            let mut collapsed = crate::collapsed_box(graph, r, &region, &ns, base, &mut b.title);
            collapsed.summary = summary;
            collapsed.sequences = sequences;
            b.collapsed = Some(collapsed);
            bands[if reached.contains(&k) { 1 } else { 2 }].push(b);
        } else if entries.contains(part.id.as_str()) {
            bands[0].push(boxed(part, &part.id, Vec::new(), style));
        } else {
            bands[4].push(boxed(part, &part.id, Vec::new(), style));
        }
    }
    for r in sel.collapsed.iter().filter(|r| r.is_group()) {
        let ns = inside(graph, r, &by_part, &by_link);
        let group = crate::group_lines(r.inside.len(), ns.len());
        let mut lines = group.clone();
        lines.extend(
            r.inside
                .iter()
                .take(MEMBERS)
                .map(|&i| graph.parts[i].id.clone()),
        );
        if r.inside.len() > MEMBERS {
            lines.push(format!("+{} more", r.inside.len() - MEMBERS));
        }
        // A group is no part: its card is drawn as the part of its block that `fold` makes.
        let part = Part {
            id: r.id.clone(),
            block: r.block.clone(),
            kind: None,
            fields: Default::default(),
            inside: None,
            per: None,
            on_border: false,
            markers: Vec::new(),
            nests: None,
        };
        let mut b = boxed(&part, &r.id, lines, style);
        b.collapsed = Some(crate::collapsed_box(
            graph,
            r,
            &group,
            &ns,
            base,
            &mut b.title,
        ));
        if entry_block(r.block.as_ref()) {
            bands[0].push(b);
        } else {
            let layer = style.block(r.block.as_deref()).layer.map(|l| l.0);
            groups.push((layer, b));
        }
    }
    // Groups in the order of their block's layer, a block without a layer last.
    groups.sort_by_key(|(layer, _)| (layer.is_none(), *layer));
    bands[3] = groups.into_iter().map(|(_, b)| b).collect();

    let titles = [ENTRIES, REACHED, REGIONS, GROUPS, REST];
    let mut rows: Vec<Band> = Vec::new();
    let mut boxes: Vec<SceneBox> = Vec::new();
    let mut width: f64 = 2.0 * MARGIN;
    let mut y = MARGIN + 4.0;
    for (title, cards) in titles.iter().zip(bands) {
        if cards.is_empty() {
            continue;
        }
        // A row of the cards `a..=b`: its margins, the cards and the gaps between them.
        let span = |_: Option<usize>, a: usize, b: usize| {
            2.0 * (MARGIN + 4.0)
                + cards[a..=b].iter().map(|c| c.w).sum::<f64>()
                + GAP * (b - a) as f64
        };
        let chunks: Vec<&[SceneBox]> =
            crate::cut_rows(cards.len(), view.wrap, view.wrap_width, span)
                .into_iter()
                .map(|r| &cards[r])
                .collect();
        let m = chunks.len();
        for (k, row) in chunks.iter().enumerate() {
            let row_title = if m == 1 {
                title.to_string()
            } else {
                format!("{title} ({}/{m})", k + 1)
            };
            let top = y + TITLE_H;
            let tallest = row.iter().map(|b| b.h).fold(0.0, f64::max);
            let mut x = MARGIN + 4.0;
            for b in row.iter() {
                let mut b = b.clone();
                b.x = scene::round(x);
                b.y = scene::round(top);
                x += b.w + GAP;
                boxes.push(b);
            }
            let h = TITLE_H + tallest;
            rows.push(Band {
                title: row_title.clone(),
                y: scene::round(y - 4.0),
                h: scene::round(h + 8.0),
            });
            let title_w = text::width(&row_title, 11.0, true) + 2.0 * MARGIN + 8.0;
            width = width.max(x - GAP + MARGIN + 4.0).max(title_w);
            y += h + 8.0 + BAND_GAP;
        }
    }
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
        edges: Vec::new(),
        badges: Vec::new(),
        marks: Vec::new(),
        legend: Vec::new(),
        matrix: None,
    };
    crate::attach(&mut scene, findings);
    scene.legend = crate::legend_of(&scene, style);
    scene
}
