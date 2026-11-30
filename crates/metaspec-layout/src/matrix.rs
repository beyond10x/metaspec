//! The layout `matrix`: for document classes where a drawing of boxes and edges fails (many
//! links into few targets), a table. The targets (the shown parts with at least `in_degree`
//! incoming links shown, and the parts `targets.parts` names) are its columns, the shown parts
//! that link to one of them its rows, and a cell holds the names of the links from its row to
//! its column. The parts and links in none of them are listed, so the view hides nothing.
//!
//! The matrix reads what the view shows after selection and after the roll-up: a collapsed
//! region's or a group's box is a part like any other, its rolled-up links named `<name> ×<n>`,
//! a rolled-up link counts once toward `in_degree`, and a cell that holds one says how many
//! links it stands for (`count`). A matrix has no coordinates: its scene has no rows, boxes,
//! edges, badges or marks, only [`Matrix`].
//!
//! With `cells: count` every cell says how many links it stands for and carries a shade of 1 to
//! 4, `ceil(4 * count / max)`; a collapsed region or group with links inside it is a row and a
//! column, its diagonal cell those links; and the matrix says its `total`, the cell counts plus
//! the listed links (a rolled-up one by its count).

use crate::scene::{Cell, Head, LegendEntry, Listed, Matrix, MatrixMark, Scene, SceneView};
use crate::{
    Boxed, BySubject, Selection, Style, ViewSpec, card, collapsed_box, counted, link_label,
    link_title, numbers,
};
use metaspec_core::graph::Graph;
use metaspec_core::manifest::{Cells, MATRIX_IN_DEGREE, Targets};
use metaspec_core::tool::Finding;
use std::collections::{BTreeMap, BTreeSet};

/// For a link of the folded graph: the number of links it stands for, their ids and its hover
/// text when it is rolled up.
pub(crate) type Rolled<'a> = &'a dyn Fn(&str) -> Option<(usize, Vec<String>, String)>;

