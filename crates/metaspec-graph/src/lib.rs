//! metaspec-graph: pure predicates over a graph in the shape of `metaspec-graph/1`.
//!
//! The parts of a [`Graph`] are its nodes and its links the edges, the link's `carries` the edge
//! type. A whole `metaspec-graph/1` document reads in as a [`Graph`] (fields the predicates do
//! not read are ignored). No predicate reads a file, the clock or a random source.
//!
//! - [`cycles`]: the strongly connected components that hold a cycle (P1).
//! - [`reachable`], [`reaching`], [`path`]: reachability from a node, to a node, and one
//!   shortest path as its witness (P2, P3).
//! - [`layers`]: the edges that break a layer matrix (P4).
//! - [`project`]: every node and only the edges of chosen types (P5); [`path`] on chosen types.
//! - [`tree`]: whether the edges of a containment type form a forest (P6).
//! - [`diff`]: the nodes and edges one graph adds to another and removes from it (P7).
//! - [`nodes`], [`edges`]: the nodes and edges every predicate reads.
//!
//! What counts:
//!
//! - A node is a distinct part id. An edge is a triple (from, to, carries): parallel links with
//!   the same triple are one edge, and a link with a missing field or an end that names no part
//!   is no edge.
//! - [`EdgeTypes`] chooses the edge types a predicate follows: `All`, or `Only` a set, where an
//!   empty set follows no edge. A predicate run with a choice equals its run on
//!   [`project`] of that choice with `All`.
//!
//! The order of every output, the same on every run and for every order of the input:
//!
//! - ids (nodes, layers, types) by their bytes, so `n10` comes before `n9`;
//! - edges by `from`, then `to`, then `carries`;
//! - a path in path order; of all shortest paths, [`path`] gives the least by its sequence of
//!   node ids, then by its sequence of edge types;
//! - cycles each sorted inside, then by their first member.

mod diff;
mod layers;
mod model;
mod order;
mod reach;
mod scc;
mod tree;

pub use diff::{Diff, diff};
pub use layers::{LayerReport, layers};
pub use model::{Edge, EdgeTypes, Graph, Link, Part};
pub use order::{edges, nodes};
pub use reach::{path, project, reachable, reaching};
pub use scc::cycles;
pub use tree::{Parent, Parents, TreeReport, tree};
