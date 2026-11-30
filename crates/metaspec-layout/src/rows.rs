//! The layout `rows`: a part's row is the layer of its block (or its family's row), the highest
//! layer on top.
//!
//! Between two rows of boxes lies a row of labels. An edge that crosses rows passes through one
//! label of the width its text needs, in the label row nearest its middle, and through a narrow
//! gap in every other row it crosses. An edge between two boxes of one row, or from a box to
//! itself, goes up to its label in the label row above. Items of a row are ordered by
//! barycentre sweeps (the order with the fewest crossings is kept) and placed by isotonic
//! regression (pool adjacent violators), so no two items of a row overlap.
//!
//! The hubs of a view get the bottom row, `hubs`, and are never drawn inside a host; a link to a
//! hub is a badge inside its caller's box, which grows by the rows of its badges.
//!
//! A view with `wrap: <n>` cuts each band of more than `n` boxes into rows of at most `n`, in the
//! order of the boxes, before the sweeps; each row is a row of its own, titled `<band> (k/m)`.
//! `wrap_width: <px>` cuts the same way where the boxes of a row, their gaps and the margins,
//! or the labels of its label row (those of the links inside the row and from the row above),
//! would pass that width; a box wider stands alone. With both, the earlier cut wins. A row (or a
//! row of labels) the placement spreads past that width is pulled in from the right. A row of
//! labels still past it stacks its pills on lines, clear of the gaps that cross it; a band whose
//! row of boxes is still past it with its gaps is cut once more on a second pass, the gaps
//! counted, where that makes the band narrower (D560 to D569).
//!
//! A view with `order: [<word>, ...]` draws the bands it names first, in its order, and the
//! others after them in the order above; a band's word is its title without the number. The
//! rows of a band that wrapped stay together. `order` moves whole bands and changes nothing
//! else; under `wrap_width` each band is cut against the band drawn above it, so a band's split
//! into `(k/m)` rows may differ from the split without `order`.
//!
//! A view with `route: direct` draws no row of labels and no gap: each link is one curve of two
//! points from a port on the lower side of the upper box to a port on the upper side of the lower
//! box, a link inside one row an arc over the row or under it (its `bend`), and its `weight` is
//! the links it stands for. The sweeps order the boxes as above with a point of no width for each
//! edge in every layer it crosses and the two ends of a link inside a row as neighbours; the
//! boxes are placed alone, and the order whose curves cross least as drawn is kept. Every row is
//! pulled in to the widest row of boxes; an edge with a finding has its pill where it overlaps no
//! box and no band's title (D360 to D369).
//!
//! The idea and the placement are lifted from agenticspec's renderer and made generic: rows come
//! from the layers of the pack, not from a table of block names.

use crate::scene::{self, Band, Edge, Rect, Scene, SceneBox, SceneView};
use crate::{
    Card, Elision, PAD, Selection, Style, ViewSpec, badges_h, badges_least_w, card, ghost_card,
    grow, label_width, scene_box,
};
use metaspec_core::graph::Graph;
use metaspec_core::manifest::RowsBy;
use std::collections::BTreeMap;

const MARGIN: f64 = 16.0;
const TITLE_H: f64 = 20.0;
const LAYER_GAP: f64 = 8.0;
const LABEL_H: f64 = 18.0;
const DUMMY_W: f64 = 8.0;
/// Between two boxes of a row.
const CARD_GAP: f64 = 32.0;
/// Between two labels (or gaps) of a row of labels.
const LABEL_GAP: f64 = 10.0;
/// Between a box and a label or gap beside it.
const SIDE_GAP: f64 = 18.0;
/// From one line of stacked pills to the next: a pill and 4 px (D561).
const PITCH: f64 = LABEL_H + 4.0;
/// Height of a part drawn inside its host, without badges.
pub const CHILD_H: f64 = 24.0;
const CHILD_GAP: f64 = 4.0;
const PORT_GAP: f64 = 18.0;

struct Node {
    part: Option<usize>,
    id: String,
    card: Card,
    children: Vec<usize>,
    head_h: f64,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Card,
    Label(usize),
    Dummy,
}

struct Item {
    kind: Kind,
    layer: usize,
    w: f64,
    h: f64,
    x: f64,
}

struct Route {
    link: usize,
    /// Items from the upper (or first) card to the lower (or last) card.
    chain: Vec<usize>,
    label: usize,
    /// Whether the chain runs from the link's `from` to its `to`.
    forward: bool,
    /// Both ends on the top side: an edge within one row.
    level: bool,
}

/// Pool adjacent violators: the non-decreasing sequence nearest to `target` in weighted least
/// squares.
pub fn pava(target: &[f64], weight: &[f64]) -> Vec<f64> {
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for (i, &t) in target.iter().enumerate() {
        blocks.push((t * weight[i], weight[i], 1));
        while blocks.len() > 1 {
            let n = blocks.len();
            let (s1, w1, c1) = blocks[n - 2];
            let (s2, w2, c2) = blocks[n - 1];
            if s1 / w1 > s2 / w2 {
                blocks.truncate(n - 2);
                blocks.push((s1 + s2, w1 + w2, c1 + c2));
            } else {
                break;
            }
        }
    }
    let mut out = Vec::with_capacity(target.len());
    for (s, w, c) in blocks {
        out.extend(std::iter::repeat_n(s / w, c));
    }
    out
}

/// The scene of a rows view. Under `wrap_width` a layered view whose row of two boxes or more
/// passes the bound with its gaps is drawn once more, each band of such a row cut with the gaps
/// counted where that makes the band narrower: at most two passes (D563, D568).
pub fn layout(
    graph: &Graph,
    view: &ViewSpec,
    style: &Style,
    sel: &Selection,
    marked: &BTreeMap<&str, Vec<usize>>,
    elision: &Elision,
) -> Scene {
    let (scene, over) = pass(graph, view, style, sel, marked, elision, &BTreeMap::new());
    if over.is_empty() {
        return scene;
    }
    pass(graph, view, style, sel, marked, elision, &over).0
}

