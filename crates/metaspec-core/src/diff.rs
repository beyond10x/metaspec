//! Two variants of a document (D490 to D499): what differs between two graphs, part by part and
//! link by link, and inside the documents their parts nest. `metaspec diff` writes it as
//! `metaspec-diff/1` with the marked scenes of both documents (`metaspec_layout::diff`).
//!
//! A part is matched by its id, a link by its id as it is (D493 b: a renamed link is removed and
//! added), repeats of one link text by equal fields first (D543). A part's fields count by their value: a marked place is its value, its `vary` range is
//! not compared (D493 c). A part that nests a document on both sides is compared by the graphs of
//! the two documents, not by their digests (D492): equal graphs are no change, and an inner
//! change makes the nesting part `inside`. A digest no document has, a chain of nesting that
//! closes, and a part past the depth are compared by the text of the digest.

use crate::graph::{Graph, Link, Part};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

/// The format name of a diff.
pub const FORMAT: &str = "metaspec-diff/1";

/// The schema of a diff.
pub const SCHEMA: &str = include_str!("../../../schema/metaspec-diff-1.schema.json");

/// How a part or a link differs between the two documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    /// Only the other document has it.
    Added,
    /// Only the base document has it.
    Removed,
    /// Both have it, and a field of it differs.
    Changed,
    /// Both have it unchanged, and the document it nests differs.
    Inside,
}

impl Change {
    /// The word of the change, as written.
    pub fn as_str(self) -> &'static str {
        match self {
            Change::Added => "added",
            Change::Removed => "removed",
            Change::Changed => "changed",
            Change::Inside => "inside",
        }
    }
}

/// What an entry is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Part,
    Link,
}

/// One part or link that differs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub kind: Kind,
    /// The ids of the parts that nest it, outermost first, then its own id.
    pub path: Vec<String>,
    pub change: Change,
    /// For a change: the names of the fields that differ, sorted; `block` for the block word
    /// and `border` for a part on the border of one document only. Empty for the others.
    pub fields: Vec<String>,
}

/// The number of entries of each change.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
    pub inside: usize,
}

impl Summary {
    pub fn of(entries: &[Entry]) -> Summary {
        let mut s = Summary::default();
        for e in entries {
            match e.change {
                Change::Added => s.added += 1,
                Change::Removed => s.removed += 1,
                Change::Changed => s.changed += 1,
                Change::Inside => s.inside += 1,
            }
        }
        s
    }
}

/// One of the two documents: its graph and the digest of its bytes, where the chain of nesting
/// starts.
#[derive(Debug, Clone, Copy)]
pub struct Variant<'a> {
    pub graph: &'a Graph,
    pub digest: Option<&'a str>,
}

/// What differs between `base` and `other`, in this order (D494): the parts of the base in its
/// order, each removed or changed or inside, a nesting part's inner entries right after it; then
/// the parts only the other has, in its order; then the links the same way. `documents` gives
/// the graph of the document a digest names; nesting is followed at most `max_depth` levels
/// deep, as the drawing is.
pub fn compare<'a>(
    base: Variant<'a>,
    other: Variant<'a>,
    documents: &dyn Fn(&str) -> Option<&'a Graph>,
    max_depth: usize,
) -> Vec<Entry> {
    let mut out = Vec::new();
    let walk = Walk {
        documents,
        max_depth,
    };
    walk.graphs(
        base.graph,
        other.graph,
        &[],
        &base.digest.into_iter().collect::<Vec<_>>(),
        &other.digest.into_iter().collect::<Vec<_>>(),
        &mut out,
    );
    out
}

struct Walk<'a, 'f> {
    documents: &'f dyn Fn(&str) -> Option<&'a Graph>,
    max_depth: usize,
}

