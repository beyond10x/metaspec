---
format: aep.planning-md/3
id: story:cloudspec-architecture-files
kind: story
status: implemented
title: The cloudspec rows count architecture files only
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/check_companions.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/formats.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/formats_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-architecture-files.sh
- confidence: cited
  path: scripts/acceptance.sh
- confidence: cited
  path: spec/domains/documents.yaml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:22:48Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:22:48Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:13Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The cloudspec rows count architecture files only

## Context

On cloudspec main 5e3fefd, `architectures/broken/` holds 96 files `cloudspec check --json` answers:
92 architectures and 4 files of other formats (2 `cloudspec-kpi-binding/1`, 2
`cloudspec-measured/1`). metaspec draws the 92. The rows `documents:broken-architecture` and
`pages:broken` of `scripts/acceptance.sh` take their want from `cloud_architectures`, which keeps
every entry with the key `architecture`; the 4 other files answer `architecture: null`, so the want
is 96 and both rows read NO.

## Decisions (2026-11-29)

- D258: `cloud_architectures` keeps an entry when its `parts` is not null. cloudspec sets `parts` and
  `links` exactly when the file is an architecture (its answer, 2026-11-29); `architecture` is null
  also for an architecture without a name. When cloudspec's answer gains `format`, the rows read it
  instead.

## Scope

`scripts/acceptance.sh` (`cloud_architectures`), `CHANGELOG.md`.

## Acceptance

- On cloudspec main 5e3fefd: `documents:broken-architecture` and `pages:broken` 92 = 92; every other
  row of the three packs unchanged.
- On cloudspec main 7a52ba1 the two rows stay 90 = 90.
- A file whose answer has `parts` but no `architecture` name is counted.

## Decisions in delivery (2026-11-29)

- The context above has the two columns the wrong way round: metaspec drew 96 files of
  `architectures/broken/` and cloudspec reads 92 as architectures. The 4 others (2
  `cloudspec-kpi-binding/1`, 2 `cloudspec-measured/1`) were drawn as broken architectures. The
  want of D258 stays (it counts an architecture without a name).
- D285: a document class may name `formats: [<value>, ...]`; a file matched by `paths` belongs to
  the class when its top-level `format` is one of them or it has no `format` (the retired form);
  any other file is left out as `exclude` leaves it out. `packs/cloudspec.yaml` names
  `formats: [cloudspec-architecture/2, cloudspec-architecture/1]` on both classes (the retired
  form carries `/1`).
- D300: with cloudspec main f0b606e, `check --json` names each file's `format`; `cloud_architectures`
  keeps an entry whose `format` is an architecture format, and falls back to `parts` on an answer
  without the key.
- D301: a file whose top-level `format` is not a text (null, a number, a list, a mapping) counts
  as having no `format` and stays in its class; cloudspec reads such a value as no format.