/// One drawing of a rows view: the scene, and, by band index, the width after this first pass
/// of each band whose row of boxes passes `wrap_width` with its gaps. A band of `recut` counts
/// the gaps that cross a row in its cut, and keeps that cut only when its widest row so counted
/// is narrower than the width `recut` gives it (D568).
fn pass(
    graph: &Graph,
    view: &ViewSpec,
    style: &Style,
    sel: &Selection,
    marked: &BTreeMap<&str, Vec<usize>>,
    elision: &Elision,
    recut: &BTreeMap<usize, f64>,
) -> (Scene, BTreeMap<usize, f64>) {
    let parts = &graph.parts;
    let index = |name: &str| sel.parts.iter().copied().find(|&i| parts[i].id == name);

    // A part that exists once per instance of another shown part is drawn inside it; a hub is
    // drawn apart, in the band of hubs. A part whose box holds the room of a nested drawing is
    // drawn as a box of its own, `per <host>` in its text, since its one line inside the host
    // holds no room (D469 b); the parts per it are drawn inside it.
    let mut host: BTreeMap<usize, usize> = BTreeMap::new();
    for &i in sel.parts.iter().filter(|i| !elision.hubs.contains(i)) {
        let mut cur = i;
        for _ in 0..8 {
            if elision.rooms.contains_key(&parts[cur].id) {
                break;
            }
            match parts[cur].per.as_deref().and_then(index) {
                Some(next) if next != i && next != cur => cur = next,
                _ => break,
            }
        }
        if cur != i {
            host.insert(i, cur);
        }
    }
    let top = |i: usize| host.get(&i).copied().unwrap_or(i);

    // Boxes: in the order the links first name them, then the rest in the document's order,
    // then the names no part has.
    let mut order: Vec<usize> = Vec::new();
    for &li in &sel.links {
        for end in [&graph.links[li].from, &graph.links[li].to] {
            if let Some(i) = end.as_deref().and_then(index).map(top)
                && !order.contains(&i)
            {
                order.push(i);
            }
        }
    }
    for &i in &sel.parts {
        if !host.contains_key(&i) && !order.contains(&i) {
            order.push(i);
        }
    }
    let mut nodes: Vec<Node> = Vec::new();
    for &i in &order {
        let part = &parts[i];
        let mut noted = Vec::new();
        if let Some(inside) = &part.inside {
            noted.push(format!("in {inside}"));
        }
        if let Some(per) = &part.per
            && !host.contains_key(&i)
        {
            noted.push(format!("per {per}"));
        }
        noted.extend(elision.lines(&part.id));
        let mut c = card(part, style, &noted);
        grow(&mut c, &elision.widths(&part.id));
        elision.reserve(&mut c, &part.id);
        let children: Vec<usize> = sel
            .parts
            .iter()
            .copied()
            .filter(|c| host.get(c) == Some(&i))
            .collect();
        let head_h = c.h;
        for &k in &children {
            let w = crate::text::width(&child_label(graph, style, k, &part.id), 11.0, false)
                + 16.0
                + 2.0 * PAD;
            // A part inside its host has the host's room less its own padding (D325).
            let least = badges_least_w(&elision.widths(&parts[k].id), 2.0 * PAD);
            c.w = c.w.max(w.ceil()).max(least);
        }
        for &k in &children {
            c.h += child_h(elision, &parts[k].id, c.w) + CHILD_GAP;
        }
        if !children.is_empty() {
            c.h += 2.0;
        }
        nodes.push(Node {
            part: Some(i),
            id: part.id.clone(),
            card: c,
            children,
            head_h,
        });
    }
    for name in &sel.ghosts {
        let mut c = ghost_card(name);
        grow(&mut c, &elision.widths(name));
        let head_h = c.h;
        nodes.push(Node {
            part: None,
            id: name.clone(),
            card: c,
            children: Vec::new(),
            head_h,
        });
    }
    let node_of = |name: &str| -> Option<usize> {
        match index(name) {
            Some(i) => nodes.iter().position(|n| n.part == Some(top(i))),
            None => nodes.iter().position(|n| n.part.is_none() && n.id == name),
        }
    };

    // Rows, highest first; the bands the view's `order` names by their word (the title without
    // the number) before the others, in its order.
    let row_key = |n: &Node| -> (i64, String, String) {
        let Some(i) = n.part else {
            let word = String::from("names no part has");
            return (-2, word.clone(), word);
        };
        if elision.hubs.contains(&i) {
            return (-3, String::from("hubs"), String::from("hubs"));
        }
        let s = style.block(parts[i].block.as_deref());
        if view.rows == RowsBy::Family
            && let Some(family) = &s.family
        {
            return (
                s.family_rank.map_or(-1, i64::from),
                family.clone(),
                family.clone(),
            );
        }
        match &s.layer {
            Some((number, name)) => (
                i64::from(*number),
                crate::layer_title(*number, name),
                name.clone(),
            ),
            None => (-1, s.group.clone(), s.group.clone()),
        }
    };
    let mut keys: Vec<(i64, String, String)> = nodes.iter().map(row_key).collect();
    keys.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    keys.dedup();
    let listed = |k: &(i64, String, String)| {
        view.order
            .iter()
            .position(|w| *w == k.2)
            .unwrap_or(view.order.len())
    };
    keys.sort_by_key(listed);
    let band_of: Vec<usize> = nodes
        .iter()
        .map(|n| {
            let k = row_key(n);
            keys.iter().position(|r| *r == k).unwrap_or(0)
        })
        .collect();
    // A band of more than `wrap` boxes, or wider than `wrap_width`, is cut into rows in the
    // order of the nodes; each row is a layer of its own. A band that wrapped titles each row
    // `(k/m)`.
    // With `wrap_width`, the links between two shown nodes and the widths of their labels: the
    // label row above a row holds the labels of the links inside the row and of those from the
    // row just above it, so the cut counts them too. A direct view has no row of labels: its
    // cut counts the boxes alone.
    let direct = view.route == metaspec_core::manifest::Route::Direct;
    let labelled: Vec<(usize, usize, f64)> = if view.wrap_width.is_some() && !direct {
        let empty = Vec::new();
        sel.links
            .iter()
            .filter_map(|&li| {
                let link = &graph.links[li];
                let a = node_of(link.from.as_deref().unwrap_or("?"))?;
                let b = node_of(link.to.as_deref().unwrap_or("?"))?;
                let marks = marked.get(link.id.as_str()).unwrap_or(&empty);
                Some((a, b, label_width(&elision.label(li, link, style), marks)))
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut titles: Vec<String> = Vec::new();
    let mut row_band: Vec<usize> = Vec::new();
    let mut row_of: Vec<usize> = vec![0; nodes.len()];
    for (band, (_, title, _)) in keys.iter().enumerate() {
        let members: Vec<usize> = (0..nodes.len()).filter(|&k| band_of[k] == band).collect();
        // The row above the first row of this band: the last row of the bands above.
        let above: Vec<usize> = (0..nodes.len())
            .filter(|&k| band_of[k] < band && row_of[k] + 1 == titles.len())
            .collect();
        // The boxes of the members `a..=b` in one row with the gaps between them and the
        // margins.
        let boxes = |a: usize, b: usize| {
            2.0 * MARGIN
                + members[a..=b].iter().map(|&k| nodes[k].card.w).sum::<f64>()
                + CARD_GAP * (b - a) as f64
        };
        // The room of the gaps of the links from a row above the row of the members `a..=b` to
        // a row below it, each at the most room a gap can take in a row of boxes, whatever the
        // order (D563).
        let gaps = |a: usize, b: usize| {
            let over = |k: &usize| band_of[*k] < band || members[..a].contains(k);
            let under = |k: &usize| band_of[*k] > band || members[b + 1..].contains(k);
            let n = labelled
                .iter()
                .filter(|(x, y, _)| (over(x) && under(y)) || (over(y) && under(x)))
                .count();
            (DUMMY_W + LABEL_GAP) * n as f64 + (SIDE_GAP - LABEL_GAP) * n.min(2) as f64
        };
        // A row of the members `a..=b` after the row from `prev` (or `above`): the wider of its
        // boxes, with the room of their gaps when `counted`, and its row of labels, each with
        // the margins.
        let span = |counted: bool, prev: Option<usize>, a: usize, b: usize| {
            let row = &members[a..=b];
            let before: &[usize] = match prev {
                Some(p) => &members[p..a],
                None => &above,
            };
            let labels: Vec<f64> = labelled
                .iter()
                .filter(|(x, y, _)| {
                    (row.contains(x) && (row.contains(y) || before.contains(y)))
                        || (row.contains(y) && before.contains(x))
                })
                .map(|l| l.2)
                .collect();
            let labels_w = if labels.is_empty() {
                0.0
            } else {
                2.0 * MARGIN + labels.iter().sum::<f64>() + LABEL_GAP * (labels.len() - 1) as f64
            };
            let room = if counted { gaps(a, b) } else { 0.0 };
            (boxes(a, b) + room).max(labels_w)
        };
        let plain = || {
            crate::cut_rows(members.len(), view.wrap, view.wrap_width, |p, a, b| {
                span(false, p, a, b)
            })
        };
        // On a second pass a band whose row of boxes passed the bound is cut with its gaps
        // counted (D563), and keeps that cut only when its widest row of boxes with its gaps is
        // narrower than the band was on the first pass; else it keeps the first cut (D568).
        let cut = match recut.get(&band) {
            Some(&drawn) => {
                let counted =
                    crate::cut_rows(members.len(), view.wrap, view.wrap_width, |p, a, b| {
                        span(true, p, a, b)
                    });
                let widest = counted
                    .iter()
                    .map(|r| boxes(r.start, r.end - 1) + gaps(r.start, r.end - 1))
                    .fold(0.0, f64::max);
                if widest < drawn { counted } else { plain() }
            }
            None => plain(),
        };
        let m = cut.len().max(1);
        for (r, range) in cut.into_iter().enumerate() {
            for &k in &members[range] {
                row_of[k] = titles.len() + r;
            }
        }
        row_band.extend(std::iter::repeat_n(band, m));
        for k in 1..=m {
            titles.push(if m == 1 {
                title.clone()
            } else {
                format!("{title} ({k}/{m})")
            });
        }
    }
    let n_layers = 2 * titles.len() + 1;

    // Items: the boxes, then the labels and gaps of the edges.
    let mut items: Vec<Item> = nodes
        .iter()
        .enumerate()
        .map(|(k, n)| Item {
            kind: Kind::Card,
            layer: 2 * row_of[k] + 1,
            w: n.card.w,
            h: n.card.h,
            x: 0.0,
        })
        .collect();
    let mut up: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    let mut down: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    let mut routes: Vec<Route> = Vec::new();
    for &li in &sel.links {
        let link = &graph.links[li];
        let (Some(a), Some(b)) = (
            node_of(link.from.as_deref().unwrap_or("?")),
            node_of(link.to.as_deref().unwrap_or("?")),
        ) else {
            continue;
        };
        let label = elision.label(li, link, style);
        let empty = Vec::new();
        let marks = marked.get(link.id.as_str()).unwrap_or(&empty);
        let (la, lb) = (items[a].layer, items[b].layer);
        let push = |items: &mut Vec<Item>, kind: Kind, layer: usize, w: f64, h: f64| {
            items.push(Item {
                kind,
                layer,
                w,
                h,
                x: 0.0,
            });
            items.len() - 1
        };
        // A direct edge is one curve between its two boxes: no label and no gap is drawn. For
        // the order alone it passes a point of no width in every layer between them, so the
        // sweeps weigh every neighbour of a box, in any row, through the layers between.
        if direct {
            let (u, d, forward) = if la <= lb {
                (a, b, true)
            } else {
                (b, a, false)
            };
            let mut chain = vec![u];
            for layer in items[u].layer + 1..items[d].layer {
                chain.push(push(&mut items, Kind::Dummy, layer, 0.0, 0.0));
            }
            chain.push(d);
            up.resize(items.len(), Vec::new());
            down.resize(items.len(), Vec::new());
            if la != lb {
                for w in chain.windows(2) {
                    down[w[0]].push(w[1]);
                    up[w[1]].push(w[0]);
                }
            }
            routes.push(Route {
                link: li,
                chain,
                label: usize::MAX,
                forward,
                level: la == lb,
            });
            continue;
        }
        if la == lb {
            let l = push(
                &mut items,
                Kind::Label(routes.len()),
                la - 1,
                label_width(&label, marks),
                LABEL_H,
            );
            up.resize(items.len(), Vec::new());
            down.resize(items.len(), Vec::new());
            for c in [a, b] {
                up[c].push(l);
                down[l].push(c);
            }
            routes.push(Route {
                link: li,
                chain: vec![a, l, b],
                label: l,
                forward: true,
                level: true,
            });
            continue;
        }
        let (u, d, forward) = if la < lb { (a, b, true) } else { (b, a, false) };
        let (lu, ld) = (items[u].layer, items[d].layer);
        let gaps = (ld - lu) / 2;
        let label_layer = lu + 1 + 2 * ((gaps - 1) / 2);
        let mut chain = vec![u];
        let mut label_item = 0;
        for layer in lu + 1..ld {
            let it = if layer == label_layer {
                let it = push(
                    &mut items,
                    Kind::Label(routes.len()),
                    layer,
                    label_width(&label, marks),
                    LABEL_H,
                );
                label_item = it;
                it
            } else {
                push(&mut items, Kind::Dummy, layer, DUMMY_W, 0.0)
            };
            chain.push(it);
        }
        chain.push(d);
        up.resize(items.len(), Vec::new());
        down.resize(items.len(), Vec::new());
        for w in chain.windows(2) {
            down[w[0]].push(w[1]);
            up[w[1]].push(w[0]);
        }
        routes.push(Route {
            link: li,
            chain,
            label: label_item,
            forward,
            level: false,
        });
    }

    // A direct link inside one row pulls its two boxes toward each other like any other link
    // (D368): each is a neighbour of the other in the sweeps and in the placement. A layered
    // view has none: its link inside a row passes its label in the row above.
    let mut side: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    if direct {
        for r in routes.iter().filter(|r| r.level) {
            let (a, b) = (r.chain[0], r.chain[r.chain.len() - 1]);
            if a != b {
                side[a].push(b);
                side[b].push(a);
            }
        }
    }

    // Order within each layer: barycentre sweeps, keeping the order with the fewest crossings.
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); n_layers];
    for (it, item) in items.iter().enumerate() {
        layers[item.layer].push(it);
    }
    let mut pos = vec![0.0; items.len()];
    let renumber = |layers: &Vec<Vec<usize>>, pos: &mut Vec<f64>| {
        for layer in layers {
            for (k, &it) in layer.iter().enumerate() {
                pos[it] = k as f64;
            }
        }
    };
    renumber(&layers, &mut pos);
    let crossings = |layers: &Vec<Vec<usize>>, pos: &[f64]| -> usize {
        let mut total = 0;
        for layer in layers {
            let segs: Vec<(f64, f64)> = layer
                .iter()
                .flat_map(|&a| down[a].iter().map(move |&b| (a, b)))
                .map(|(a, b)| (pos[a], pos[b]))
                .collect();
            for i in 0..segs.len() {
                for j in i + 1..segs.len() {
                    if (segs[i].0 - segs[j].0) * (segs[i].1 - segs[j].1) < 0.0 {
                        total += 1;
                    }
                }
            }
        }
        total
    };
    let mut best = layers.clone();
    let mut best_cross = crossings(&layers, &pos);
    // A direct view keeps every order the sweeps reach and takes the one whose curves cross
    // least once placed.
    let mut tried: Vec<Vec<Vec<usize>>> = Vec::new();
    for _ in 0..8 {
        for downward in [true, false] {
            let seq: Vec<usize> = if downward {
                (1..n_layers).collect()
            } else {
                (0..n_layers.saturating_sub(1)).rev().collect()
            };
            for li in seq {
                let (near, far) = if downward { (&up, &down) } else { (&down, &up) };
                let mut keyed: Vec<(f64, f64, usize)> = layers[li]
                    .iter()
                    .map(|&it| {
                        let ns = if near[it].is_empty() {
                            &far[it]
                        } else {
                            &near[it]
                        };
                        let n = ns.len() + side[it].len();
                        let k = if n == 0 {
                            pos[it]
                        } else {
                            ns.iter().chain(&side[it]).map(|&n| pos[n]).sum::<f64>() / n as f64
                        };
                        (k, pos[it], it)
                    })
                    .collect();
                keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
                layers[li] = keyed.into_iter().map(|(_, _, it)| it).collect();
                renumber(&layers, &mut pos);
            }
            let c = crossings(&layers, &pos);
            if c < best_cross {
                best_cross = c;
                best = layers.clone();
            }
            if direct {
                tried.push(layers.clone());
            }
        }
    }

    // Horizontal placement.
    let kinds: Vec<Kind> = items.iter().map(|it| it.kind).collect();
    let gap = |a: usize, b: usize| -> f64 {
        match (kinds[a], kinds[b]) {
            (Kind::Card, Kind::Card) => CARD_GAP,
            (Kind::Card, _) | (_, Kind::Card) => SIDE_GAP,
            _ => LABEL_GAP,
        }
    };

    // Vertical placement: the rows and the gaps between them do not depend on the order. A row
    // of labels stacked on `lines[li]` lines grows by a pitch per line after the first (D561).
    let tallest: Vec<f64> = best
        .iter()
        .map(|l| l.iter().map(|&it| items[it].h).fold(0.0, f64::max))
        .collect();
    let bare: Vec<bool> = best.iter().map(Vec::is_empty).collect();
    let vertical = |lines: &[usize]| {
        let mut top_of = vec![0.0; n_layers];
        let mut h_of = vec![0.0; n_layers];
        let mut y = MARGIN;
        for li in 0..n_layers {
            let h = if li % 2 == 1 {
                TITLE_H + tallest[li]
            } else if bare[li] {
                if li == 0 || li == n_layers - 1 {
                    0.0
                } else {
                    10.0
                }
            } else {
                tallest[li].max(10.0) + PITCH * (lines[li] - 1) as f64
            };
            top_of[li] = y;
            h_of[li] = h;
            y += h + if h > 0.0 { LAYER_GAP } else { 0.0 };
        }
        (top_of, h_of, (y + MARGIN).ceil())
    };
    let (mut top_of, mut h_of, mut height) = vertical(&vec![1; n_layers]);

    // With `wrap_width`, a layer that the sweeps spread past the bound is pulled in from the
    // right, its order and gaps kept, as far as its left margin allows; a row the cut made then
    // fits. Left edges are whole pixels there. A layer within the bound keeps its places.
    // A direct view is pulled in the same way to its widest row of boxes (with `wrap_width`, to
    // the narrower of the two), so no row is wider than its boxes need.
    let widest = direct.then(|| {
        best.iter()
            .map(|l| {
                l.iter()
                    .copied()
                    .filter(|&it| kinds[it] == Kind::Card)
                    .collect::<Vec<_>>()
            })
            .filter(|l| !l.is_empty())
            .map(|l| {
                2.0 * MARGIN
                    + l.iter().map(|&it| items[it].w).sum::<f64>()
                    + CARD_GAP * (l.len() - 1) as f64
            })
            .fold(0.0, f64::max)
    });
    let bound = match (view.wrap_width.filter(|&w| w > 0), widest) {
        (Some(w), Some(b)) => Some(f64::from(w).min(b)),
        (Some(w), None) => Some(f64::from(w)),
        (None, b) => b,
    };

    let mut over: BTreeMap<usize, f64> = BTreeMap::new();
    // By item, the line of a stacked pill; by layer, the lines of its row of labels.
    let mut line: Vec<usize> = vec![0; items.len()];
    let mut stacked: Vec<usize> = vec![1; n_layers];
    let (_, xs, drawn) = if direct {
        // A direct view places its boxes alone, each pulled toward the boxes it links to; the
        // points that ordered the edges are dropped. Each order is judged on its curves as they
        // are drawn, arcs included (D368): the pairs of curves that cross, an arc that would meet
        // its band's title bent under its row (D369). Of the orders the sweeps reached, the best
        // is kept; then one box moves to another place in its row, alone or with every other
        // row put in the order of its neighbours, while that lowers the count, at most eight
        // rounds over every row.
        let mut up: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
        let mut down: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
        for r in routes.iter().filter(|r| !r.level) {
            let (u, d) = (r.chain[0], r.chain[r.chain.len() - 1]);
            down[u].push(d);
            up[d].push(u);
        }
        let titles_at: Vec<Option<Rect>> = (0..n_layers)
            .map(|l| (l % 2 == 1).then(|| title_rect(&titles[l / 2], top_of[l])))
            .collect();
        let judge = Judge {
            items: &items,
            routes: &routes,
            cards: nodes.len(),
            up,
            down,
            side: &side,
            gap: &gap,
            bound,
            top: (0..n_layers).map(|l| top_of[l] + TITLE_H).collect(),
            titles: titles_at.iter().flatten().copied().collect(),
            title_of: titles_at,
        };
        let boxes_only = |l: &Vec<Vec<usize>>| -> Vec<Vec<usize>> {
            l.iter()
                .map(|l| l.iter().copied().filter(|&it| it < nodes.len()).collect())
                .collect()
        };
        let mut chosen = boxes_only(&best);
        let (mut xs, mut below, mut lines, mut cost) = judge.all(&chosen);
        for l in &tried {
            if cost == 0 {
                break;
            }
            let l = boxes_only(l);
            let (x, b, li, c) = judge.all(&l);
            if c < cost {
                (chosen, xs, below, lines, cost) = (l, x, b, li, c);
            }
        }
        for _ in 0..8 {
            let mut better = false;
            for row in 0..chosen.len() {
                let n = chosen[row].len();
                for from in 0..n {
                    for to in 0..n {
                        if cost == 0 || from == to {
                            continue;
                        }
                        let mut l = chosen.clone();
                        let it = l[row].remove(from);
                        l[row].insert(to, it);
                        // The move alone, and the move with every other row put in the order
                        // of where its boxes' neighbours then lie.
                        let (x, b, li, c) = judge.all(&l);
                        let again = judge.resort(&l, &x, row);
                        if c < cost {
                            (chosen, xs, below, lines, cost) = (l, x, b, li, c);
                            better = true;
                        }
                        let (x, b, li, c) = judge.all(&again);
                        if c < cost {
                            (chosen, xs, below, lines, cost) = (again, x, b, li, c);
                            better = true;
                        }
                    }
                }
            }
            if !better {
                break;
            }
        }
        // Then each arc bends below its row instead while that lowers the count; an arc bent
        // below because it met a title stays there (D368, D369).
        let forced = below.clone();
        loop {
            let mut better = false;
            for ri in (0..routes.len()).filter(|&ri| routes[ri].level && !forced[ri]) {
                below[ri] = !below[ri];
                let l = judge.lines(&xs, &below);
                let c = judge.count(&l);
                if c < cost {
                    (lines, cost) = (l, c);
                    better = true;
                } else {
                    below[ri] = !below[ri];
                }
            }
            if !better {
                break;
            }
        }
        // The place of each edge's label, where an edge with a finding draws its pill and its
        // marks (D366). A marked arc over its row whose pill has no place clear of the boxes
        // but its ends and of every title bends below its row (D369).
        let widths: Vec<f64> = routes
            .iter()
            .map(|r| {
                let link = &graph.links[r.link];
                let empty = Vec::new();
                let marks = marked.get(link.id.as_str()).unwrap_or(&empty);
                label_width(&elision.label(r.link, link, style), marks)
            })
            .collect();
        let pill = |ri: usize, lines: &[Line]| {
            let r = &routes[ri];
            judge.pill(
                &lines[ri],
                widths[ri],
                [r.chain[0], r.chain[r.chain.len() - 1]],
                &xs,
            )
        };
        for ri in 0..routes.len() {
            let link = &graph.links[routes[ri].link];
            if routes[ri].level
                && !below[ri]
                && marked.contains_key(link.id.as_str())
                && !pill(ri, &lines).1
            {
                below[ri] = true;
                lines = judge.lines(&xs, &below);
            }
        }
        let pills: Vec<Rect> = (0..routes.len()).map(|ri| pill(ri, &lines).0).collect();
        // An arc below the last row, and the pill of a marked one, keep inside the scene.
        let low = (0..routes.len())
            .filter(|&ri| below[ri])
            .map(|ri| {
                let p = &pills[ri];
                let pill = if marked.contains_key(graph.links[routes[ri].link].id.as_str()) {
                    p.y + p.h
                } else {
                    0.0
                };
                lines[ri]
                    .sampled()
                    .iter()
                    .map(|q| q[1] + 2.0)
                    .fold(pill, f64::max)
            })
            .fold(0.0, f64::max);
        height = height.max((low + LAYER_GAP).ceil());
        (chosen, xs, Some((lines, pills)))
    } else {
        let mut xs = place(&best, &items, &up, &down, &side, &gap);
        fit(&best, &items, &mut xs, false, bound, &gap);
        // A row of boxes, two or more, still past the bound: on a first pass its band is cut
        // again with its gaps counted (D563), against the width of its widest row of boxes
        // here (D568).
        if let Some(bound) = bound.filter(|_| recut.is_empty()) {
            let right = |l: &[usize]| {
                l.iter()
                    .map(|&it| xs[it] + items[it].w / 2.0 + MARGIN)
                    .fold(0.0, f64::max)
            };
            for (li, l) in best.iter().enumerate().skip(1).step_by(2) {
                if l.iter().filter(|&&it| kinds[it] == Kind::Card).count() > 1 && right(l) > bound {
                    over.insert(row_band[li / 2], 0.0);
                }
            }
            for (li, l) in best.iter().enumerate().skip(1).step_by(2) {
                if let Some(w) = over.get_mut(&row_band[li / 2]) {
                    *w = w.max(right(l));
                }
            }
        }
        // A row of labels still past the bound is stacked on lines (D560).
        (line, stacked) = stack(&best, &items, &mut xs, bound, &gap);
        (best, xs, None)
    };
    if stacked.iter().any(|&n| n > 1) {
        (top_of, h_of, height) = vertical(&stacked);
    }
    for (it, x) in xs.into_iter().enumerate() {
        items[it].x = x;
    }
    // The points that ordered direct edges have no place.
    let placed = |it: &&Item| !direct || it.kind == Kind::Card;
    let title_w = titles
        .iter()
        .map(|t| crate::text::width(t, 11.0, true) + 2.0 * MARGIN + 8.0)
        .fold(0.0, f64::max);
    let width = items
        .iter()
        .filter(placed)
        .map(|it| it.x + it.w / 2.0 + MARGIN)
        .fold(title_w.max(2.0 * MARGIN), f64::max)
        .ceil();
    let card_y = |it: usize| top_of[items[it].layer] + TITLE_H;
    let centre_y = |it: usize| {
        let l = items[it].layer;
        if stacked[l] > 1 && matches!(items[it].kind, Kind::Label(_)) {
            top_of[l] + LABEL_H / 2.0 + PITCH * line[it] as f64
        } else {
            top_of[l] + h_of[l] / 2.0
        }
    };

    // Ports: the ends of edges on one side of a box, spread in the order of where they go. A
    // direct view's ports are its lines' ends.
    let mut ends: Vec<End> = Vec::new();
    for (ri, r) in routes.iter().enumerate().filter(|_| !direct) {
        let first = r.chain[0];
        let last = r.chain[r.chain.len() - 1];
        if r.level {
            ends.push((first, true, items[r.label].x, ri, 0));
            ends.push((last, true, items[r.label].x, ri, 1));
        } else {
            ends.push((first, false, items[r.chain[1]].x, ri, 0));
            ends.push((last, true, items[r.chain[r.chain.len() - 2]].x, ri, 1));
        }
    }
    let xs: Vec<f64> = items.iter().map(|it| it.x).collect();
    let port = spread(&ends, &items, &xs, nodes.len());
    // Boxes.
    let mut boxes: Vec<SceneBox> = Vec::new();
    for (ci, n) in nodes.iter().enumerate() {
        let x = items[ci].x - n.card.w / 2.0;
        let y = card_y(ci);
        let part = n.part.map(|i| &parts[i]);
        let mut b = scene_box(part, &n.id, &n.card, style, (x, y, n.card.w, n.card.h));
        b.container = !n.children.is_empty();
        boxes.push(b);
        let mut cy = y + n.head_h - 2.0;
        for &c in &n.children {
            let child = &parts[c];
            let h = child_h(elision, &child.id, n.card.w);
            let text = Card {
                label: child_label(graph, style, c, &n.id),
                lines: Vec::new(),
                title: card(child, style, &[format!("per {}", n.id)]).title,
                w: n.card.w - 2.0 * PAD,
                h,
            };
            let mut b = scene_box(
                Some(child),
                &child.id,
                &text,
                style,
                (x + PAD, cy, text.w, h),
            );
            b.parent = Some(n.id.clone());
            boxes.push(b);
            cy += h + CHILD_GAP;
        }
    }

    // Edges.
    let mut edges: Vec<Edge> = Vec::new();
    for (ri, r) in routes.iter().enumerate() {
        let link = &graph.links[r.link];
        if let Some((lines, pills)) = &drawn {
            edges.push(direct_edge(graph, style, elision, r, &lines[ri], pills[ri]));
            continue;
        }
        let first = r.chain[0];
        let last = r.chain[r.chain.len() - 1];
        let mut pts: Vec<[f64; 2]> = Vec::new();
        let p0 = port[&(ri, 0)];
        let p1 = port[&(ri, 1)];
        if r.level {
            pts.push([p0, card_y(first)]);
            pts.push([items[r.label].x, centre_y(r.label)]);
            pts.push([p1, card_y(last)]);
        } else {
            pts.push([p0, card_y(first) + items[first].h]);
            for &it in &r.chain[1..r.chain.len() - 1] {
                let x = items[it].x;
                match items[it].kind {
                    Kind::Label(_) => pts.push([x, centre_y(it)]),
                    _ => {
                        let l = items[it].layer;
                        pts.push([x, top_of[l]]);
                        pts.push([x, top_of[l] + h_of[l]]);
                    }
                }
            }
            pts.push([p1, card_y(last)]);
        }
        if !r.forward {
            pts.reverse();
        }
        let label = &items[r.label];
        let cy = centre_y(r.label);
        edges.push(Edge {
            id: link.id.clone(),
            from: link.from.clone().unwrap_or_else(|| String::from("?")),
            to: link.to.clone().unwrap_or_else(|| String::from("?")),
            carries: link.carries.clone(),
            label: elision.label(r.link, link, style),
            points: pts
                .iter()
                .map(|p| [scene::round(p[0]), scene::round(p[1])])
                .collect(),
            label_at: Rect {
                x: scene::round(label.x - label.w / 2.0),
                y: scene::round(cy - label.h / 2.0),
                w: scene::round(label.w),
                h: scene::round(label.h),
            },
            added_by: link.added_by.clone(),
            findings: Vec::new(),
            title: crate::link_title(link),
            count: None,
            links: Vec::new(),
            weight: None,
            bend: None,
            change: None,
        });
    }

    let rows = titles
        .iter()
        .enumerate()
        .map(|(r, title)| {
            let l = 2 * r + 1;
            Band {
                title: title.clone(),
                y: scene::round(top_of[l] - 4.0),
                h: scene::round(h_of[l] + 8.0),
            }
        })
        .collect();

    let scene = Scene {
        format: String::new(),
        document: String::new(),
        view: SceneView {
            id: String::new(),
            title: String::new(),
            layout: String::new(),
            implicit: false,
            edges_of: None,
        },
        width: scene::round(width),
        height: scene::round(height),
        rows,
        boxes,
        edges,
        badges: Vec::new(),
        marks: Vec::new(),
        legend: Vec::new(),
        matrix: None,
    };
    (scene, over)
}

/// The height of a part drawn inside a host of width `host_w`: its line, and its badges below.
fn child_h(elision: &Elision, id: &str, host_w: f64) -> f64 {
    let widths = elision.widths(id);
    if widths.is_empty() {
        return CHILD_H;
    }
    CHILD_H + badges_h(&widths, host_w - 2.0 * PAD)
}

/// The one line of a part drawn inside its host: its id and block, and the part it sits in when
/// that is not the host it is drawn in.
fn child_label(graph: &Graph, style: &Style, part: usize, host: &str) -> String {
    let p = &graph.parts[part];
    let mut label = match &p.block {
        Some(b) => format!("{} · {}", p.id, style.word(b)),
        None => p.id.clone(),
    };
    if let Some(inside) = p.inside.as_deref().filter(|&inside| inside != host) {
        label.push_str(&format!(" · in {inside}"));
    }
    label
}

/// How high above its row a direct edge between two boxes of that row rises: the control points
/// of its curve lie this far above its ends, its middle three quarters of it.
pub const ARC: f64 = 32.0;

/// The points a drawn curve is judged on: each curve sampled at this many steps, as the
/// acceptance counts the crossings of a scene.
const STEPS: u32 = 23;

/// The end of an edge on a side of a box: the box, whether on its upper side, the place the
/// edge goes toward, its route, and which end (0 the first of the route, 1 the last).
type End = (usize, bool, f64, usize, usize);

/// A direct edge as svg.rs draws it (D361): its two points from the first box of its route to
/// the last, and for a link inside one row the height of both control points of its arc.
#[derive(Clone)]
struct Line {
    pts: [[f64; 2]; 2],
    bend: Option<f64>,
}

impl Line {
    /// The control points of its cubic, or none for a vertical line.
    fn controls(&self) -> Option<[[f64; 2]; 2]> {
        let [a, b] = self.pts;
        match self.bend {
            Some(y) => Some([[a[0], y], [b[0], y]]),
            None if (a[0] - b[0]).abs() < 0.05 => None,
            None => {
                let my = (a[1] + b[1]) / 2.0;
                Some([[a[0], my], [b[0], my]])
            }
        }
    }

    /// Its point at `t` from its first point (0) to its last (1).
    fn at(&self, t: f64) -> [f64; 2] {
        let [a, b] = self.pts;
        let u = 1.0 - t;
        match self.controls() {
            Some([c, d]) => {
                let f = |i: usize| {
                    u * u * u * a[i]
                        + 3.0 * u * u * t * c[i]
                        + 3.0 * u * t * t * d[i]
                        + t * t * t * b[i]
                };
                [f(0), f(1)]
            }
            None => [u * a[0] + t * b[0], u * a[1] + t * b[1]],
        }
    }

    /// The line as a polyline: its ends, or its cubic at [`STEPS`] steps.
    fn sampled(&self) -> Vec<[f64; 2]> {
        match self.controls() {
            None => self.pts.to_vec(),
            Some(_) => (0..=STEPS)
                .map(|k| self.at(f64::from(k) / f64::from(STEPS)))
                .collect(),
        }
    }
}

/// What the orders of a direct view are judged by (D368): its boxes placed and pulled in, its
/// edges drawn between their ports.
struct Judge<'a> {
    items: &'a [Item],
    routes: &'a [Route],
    cards: usize,
    up: Vec<Vec<usize>>,
    down: Vec<Vec<usize>>,
    side: &'a [Vec<usize>],
    gap: &'a dyn Fn(usize, usize) -> f64,
    bound: Option<f64>,
    /// By layer: the top of its boxes.
    top: Vec<f64>,
    /// By layer: the text of its band's title, for a layer of boxes.
    title_of: Vec<Option<Rect>>,
    /// The text of every band's title.
    titles: Vec<Rect>,
}

