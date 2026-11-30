//! Cases of story:graph-predicates (D580 to D591). Each predicate is compared with a naive
//! oracle (`oracle`) on graphs of an inlined seeded generator (`generate`, D589) and on every
//! committed fixture graph (`fixtures`); `size` times each predicate on 1,000 nodes and 20,000
//! edges.

mod adversary;
mod compare;
mod cycles;
mod determinism;
mod diff;
mod fixtures;
mod generate;
mod layers;
mod model;
mod oracle;
mod project;
mod reach;
mod size;
mod tree;
