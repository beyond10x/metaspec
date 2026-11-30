---
format: aep.planning-md/3
id: story:graph-predicates
kind: story
status: implemented
title: A pure crate of graph predicates over metaspec-graph/1
relations:
- decomposes: epic:graph-library
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: Cargo.lock
- confidence: cited
  path: Cargo.toml
- confidence: inferred
  path: crates/metaspec-graph
- confidence: cited
  path: design/metaspec.md
revision: 12
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:31:33Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:31:33Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:41Z", actor: "human:operator", revision: 12, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A pure crate of graph predicates over metaspec-graph/1

## Context

Filed 2026-11-30 for an adopter whose documents follow the parts/links shape of
`metaspec-graph/1`; cloudspec, orgspec and agenticspec each keep a private copy of such checks
today. The adopter codes against a trait of its own until this crate is released.

## Need

A Rust crate in this workspace with no IO, no clock and no randomness, over a `metaspec-graph/1`
graph (parts as nodes, links as edges, `carries` as the edge type), with output in a deterministic
order:

- P1 cycles: strongly connected components over a chosen subset of edge types; each cycle once,
  its members sorted; a self-loop is a cycle of one.
- P2 reachability from a node over an edge-type subset, with one shortest path as witness.
- P3 reverse reachability.
- P4 layer matrix: a node-to-layer map and the allowed (from, to) layer pairs give the violating
  edges.
- P5 projection: a path counts only if every edge is in the chosen subset.
- P6 tree check for a containment edge type: acyclic, one parent per node.
- P7 graph diff: added and removed nodes and edges between two graphs.

## Scope

Derived 2026-11-30 by the story scoper; cited lines name a file, the rest is inferred.

- New crate `metaspec-graph` at `crates/metaspec-graph` (name after the format
  `metaspec-graph/1`, `crates/metaspec-core/src/graph.rs:18`): `src/lib.rs`, `model.rs`,
  `order.rs`, `scc.rs` (P1), `reach.rs` (P2, P3, P5), `layers.rs` (P4), `tree.rs` (P6),
  `diff.rs` (P7), `clippy.toml`, `README.md`, `tests/main.rs` with `tests/cases/` (one test
  binary).
- Workspace: `Cargo.toml` `members` and `[workspace.dependencies]`, one `Cargo.lock` entry. The
  crate's manifest takes the workspace fields like `crates/metaspec-layout/Cargo.toml:1-14`.
- Input: its own `Graph { parts: [Part { id }], links: [Link { from, to, carries }] }`, the
  required fields of `schema/metaspec-graph-1.schema.json`, `Deserialize` only and no
  `deny_unknown_fields`, so a whole `metaspec-graph/1` document reads in directly.
- Dependencies: `serde` (derive) only, already in `Cargo.lock`; dev: `serde_json`. No
  `metaspec-core` (it pulls a schema validator and five more libraries), no `proptest`, `rand` or
  `petgraph`.
- Shared: `Edge { from, to, carries }`, `EdgeTypes` (`All` or a sorted set), one ordering in
  `order.rs` (nodes by id bytes, edges by (from, to, carries), paths in path order). No
  `HashMap` or `HashSet`: `clippy.toml` disallows both.
