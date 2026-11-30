//! The layout `nested`: a part is drawn inside the part that contains it (`in` or `per`).
//! A part that has both is drawn inside its `in` container, and its box says `per <part>`.
//!
//! The parts of one container, and the parts that no shown part contains, flow left to right
//! in the order of the document and wrap at a fixed width. An edge is a straight segment between
//! the borders of its two boxes; an edge between a part and a part that contains it runs from
//! the inner box up to the head of the outer one. A container with a shown link to a part
//! directly inside it keeps a gap under its head (D315): the parts start below it, the link's
//! stub spans it, and its label sits beside the stub inside the gap, a row lower when the row is
//! taken. These labels are placed before every other label, and no other label goes into a gap
//! (D331); a label wider than its container takes no row and is placed as any other (D332). A
//! label that would overlap an earlier one moves down until it is free.
//!
//! The hubs of a view that no shown part contains start a row of their own after the other
//! parts; a box grows by the rows of the badges of its links to a hub.

use crate::scene::{self, Edge, Rect, Scene, SceneBox, SceneView};
use crate::{Card, Elision, Selection, Style, card, ghost_card, grow, label_width, scene_box};
use metaspec_core::graph::Graph;
use std::collections::BTreeMap;

const MARGIN: f64 = 16.0;
const GAP: f64 = 24.0;
const TOP_GAP: f64 = 48.0;
const INNER_MAX: f64 = 560.0;
const TOP_MAX: f64 = 1100.0;
const LABEL_H: f64 = 18.0;
/// One row of labels in the gap a container keeps under its head for its links to the parts
/// directly inside it (D315): a label and a margin.
const LINK_GAP: f64 = LABEL_H + 10.0;
/// The room between a stub and the label beside it.
const BESIDE: f64 = 6.0;
/// How far a stub that is not at the middle of its member's top edge stands from its end.
const INSET: f64 = 12.0;

struct Node {
    part: Option<usize>,
    id: String,
    card: Card,
    children: Vec<usize>,
    /// The gap under the head, rows of [`LINK_GAP`]; 0 without a link to a direct member.
    gap: f64,
    w: f64,
    h: f64,
    x: f64,
    y: f64,
}

/// Rows of a flow: items of `widths` left to right, wrapped before `max`.
fn flow(widths: &[f64], gap: f64, max: f64) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut used = 0.0;
    for (i, &w) in widths.iter().enumerate() {
        match rows.last_mut() {
            Some(row) if used + gap + w <= max => {
                row.push(i);
                used += gap + w;
            }
            _ => {
                rows.push(vec![i]);
                used = w;
            }
        }
    }
    rows
}

/// The node of a name: a shown part, else a name no part has.
fn node_named(nodes: &[Node], name: &str) -> Option<usize> {
    nodes
        .iter()
        .position(|n| n.part.is_some() && n.id == name)
        .or_else(|| nodes.iter().position(|n| n.part.is_none() && n.id == name))
}

/// The left of each part of container `k`, from the left of the container, as `place` puts it.
fn offsets(nodes: &[Node], k: usize) -> Vec<(usize, f64)> {
    let children = &nodes[k].children;
    let widths: Vec<f64> = children.iter().map(|&c| nodes[c].w).collect();
    let mut out = Vec::new();
    for row in flow(&widths, GAP, INNER_MAX) {
        let mut cx = crate::PAD;
        for i in row {
            out.push((children[i], cx));
            cx += widths[i] + GAP;
        }
    }
    out
}

