---
format: aep.planning-md/3
id: story:reference-ranking
kind: story
status: implemented
title: A search with a reference ranks by distance
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:reference-distance
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/search
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_climb.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_rank_distance.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_rank_distance_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_reference.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_reference_adversary.rs
- confidence: cited
  path: crates/metaspec/src/search.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/search/compare-distance.yaml
- confidence: cited
  path: fixtures/search/stub-compare-distance.sh
- confidence: cited
  path: fixtures/search/stub-simulate-grid.sh
- confidence: cited
  path: schema/metaspec-result-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-compare.sh
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:30:24Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:30:24Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:13Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A search with a reference ranks by distance

## Context

story:reference-distance gives each score a `distance` from a measured reference. Search still
ranks by dominance over KPIs (`search/order.rs` `better`, `front`, `rank`), and a written result
recomputes `rank` on read (`search/result.rs`). cloudspec's third gap asks that a variant be ranked
against the measured reference (2026-11-29).

## Decisions (2026-11-29)

- D282: with `--reference`, `front`, `best`, and the moves of `hill_climb` and `beam` order by
  dominance over `distance` only (lower is better per figure); the KPIs and figures stay in each
  score. The result records `order: distance` and the reference path and digest; reading a result
  back recomputes the same front and best.
- D283: without `--reference`, ordering is as before, byte for byte.

## Scope

`crates/metaspec-core/src/search/order.rs`, `result.rs`, `run.rs`, `climb.rs`, `beam.rs`,
`schema/metaspec-result-1.schema.json`, tests, `scripts/acceptance.d/cloudspec-compare.sh`,
`design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

On cloudspec main 5e3fefd, wants from cloudspec's own `compare --json` per candidate:

- `compare:front`: `search --simulate --reference <snapshot>` over `architectures/journeys.yaml`
  has as front exactly the candidates no other candidate dominates on distance, computed from
  cloudspec's answers.
- `compare:front-without`: without `--reference` the front is as before (`[baseline, v3, v6, v9]`).
- `compare:read-back`: the written result validates against `metaspec-result/1` and recomputes the
  same front and best.
- Unit tests, each under 5 s: `hill_climb` and `beam` move by distance with a stub compare.

## Decisions in delivery (2026-11-29)

- D307: dominance on distance compares the `distance` of each comparable entry, keyed by group,
  subject and id, lower better; a not-comparable entry takes no part; a candidate whose compare or
  score failed is never in the front or best; two candidates compare over the keys both have.
- D308: the result records `order: distance`, the reference path relative to the pack and its
  sha256 digest; a result without `order` reads as dominance over KPIs, as before.
- D309: the stub compare answer of the tests names its key `model` no more: the word is a block
  word of a real pack, and the vocabulary check of the three-pack acceptance found it.
- D310: a hill climb moves only to a point not already on its path, and stops with
  `no_better_neighbour` when every better neighbour is on it, since dominance on distance over
  shared keys is not transitive and the climb could cycle.
- D311: the rows `compare:front` and `compare:read-back` start from a value no want can equal, so
  a failed `search --reference` turns them red.
- D312: the format list of the design says what `front` and `best` hold.
- The implementor's choices: a candidate still passes the KPI gate to be feasible; a ran score
  without `distance` is not feasible under distance order; the digest is read when the search starts;
  `docs build` does not check it against the file.