impl Judge<'_> {
    /// The places of the items in `layers`, the arcs that bend below their row, the lines of the
    /// edges and the pairs of them that cross. Every arc is over its row but one that would meet
    /// its band's title there (D369).
    fn all(&self, layers: &[Vec<usize>]) -> (Vec<f64>, Vec<bool>, Vec<Line>, usize) {
        let mut xs = place(
            layers, self.items, &self.up, &self.down, self.side, self.gap,
        );
        fit(layers, self.items, &mut xs, true, self.bound, self.gap);
        let mut below = vec![false; self.routes.len()];
        let mut lines = self.lines(&xs, &below);
        for (ri, r) in self.routes.iter().enumerate() {
            if r.level
                && self.title_of[self.items[r.chain[0]].layer]
                    .is_some_and(|t| meets(&lines[ri].sampled(), &t))
            {
                below[ri] = true;
            }
        }
        if below.iter().any(|&b| b) {
            lines = self.lines(&xs, &below);
        }
        let c = self.count(&lines);
        (xs, below, lines, c)
    }

    /// The pairs of `lines` that cross as drawn.
    fn count(&self, lines: &[Line]) -> usize {
        let drawn: Vec<Vec<[f64; 2]>> = lines.iter().map(Line::sampled).collect();
        crossings(&drawn)
    }

    /// `layers` with every row but `keep` in the order of the mean place in `xs` of its boxes'
    /// neighbours (a box without one at its own place), equal places in their order in `xs`.
    fn resort(&self, layers: &[Vec<usize>], xs: &[f64], keep: usize) -> Vec<Vec<usize>> {
        layers
            .iter()
            .enumerate()
            .map(|(li, l)| {
                if li == keep {
                    return l.clone();
                }
                let mut keyed: Vec<(f64, f64, usize)> = l
                    .iter()
                    .map(|&it| {
                        let ns: Vec<usize> = self.up[it]
                            .iter()
                            .chain(&self.down[it])
                            .chain(&self.side[it])
                            .copied()
                            .collect();
                        let k = if ns.is_empty() {
                            xs[it]
                        } else {
                            ns.iter().map(|&n| xs[n]).sum::<f64>() / ns.len() as f64
                        };
                        (k, xs[it], it)
                    })
                    .collect();
                keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
                keyed.into_iter().map(|(_, _, it)| it).collect()
            })
            .collect()
    }

    /// The lines of the edges: from the lower side of the upper box to the upper side of the
    /// lower box, each at its port; an arc inside one row over the upper sides of its boxes, or
    /// under their lower sides when `below` says so (its control points [`ARC`] below the lower
    /// of its ends).
    fn lines(&self, xs: &[f64], below: &[bool]) -> Vec<Line> {
        let mut ends: Vec<End> = Vec::new();
        for (ri, r) in self.routes.iter().enumerate() {
            let (first, last) = (r.chain[0], r.chain[r.chain.len() - 1]);
            ends.push((first, r.level && !below[ri], xs[last], ri, 0));
            ends.push((last, !below[ri], xs[first], ri, 1));
        }
        let port = spread(&ends, self.items, xs, self.cards);
        self.routes
            .iter()
            .enumerate()
            .map(|(ri, r)| {
                let (first, last) = (
                    &self.items[r.chain[0]],
                    &self.items[r.chain[r.chain.len() - 1]],
                );
                let low = below[ri];
                let y0 = self.top[first.layer] + if r.level && !low { 0.0 } else { first.h };
                let y1 = self.top[last.layer] + if low { last.h } else { 0.0 };
                let pts = [
                    [scene::round(port[&(ri, 0)]), scene::round(y0)],
                    [scene::round(port[&(ri, 1)]), scene::round(y1)],
                ];
                let bend = if low {
                    pts[0][1].max(pts[1][1]) + ARC
                } else {
                    pts[0][1] - ARC
                };
                Line {
                    pts,
                    bend: r.level.then_some(bend),
                }
            })
            .collect()
    }

    /// The place of the label of an edge `w` wide on `line` (D366): at the first point along
    /// the line, its middle first and then points evenly spaced from there, where it overlaps
    /// no box and no band's title; else the first where it overlaps no box but its ends and no
    /// title; else its middle. With whether the place found is clear of those.
    fn pill(&self, line: &Line, w: f64, ends: [usize; 2], xs: &[f64]) -> (Rect, bool) {
        let at = |t: f64| {
            let p = line.at(t);
            Rect {
                x: scene::round(p[0] - w / 2.0),
                y: scene::round(p[1] - LABEL_H / 2.0),
                w: scene::round(w),
                h: LABEL_H,
            }
        };
        let boxes: Vec<(usize, Rect)> = (0..self.cards)
            .map(|ci| {
                let it = &self.items[ci];
                let r = Rect {
                    x: xs[ci] - it.w / 2.0,
                    y: self.top[it.layer],
                    w: it.w,
                    h: it.h,
                };
                (ci, r)
            })
            .collect();
        let free = |r: &Rect, own: bool| {
            !self.titles.iter().any(|t| overlap(r, t))
                && !boxes
                    .iter()
                    .any(|(ci, b)| !(own && ends.contains(ci)) && overlap(r, b))
        };
        let ts: Vec<f64> = std::iter::once(0.5)
            .chain((1..8).flat_map(|k| [0.5 - f64::from(k) / 16.0, 0.5 + f64::from(k) / 16.0]))
            .collect();
        for own in [false, true] {
            if let Some(r) = ts.iter().map(|&t| at(t)).find(|r| free(r, own)) {
                return (r, true);
            }
        }
        (at(0.5), false)
    }
}