/// The matrix of what a view shows. `marked` holds the findings of each shown link (of a
/// rolled-up link: of the links it stands for); `regions` the collapsed regions and groups, whose
/// views are `<base>/<box id>`.
pub(crate) fn layout(
    graph: &Graph,
    view: &ViewSpec,
    style: &Style,
    findings: &[Finding],
    sel: &Selection,
    (marked, rolled): (&BySubject<'_>, Rolled<'_>),
    (regions, base): (&[Boxed<'_>], &str),
) -> Scene {
    let (by_part, _) = numbers(findings);
    let mut shown: BTreeMap<&str, usize> = BTreeMap::new();
    for &i in &sel.parts {
        shown.entry(graph.parts[i].id.as_str()).or_insert(i);
    }
    // The in-degree over the shown links; a rolled-up link counts once.
    let mut degree: BTreeMap<&str, usize> = BTreeMap::new();
    for &li in &sel.links {
        if let Some(to) = graph.links[li].to.as_deref() {
            *degree.entry(to).or_default() += 1;
        }
    }
    let default = Targets {
        in_degree: Some(MATRIX_IN_DEGREE),
        parts: Vec::new(),
    };
    let spec = view.targets.as_ref().unwrap_or(&default);
    let counting = view.cells == Some(Cells::Count);
    // With `cells: count`, by the index of its head: the links inside each collapsed region or
    // group, which make it a row and a column and fill its diagonal cell.
    let inside: BTreeMap<usize, &[usize]> = regions
        .iter()
        .filter(|(r, _, _)| counting && !r.links.is_empty())
        .filter_map(|(r, _, _)| Some((*shown.get(r.id.as_str())?, r.links.as_slice())))
        .collect();
    let targets: Vec<usize> = sel
        .parts
        .iter()
        .copied()
        .filter(|&i| {
            let id = graph.parts[i].id.as_str();
            spec.in_degree
                .is_some_and(|n| degree.get(id).copied().unwrap_or(0) >= n)
                || spec.parts.iter().any(|p| p == id)
                || inside.contains_key(&i)
        })
        .collect();
    let mut cells: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    let mut rest: Vec<usize> = Vec::new();
    for &li in &sel.links {
        let link = &graph.links[li];
        let from = link.from.as_deref().and_then(|n| shown.get(n)).copied();
        let to = link
            .to
            .as_deref()
            .and_then(|n| shown.get(n))
            .copied()
            .filter(|t| targets.contains(t));
        match (from, to) {
            (Some(f), Some(t)) => cells.entry((f, t)).or_default().push(li),
            _ => rest.push(li),
        }
    }
    for (&i, links) in &inside {
        cells.entry((i, i)).or_default().extend_from_slice(links);
    }
    let callers: Vec<usize> = sel
        .parts
        .iter()
        .copied()
        .filter(|i| cells.keys().any(|(f, _)| f == i))
        .collect();
    let targets = by_block(graph, &targets);
    let callers = by_block(graph, &callers);
    let heads: BTreeSet<usize> = targets.iter().chain(&callers).copied().collect();

    let head = |i: usize| -> Head {
        let part = &graph.parts[i];
        let s = style.block(part.block.as_deref());
        let mut title = card(part, style, &[]).title;
        let collapsed = regions
            .iter()
            .find(|(r, _, _)| r.id == part.id)
            .map(|(r, lines, ns)| collapsed_box(graph, r, lines, ns, base, &mut title));
        Head {
            id: part.id.clone(),
            block: part.block.clone(),
            block_label: part
                .block
                .as_deref()
                .map_or_else(|| String::from("no block"), |b| style.word(b)),
            colour: s.colour,
            icon: s.icon,
            group: s.group,
            findings: by_part.get(part.id.as_str()).cloned().unwrap_or_default(),
            title,
            collapsed,
        }
    };
    let found = |id: &str| marked.get(id).cloned().unwrap_or_default();

    let mut out_cells = Vec::new();
    for &c in &callers {
        for &t in &targets {
            let Some(links) = cells.get(&(c, t)) else {
                continue;
            };
            let (mut names, mut ids, mut ns) = (Vec::new(), Vec::new(), Vec::new());
            let (mut count, mut any_rolled) = (0, false);
            for &li in links {
                let link = &graph.links[li];
                match rolled(&link.id) {
                    Some((n, members, _)) => {
                        names.push(counted(link_label(link, style), Some(&n)));
                        ids.extend(members);
                        count += n;
                        any_rolled = true;
                    }
                    None => {
                        names.push(link_label(link, style));
                        ids.push(link.id.clone());
                        count += 1;
                    }
                }
                ns.extend(found(&link.id));
            }
            names.sort();
            names.dedup();
            ns.sort_unstable();
            ns.dedup();
            out_cells.push(Cell {
                caller: graph.parts[c].id.clone(),
                target: graph.parts[t].id.clone(),
                names,
                links: ids,
                findings: ns,
                count: (counting || any_rolled).then_some(count),
                shade: None,
            });
        }
    }
    let links: Vec<Listed> = rest
        .iter()
        .map(|&li| {
            let link = &graph.links[li];
            let r = rolled(&link.id);
            let end = |e: &Option<String>| e.clone().unwrap_or_else(|| String::from("?"));
            let (from, to) = (end(&link.from), end(&link.to));
            // A name no part has is drawn nowhere else: the links naming it carry its findings.
            let mut ns = found(&link.id);
            for name in [&from, &to] {
                if sel.ghosts.contains(name) {
                    ns.extend(by_part.get(name.as_str()).into_iter().flatten());
                }
            }
            ns.sort_unstable();
            ns.dedup();
            Listed {
                id: link.id.clone(),
                carries: link.carries.clone(),
                label: counted(link_label(link, style), r.as_ref().map(|x| &x.0)),
                findings: ns,
                from,
                to,
                title: r.as_ref().map_or_else(|| link_title(link), |x| x.2.clone()),
                count: r.as_ref().map(|x| x.0),
                links: r.map(|x| x.1).unwrap_or_default(),
            }
        })
        .collect();
    let mut total = None;
    if counting {
        let max = out_cells.iter().filter_map(|c| c.count).max().unwrap_or(1);
        for c in &mut out_cells {
            c.shade = c.count.map(|n| (4 * n).div_ceil(max));
        }
        let in_cells: usize = out_cells.iter().filter_map(|c| c.count).sum();
        let listed: usize = links.iter().map(|l| l.count.unwrap_or(1)).sum();
        total = Some(in_cells + listed);
    }
    let matrix = Matrix {
        targets: targets.iter().map(|&i| head(i)).collect(),
        callers: callers.iter().map(|&i| head(i)).collect(),
        cells: out_cells,
        parts: sel
            .parts
            .iter()
            .copied()
            .filter(|i| !heads.contains(i))
            .map(head)
            .collect(),
        links,
        marks: Vec::new(),
        total,
    };
    let numbers: BTreeSet<usize> = all_heads(&matrix)
        .flat_map(|h| h.findings.iter())
        .chain(matrix.cells.iter().flat_map(|c| c.findings.iter()))
        .chain(matrix.links.iter().flat_map(|l| l.findings.iter()))
        .copied()
        .collect();
    let marks = numbers
        .into_iter()
        .filter_map(|n| {
            let f = findings.get(n.checked_sub(1)?)?;
            Some(MatrixMark {
                finding: n,
                rule: f.rule.clone(),
                gate: f.gate,
                subject: f.subject.clone(),
                outcome: f.outcome,
            })
        })
        .collect();
    let legend = legend(all_heads(&matrix));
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
        width: 0.0,
        height: 0.0,
        rows: Vec::new(),
        boxes: Vec::new(),
        edges: Vec::new(),
        badges: Vec::new(),
        marks: Vec::new(),
        legend,
        matrix: Some(Matrix { marks, ..matrix }),
    }
}

/// The targets, the callers and the parts listed, in that order.
fn all_heads(m: &Matrix) -> impl Iterator<Item = &Head> {
    m.targets.iter().chain(&m.callers).chain(&m.parts)
}

/// `list` with the parts of one block next to each other: the blocks in the order of their first
/// part, the parts of a block in the order of `list`.
fn by_block(graph: &Graph, list: &[usize]) -> Vec<usize> {
    let mut blocks: Vec<Option<&str>> = Vec::new();
    for &i in list {
        let b = graph.parts[i].block.as_deref();
        if !blocks.contains(&b) {
            blocks.push(b);
        }
    }
    blocks
        .iter()
        .flat_map(|&b| {
            list.iter()
                .copied()
                .filter(move |&i| graph.parts[i].block.as_deref() == b)
        })
        .collect()
}

/// What each colour of the matrix stands for, in the order the heads first show it.
fn legend<'a>(heads: impl Iterator<Item = &'a Head>) -> Vec<LegendEntry> {
    let mut out: Vec<LegendEntry> = Vec::new();
    for h in heads {
        match out.iter_mut().find(|e| e.label == h.group) {
            Some(entry) => {
                if !entry.blocks.contains(&h.block_label) {
                    entry.blocks.push(h.block_label.clone());
                }
            }
            None => out.push(LegendEntry {
                label: h.group.clone(),
                colour: h.colour.clone(),
                icon: h.icon.clone(),
                blocks: vec![h.block_label.clone()],
            }),
        }
    }
    out
}
