---
format: aep.planning-md/3
id: story:collapse-one-region
kind: story
status: implemented
title: A warning when one collapsed region holds almost every part
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/collapse_one_region.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/collapse_one_region_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-layout/src/cards.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/collapse_root.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/collapse_root_adversary.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-check-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-cards.sh
- confidence: cited
  path: scripts/acceptance.d/cloudspec-collapse.sh
- confidence: cited
  path: scripts/acceptance.d/cloudspec-overview.sh
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:28:51Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:28:51Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:12Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A warning when one collapsed region holds almost every part

## Context

`collapse: all` collapses the outermost `in` holders. A document whose one scope part holds every
other part is then drawn as a single box. On cloudspec main 7a52ba1 this is 10 of 24 architectures
in the `overview` view of `packs/cloudspec.yaml`, and their `regions` matrices are 0 by 0 (scope,
2026-11-29). A consumer that extends the pack reported the same and used `collapse.blocks` with
`collapse.groups` instead.

## Decisions (2026-11-29)

- D268: `pack check` warns `view_collapse_one_region` once per view, naming the documents in which
  one collapsed region (the region and the parts inside it) holds more than 90 % of the shown parts
  of a document with at least 2 parts. The region rule is the layout's (`collapse: all`: outermost
  holders).
- D269: `packs/cloudspec.yaml` changes its `regions` and `overview` views so that no cloudspec
  architecture collapses into one box: the collapse names the region kinds or blocks, read from
  cloudspec's documents, rather than `all`. `pack check cloudspec` then gives no
  `view_collapse_one_region`.
- D270: no new fixture pack; tests on hand-built manifests and graphs with invented words; rows
  `collapse:*` in `scripts/acceptance.d/cloudspec-collapse.sh`. No pack word in the code.

## Scope

`crates/metaspec-core/src/pack.rs` (`collapse_warnings`), `schema/metaspec-pack-check-1.schema.json`,
`packs/cloudspec.yaml`, tests, `scripts/acceptance.d/cloudspec-collapse.sh`, the `overview:*` and
`overview:matrix-*` rows where their wants follow the new views, `design/metaspec.md`,
`CHANGELOG.md`.

## Acceptance

- `collapse:warned`: on a scratch copy of the pack with the views of 3fbe0d9, the warning names the
  documents of cloudspec in which one part without `in` holds every other part (read with yq; 10 at
  7a52ba1).
- `collapse:none`: `pack check cloudspec` with the changed views gives no such warning; no
  `overview` scene of an architecture with at least 2 parts is a single box.
- The `overview:*` and `overview:matrix-*` rows stay equal with wants read from cloudspec's files.
- Unit tests, each under 5 s: 90 % no warning, above 90 % a warning, a document without holders, a
  one-part document.

## Decisions in delivery (2026-11-29)

- D284 (replaces D269): `collapse: all` passes through a root, a holder that holds every other
  shown part of the document: the root is not collapsed, the outermost holders inside it are. A
  document without a root draws as before. `packs/cloudspec.yaml` keeps `collapse: all` on its
  `regions` and `overview` views. The warning of D268 stays for a region holding more than 90 % but
  not every part. D269 as first built collapsed groups only and left 12 region cards of 120.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D298: `view_collapse_one_region` is not computed for a view whose layout ignores `collapse`.
- D299: the cards layout says a root under `collapse: all` is a plain card and the regions inside it
  are region cards.
