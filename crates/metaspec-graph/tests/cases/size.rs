//! Each predicate on 1,000 nodes and 20,000 edges answers in under 5 s, in a test of its own,
//! on three shapes (acceptance row 12): random; a chain `zz_n0000` to `zz_n0999` with edges back
//! only, so P2's witness has 999 edges; and one component, a ring with chords. Building the
//! graph is not timed.

use crate::cases::generate::Rng;
use metaspec_graph::{
    EdgeTypes, Graph, Link, Parent, Part, cycles, diff, edges, layers, path, project, reachable,
    reaching, tree,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

const NODES: usize = 1_000;
const EDGES: usize = 20_000;
const LIMIT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy)]
enum Shape {
    Random,
    Chain,
    Component,
}

const SHAPES: [Shape; 3] = [Shape::Random, Shape::Chain, Shape::Component];

fn id(i: usize) -> String {
    format!("zz_n{i:04}")
}

fn build(shape: Shape) -> Graph {
    let mut rng = Rng::new(7 + shape as u64);
    let mut triples: BTreeSet<(usize, usize, usize)> = BTreeSet::new();
    match shape {
        Shape::Random => {}
        Shape::Chain => triples.extend((0..NODES - 1).map(|i| (i, i + 1, 0))),
        Shape::Component => triples.extend((0..NODES).map(|i| (i, (i + 1) % NODES, 0))),
    }
    while triples.len() < EDGES {
        let (a, b) = (rng.below(NODES), rng.below(NODES));
        let (a, b) = match shape {
            Shape::Chain => (a.max(b), a.min(b)),
            _ => (a, b),
        };
        triples.insert((a, b, rng.below(3)));
    }
    let mut parts: Vec<Part> = (0..NODES).map(|i| Part::new(id(i))).collect();
    let mut links: Vec<Link> = triples
        .into_iter()
        .map(|(a, b, t)| Link::new(id(a), id(b), format!("zz_t{t}")))
        .collect();
    rng.shuffle(&mut parts);
    rng.shuffle(&mut links);
    let g = Graph::new(parts, links);
    assert_eq!(edges(&g, &EdgeTypes::All).len(), EDGES);
    g
}

fn timed<T>(what: &str, shape: Shape, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let value = run();
    let took = start.elapsed();
    println!("{what} {shape:?}: {took:?}");
    assert!(took < LIMIT, "{what} {shape:?} took {took:?}");
    value
}

#[test]
fn p1_cycles_on_20000_edges() {
    for shape in SHAPES {
        let g = build(shape);
        let found = timed("P1 cycles", shape, || cycles(&g, &EdgeTypes::All));
        if let Shape::Component = shape {
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].len(), NODES);
        }
    }
}

#[test]
fn p2_reachable_and_its_witness_on_20000_edges() {
    for shape in SHAPES {
        let g = build(shape);
        let reached = timed("P2 reachable", shape, || {
            reachable(&g, &id(0), &EdgeTypes::All)
        });
        let witness = timed("P2 path", shape, || {
            path(&g, &id(0), &id(NODES - 1), &EdgeTypes::All)
        });
        if let Shape::Chain | Shape::Component = shape {
            assert_eq!(reached.len(), NODES);
        }
        if let Shape::Chain = shape {
            assert_eq!(witness.map(|p| p.len()), Some(NODES - 1));
        }
    }
}

#[test]
fn p3_reaching_on_20000_edges() {
    for shape in SHAPES {
        let g = build(shape);
        let found = timed("P3 reaching", shape, || {
            reaching(&g, &id(NODES - 1), &EdgeTypes::All)
        });
        if let Shape::Chain | Shape::Component = shape {
            assert_eq!(found.len(), NODES);
        }
    }
}

#[test]
fn p4_layers_on_20000_edges() {
    let layer_of: BTreeMap<String, String> = (0..NODES)
        .map(|i| (id(i), format!("zz_l{}", i % 10)))
        .collect();
    let allowed: BTreeSet<(String, String)> = (0..10)
        .flat_map(|a| (a..10).map(move |b| (format!("zz_l{a}"), format!("zz_l{b}"))))
        .collect();
    for shape in SHAPES {
        let g = build(shape);
        let report = timed("P4 layers", shape, || layers(&g, &layer_of, &allowed));
        assert!(report.unmapped.is_empty());
        assert!(!report.violations.is_empty());
    }
}

#[test]
fn p5_project_and_path_on_20000_edges() {
    let chosen = EdgeTypes::only(["zz_t0", "zz_t1"]);
    for shape in SHAPES {
        let g = build(shape);
        let p = timed("P5 project", shape, || project(&g, &chosen));
        assert_eq!(p.parts.len(), NODES);
        timed("P5 path on chosen types", shape, || {
            path(&g, &id(0), &id(NODES - 1), &chosen)
        });
    }
}

#[test]
fn p6_tree_on_20000_edges() {
    for shape in SHAPES {
        let g = build(shape);
        let report = timed("P6 tree", shape, || {
            tree(&g, &EdgeTypes::only(["zz_t0"]), Parent::From)
        });
        assert!(!report.passes());
    }
}

#[test]
fn p7_diff_on_20000_edges() {
    let graphs: Vec<Graph> = SHAPES.iter().map(|&s| build(s)).collect();
    for (i, shape) in SHAPES.into_iter().enumerate() {
        let other = &graphs[(i + 1) % graphs.len()];
        let d = timed("P7 diff", shape, || diff(&graphs[i], other));
        assert!(d.added_nodes.is_empty() && !d.added_edges.is_empty());
    }
}