/// Where the stub of a link to a member and its label of width `w` go in the gap of a container
/// `cw` wide, all from the left of the container: the stub's x, the left of the label and its
/// row. The stub stands on the member's top edge `top` (left and right): at its middle, else
/// [`INSET`] from either end. The label goes right of the stub, else left of it, else pushed
/// back inside the container (2 px from its border, less when the label is nearly as wide), in
/// the first of `rows` rows where it covers no label of `taken` (left, right, row). Best first:
/// a place that crosses no stub, its own and `others` included, and whose stub crosses no label
/// of `taken`; else one that crosses another stub; else one across its own stub. None for a
/// label wider than the container (D332).
fn spot(
    w: f64,
    top: (f64, f64),
    cw: f64,
    rows: usize,
    others: &[f64],
    taken: &[(f64, f64, usize)],
) -> Option<(f64, f64, usize)> {
    if w > cw {
        return None;
    }
    let margin = ((cw - w) / 2.0).min(2.0);
    let (lo, hi) = (margin, cw - margin - w);
    let (l, r) = top;
    let inset = INSET.min((r - l) / 2.0);
    let stubs = [(l + r) / 2.0, l + inset, r - inset];
    let across = |s: f64, x: f64, w: f64| s > x && s < x + w;
    let free = |x: f64, row: usize| {
        taken
            .iter()
            .all(|&(a, b, at)| at != row || x + w <= a || b <= x)
    };
    (0..3).find_map(|level| {
        stubs.iter().find_map(|&sx| {
            if level == 0 && taken.iter().any(|&(a, b, _)| across(sx, a, b - a)) {
                return None;
            }
            let (right, left) = (sx + BESIDE, sx - BESIDE - w);
            let xs = [right, left, right.clamp(lo, hi), left.clamp(lo, hi)];
            (0..rows).find_map(|row| {
                xs.iter()
                    .copied()
                    .filter(|&x| x >= lo && x <= hi)
                    .filter(|&x| level == 2 || !across(sx, x, w))
                    .filter(|&x| level >= 1 || !others.iter().any(|&s| across(s, x, w)))
                    .find(|&x| free(x, row))
                    .map(|x| (sx, x, row))
            })
        })
    })
}

