---
format: aep.planning-md/3
id: story:region-matrix-counts
kind: story
status: implemented
title: A matrix view counts the links between regions and groups
summary: 'cells: count on a matrix view: every cell counted, the diagonal, a shade and a total (D236-D238); split from region-overview.'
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
  path: crates/metaspec-core/tests/cases/matrix_counts.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/matrix.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/contain_edges.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/hubs.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/matrix_counts.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/matrix_counts_adversary.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap_adversary.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: crates/metaspec/tests/matrix_counts/mod.rs
- confidence: cited
  path: crates/metaspec/tests/matrix_counts_adversary/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-check-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-overview.sh
- confidence: cited
  path: spec/domains/documents.yaml
- confidence: cited
  path: web/ui/src/MatrixTable.tsx
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/matrix-counts.test.tsx
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:16:29Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T15:16:29Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T18:05:18Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A matrix view counts the links between regions and groups

## Context

Split from story:region-overview (D231, 2026-11-29). story:matrix-view draws a matrix of the
parts a view selects; a cell carries `count` only when links are rolled up for a collapsed region
(`crates/metaspec-layout/src/scene.rs:112-129`, `matrix.rs:7-11`, `:124-154`). Links inside a
region sit in `Region.links` and are not in the matrix. A region-level picture of how much talks
to what needs every cell counted, the diagonal included, and a total.

## Decisions (2026-11-29)

- D236: a matrix view gains `cells: count`. Every cell carries `count`; a new `Cell.shade` (1 to
  4, `ceil(4 * count / max)`) and `Matrix.total` are added. A region with internal links is a row
  and a column, and its diagonal cell counts them. Links with a ghost end stay listed below the
  matrix; `total` is the cell counts plus the listed ones. `cells` on another layout is a `pack
  check` warning (`view_cells_not_matrix`).
- D237: the static page, the docs site's `matrix_sentence` and `MatrixTable` draw the count and the
  shade; a view without `cells` draws as before, byte for byte.
- D238: no new fixture pack; tests on hand-built graphs and on a manifest derived in scratch from
  the harbor fixture; rows `overview:matrix-*` in `scripts/acceptance.d/cloudspec-overview.sh`.
  No pack word in the code.

## Scope

`crates/metaspec-layout/src/matrix.rs`, `crates/metaspec-layout/src/scene.rs` (`Cell`, `Matrix`),
`crates/metaspec-core/src/manifest.rs` (`View`), `crates/metaspec-core/src/pack.rs` (the warning),
`crates/metaspec/src/page.rs` (the matrix table), `crates/metaspec-docs/src/documents.rs`
(`matrix_sentence`), `web/ui/src/MatrixTable.tsx`, `web/ui/src/types.ts`,
`schema/metaspec-pack-1.schema.json`, `schema/metaspec-scene-1.schema.json`,
`spec/domains/documents.yaml`, `packs/cloudspec.yaml`, tests, `design/metaspec.md`,
`CHANGELOG.md`. Collides with story:journey-lanes and story:region-overview in `manifest.rs`
(`View`), the pack and scene schemas and `packs/cloudspec.yaml` (text only).

## Acceptance

Unit tests on invented words, each under 5 s: every cell counted, the diagonal, the shade for
counts 1, 3, 12 against a max of 12 (1, 1, 4), the total with ghost-ended links, the warning, a view
without `cells` unchanged. Rows on cloudspec main 7a52ba1 or later with a view `regions` (`layout:
matrix`, `collapse: all`, `targets: { in_degree: 1 }`, `cells: count`), wants read at run time from
cloudspec's files:

- `overview:matrix-total`: the total equals the links of the document (cross-region plus internal).
- `overview:matrix-diagonal`: diagonal counts equal each region's internal links.
- `overview:matrix-shade`: every cell's shade follows D236.
- Existing `view:*` rows and committed fixture pages stay unchanged.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D246: `overview:matrix-total` also requires that the links drawn (the links of every cell plus
  the listed ones) equal `total`; the adversary's `overview:matrix-drawn` row moves into
  `cloudspec-overview.sh`.
- D247: a row `overview:matrix-cells` compares every off-diagonal cell with the links of the file,
  each end taken to its outermost `in` holder; a link moved to another cell turns it red.
