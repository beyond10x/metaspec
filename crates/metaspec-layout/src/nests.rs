//! A part that nests a document (D460 to D468): a part field the class's `nests` names holds
//! the digest of another document of the pack, and the part's box holds a drawing of that
//! document. The room is reserved in the outer layout at build time, below the box's text and
//! badges, whether a viewer shows the drawing or not, so showing it moves no other box and no
//! edge (edges end on the box, the room inside it). The drawing is the nested document's first
//! view of layout `nested` or `rows`, laid out as alone and moved into the room.
//!
//! A digest no document of the pack has draws the part as a plain box, and is one finding
//! [`NEST_UNKNOWN`] that does not gate. A document that nests itself, directly or through
//! others, is cut where the chain closes, and the drawing goes at most [`MAX_DEPTH`] levels
//! deep: the part past the cap, or where the chain closes, is a plain box.

use crate::scene::{Nested, Scene};
use crate::{Elision, Selection, Style, ViewSpec, views_of};
use metaspec_core::adapter::NEST_UNKNOWN;
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{DocumentClass, Layout, Shape};
use metaspec_core::pack::Pack;
use metaspec_core::tool::Finding;
use std::collections::BTreeMap;

/// The most levels of nested drawings inside one outer document.
pub const MAX_DEPTH: usize = 3;

/// A document a part may nest: its graph and the view drawn inside the part, none when its class
/// has no view of layout `nested` or `rows` (the part is then a plain box).
#[derive(Debug, Clone)]
pub struct Nestable {
    pub graph: Graph,
    pub view: Option<ViewSpec>,
}

/// The documents of a pack a part may nest, by digest (`sha256:<hex>`).
#[derive(Debug, Clone, Default)]
pub struct Nests {
    pub documents: BTreeMap<String, Nestable>,
}

impl Nests {
    /// Every readable `parts-links/1` document of `pack` by its digest, when a class of the
    /// pack has `nests`; none otherwise, so a pack without `nests` reads nothing more. Of two
    /// documents with the same bytes the first in the order of the classes is taken.
    pub fn of_pack(pack: &Pack) -> Nests {
        let mut documents = BTreeMap::new();
        if !pack.manifest.documents.iter().any(|c| c.nests.is_some()) {
            return Nests { documents };
        }
        let blocks = pack.manifest.blocks();
        for (class, docs) in pack.manifest.documents.iter().zip(&pack.documents) {
            if class.shape != Shape::PartsLinks {
                continue;
            }
            for d in docs {
                let (Some(value), Some(digest)) = (&d.value, &d.digest) else {
                    continue;
                };
                documents.entry(digest.clone()).or_insert_with(|| {
                    let graph = graph::read_with_aliases(
                        class,
                        &d.path,
                        value,
                        &blocks.fields(),
                        &blocks.aliases,
                    );
                    let view = view_of(class, &graph);
                    Nestable { graph, view }
                });
            }
        }
        Nests { documents }
    }

    /// metaspec's own findings about `graph`'s parts: one [`NEST_UNKNOWN`] per part whose
    /// `nests` names a digest no document has, about the part and not gated.
    pub fn findings(&self, graph: &Graph) -> Vec<Finding> {
        graph
            .parts
            .iter()
            .filter_map(|p| {
                let digest = p.nests.as_ref()?;
                (!self.documents.contains_key(digest)).then(|| Finding {
                    rule: String::from(NEST_UNKNOWN),
                    gate: false,
                    subject: format!("part:{}", p.id),
                    message: format!(
                        "{digest}: no document of the pack has this digest, so the part is drawn without the document it nests."
                    ),
                    not_run: false,
                    outcome: None,
                    fields: BTreeMap::new(),
                })
            })
            .collect()
    }
}

/// The view a nested document is drawn in: the first of its views of layout `nested` or `rows`.
pub fn view_of(class: &DocumentClass, graph: &Graph) -> Option<ViewSpec> {
    views_of(class, graph)
        .into_iter()
        .find(|v| matches!(v.layout, Layout::Nested | Layout::Rows))
}

/// Where a graph is drawn in the nesting: the documents, the digests of the documents drawn
/// around it (itself first), and how many levels deep it is.
#[derive(Debug, Clone)]
pub struct Within<'a> {
    nests: &'a Nests,
    chain: Vec<&'a str>,
    depth: usize,
}

impl<'a> Within<'a> {
    /// The drawing of each shown part of `graph` that nests a document it may draw, by the
    /// part's id: the nested document's scene alone and its name.
    pub(crate) fn drawings(
        &self,
        graph: &Graph,
        sel: &Selection,
        style: &Style,
    ) -> BTreeMap<String, (Scene, String)> {
        let mut out = BTreeMap::new();
        if self.depth >= MAX_DEPTH {
            return out;
        }
        for &i in &sel.parts {
            let part = &graph.parts[i];
            let Some(digest) = part.nests.as_deref() else {
                continue;
            };
            if self.chain.contains(&digest) {
                continue;
            }
            let Some((key, inner)) = self.nests.documents.get_key_value(digest) else {
                continue;
            };
            let Some(view) = &inner.view else {
                continue;
            };
            let mut chain = self.chain.clone();
            chain.push(key.as_str());
            let deeper = Within {
                nests: self.nests,
                chain,
                depth: self.depth + 1,
            };
            let scene = crate::layout_in(&inner.graph, view, style, &[], Some(&deeper));
            out.insert(part.id.clone(), (scene, inner.graph.name.clone()));
        }
        out
    }
}

/// Lays out one view of `graph` as [`crate::layout`] does, with the drawing of each document a
/// shown part nests in its box (`nested`). `own` is the digest of `graph`'s document, where the
/// chain of nesting starts; none starts it at the first nested document.
pub fn layout_nesting(
    graph: &Graph,
    view: &ViewSpec,
    style: &Style,
    findings: &[Finding],
    nests: &Nests,
    own: Option<&str>,
) -> Scene {
    let within = Within {
        nests,
        chain: own.into_iter().collect(),
        depth: 0,
    };
    crate::layout_in(graph, view, style, findings, Some(&within))
}

/// Moves each drawing into the room its part's box reserves: at the box's left, below its text
/// and badges. Every shown part with a drawing has a box with its room: `rows` draws a part per
/// another that nests as a box of its own, not as one line inside its host (D469 b).
pub(crate) fn place(
    scene: &mut Scene,
    graph: &Graph,
    mut drawings: BTreeMap<String, (Scene, String)>,
    elision: &Elision,
) {
    for b in scene.boxes.iter_mut() {
        if b.ghost || !elision.rooms.contains_key(&b.id) {
            continue;
        }
        let Some((inner, _)) = drawings.remove(&b.id) else {
            continue;
        };
        let Some(digest) = graph.part(&b.id).and_then(|p| p.nests.clone()) else {
            continue;
        };
        let top = b.y + crate::text_h(b) + crate::badges_h(&elision.widths(&b.id), b.w);
        b.nested = Some(Nested::of(inner, &digest, (b.x, top)));
    }
}
