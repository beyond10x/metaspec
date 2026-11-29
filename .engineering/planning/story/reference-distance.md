---
format: aep.planning-md/3
id: story:reference-distance
kind: story
status: implemented
title: A score measures its distance from a measured reference
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:keyed-figures
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/quality/spec/static_measures.rs
- confidence: cited
  path: crates/metaspec-core/src/search
- confidence: cited
  path: crates/metaspec-core/src/tool.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/pack_kpi_catalogues_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_figures_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_order.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_order_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_reference.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_reference_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_score.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_score_adversary.rs
- confidence: cited
  path: crates/metaspec/src/score.rs
- confidence: cited
  path: crates/metaspec/src/search.rs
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
  path: scripts/acceptance.d/cloudspec-compare.sh
- confidence: cited
  path: spec/domains/packs.yaml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:30:24Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:30:24Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:12Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A score measures its distance from a measured reference

## Context

cloudspec main 5e3fefd has `compare --measured <snapshot> --simulated <simulate.json>
[--tolerance <file>] --json` (`cloudspec-compare/1`): per figure (`overall`, `journeys.<id>`,
`parts.<id>`, `routes.<id>`) `{verdict, measured, simulated, difference, ratio, unit, tolerance}`,
or `{verdict: not_comparable, reason}`; exit 0 all within, 1 some outside, 2 usage error. A measured
snapshot (`cloudspec-measured/1`) names its binding and load itself; the committed one is
`fixtures/measured/journeys.measured/2026-11-20T1700Z.yaml` with `fixtures/measured/journeys.tolerance.yaml`.
cloudspec named "a measured snapshot as the reference a variant is ranked against" its third gap
(2026-11-29). The verb takes no document, and metaspec's `launch` always appends one.

## Decisions (2026-11-29)

- D277: a tool gains the verb `compare`. Its args are complete; metaspec appends no document and
  fills two placeholders: `{reference}` (the CLI value) and `{simulated}` (a file holding the
  candidate's raw simulate answer, written in the candidate's scratch directory). The answer is read
  at pointers per group (`overall`, `journey`, `part`, `route` in `packs/cloudspec.yaml`) with
  `difference`, `measured` and `simulated` inside an entry. Exits 0 and 1 answer; 2 fails.
- D278: `score --simulate` and `search --simulate` take `--reference <file>`, a path inside the
  pack, refused as a document outside it is; refused without a `compare` verb or without
  `--simulate`. A run without it is byte for byte as before.
- D279: a score with a reference gains `distance`: `{group, subject, id, measured, simulated,
  difference, unit?, verdict}`, the distance `|difference|`, lower is better. `not_comparable` is
  counted with its reason and never ranked. The tool's verdict and tolerance are data; metaspec has
  no tolerance of its own.
- D280: a compare that exits 2 makes that candidate `failed`; the others keep their scores.
- D281: no new fixture pack; unit tests with stub tools (`fixtures/search/stub-compare-*.sh`, POSIX
  sh); rows `compare:*` in `scripts/acceptance.d/cloudspec-compare.sh`. No pack word in the code.

## Scope

`crates/metaspec-core/src/manifest.rs` (`Verbs`), `tool.rs` (`Simulation`, `launch`),
`adapter.rs`, `search/score.rs`, `search/simulate.rs`, `search/run.rs`, `search/batch.rs`,
`quality/spec/static_measures.rs` (`declarable_verbs`), `crates/metaspec/src/score.rs`,
`crates/metaspec/src/search.rs`, pack, score and result schemas, `packs/cloudspec.yaml` (tool
section), tests, `fixtures/search/`, `scripts/acceptance.d/cloudspec-compare.sh`,
`design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

Wants read at run time from cloudspec's own `compare --json` on main 5e3fefd:

- `compare:counts`: `score --simulate --reference fixtures/measured/journeys.measured/2026-11-20T1700Z.yaml`
  on `architectures/journeys.yaml`, seed 1: within, outside and not comparable equal cloudspec's
  counts (7, 0, 3 at 5e3fefd).
- `compare:distance`: each comparable `distance` equals `|difference|` of cloudspec's answer.
- `compare:search`: over the 12 points of the search, each candidate's distances equal cloudspec's
  compare of that candidate's simulate answer.
- `compare:failed`: a stub compare that exits 2 leaves that candidate `failed`.
- `compare:none`: without `--reference`, score and search byte for byte as before.

## Decisions in delivery (2026-11-29)

- D302: the implementor's choices stand: a group without subjects (`overall`) has no `subject`;
  each comparable entry carries `distance = |difference|`; a not-comparable entry keeps `verdict`
  and `reason` and drops the tool's numbers; the compare's scratch files live under
  `<state>/compare/<pid>-<n>/` and are removed after the run; `--reference` without `--simulate`
  exits 2, a manifest without `compare` exits 1, a reference outside the pack exits 2 for `score`
  and 1 for `search`.
- D303: `{simulated}` holds the value at the simulate adapter's `at`, as JSON, whether the
  simulation ran alone or in a batch, so a batch gives the same distance as one run.
- D304: `{reference}` and `{simulated}` are replaced in one pass.
- D305: every figure of the compare answer appears in `distance`; cloudspec's `no_kpi` figures are
  one more group, and the `compare:counts` row also compares `counts.no_kpi`.
- D306: cloudspec's `/no_kpi` is read as four groups (`overall_no_kpi`, `journey_no_kpi`,
  `part_no_kpi`, `route_no_kpi`), each with verdict `no_kpi`, since a subject can be both a part
  and a route; a group may name the `verdict` word of entries that carry none.