- P1 iterative Tarjan (no recursion on the Windows target's stack); P2 and P3 breadth-first with
  sorted adjacency; P6 reuses P1; P7 compares edges as triples, not link ids, whose `#<n>` is
  positional (`graph.rs:104-105`).
- Tests: generated graphs from an inlined seeded generator (at most 16 nodes, 40 edges, 1 to 3
  edge types, self-loops, parallel edges, dangling ends) against naive oracles; every committed
  `fixtures/expected/<pack>/graphs/*.json`; seven size tests on 1,000 nodes and 20,000 edges
  (random, a chain, one component), each under 5 s, the graph build untimed.
- Documents: `CHANGELOG.md` Unreleased (release 0.3.0), `design/metaspec.md` crate tree and a
  short section, `crates/metaspec-graph/README.md` for the adopter.
- Not touched: `crates/metaspec-core/src`, `crates/metaspec-layout`, `crates/metaspec-docs`,
  `crates/metaspec`, `schema/`, `web/`, `fixtures/`, `scripts/`, `.github/`.
- Collides with: units that edit the workspace manifests or lock, `CHANGELOG.md` and
  `design/metaspec.md` (mechanical). No source file is shared with story:rows-wrap-width-labels
  or story:spec-quality-metadata.

## Decisions

Taken on their defaults on 2026-11-30; numbered D580 to D591 in `design/metaspec.md`.

- D1: the crate is `metaspec-graph`.
- D2: it does not depend on `metaspec-core`; it owns the three-field shape and depends on `serde`.
- D3: nodes are the distinct part ids; an edge is the triple (from, to, carries), parallel
  identical links collapse to one; a link with a missing field or an end that names no part is
  no edge.
- D4: `EdgeTypes` is `All` or `Only(set)`; an empty set means no edges.
- D5: P5 is `project` (all nodes, the chosen edges) and `path(from, to, types)`; P1 to P3 and P6
  take the same `EdgeTypes`, and each equals its run on `project`.
- D6: P2's witness is the shortest path least by node ids, then by carries.
- D7: P4 allows only the listed layer pairs (same layer included only when listed); an edge with
  an unmapped end is no violation and its node is named in `unmapped`.
- D8: P6 reads `from` as parent and `to` as child, with a switch for the other way; a forest
  passes; the report names cycles, nodes with more than one parent (sorted) and roots.
- D9: sorted collections only, enforced by clippy.
- D10: the property tests use an inlined seeded generator, no new dependency.
- D11: the crate stays `publish = false`; an adopter takes it by git tag. Publishing it waits
  for the owner.
- D12: the workspace version stays; the release step moves it to 0.3.0.

## Acceptance

1. `cargo tree -p metaspec-graph -e normal` shows `serde` as its one dependency (`serde_json` is a dev-dependency); `cargo tree -p
   metaspec-graph` shows no `metaspec-core`, `jsonschema`, `serde_yaml_ng`, `glob`, `sha2`,
   `libc` or `windows-sys`.
2. `task check:rust` passes, Windows clippy included; a `HashMap` or `HashSet` in the crate fails
   it.
3. `cargo nextest run -p metaspec-graph` runs one test binary.
4. Every committed `fixtures/expected/<pack>/graphs/*.json` reads in; each predicate passes on
   each, and a mismatch names the pack and the file.
5. P1: a self-loop, a 2-cycle and a 3-cycle give three cycles, sorted inside and by first member;
   removing a closing edge's type removes its cycle.
6. P2, P3: on generated graphs, reachability equals the oracle's closure, the witness has the
   shortest length, uses only chosen types and is least by node ids; `a` reaches `b` exactly when
   `b` is reached from `a`.
7. P4: the returned edges are exactly those whose layer pair is not allowed; unmapped ends are
   named, not returned.
8. P5: `project` keeps all nodes and only chosen edges; `path` is found exactly when the oracle
   finds one on chosen edges.
9. P6: a tree passes; a node with two parents is named with both; a cycle on the chosen type is
   reported and one on another type is not.
10. P7: `diff(a, a)` is empty; generated pairs equal the oracle's set differences; two links that
    differ only in their `#<n>` give no diff.
11. Every predicate gives equal values on two runs and on a shuffled copy of the same graph.
12. On 1,000 nodes and 20,000 edges each predicate answers in under 5 s in its own test, on a
    random shape, a chain (P2's witness has 999 edges) and one component.
13. `task test` stays within 120 s and no test of the crate runs over 60 s; a test over 5 s is
    named with its time.
14. `scripts/check-vocabulary.sh` and `scripts/check-public.sh` pass.
15. `CHANGELOG.md`, `design/metaspec.md` and `crates/metaspec-graph/README.md` say what the crate
    is, how to take it and its order rules.
16. The change touches nothing under `crates/metaspec-core/src`, `crates/metaspec-layout`,
    `crates/metaspec-docs`, `crates/metaspec`, `schema/`, `web/` or `fixtures/`.

## Decisions in delivery (2026-11-30)

- Acceptance row 1 reads the normal dependencies: `serde_json` is a dev-dependency and in `Cargo.lock`.
- The fixture case is one test over every committed graph; each mismatch names its pack and file.
- D592: `Graph`, `Part` and `Link` are `#[non_exhaustive]` with constructors; a field added later is no breaking change.
- The adversary's cases in `adversary.rs` stay; the 128 KiB stack case catches a recursive Tarjan.
