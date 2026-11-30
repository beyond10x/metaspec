//! The seeded generator of the property cases (D589): at most 16 nodes and 40 links, 1 to 3
//! edge types, with self-loops, parallel links, duplicate part ids, dangling ends and missing
//! fields. Invented words only: nodes `zz_n<i>` (unpadded, so `zz_n10` sorts before `zz_n2`),
//! types `zz_t<i>`, dangling ends `zz_gone<i>`, layers `zz_l<i>`.

use metaspec_graph::{EdgeTypes, Graph, Link, Part};
use std::collections::{BTreeMap, BTreeSet};

/// The number of generated graphs per property case.
pub const SEEDS: u64 = 200;

/// splitmix64.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`; 0 when `n` is 0.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    pub fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

pub fn node_id(i: usize) -> String {
    format!("zz_n{i}")
}

pub fn type_id(i: usize) -> String {
    format!("zz_t{i}")
}

/// A generated graph and the edge types it may use.
pub struct Generated {
    pub graph: Graph,
    pub types: Vec<String>,
}

pub fn graph(rng: &mut Rng) -> Generated {
    let n = rng.below(17);
    let k = 1 + rng.below(3);
    let types: Vec<String> = (0..k).map(type_id).collect();
    let mut parts: Vec<Part> = (0..n).map(|i| Part::new(node_id(i))).collect();
    if n > 0 && rng.one_in(4) {
        parts.push(Part::new(node_id(rng.below(n))));
    }
    rng.shuffle(&mut parts);
    let m = rng.below(41);
    let mut links: Vec<Link> = Vec::with_capacity(m);
    for _ in 0..m {
        if !links.is_empty() && rng.one_in(8) {
            let again = links[rng.below(links.len())].clone();
            links.push(again);
            continue;
        }
        let from = end(rng, n);
        let to = if rng.one_in(8) {
            from.clone()
        } else {
            end(rng, n)
        };
        let carries = if rng.one_in(20) {
            None
        } else {
            Some(types[rng.below(k)].clone())
        };
        links.push(Link::partial(
            from.as_deref(),
            to.as_deref(),
            carries.as_deref(),
        ));
    }
    Generated {
        graph: Graph::new(parts, links),
        types,
    }
}

fn end(rng: &mut Rng, n: usize) -> Option<String> {
    if rng.one_in(20) {
        None
    } else if n == 0 || rng.one_in(10) {
        Some(format!("zz_gone{}", rng.below(3)))
    } else {
        Some(node_id(rng.below(n)))
    }
}

/// The edge-type choices a case runs: all, none, each type alone, and a random subset that may
/// name a type no link carries.
pub fn type_choices(rng: &mut Rng, types: &[String]) -> Vec<EdgeTypes> {
    let mut out = vec![EdgeTypes::All, EdgeTypes::Only(BTreeSet::new())];
    out.extend(types.iter().map(|t| EdgeTypes::only([t.clone()])));
    let mut some: BTreeSet<String> = types.iter().filter(|_| rng.one_in(2)).cloned().collect();
    if rng.one_in(3) {
        some.insert("zz_tnone".to_string());
    }
    out.push(EdgeTypes::Only(some));
    out
}

/// A copy of the graph with its parts and links in another order.
pub fn shuffled(rng: &mut Rng, graph: &Graph) -> Graph {
    let mut copy = graph.clone();
    rng.shuffle(&mut copy.parts);
    rng.shuffle(&mut copy.links);
    copy
}

/// A layer per part id (some left unmapped, some ids that are no part) and a random set of
/// allowed layer pairs.
pub fn layering(
    rng: &mut Rng,
    graph: &Graph,
) -> (BTreeMap<String, String>, BTreeSet<(String, String)>) {
    let layers: Vec<String> = (0..3).map(|i| format!("zz_l{i}")).collect();
    let mut layer_of = BTreeMap::new();
    for part in &graph.parts {
        if !rng.one_in(5) {
            layer_of.insert(part.id.clone(), layers[rng.below(3)].clone());
        }
    }
    layer_of.insert("zz_gone0".to_string(), layers[0].clone());
    let mut allowed = BTreeSet::new();
    for a in &layers {
        for b in &layers {
            if rng.one_in(2) {
                allowed.insert((a.clone(), b.clone()));
            }
        }
    }
    (layer_of, allowed)
}
