---
format: aep.planning-md/3
id: story:matrix-view
kind: story
status: implemented
title: 'A matrix view: callers by targets'
summary: 'layout: matrix draws callers as rows, targets as columns, link names in the cells.'
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:cloudspec-manifest
- depends_on: story:part-block-aliases
- depends_on: story:collapsed-regions
- depends_on: story:extends-inherits
- depends_on: story:band-wrap
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: inferred
  path: crates/metaspec-layout/src/matrix.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: inferred
  path: crates/metaspec/tests/main.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected/harbor/pages/plan
- confidence: inferred
  path: fixtures/expected/orchard/pages/layout
- confidence: inferred
  path: fixtures/expected/site/harbor/docs/plan
- confidence: inferred
  path: fixtures/expected/site/harbor/pages/plan
- confidence: inferred
  path: fixtures/expected/site/orchard/docs/layout
- confidence: inferred
  path: fixtures/expected/site/orchard/pages/layout
- confidence: inferred
  path: fixtures/manifests/harbor.yaml
- confidence: inferred
  path: fixtures/manifests/orchard.yaml
- confidence: inferred
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: inferred
  path: spec/domains/documents.yaml
revision: 26
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:54:28Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:54:28Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T00:23:31Z", actor: "human:operator", revision: 25, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A matrix view: callers by targets

## Context

For document classes where a node-link drawing fails (many links into few targets), the consumer
asked (V3, 2026-11-28) for a matrix: callers as rows, targets as columns, the link name in the
cell.

## Scope

- A view may have `layout: matrix` with `targets: {in_degree: <N>}` (default 3) or named parts:
  columns are the targets, rows the parts that link to at least one of them, a cell the link
  names from row to column (several names in one cell, sorted).
- `metaspec-scene/1` gains the matrix form; the static page draws it as a table with sticky
  headers, rows and columns grouped by block; a finding on a link is marked in its cell.
- Parts and links outside the matrix are listed below it, so the view hides nothing.

## Acceptance

`cargo nextest run -p metaspec-core -p metaspec -E 'test(matrix_)'` passes with cases showing that
a fixture view with `layout: matrix` and `targets: {in_degree: 2}` has one column per part with
at least 2 incoming links, one row per caller of them, the link names in the cells, a finding on
a link marked in its cell, and every other link listed below; the existing pages of both real
packs stay byte for byte.

It lands after story:band-wrap (D61, the consumer's gaps first): both edit `crates/metaspec-core/src/manifest.rs`, `crates/metaspec-layout/src/lib.rs`, `schema/metaspec-pack-1.schema.json`, `spec/domains/documents.yaml`, `fixtures/manifests/harbor.yaml` and the harbor goldens.

## Consumer notice (not sent)

Not sent: the consumer's session is stopped on the operator's order (2026-11-28); a message would
start it again. To send when it runs:

- story:matrix-view is on metaspec main at e6d4f2a.
- `layout: matrix` draws callers by targets: one column per target, one row per part that links
  to a target, the link names in the cells, a finding marked in its cell, every other link and part
  listed below.
- Targets are the parts with at least `targets.in_degree` incoming links (default 3) and the parts
  `targets.parts` names.
- Collapsed regions and group boxes are rows or columns with rolled-up names `<name> ×<n>` and a
  count; their head links a drill-down view that is a matrix too.
