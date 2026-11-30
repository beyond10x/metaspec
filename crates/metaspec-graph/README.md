# metaspec-graph

Pure predicates over a graph in the shape of `metaspec-graph/1`: the parts are the nodes, the
links the edges, a link's `carries` the edge type. The crate reads no file, no clock and no
random source, and every output comes in one fixed order. Its one dependency is `serde`.

## How to take it

The crate is not published on crates.io. Depend on it by the git tag of a metaspec release
(the first with this crate is 0.3.0):

```toml
[dependencies]
metaspec-graph = { git = "https://github.com/beyond10x/metaspec", tag = "0.3.0" }
```

A whole `metaspec-graph/1` document reads in as a `Graph`, with any serde format; fields the
predicates do not read are ignored. A graph can also be built in code, with `Graph::new`,
`Part::new`, `Link::new` (all three fields set) and `Link::partial` (each field an `Option`):

```rust
use metaspec_graph::{EdgeTypes, Graph, Link, Part, cycles, path};

let graph = Graph::new(
    ["zz_a", "zz_b", "zz_c"].into_iter().map(Part::new).collect(),
    vec![
        Link::new("zz_a", "zz_b", "zz_calls"),
        Link::new("zz_b", "zz_a", "zz_calls"),
        Link::new("zz_b", "zz_c", "zz_reads"),
    ],
);
assert_eq!(cycles(&graph, &EdgeTypes::All), vec![vec!["zz_a".to_string(), "zz_b".to_string()]]);
assert_eq!(path(&graph, "zz_a", "zz_c", &EdgeTypes::only(["zz_calls"])), None);
```

`Graph`, `Part` and `Link` are `#[non_exhaustive]` (D592): their fields are public to read, but
a value outside the crate comes from a document or a constructor, never a struct literal. So a
field added after 0.3.0 (a link's id, a part's container) breaks no adopter.

## The predicates

| Function | Answers |
|---|---|
| `cycles(graph, types)` | every strongly connected component of more than one node, and every node with an edge to itself, each once |
| `reachable(graph, from, types)` | the nodes `from` reaches, `from` included |
| `reaching(graph, to, types)` | the nodes that reach `to`, `to` included |
| `path(graph, from, to, types)` | one shortest path whose every edge is of a chosen type, or `None` |
| `project(graph, types)` | the graph with every node and only the edges of the chosen types |
| `layers(graph, layer_of, allowed)` | the edges whose (from layer, to layer) pair is not listed in `allowed`, and the edge ends that have no layer |
| `tree(graph, types, parent)` | the cycles, the nodes with more than one parent and the roots of a containment type; `passes()` when it is a forest |
| `diff(before, after)` | the nodes and edges `after` adds and removes |
| `nodes(graph)`, `edges(graph, types)` | the nodes and edges every predicate reads |

`types` is `EdgeTypes::All` or `EdgeTypes::Only(set)` (`EdgeTypes::only([...])`); an empty set
follows no edge. Every predicate run with a choice equals its run on `project` of that choice
with `All`. `layers` and `diff` read every edge type; for a subset, run them on `project`.
`tree` reads `from` as the parent with `Parent::From`, `to` with `Parent::To`.

## What counts

- A node is a distinct part id.
- An edge is the triple (from, to, carries). Parallel links with one triple are one edge; a link
  with a missing field, or with an end that names no part, is no edge.
- `diff` compares edges as triples, never by a link's `id`, so two links that differ only in
  their repeat number `#<n>` are the same edge.
- In `layers`, an edge within one layer is allowed only when that pair is listed. An edge with an
  end that has no layer is no violation; that end is named in `unmapped`.
- In `tree`, a node's parents are its distinct parent nodes, and every node without a parent is a
  root, an isolated node too.

## The order

The same on every run and for every order of the parts and links:

- ids (nodes, layers, types) by their bytes: `zz_n10` before `zz_n9`, `zz_B` before `zz_a`;
- edges by `from`, then `to`, then `carries`;
- a path in path order; of all shortest paths, `path` gives the least by its sequence of node
  ids, then by its sequence of edge types;
- each cycle sorted inside, the cycles by their first member;
- the nodes with more than one parent by node, each with its parents sorted.

No `HashMap` or `HashSet` is used: `clippy.toml` of the crate disallows both.

## Size

On 1,000 nodes and 20,000 edges each predicate answers well under 5 s in a debug build
(`tests/cases/size.rs`). Cycles are found by an iterative Tarjan, so a long chain does not
overflow a small stack.