/// The text of a band's title as svg.rs writes it (11 px bold from x 12, its baseline 12 px
/// below the top of its layer), with 2 px around.
fn title_rect(title: &str, top: f64) -> Rect {
    Rect {
        x: 10.0,
        y: top + 1.0,
        w: crate::text::width(title, 11.0, true) + 4.0,
        h: 16.0,
    }
}

/// Whether two rectangles overlap (touching is not overlapping).
fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

/// Whether a polyline meets a rectangle: a segment of it clipped to the rectangle leaves
/// something (Liang and Barsky).
fn meets(line: &[[f64; 2]], r: &Rect) -> bool {
    line.windows(2).any(|s| {
        let (a, b) = (s[0], s[1]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (p, q) in [
            (-dx, a[0] - r.x),
            (dx, r.x + r.w - a[0]),
            (-dy, a[1] - r.y),
            (dy, r.y + r.h - a[1]),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
            }
        }
        t0 <= t1
    })
}

/// The pairs of polylines that cross: a segment of one and a segment of the other cross
/// properly (two that only touch do not).
fn crossings(lines: &[Vec<[f64; 2]>]) -> usize {
    let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let v = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if v > 1e-9 {
            1
        } else if v < -1e-9 {
            -1
        } else {
            0
        }
    };
    let bbox = |l: &Vec<[f64; 2]>| {
        l.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |b, p| {
                [
                    b[0].min(p[0]),
                    b[1].min(p[1]),
                    b[2].max(p[0]),
                    b[3].max(p[1]),
                ]
            },
        )
    };
    let boxes: Vec<[f64; 4]> = lines.iter().map(bbox).collect();
    let mut total = 0;
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            let (p, q) = (boxes[i], boxes[j]);
            if p[0] > q[2] || q[0] > p[2] || p[1] > q[3] || q[1] > p[3] {
                continue;
            }
            let crossed = lines[i].windows(2).any(|x| {
                lines[j].windows(2).any(|y| {
                    orient(x[0], x[1], y[0]) * orient(x[0], x[1], y[1]) < 0
                        && orient(y[0], y[1], x[0]) * orient(y[0], y[1], x[1]) < 0
                })
            });
            if crossed {
                total += 1;
            }
        }
    }
    total
}

