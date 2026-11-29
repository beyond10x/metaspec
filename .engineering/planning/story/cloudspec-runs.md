---
format: aep.planning-md/3
id: story:cloudspec-runs
kind: story
status: implemented
title: 'cloudspec''s runs: simulate, and metaspec''s search over its architectures'
summary: cloudspec's simulate and search through metaspec-result/1, after metaspec's runs and cloudspec's verbs.
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:cloudspec-manifest
- informed_by: architecture-decision-record:shared-search
- depends_on: story:search-enumerate
- depends_on: story:search-score
- depends_on: story:search-batch-scoring
- depends_on: story:cloudspec-warnings
- depends_on: story:cloudspec-simulate
- depends_on: story:cloudspec-check-companions
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: scripts/acceptance.d/cloudspec-runs.sh
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:16:51Z", actor: "human:operator", revision: 9}
- {from: "proposed", to: "active", at: "2026-11-29T11:16:51Z", actor: "human:operator", revision: 10}
- {from: "active", to: "implemented", at: "2026-11-29T12:04:59Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# cloudspec's runs: metaspec's search over cloudspec architectures, scored by check

## Context

architecture-decision-record:shared-search (the owner's decision B, 2026-11-28): metaspec runs the
search for every pack and a pack's tool only scores a candidate. cloudspec keeps its own search
(`cloudspec-sim`, modes exhaustive and fit) as it is.

cloudspec plans a `cloudspec simulate` verb to the terms of story:search-simulate-adapter
(cloudspec's story:cloudspec-simulate). Which engine it uses is an open architecture question on
cloudspec's side. This story is planned on `check` alone: the KPI values of a candidate are the
`/kpis` counts that `cloudspec check --json` answers. Declaring `simulate` is a later story, once
cloudspec's verb exists.

The adapters come from epic:shared-search: story:search-score (`kpis.directions`),
story:search-batch-scoring (`batch`) and story:search-enumerate (`metaspec search`).

## Scope

- Marked places are the `{value, vary}` fields cloudspec's architectures write, including a
  choice of block.
- `packs/cloudspec.yaml` declares a `batch` entry on `check`:
  `batch: {args: [check, --json, --batch], limit: 256, at: /results}`, with `exit: [0, 1]`
  (story:search-batch-scoring). The manifest lives in metaspec; cloudspec holds no manifest of
  metaspec. The `kpis` section of that file, `kpis.directions` included, is declared by
  story:cloudspec-simulate, not here.
- Acceptance rows for cloudspec's runs.

## Not in this story

- `simulate` in `packs/cloudspec.yaml`: a later story once cloudspec's `simulate` verb exists
  (dependency-blocker:cloudspec-run-verbs).

## Waits on

- metaspec: story:search-score, story:search-batch-scoring and story:search-enumerate.
- cloudspec: `cloudspec check --json --batch <p1>..<pn>` answering `results` in path order: on
  cloudspec main since 8d919bf (cloudspec PR 26), limit 256, exit [0, 1].

## Acceptance

`task acceptance -- ... <cloudspec>` exits 0 with a row showing that `metaspec search` of one public
cloudspec architecture with a marked place writes a `metaspec-result/1`, valid against its schema,
whose variants' KPI values equal the `/kpis` of `cloudspec check --json` for each variant, and a
row showing that the same search with the batch entry gives the same result as without it.

## Amendments (2026-11-29, goal-first order of epic:cloudspec-pack)

Accepted once cloudspec main e48329b gave `architectures/journeys.yaml` two marked places
(`parts.search.replicas` `{value: 3, vary: {min: 3, max: 6, step: 1}}` and
`parts.payments.replicas` `{value: 2, vary: [2, 3, 4]}`, 12 points). Where these lines and the
text above differ, these lines hold.

- D193: the `check` verb already runs `check --json --batch --binding-beside` and reads
  `/results/0` (story:cloudspec-check-companions). Its `batch` entry is
  `batch: {args: [check, --json, --batch, --binding-beside], limit: 256, at: /results}`.
- D194: the row moved here from story:cloudspec-simulate (D169): `metaspec search --simulate` of
  `architectures/journeys.yaml` writes a `metaspec-result/1`, valid against its schema, equal with
  and without the `batch` entries apart from `runs`.
- D195: the acceptance runs on cloudspec main e48329b or later. The variants' KPI values equal
  cloudspec's own answers for each variant: `check --json` `/kpis` for checked KPIs, and
  `simulate --load architectures/journeys.load.yaml --seed 1` `/kpis` for the simulated ones.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D197: at cloudspec e48329b the check answers the same for all 12 candidates of
  `architectures/journeys.yaml`, so a check result given to the wrong candidate changes no row of
  it. The rows also search a copy they write with `parts.orders.spread.required: { value: false,
  vary: [false, true] }` marked (24 points), on which the check answers two ways
  (`runs:apart-*`, `runs:check-tells-apart`).
- D198: a candidate without an answer with KPIs counts its KPIs as expected and none as equal
  (`runs:own-answered`).
- D199: no variant's edits leave every marked place at its original value
  (`runs:variants-original`).