impl<'a> Walk<'a, '_> {
    fn graphs(
        &self,
        base: &Graph,
        other: &Graph,
        prefix: &[String],
        base_chain: &[&str],
        other_chain: &[&str],
        out: &mut Vec<Entry>,
    ) {
        let at = |id: &str| {
            let mut path = prefix.to_vec();
            path.push(id.to_string());
            path
        };
        for a in &base.parts {
            let Some(b) = other.part(&a.id) else {
                out.push(entry(Kind::Part, at(&a.id), Change::Removed, Vec::new()));
                continue;
            };
            let mut inner = Vec::new();
            let mut by_graphs = false;
            if let (Some(da), Some(db)) = (a.nests.as_deref(), b.nests.as_deref())
                && da != db
                && prefix.len() < self.max_depth
                && !base_chain.contains(&da)
                && !other_chain.contains(&db)
                && let (Some(ga), Some(gb)) = ((self.documents)(da), (self.documents)(db))
            {
                by_graphs = true;
                let (mut bc, mut oc) = (base_chain.to_vec(), other_chain.to_vec());
                bc.push(da);
                oc.push(db);
                self.graphs(ga, gb, &at(&a.id), &bc, &oc, &mut inner);
            }
            // The nesting field by its name (D544): the field both classes name, no other field
            // that happens to hold the same text.
            let nesting = base
                .nests_field
                .as_deref()
                .filter(|f| by_graphs && other.nests_field.as_deref() == Some(*f));
            let fields = part_fields(a, b, nesting);
            if !fields.is_empty() {
                out.push(entry(Kind::Part, at(&a.id), Change::Changed, fields));
            } else if !inner.is_empty() {
                out.push(entry(Kind::Part, at(&a.id), Change::Inside, Vec::new()));
            }
            out.append(&mut inner);
        }
        let ids: HashSet<&str> = base.parts.iter().map(|p| p.id.as_str()).collect();
        for b in other.parts.iter().filter(|b| !ids.contains(b.id.as_str())) {
            out.push(entry(Kind::Part, at(&b.id), Change::Added, Vec::new()));
        }
        let pairs = pair_links(&base.links, &other.links);
        let mut paired = vec![false; other.links.len()];
        for (a, pair) in base.links.iter().zip(&pairs) {
            match pair {
                None => out.push(entry(Kind::Link, at(&a.id), Change::Removed, Vec::new())),
                Some(j) => {
                    paired[*j] = true;
                    let fields = link_fields(a, &other.links[*j]);
                    if !fields.is_empty() {
                        out.push(entry(Kind::Link, at(&a.id), Change::Changed, fields));
                    }
                }
            }
        }
        for (b, _) in other.links.iter().zip(&paired).filter(|(_, p)| !**p) {
            out.push(entry(Kind::Link, at(&b.id), Change::Added, Vec::new()));
        }
    }
}

/// The text a link's id is made of, without the `#<n>` of a repeat: `<from>-><to>:<carries>`,
/// `?` for a missing end or name (as `graph::read` writes it).
fn link_text(l: &Link) -> String {
    let shown = |v: &Option<String>| v.as_deref().unwrap_or("?").to_string();
    format!("{}->{}:{}", shown(&l.from), shown(&l.to), shown(&l.carries))
}

/// For each link of `base`, the index of the link of `other` it is paired with; none when it is
/// removed (D493 b, D543). A link pairs by its id; repeats of one text pair by equal fields
/// first (the one of the same id, else the first equal one left in `other`'s order), then the
/// rest by their order among the repeats, the same id. A pair has one id unless its fields are
/// equal, so a changed pair is marked on the same edge id in both scenes.
fn pair_links(base: &[Link], other: &[Link]) -> Vec<Option<usize>> {
    let mut by_id: HashMap<&str, usize> = HashMap::new();
    let mut by_text: HashMap<String, Vec<usize>> = HashMap::new();
    for (j, l) in other.iter().enumerate() {
        by_id.entry(l.id.as_str()).or_insert(j);
        by_text.entry(link_text(l)).or_default().push(j);
    }
    let same = |a: &Link, j: usize| link_fields(a, &other[j]).is_empty();
    let mut taken = vec![false; other.len()];
    let mut out: Vec<Option<usize>> = vec![None; base.len()];
    for (i, a) in base.iter().enumerate() {
        if let Some(&j) = by_id.get(a.id.as_str())
            && same(a, j)
        {
            taken[j] = true;
            out[i] = Some(j);
        }
    }
    for (i, a) in base.iter().enumerate() {
        if out[i].is_some() {
            continue;
        }
        let found = by_text
            .get(&link_text(a))
            .and_then(|js| js.iter().copied().find(|&j| !taken[j] && same(a, j)));
        if let Some(j) = found {
            taken[j] = true;
            out[i] = Some(j);
        }
    }
    for (i, a) in base.iter().enumerate() {
        if out[i].is_none()
            && let Some(&j) = by_id.get(a.id.as_str())
            && !taken[j]
        {
            taken[j] = true;
            out[i] = Some(j);
        }
    }
    out
}

fn entry(kind: Kind, path: Vec<String>, change: Change, fields: Vec<String>) -> Entry {
    Entry {
        kind,
        path,
        change,
        fields,
    }
}

/// The names of the fields of two parts that differ. `nesting`: the field that holds the digests
/// of the two documents the parts nest when those are compared by their graphs, not counted
/// (D544); every other field counts, whatever text it holds.
fn part_fields(a: &Part, b: &Part, nesting: Option<&str>) -> Vec<String> {
    let mut out: BTreeSet<String> = differing(&a.fields, &b.fields)
        .into_iter()
        .filter(|k| Some(k.as_str()) != nesting)
        .collect();
    if a.block != b.block {
        out.insert(String::from("block"));
    }
    if a.on_border != b.on_border {
        out.insert(String::from("border"));
    }
    out.into_iter().collect()
}

/// The names of the fields of two links that differ, `added_by` among them.
fn link_fields(a: &Link, b: &Link) -> Vec<String> {
    let mut out = differing(&a.fields, &b.fields);
    if a.added_by != b.added_by {
        out.insert(String::from("added_by"));
    }
    out.into_iter().collect()
}

fn differing(
    a: &serde_json::Map<String, Value>,
    b: &serde_json::Map<String, Value>,
) -> BTreeSet<String> {
    a.keys()
        .chain(b.keys())
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect()
}