/// A direct edge (D361): the two points of its line, turned to run from the link's `from` to
/// its `to`, and the place of its label, where an edge with a finding draws its pill and marks.
/// Its weight is 1 until the roll-up sets the links it stands for.
fn direct_edge(
    graph: &Graph,
    style: &Style,
    elision: &Elision,
    r: &Route,
    line: &Line,
    label_at: Rect,
) -> Edge {
    let link = &graph.links[r.link];
    let mut pts = line.pts.to_vec();
    if !r.forward {
        pts.reverse();
    }
    Edge {
        id: link.id.clone(),
        from: link.from.clone().unwrap_or_else(|| String::from("?")),
        to: link.to.clone().unwrap_or_else(|| String::from("?")),
        carries: link.carries.clone(),
        label: elision.label(r.link, link, style),
        points: pts,
        label_at,
        added_by: link.added_by.clone(),
        findings: Vec::new(),
        title: crate::link_title(link),
        count: None,
        links: Vec::new(),
        weight: Some(1),
        bend: line.bend,
        change: None,
    }
}

/// The horizontal places of the items of `layers`, by item: each layer packed from the left, then
/// 40 sweeps down and up, each placing a layer by isotonic regression toward the mean place of
/// its items' neighbours (`up`, `down` and, inside the layer, `side`), its order and gaps kept.
/// An item in no layer keeps its place.
fn place(
    layers: &[Vec<usize>],
    items: &[Item],
    up: &[Vec<usize>],
    down: &[Vec<usize>],
    side: &[Vec<usize>],
    gap: &dyn Fn(usize, usize) -> f64,
) -> Vec<f64> {
    let mut xs: Vec<f64> = items.iter().map(|it| it.x).collect();
    let n_layers = layers.len();
    for layer in layers {
        let mut x = 0.0;
        for (k, &it) in layer.iter().enumerate() {
            if k > 0 {
                x += gap(layer[k - 1], it);
            }
            xs[it] = x + items[it].w / 2.0;
            x += items[it].w;
        }
    }
    for _ in 0..40 {
        let seq: Vec<usize> = (0..n_layers).chain((0..n_layers).rev()).collect();
        for li in seq {
            let layer = &layers[li];
            if layer.is_empty() {
                continue;
            }
            let mut offs = vec![0.0; layer.len()];
            for k in 1..layer.len() {
                let (a, b) = (layer[k - 1], layer[k]);
                offs[k] = offs[k - 1] + (items[a].w + items[b].w) / 2.0 + gap(a, b);
            }
            let target: Vec<f64> = layer
                .iter()
                .zip(&offs)
                .map(|(&it, o)| {
                    let ns: Vec<usize> = up[it]
                        .iter()
                        .chain(down[it].iter())
                        .chain(side[it].iter())
                        .copied()
                        .collect();
                    let want = if ns.is_empty() {
                        xs[it]
                    } else {
                        ns.iter().map(|&n| xs[n]).sum::<f64>() / ns.len() as f64
                    };
                    want - o
                })
                .collect();
            let weight: Vec<f64> = layer
                .iter()
                .map(|&it| match items[it].kind {
                    Kind::Card => 1.0,
                    Kind::Label(_) => 1.5,
                    Kind::Dummy => 2.0,
                })
                .collect();
            let placed = pava(&target, &weight);
            for (k, &it) in layer.iter().enumerate() {
                xs[it] = placed[k] + offs[k];
            }
        }
    }
    xs
}

