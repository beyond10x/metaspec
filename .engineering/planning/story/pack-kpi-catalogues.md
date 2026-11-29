---
format: aep.planning-md/3
id: story:pack-kpi-catalogues
kind: story
status: implemented
title: A pack manifest names more than one KPI catalogue, and counts that are no KPI
summary: 'Backlog from adversary pass 1 of search-simulate-adapter: one kpis.path leaves the second catalogue''s KPIs undirected and lets count ids enter scores.'
relations:
- decomposes: epic:shared-search
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/src/search/score.rs
- confidence: cited
  path: crates/metaspec-core/src/search/simulate.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases
- confidence: cited
  path: crates/metaspec-docs/src/blocks.rs
- confidence: cited
  path: crates/metaspec-docs/src/catalogue.rs
- confidence: cited
  path: crates/metaspec/tests/kpi_catalogues_adversary
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/agenticspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/kpi-quality-catalogue-shape.sh
- confidence: cited
  path: scripts/acceptance.d/search-orgspec.sh
- confidence: cited
  path: scripts/acceptance.d/search-score.sh
- confidence: cited
  path: scripts/acceptance.d/search-simulate.sh
- confidence: cited
  path: scripts/acceptance.sh
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T07:39:07Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-29T07:39:07Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-29T09:12:07Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A pack manifest names more than one KPI catalogue, and counts that are no KPI

## Context

Found by adversary pass 1 of story:search-simulate-adapter (finding on `packs/agenticspec.yaml`
line 13, INFEASIBLE in that story). `metaspec-pack/1` allows one `kpis.path`, so the two directed
KPIs of agenticspec's second catalogue (`fields/coding/kpis.yaml`: `false_completions_shipped`,
`merge_conflicts`) get direction `none`, and the 14 count ids the simulation answers enter a
simulated score as KPIs. The three-pack acceptance row `simulate:unlisted` reports 16 ids the
catalogue does not list.

Shape decided (D152 = A): `kpis` takes a list of catalogue paths, and the manifest gains
`counts: [ids]`. Additive, inside metaspec only.

## Scope

- `schema/metaspec-pack-1.schema.json` and `manifest::Kpis` (`crates/metaspec-core/src/manifest.rs`):
  `kpis.path` is one path or a non-empty list of unique paths, read with `one_or_more` like
  `blocks.field` (D153). One path still serialises as the same string, and an empty `counts` is not
  written, so `quality::registry::source_digest` and the recorded quality reports do not change.
- A new top-level `counts`: a list of unique ids the tools answer that are no KPI. Its schema
  description says it is not `tool.verbs.check.counts`. `counts` is inherited with `kpis` under
  `extends` when the extending manifest declares neither (D154).
- `pack.rs`: the catalogue loader appends the rows of every path to `pack.kpis`; `kpi_duplicate`
  runs over all of them; `Counts.kpis` is their sum; every path must stay inside the pack. A count
  id that is also a catalogue row gives a pack-check warning `count_is_kpi` (D155).
- `search/score.rs` (`of_check`) and `search/simulate.rs` (`join`): an id listed in `counts` enters
  no score, from either source, and its per-part values are dropped with it (D160). A KPI of any
  named catalogue takes the direction of its row.
- `crates/metaspec-docs` (`catalogue.rs`, `blocks.rs`): the catalogue page's `source` is the first
  path (D157); its table lists the rows of all of them.
- `packs/agenticspec.yaml`: names `kpis/catalogue.yaml` and `fields/coding/kpis.yaml`, and lists
  the 14 count ids of agenticspec's `kpis/counts.yaml`: tasks_arrived, tasks_started, firings,
  firings_started, jobs, posts, steps, reviews, reviews_rejected, questions_forwarded,
  tokens_input, tokens_output, tokens_cache_read, tokens_cache_write.
- Acceptance scripts (`scripts/acceptance.sh` `kpis_ok`, `scripts/acceptance.d/search-simulate.sh`,
  `search-score.sh`, `search-orgspec.sh`, `kpi-quality-catalogue-shape.sh`) read every path of
  `kpis` and the `counts` list. `simulate:unlisted` counts ids in neither a catalogue nor `counts`;
  `simulate:numbers` leaves the count ids out; a new row `simulate:counts` checks that the score
  holds no count id and that the manifest's `counts` equals the pack's `kpis/counts.yaml` (D156);
  a direction row checks `false_completions_shipped` and `merge_conflicts` read `lower`.
- orgspec is left as it is; `design/metaspec.md` stops naming this draft in its orgspec gap (D158).
- Tests use a scratch copy of a fixture pack with the second catalogue written there; the
  recorded `fixtures/packs/*/kpis/catalogue.yaml` files stay unchanged (D159). The harbor stub's
  `tide_turn_count` serves as the count id.
- `design/metaspec.md` (the `kpis` paragraphs and the agenticspec paragraph), `CHANGELOG.md`.

## Constraints

No test over 60 s, the test step within 120 s, a slot job within 10 minutes. Tests read recorded
fixtures and stubs: no tool run, no network. No Python. No word of a pack in the code.

## Acceptance

`cargo nextest run --locked -p metaspec-core -E 'test(pack_kpi_catalogues)'` passes, and its tests show:
(1) a fixture pack manifest whose `kpis.path` lists two catalogue files and whose `counts` lists
`tide_turn_count` loads with `pack.kpis` holding the rows of both, and the schema and `parse`
accept it, while a single `kpis.path` string still loads and serialises as the same string;
(2) `score --simulate` on the harbor stub with `tide_turn_count` in `counts` gives a score whose
KPIs hold no count id and no per-part value for it, every other simulated id stays, and a KPI of
the second catalogue has the direction of its row, not `none`;
(3) `packs/agenticspec.yaml` validates against the schema, names two catalogue paths, and its
`counts` holds the 14 ids above, none repeated.
