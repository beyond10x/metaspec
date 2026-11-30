//! The input graph, the edges read from it and the choice of edge types.

use serde::Deserialize;
use std::collections::BTreeSet;

/// A graph in the shape of `metaspec-graph/1`: its parts are the nodes, its links the edges.
///
/// Only the fields the predicates read are kept. Every other field of a `metaspec-graph/1`
/// document (`format`, `groups`, a part's `block`, a link's `id`, ...) is ignored when read, so
/// a whole document reads in with `serde_json::from_str::<Graph>`.
///
/// `Graph`, [`Part`] and [`Link`] are `#[non_exhaustive]` (D592): their fields are public to
/// read, and a value is made by reading a document or with [`Graph::new`], [`Part::new`],
/// [`Link::new`] and [`Link::partial`], so a field added later breaks no caller.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Graph {
    pub parts: Vec<Part>,
    pub links: Vec<Link>,
}

/// One part: a node, named by its id. Two parts with the same id are one node.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Part {
    pub id: String,
}

/// One link. It is an edge only when all three fields are set and both ends name a part.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Link {
    pub from: Option<String>,
    pub to: Option<String>,
    /// The edge type.
    pub carries: Option<String>,
}

impl Graph {
    /// A graph of these parts and links.
    pub fn new(parts: Vec<Part>, links: Vec<Link>) -> Self {
        Graph { parts, links }
    }
}

impl Part {
    /// A part with this id.
    pub fn new(id: impl Into<String>) -> Self {
        Part { id: id.into() }
    }
}

impl Link {
    /// A link with all three fields set.
    pub fn new(from: impl Into<String>, to: impl Into<String>, carries: impl Into<String>) -> Self {
        Link {
            from: Some(from.into()),
            to: Some(to.into()),
            carries: Some(carries.into()),
        }
    }

    /// A link whose fields may be missing, each as a document gives it.
    pub fn partial(from: Option<&str>, to: Option<&str>, carries: Option<&str>) -> Self {
        Link {
            from: from.map(str::to_string),
            to: to.map(str::to_string),
            carries: carries.map(str::to_string),
        }
    }
}

/// An edge: the triple (from, to, carries). Parallel links with the same triple are one edge.
///
/// Edges are ordered by `from`, then `to`, then `carries`, each compared by its bytes (the
/// derived order of the fields as declared).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub carries: String,
}

/// The edge types a predicate follows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum EdgeTypes {
    /// Every edge type.
    #[default]
    All,
    /// Only these; an empty set follows no edge.
    Only(BTreeSet<String>),
}

impl EdgeTypes {
    /// `Only` the given types.
    pub fn only<I, S>(types: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        EdgeTypes::Only(types.into_iter().map(Into::into).collect())
    }

    /// Whether an edge of type `carries` is followed.
    pub fn contains(&self, carries: &str) -> bool {
        match self {
            EdgeTypes::All => true,
            EdgeTypes::Only(set) => set.contains(carries),
        }
    }
}