/// The places `xs` moved so the leftmost item (box, with `cards_only`) has the left margin,
/// rounded to whole pixels; then, under `bound`, each layer wider than it pulled in from the
/// right, its order and gaps kept, as far as its left margin allows.
fn fit(
    layers: &[Vec<usize>],
    items: &[Item],
    xs: &mut [f64],
    cards_only: bool,
    bound: Option<f64>,
    gap: &dyn Fn(usize, usize) -> f64,
) {
    let left = items
        .iter()
        .zip(xs.iter())
        .filter(|(it, _)| !cards_only || it.kind == Kind::Card)
        .map(|(it, x)| x - it.w / 2.0)
        .fold(f64::INFINITY, f64::min);
    let shift = if left.is_finite() { MARGIN - left } else { 0.0 };
    for x in xs.iter_mut() {
        *x = (*x + shift).round();
    }
    let Some(bound) = bound else {
        return;
    };
    for layer in layers {
        pull_in(layer, items, xs, bound - MARGIN, gap);
    }
}

/// The items of `layer`, when one ends past `right`, pulled in from the right, their order and
/// gaps kept, as far as the left margin allows; left edges whole pixels.
fn pull_in(
    layer: &[usize],
    items: &[Item],
    xs: &mut [f64],
    right: f64,
    gap: &dyn Fn(usize, usize) -> f64,
) {
    if !layer.iter().any(|&it| xs[it] + items[it].w / 2.0 > right) {
        return;
    }
    let mut left: Vec<f64> = layer.iter().map(|&it| xs[it] - items[it].w / 2.0).collect();
    let mut cap = right;
    for k in (0..layer.len()).rev() {
        let it = layer[k];
        left[k] = left[k].min((cap - items[it].w).floor());
        if k > 0 {
            cap = left[k] - gap(layer[k - 1], it);
        }
    }
    let mut floor = MARGIN;
    for k in 0..layer.len() {
        let it = layer[k];
        left[k] = left[k].max(floor.ceil());
        if k + 1 < layer.len() {
            floor = left[k] + items[it].w + gap(it, layer[k + 1]);
        }
    }
    for (k, &it) in layer.iter().enumerate() {
        xs[it] = left[k] + items[it].w / 2.0;
    }
}