pub fn layout(
    graph: &Graph,
    style: &Style,
    sel: &Selection,
    marked: &BTreeMap<&str, Vec<usize>>,
    elision: &Elision,
) -> Scene {
    let parts = &graph.parts;
    let index = |name: &str| sel.parts.iter().position(|&i| parts[i].id == name);

    // Nodes: the shown parts, then the names no part has.
    let mut nodes: Vec<Node> = Vec::new();
    for &i in &sel.parts {
        nodes.push(Node {
            part: Some(i),
            id: parts[i].id.clone(),
            card: {
                let mut c = card(&parts[i], style, &elision.lines(&parts[i].id));
                grow(&mut c, &elision.widths(&parts[i].id));
                elision.reserve(&mut c, &parts[i].id);
                c
            },
            children: Vec::new(),
            gap: 0.0,
            w: 0.0,
            h: 0.0,
            x: 0.0,
            y: 0.0,
        });
    }
    for name in &sel.ghosts {
        nodes.push(Node {
            part: None,
            id: name.clone(),
            card: {
                let mut c = ghost_card(name);
                grow(&mut c, &elision.widths(name));
                c
            },
            children: Vec::new(),
            gap: 0.0,
            w: 0.0,
            h: 0.0,
            x: 0.0,
            y: 0.0,
        });
    }

    // The container of each shown part: the part it sits `in`, else the part it exists `per`;
    // a cycle of containment is cut where it closes.
    let mut parent: Vec<Option<usize>> = (0..nodes.len())
        .map(|k| {
            let p = &parts[nodes[k].part?];
            let shown = |holder: Option<&str>| index(holder?).filter(|&h| h != k);
            shown(p.inside.as_deref()).or_else(|| shown(p.per.as_deref()))
        })
        .collect();
    for k in 0..nodes.len() {
        let mut cur = parent[k];
        let mut steps = 0;
        while let Some(c) = cur {
            if c == k || steps > nodes.len() {
                parent[k] = None;
                break;
            }
            cur = parent[c];
            steps += 1;
        }
    }
    // A part that sits in one part and exists per another says which of the two its box is
    // not drawn inside.
    for k in 0..nodes.len() {
        let Some(i) = nodes[k].part else { continue };
        let p = &parts[i];
        let (Some(inside), Some(per)) = (&p.inside, &p.per) else {
            continue;
        };
        let drawn_in = parent[k].map(|h| nodes[h].id.as_str());
        let mut noted = Vec::new();
        if drawn_in != Some(inside.as_str()) {
            noted.push(format!("in {inside}"));
        }
        if drawn_in != Some(per.as_str()) {
            noted.push(format!("per {per}"));
        }
        noted.extend(elision.lines(&p.id));
        nodes[k].card = card(p, style, &noted);
        grow(&mut nodes[k].card, &elision.widths(&p.id));
        elision.reserve(&mut nodes[k].card, &p.id);
    }
    for (k, holder) in parent.iter().enumerate() {
        if let Some(p) = *holder {
            nodes[p].children.push(k);
        }
    }
    let roots: Vec<usize> = (0..nodes.len()).filter(|&k| parent[k].is_none()).collect();

    // Sizes, inner boxes first.
    fn size(nodes: &mut Vec<Node>, k: usize) {
        let children = nodes[k].children.clone();
        if children.is_empty() {
            nodes[k].w = nodes[k].card.w;
            nodes[k].h = nodes[k].card.h;
            return;
        }
        for &c in &children {
            size(nodes, c);
        }
        let widths: Vec<f64> = children.iter().map(|&c| nodes[c].w).collect();
        let rows = flow(&widths, GAP, INNER_MAX);
        let mut inner_w: f64 = 0.0;
        let mut inner_h = 0.0;
        for (r, row) in rows.iter().enumerate() {
            let w: f64 =
                row.iter().map(|&i| widths[i]).sum::<f64>() + GAP * (row.len() as f64 - 1.0);
            inner_w = inner_w.max(w);
            inner_h += row
                .iter()
                .map(|&i| nodes[children[i]].h)
                .fold(0.0, f64::max);
            if r > 0 {
                inner_h += GAP;
            }
        }
        nodes[k].w = nodes[k].card.w.max(inner_w + 2.0 * crate::PAD).ceil();
        nodes[k].h = nodes[k].card.h + nodes[k].gap + inner_h + crate::PAD;
    }
    fn place(nodes: &mut Vec<Node>, k: usize, x: f64, y: f64) {
        nodes[k].x = x;
        nodes[k].y = y;
        let children = nodes[k].children.clone();
        if children.is_empty() {
            return;
        }
        let widths: Vec<f64> = children.iter().map(|&c| nodes[c].w).collect();
        let mut cy = y + nodes[k].card.h + nodes[k].gap;
        for row in flow(&widths, GAP, INNER_MAX) {
            let mut cx = x + crate::PAD;
            let mut tallest: f64 = 0.0;
            for &i in &row {
                let c = children[i];
                place(nodes, c, cx, cy);
                cx += nodes[c].w + GAP;
                tallest = tallest.max(nodes[c].h);
            }
            cy += tallest + GAP;
        }
    }
    for &r in &roots {
        size(&mut nodes, r);
    }
    // A container with a shown link to a part directly inside it keeps a gap under its head
    // (D315): the link's stub spans it and its label sits beside the stub inside it, one row of
    // labels more for a label that finds no room in the rows before. The gap changes no width,
    // so the parts are sized again only for their heights.
    let empty = Vec::new();
    let mut members: BTreeMap<usize, Vec<(usize, usize, f64)>> = BTreeMap::new();
    for &li in &sel.links {
        let link = &graph.links[li];
        let (Some(a), Some(b)) = (
            node_named(&nodes, link.from.as_deref().unwrap_or("?")),
            node_named(&nodes, link.to.as_deref().unwrap_or("?")),
        ) else {
            continue;
        };
        let (outer, inner) = if parent[b] == Some(a) {
            (a, b)
        } else if parent[a] == Some(b) {
            (b, a)
        } else {
            continue;
        };
        let label = elision.label(li, link, style);
        let w = label_width(&label, marked.get(link.id.as_str()).unwrap_or(&empty));
        members.entry(outer).or_default().push((li, inner, w));
    }
    // The stub and label of each link to a member, by link: its container, the stub's x, the
    // label's left (both from the left of the container) and its row of the gap.
    let mut plans: BTreeMap<usize, (usize, f64, f64, usize)> = BTreeMap::new();
    for (&k, links) in &members {
        let at: BTreeMap<usize, f64> = offsets(&nodes, k).into_iter().collect();
        let mut stubs: Vec<f64> = links
            .iter()
            .map(|&(_, c, _)| at[&c] + nodes[c].w / 2.0)
            .collect();
        // A label wider than the container takes no row (D332): it is placed as any other.
        let mut taken: Vec<(f64, f64, usize)> = Vec::new();
        let mut rows = 0;
        for (j, &(li, c, w)) in links.iter().enumerate() {
            let others: Vec<f64> = (0..stubs.len())
                .filter(|&o| o != j)
                .map(|o| stubs[o])
                .collect();
            let top = (at[&c], at[&c] + nodes[c].w);
            if let Some((sx, x, row)) = spot(w, top, nodes[k].w, links.len(), &others, &taken) {
                stubs[j] = sx;
                taken.push((x, x + w, row));
                rows = rows.max(row + 1);
                plans.insert(li, (k, sx, x, row));
            }
        }
        nodes[k].gap = LINK_GAP * rows as f64;
    }
    if !members.is_empty() {
        for &r in &roots {
            size(&mut nodes, r);
        }
    }
    // The hubs no shown part contains start a row of their own after the other parts.
    let is_hub = |k: usize| nodes[k].part.is_some_and(|i| elision.hubs.contains(&i));
    let (hubs, others): (Vec<usize>, Vec<usize>) = roots.iter().partition(|&&r| is_hub(r));
    let mut y = MARGIN;
    for group in [others, hubs] {
        let widths: Vec<f64> = group.iter().map(|&r| nodes[r].w).collect();
        for row in flow(&widths, TOP_GAP, TOP_MAX) {
            let mut x = MARGIN;
            let mut tallest: f64 = 0.0;
            for &i in &row {
                let r = group[i];
                place(&mut nodes, r, x, y);
                x += nodes[r].w + TOP_GAP;
                tallest = tallest.max(nodes[r].h);
            }
            y += tallest + TOP_GAP;
        }
    }

    // Boxes, a container before its parts.
    let mut boxes: Vec<SceneBox> = Vec::new();
    fn emit(
        nodes: &[Node],
        k: usize,
        graph: &Graph,
        style: &Style,
        parent: Option<&str>,
        out: &mut Vec<SceneBox>,
    ) {
        let n = &nodes[k];
        let part = n.part.map(|i| &graph.parts[i]);
        let mut b = scene_box(part, &n.id, &n.card, style, (n.x, n.y, n.w, n.h));
        b.parent = parent.map(String::from);
        b.container = !n.children.is_empty();
        out.push(b);
        for &c in &n.children {
            emit(nodes, c, graph, style, Some(&n.id), out);
        }
    }
    for &r in &roots {
        emit(&nodes, r, graph, style, None, &mut boxes);
    }

    // Edges.
    let node_of = |name: &str| node_named(&nodes, name);
    let ancestor = |a: usize, b: usize| -> bool {
        let mut cur = parent[b];
        while let Some(c) = cur {
            if c == a {
                return true;
            }
            cur = parent[c];
        }
        false
    };
    let clip = |k: usize, from: (f64, f64), to: (f64, f64)| -> (f64, f64) {
        let n = &nodes[k];
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let tx = if dx.abs() > 1e-9 {
            (n.w / 2.0) / dx.abs()
        } else {
            f64::INFINITY
        };
        let ty = if dy.abs() > 1e-9 {
            (n.h / 2.0) / dy.abs()
        } else {
            f64::INFINITY
        };
        let t = tx.min(ty).min(1.0);
        (from.0 + t * dx, from.1 + t * dy)
    };
    let centre = |k: usize| (nodes[k].x + nodes[k].w / 2.0, nodes[k].y + nodes[k].h / 2.0);
    let mut labels: Vec<Rect> = Vec::new();
    // The text of every box: a whole box without parts, the head of a container.
    let obstacles: Vec<Rect> = nodes
        .iter()
        .map(|n| Rect {
            x: n.x,
            y: n.y,
            w: n.w,
            h: if n.children.is_empty() { n.h } else { n.card.h },
        })
        .collect();
    // The gaps under the heads: no place for a label of a link that is not one to a member.
    let gaps: Vec<Rect> = nodes
        .iter()
        .filter(|n| n.gap > 0.0)
        .map(|n| Rect {
            x: n.x,
            y: n.y + n.card.h,
            w: n.w,
            h: n.gap,
        })
        .collect();
    let mut drawn: Vec<Option<Edge>> = sel.links.iter().map(|_| None).collect();
    let mut right = nodes.iter().map(|n| n.x + n.w).fold(2.0 * MARGIN, f64::max);
    let mut bottom = nodes.iter().map(|n| n.y + n.h).fold(2.0 * MARGIN, f64::max);
    // The labels of the links to a member first, so no other label takes their room (D331);
    // then the others, in the order of the links. The edges keep the order of the links.
    let mut member_labels = 0;
    for members_first in [true, false] {
        if !members_first {
            member_labels = labels.len();
        }
        for (slot, &li) in sel.links.iter().enumerate() {
            let link = &graph.links[li];
            let (Some(a), Some(b)) = (
                node_of(link.from.as_deref().unwrap_or("?")),
                node_of(link.to.as_deref().unwrap_or("?")),
            ) else {
                continue;
            };
            let member = if a != b && parent[b] == Some(a) {
                Some((b, a))
            } else if a != b && parent[a] == Some(b) {
                Some((a, b))
            } else {
                None
            };
            if member.is_some() != members_first {
                continue;
            }
            let label = elision.label(li, link, style);
            let empty = Vec::new();
            let w = label_width(&label, marked.get(link.id.as_str()).unwrap_or(&empty));
            let pts: Vec<(f64, f64)> = if a == b {
                let n = &nodes[a];
                let (x, y) = (n.x + n.w, n.y + n.h / 3.0);
                let d = n.h / 3.0;
                vec![(x, y), (x + 22.0, y), (x + 22.0, y + d), (x, y + d)]
            } else if ancestor(a, b) || ancestor(b, a) {
                let (inner, outer) = if ancestor(a, b) { (b, a) } else { (a, b) };
                let cx = match plans.get(&li) {
                    Some(&(k, sx, _, _)) => nodes[k].x + sx,
                    None => nodes[inner].x + nodes[inner].w / 2.0,
                };
                // The stub starts in the container's head, or below the room of its nested
                // drawing, which ends the head: no edge enters the room (D469 e).
                let inset = if elision.rooms.contains_key(&nodes[outer].id) {
                    0.0
                } else {
                    6.0
                };
                let pair = vec![
                    (cx, nodes[inner].y),
                    (cx, nodes[outer].y + nodes[outer].card.h - inset),
                ];
                if inner == a {
                    pair
                } else {
                    pair.into_iter().rev().collect()
                }
            } else {
                let (ca, cb) = (centre(a), centre(b));
                vec![clip(a, ca, cb), clip(b, cb, ca)]
            };
            // Where the label may go, best first: along the segment, then beside it. The first
            // place that covers no box text and no earlier label is taken.
            let candidates: Vec<(f64, f64)> = if a == b {
                vec![(pts[1].0 + w / 2.0 + 4.0, (pts[1].1 + pts[2].1) / 2.0)]
            } else {
                let (p, q) = (pts[0], pts[pts.len() - 1]);
                let mut out = Vec::new();
                for t in [0.5, 0.35, 0.65, 0.2, 0.8] {
                    let (x, y) = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
                    out.push((x, y));
                }
                for t in [0.5, 0.35, 0.65] {
                    let (x, y) = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
                    out.push((x, y - LABEL_H - 2.0));
                    out.push((x, y + LABEL_H + 2.0));
                }
                let mx = (p.0 + q.0) / 2.0;
                let above = nodes[a].y.min(nodes[b].y) - LABEL_H / 2.0 - 3.0;
                let below =
                    (nodes[a].y + nodes[a].h).max(nodes[b].y + nodes[b].h) + LABEL_H / 2.0 + 3.0;
                out.push((mx, above));
                out.push((mx, below));
                out
            };
            let place = |(x, y): (f64, f64)| Rect {
                x: (x - w / 2.0).max(2.0),
                y: (y - LABEL_H / 2.0).max(2.0),
                w,
                h: LABEL_H,
            };
            let meets = |r: &Rect, o: &Rect| {
                r.x < o.x + o.w && o.x < r.x + r.w && r.y < o.y + o.h && o.y < r.y + r.h
            };
            let kept: &[Rect] = if member.is_some() { &[] } else { &gaps };
            let free = |r: &Rect| {
                !obstacles
                    .iter()
                    .chain(labels.iter())
                    .chain(kept)
                    .any(|o| meets(r, o))
            };
            // A link between a container and a part directly inside it: beside its stub in the
            // container's gap, where the gap was planned; no other label is in a gap (D331).
            let beside = plans.get(&li).map(|&(k, _, x, row)| {
                let o = &nodes[k];
                Rect {
                    x: o.x + x,
                    y: o.y + o.card.h + row as f64 * LINK_GAP + (LINK_GAP - LABEL_H) / 2.0,
                    w,
                    h: LABEL_H,
                }
            });
            // A label of a link that is not one to a member and that loses its place to a gap
            // takes the first free place that crosses no box border, if one exists (D370): of the
            // places above, then below the innermost box that holds both ends, else below the
            // outermost box around either end.
            let crosses = |r: &Rect| {
                nodes.iter().any(|n| {
                    let b = Rect {
                        x: n.x,
                        y: n.y,
                        w: n.w,
                        h: n.h,
                    };
                    let inside = r.x >= b.x
                        && r.x + r.w <= b.x + b.w
                        && r.y >= b.y
                        && r.y + r.h <= b.y + b.h;
                    meets(r, &b) && !inside
                })
            };
            // Its place is lost to a gap when the first place that only box text and the other
            // labels of such links leave free is in a gap or under a label of a link to a member.
            let open = |r: &Rect| {
                !obstacles
                    .iter()
                    .chain(labels[member_labels..].iter())
                    .any(|o| meets(r, o))
            };
            let lost = member.is_none()
                && candidates
                    .iter()
                    .map(|&c| place(c))
                    .find(|r| open(r))
                    .is_some_and(|r| !free(&r));
            let mut holders = Vec::new();
            if lost {
                let mx = (pts[0].0 + pts[pts.len() - 1].0) / 2.0;
                let below = |c: usize| (mx, nodes[c].y + nodes[c].h + LABEL_H / 2.0 + 3.0);
                let mut cur = parent[a];
                while let Some(c) = cur {
                    if c == b || ancestor(c, b) {
                        holders.push(below(c));
                        break;
                    }
                    cur = parent[c];
                }
                // No box holds both ends: below the outermost box around either end.
                if holders.is_empty() {
                    for end in [a, b] {
                        let mut top = None;
                        let mut cur = parent[end];
                        while let Some(c) = cur {
                            top = Some(c);
                            cur = parent[c];
                        }
                        holders.extend(top.map(below));
                    }
                }
            }
            let mut rect = beside
                .or_else(|| {
                    candidates
                        .iter()
                        .chain(holders.iter())
                        .map(|&c| place(c))
                        .find(|r| lost && free(r) && !crosses(r))
                })
                .or_else(|| candidates.iter().map(|&c| place(c)).find(|r| free(r)))
                .unwrap_or_else(|| place(candidates[0]));
            let mut tries = 0;
            while labels.iter().any(|o| meets(&rect, o)) && tries < 12 {
                rect.y += LABEL_H + 2.0;
                tries += 1;
            }
            labels.push(rect);
            right = right.max(rect.x + rect.w);
            bottom = bottom.max(rect.y + rect.h);
            for p in &pts {
                right = right.max(p.0);
            }
            drawn[slot] = Some(Edge {
                id: link.id.clone(),
                from: link.from.clone().unwrap_or_else(|| String::from("?")),
                to: link.to.clone().unwrap_or_else(|| String::from("?")),
                carries: link.carries.clone(),
                label,
                points: pts
                    .iter()
                    .map(|p| [scene::round(p.0), scene::round(p.1)])
                    .collect(),
                label_at: Rect {
                    x: scene::round(rect.x),
                    y: scene::round(rect.y),
                    w: scene::round(rect.w),
                    h: scene::round(rect.h),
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
    }
    let edges: Vec<Edge> = drawn.into_iter().flatten().collect();

    Scene {
        format: String::new(),
        document: String::new(),
        view: SceneView {
            id: String::new(),
            title: String::new(),
            layout: String::new(),
            implicit: false,
            edges_of: None,
        },
        width: scene::round((right + MARGIN).ceil()),
        height: scene::round((bottom + MARGIN).ceil()),
        rows: Vec::new(),
        boxes,
        edges,
        badges: Vec::new(),
        marks: Vec::new(),
        legend: Vec::new(),
        matrix: None,
    }
}
