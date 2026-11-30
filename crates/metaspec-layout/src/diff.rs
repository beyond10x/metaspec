//! The scenes of two variants of a document, marked with what differs (D490 to D499). Each
//! document is laid out as without a diff; [`mark`] then sets `change` on the boxes, edges and
//! badges of what differs, as [`crate::scene::Scene::link_focus`] sets `focus` after layout, so
//! no box moves and a scene without a diff keeps its bytes (D495).
//!
//! The base scene shows what was removed, changed or is inside; the other scene what was added,
//! changed or is inside (D491). A box of a nested drawing is marked by its path through the
//! parts that nest it. A collapsed region's box is `inside` when a part in the region, or a link
//! between its parts, differs; a group's box takes the change all its members share, else
//! `inside`; an edge or a badge that stands for several links the same (D496). A matrix carries
//! no marks (D497).

use crate::nests::{MAX_DEPTH, Nests};
use crate::scene::{Badge, Edge, Scene, SceneBox};
use metaspec_core::diff::{self, Change, Entry, Kind, Variant};
use metaspec_core::graph::Graph;
use std::collections::{BTreeMap, BTreeSet};

/// Which of the two documents a scene draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Base,
    Other,
}

impl Side {
    /// Whether a scene of this side marks `change`: the base no addition, the other no removal.
    pub fn shows(self, change: Change) -> bool {
        !matches!(
            (self, change),
            (Side::Base, Change::Added) | (Side::Other, Change::Removed)
        )
    }
}

/// What differs between `base` and `other` ([`diff::compare`]), the documents their parts nest
/// read from `nests`, to the depth the drawing goes ([`MAX_DEPTH`]).
pub fn compare<'a>(base: Variant<'a>, other: Variant<'a>, nests: &'a Nests) -> Vec<Entry> {
    let resolve = |d: &str| nests.documents.get(d).map(|n| &n.graph);
    diff::compare(base, other, &resolve, MAX_DEPTH)
}

/// Sets `change` on each box, edge and badge of `scene` (a scene of `graph`, on `side`) that
/// draws an entry of `entries`, in nested drawings too. Every other `change` is cleared.
pub fn mark(scene: &mut Scene, graph: &Graph, entries: &[Entry], side: Side, nests: &Nests) {
    if scene.matrix.is_some() {
        return;
    }
    let shown: Vec<&Entry> = entries.iter().filter(|e| side.shows(e.change)).collect();
    let level = Level {
        graph: Some(graph),
        prefix: Vec::new(),
        shown: &shown,
        nests,
    };
    level.mark(&mut scene.boxes, &mut scene.edges, &mut scene.badges);
}

/// Drops every `change` of `scene`, in nested drawings too.
pub fn unmark(scene: &mut Scene) {
    fn boxes(bs: &mut [SceneBox], es: &mut [Edge], hs: &mut [Badge]) {
        for b in bs.iter_mut() {
            b.change = None;
            if let Some(n) = &mut b.nested {
                boxes(&mut n.boxes, &mut n.edges, &mut n.badges);
            }
        }
        for e in es.iter_mut() {
            e.change = None;
        }
        for h in hs.iter_mut() {
            h.change = None;
        }
    }
    boxes(&mut scene.boxes, &mut scene.edges, &mut scene.badges);
}

/// One drawing of the nesting: the graph it draws (none when its digest names no document) and
/// the ids of the parts that nest it.
struct Level<'a> {
    graph: Option<&'a Graph>,
    prefix: Vec<String>,
    shown: &'a [&'a Entry],
    nests: &'a Nests,
}

impl Level<'_> {
    /// The entries of `kind` at this level, by the id of their part or link.
    fn here(&self, kind: Kind) -> BTreeMap<&str, Change> {
        self.shown
            .iter()
            .filter(|e| {
                e.kind == kind
                    && e.path.len() == self.prefix.len() + 1
                    && e.path.starts_with(&self.prefix)
            })
            .filter_map(|e| Some((e.path.last()?.as_str(), e.change)))
            .collect()
    }

    fn mark(&self, boxes: &mut [SceneBox], edges: &mut [Edge], badges: &mut [Badge]) {
        let parts = self.here(Kind::Part);
        let links = self.here(Kind::Link);
        for b in boxes.iter_mut() {
            b.change = if b.ghost {
                None
            } else {
                self.box_change(b, &parts, &links)
            };
            if let Some(n) = &mut b.nested {
                let mut prefix = self.prefix.clone();
                prefix.push(b.id.clone());
                let inner = Level {
                    graph: self.nests.documents.get(&n.digest).map(|x| &x.graph),
                    prefix,
                    shown: self.shown,
                    nests: self.nests,
                };
                inner.mark(&mut n.boxes, &mut n.edges, &mut n.badges);
            }
        }
        for e in edges.iter_mut() {
            e.change = stands_for(&e.id, &e.links, &links);
        }
        for h in badges.iter_mut() {
            h.change = stands_for(&h.id, &h.links, &links);
        }
    }

    fn box_change(
        &self,
        b: &SceneBox,
        parts: &BTreeMap<&str, Change>,
        links: &BTreeMap<&str, Change>,
    ) -> Option<Change> {
        let members: &[String] = match &b.collapsed {
            Some(c) if !c.members.is_empty() => &c.members,
            _ => &b.members,
        };
        if !members.is_empty() {
            // A group: the change its members share, else inside.
            return shared(members.iter().map(|m| parts.get(m.as_str()).copied()));
        }
        if let Some(c) = parts.get(b.id.as_str()) {
            return Some(*c);
        }
        // A collapsed region: inside when a part in it, or a link between its parts, differs.
        b.collapsed.as_ref()?;
        let graph = self.graph?;
        let within = region(graph, &b.id);
        let part = within
            .iter()
            .any(|id| *id != b.id && parts.contains_key(id.as_str()));
        let link = graph.links.iter().any(|l| {
            links.contains_key(l.id.as_str())
                && [&l.from, &l.to]
                    .iter()
                    .all(|end| end.as_ref().is_some_and(|e| within.contains(e)))
        });
        (part || link).then_some(Change::Inside)
    }
}

/// The change of an edge or a badge: its link's, or for one that stands for several links the
/// change they all share, else inside.
fn stands_for(id: &str, rolled: &[String], links: &BTreeMap<&str, Change>) -> Option<Change> {
    if rolled.is_empty() {
        return links.get(id).copied();
    }
    shared(rolled.iter().map(|l| links.get(l.as_str()).copied()))
}

/// None when no item has a change; the one change when every item has it; else inside.
fn shared(items: impl Iterator<Item = Option<Change>>) -> Option<Change> {
    let all: Vec<Option<Change>> = items.collect();
    let changes: BTreeSet<Change> = all.iter().flatten().copied().collect();
    match changes.len() {
        0 => None,
        1 if all.iter().all(Option::is_some) => changes.into_iter().next(),
        _ => Some(Change::Inside),
    }
}

/// The ids of the region `id` and of every part inside it through `in`, at any depth.
fn region(graph: &Graph, id: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([id.to_string()]);
    for p in &graph.parts {
        let mut at = p.inside.as_deref();
        for _ in 0..graph.parts.len() {
            match at {
                Some(a) if a == id => {
                    out.insert(p.id.clone());
                    break;
                }
                Some(a) => at = graph.part(a).and_then(|q| q.inside.as_deref()),
                None => break,
            }
        }
    }
    out
}
