---
format: aep.planning-md/3
id: story:keyed-figures
kind: story
status: implemented
title: A score carries the figures of a simulation per subject
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/search
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/pack_kpi_catalogues_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_figures.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_figures_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_order.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_order_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_score.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_score_adversary.rs
- confidence: cited
  path: crates/metaspec/src/score.rs
- confidence: cited
  path: crates/metaspec/tests/search_simulate/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/search
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-result-1.schema.json
- confidence: cited
  path: schema/metaspec-score-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-figures.sh
- confidence: cited
  path: spec/domains/packs.yaml
- confidence: cited
  path: web/ui/src/ResultSections.tsx
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/result-figures.test.tsx
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:30:23Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:30:23Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:11Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A score carries the figures of a simulation per subject

## Context

cloudspec main 5e3fefd answers `simulate --json` with `per_route` (route figures
`cloud.route_latency_p50/p95/p99_ms`, `cloud.route_rate_rps`) and `per_session` (held-session
figures `cloud.sessions_held_mean/p95/max`, `cloud.sessions_refused_share`) when a load profile
declares requests or sessions (`fixtures/simulate/routes.yaml`: 12 route figures;
`fixtures/simulate/sessions.yaml`: 4 session figures on `media`). metaspec reads `kpis` and
`per_part` only (`packs/cloudspec.yaml` simulate entry, `adapter.rs` `read_values`,
`search/simulate.rs` `join`), so search and ranking never see a figure of a route or a held part.
cloudspec named this its second gap (2026-11-29). The catalogue's `over:` names a subject kind
(`[route]`, `[part]`), not the answer's key: session figures sit under `per_session`.

## Decisions (2026-11-29)

- D272: a score gains `figures`, a list of `{id, axis, subject, value, direction, gate, source}`;
  `kpis` stays byte for byte (its `value` is whole-document and required).
- D273: the simulate adapter gains `subjects: { <axis>: { at } }`, one pointer per axis; the axis is
  a word of the manifest. `packs/cloudspec.yaml`: `route: { at: /per_route }`, `session: { at:
  /per_session }`. `per_part` is unchanged. `over:` stays unread.
- D274: ranking stays dominance, now over `kpis` and `figures` (same id, axis and subject); a figure
  missing on one side is treated as a missing KPI is today. A figure gates through its catalogue
  row's `gate`. No goal per figure: nothing in cloudspec states one.
- D275: the shipped simulate `--load` stays `architectures/journeys.load.yaml`; rows over routes and
  sessions use a manifest and a pack directory of the run (a copy with `--load` replaced, a marked
  copy of `fixtures/simulate/sessions.yaml`).
- D276: no new fixture pack; unit tests with stub tools (`fixtures/search/stub-simulate-*.sh`, POSIX
  sh); rows `simulate:figures*` in `scripts/acceptance.d/cloudspec-figures.sh`. No pack word in the
  code.

## Scope

`crates/metaspec-core/src/manifest.rs` (`SimulateAdapter`), `adapter.rs` (`Values`, `read_values`),
`search/simulate.rs` (`join`), `search/score.rs` (`Score`, `compare`, `gate_failed`),
`search/order.rs` (`dominates`), `schema/metaspec-pack-1.schema.json`,
`schema/metaspec-score-1.schema.json`, `schema/metaspec-result-1.schema.json`,
`packs/cloudspec.yaml` (tool section), tests, `fixtures/search/`,
`scripts/acceptance.d/cloudspec-figures.sh`, `design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

Wants read at run time from `cloudspec simulate --json` on cloudspec main 5e3fefd:

- `simulate:figures-routes`: `score --simulate` on `fixtures/simulate/routes.yaml` holds `figures`
  equal to `per_route` (12 at 5e3fefd, seed 1).
- `simulate:figures-sessions`: the same on `fixtures/simulate/sessions.yaml` (4 on `media`), with
  directions from the catalogue (refused share lower, the three held figures higher).
- `simulate:figures-search`: `search --simulate` over the marked sessions copy (media replicas 1 to
  3): each variant's figures equal cloudspec's own answer for that candidate.
- `simulate:figures-none`: on `architectures/journeys.yaml`, score and search output byte for byte
  as before (front `[baseline, v3, v6, v9]` at 5e3fefd).
- Unit test with a stub tool: a candidate that changes only a figure changes the front.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D286: score entries, verdicts and `gate_failed` key a figure by its id, axis and subject and a KPI
  by its id, apart from each other, so two figures never share an entry and a KPI never hides a
  figure; an axis key follows the pack schema's `key` pattern.
- D287: `simulate:figures-none` recomputes the front of the journeys search from cloudspec's own
  answers and catalogue directions, rather than comparing two runs of the same build.
- D288: `metaspec score` text output and the web result view show the figures.
- D289: metaspec's own specification (`spec/domains/packs.yaml`) lists `subjects`.