/// Under `bound`, each row of labels of `layers` that `fit` left past it stacks its pills on
/// lines (D560, D562): its gaps pulled in alone, then each pill in the row's order on the first
/// line where it fits, left of the bound and clear of every gap by [`LABEL_GAP`], from the left
/// margin; a pill that fits no line starts a new one, clear of the gaps if it fits there so,
/// else at the left margin. The line of each item (0 for every other), and the lines of each
/// layer (1 for every other).
fn stack(
    layers: &[Vec<usize>],
    items: &[Item],
    xs: &mut [f64],
    bound: Option<f64>,
    gap: &dyn Fn(usize, usize) -> f64,
) -> (Vec<usize>, Vec<usize>) {
    let mut line = vec![0; items.len()];
    let mut lines = vec![1; layers.len()];
    let Some(bound) = bound else {
        return (line, lines);
    };
    let right = bound - MARGIN;
    for (li, layer) in layers.iter().enumerate().step_by(2) {
        if !layer.iter().any(|&it| xs[it] + items[it].w / 2.0 > right) {
            continue;
        }
        let (pills, gaps): (Vec<usize>, Vec<usize>) = layer
            .iter()
            .partition(|&&it| matches!(items[it].kind, Kind::Label(_)));
        if pills.is_empty() {
            continue;
        }
        pull_in(&gaps, items, xs, right, gap);
        let zones: Vec<(f64, f64)> = gaps
            .iter()
            .map(|&g| {
                let half = items[g].w / 2.0 + LABEL_GAP;
                (xs[g] - half, xs[g] + half)
            })
            .collect();
        // The first left edge from `from` where a pill `w` wide meets no gap.
        let clear = |from: f64, w: f64| {
            let mut left = from;
            for &(lo, hi) in &zones {
                if left < hi && left + w > lo {
                    left = hi.ceil();
                }
            }
            left
        };
        let mut ends: Vec<f64> = Vec::new();
        for &it in &pills {
            let w = items[it].w;
            let (k, left) = match (0..ends.len()).find(|&k| clear(ends[k], w) + w <= right) {
                Some(k) => (k, clear(ends[k], w)),
                None => {
                    ends.push(MARGIN);
                    let left = clear(MARGIN, w);
                    (
                        ends.len() - 1,
                        if left + w <= right { left } else { MARGIN },
                    )
                }
            };
            xs[it] = left + w / 2.0;
            line[it] = k;
            ends[k] = (left + w + LABEL_GAP).ceil();
        }
        lines[li] = ends.len();
    }
    (line, lines)
}

/// The ports of `ends`: on each side of each box, its ends spread in the order of where they
/// go, at most [`PORT_GAP`] apart and 12 px from its corners.
fn spread(ends: &[End], items: &[Item], xs: &[f64], cards: usize) -> BTreeMap<(usize, usize), f64> {
    let mut port: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for (ci, item) in items.iter().enumerate().take(cards) {
        for upper in [true, false] {
            let mut mine: Vec<&End> = ends.iter().filter(|e| e.0 == ci && e.1 == upper).collect();
            mine.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.3.cmp(&b.3)).then(a.4.cmp(&b.4)));
            let m = mine.len();
            let span = if m > 1 {
                (item.w - 24.0).min(PORT_GAP * (m as f64 - 1.0))
            } else {
                0.0
            };
            for (j, e) in mine.iter().enumerate() {
                let x = if m > 1 {
                    xs[ci] - span / 2.0 + span * j as f64 / (m as f64 - 1.0)
                } else {
                    xs[ci]
                };
                port.insert((e.3, e.4), x);
            }
        }
    }
    port
}
