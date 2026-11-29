---
format: aep.planning-md/3
id: story:view-wrap-width
kind: story
status: implemented
title: Views wrap to a width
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
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/wrap_width.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-layout/src/cards.rs
- confidence: cited
  path: crates/metaspec-layout/src/lanes.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/rows.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/contain_edges.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/hubs.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap_adversary.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap_width.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap_width_adversary.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: crates/metaspec/tests/matrix_heads/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected/harbor/pages/plan/cove.html
- confidence: cited
  path: fixtures/expected/harbor/pages/plan/inlet.html
- confidence: cited
  path: fixtures/expected/harbor/pages/plan/lagoon.html
- confidence: cited
  path: fixtures/expected/harbor/pages/plan/marina.html
- confidence: cited
  path: fixtures/expected/harbor/pages/plan/reef.html
- confidence: cited
  path: fixtures/expected/orchard/pages/layout/hillside.html
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-check-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-width.sh
- confidence: cited
  path: spec/domains/documents.yaml
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/test/matrix-heads-adversary.test.tsx
- confidence: cited
  path: web/ui/test/matrix-heads.test.tsx
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:28:50Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:28:50Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:11Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Views wrap to a width

## Context

A consumer that extends the cloudspec pack reported cards and lanes scenes wider than the 1198 px
frame of the docs site; `wrap: <n>` cuts by box count and trades width for height. On cloudspec
main 7a52ba1, 9 of 234 `rows` scenes are wider than 1198 px (widest 2646, `node-pools` `layers`);
cards (widest 558), lanes (907), nested (1070) and sides (958) fit (scope, 2026-11-29). story:band-wrap
added `wrap`; `crates/metaspec-layout/src/rows.rs`, `cards.rs` and `lanes.rs` cut a band or lane by
count.

## Decisions (2026-11-29)

- D265: a view gains `wrap_width: <px>` beside `wrap`. A band of `rows` or `cards`, or a lane of
  `lanes`, is cut into rows by the accumulated width of its boxes, in today's order, titled `(k/m)`
  as `wrap` titles them. With both keys the earlier cut wins. A box wider than the bound stands alone
  in its row. Absent, scenes are as before, byte for byte.
- D266: `wrap_width` on `nested` or `matrix` is the `pack check` warning
  `view_wrap_width_ignored`.
- D271: the heads of a matrix table wrap on the static page and in `MatrixTable` (no
  `white-space: nowrap`), so a table with long part names narrows; a matrix scene does not change.
- D267: no new fixture pack; tests on hand-built graphs with invented words; rows `width:*` in
  `scripts/acceptance.d/cloudspec-width.sh` on a scratch copy of `packs/cloudspec.yaml` with
  `wrap_width: 1198` on its `rows`, `cards` and `lanes` views. No pack word in the code.

## Scope

`crates/metaspec-core/src/manifest.rs` (`View`), `crates/metaspec-core/src/pack.rs`,
`crates/metaspec-layout/src/lib.rs` (`ViewSpec`), `rows.rs`, `cards.rs`, `lanes.rs`,
`schema/metaspec-pack-1.schema.json`, `schema/metaspec-pack-check-1.schema.json`, `crates/metaspec/src/page.rs` (matrix CSS), `web/ui/src/styles.css`,
`spec/domains/documents.yaml`, tests, `scripts/acceptance.d/cloudspec-width.sh`,
`design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

- `width:default`: without `wrap_width`, every page and the committed site byte for byte.
- `width:fit`: with `wrap_width: 1198`, 0 `rows`, `cards` and `lanes` scenes of cloudspec are wider
  than 1198 px, apart from a row holding one box wider than that.
- `width:no-box-lost`: the boxes of each scene equal those without `wrap_width`.
- Unit tests, each under 5 s: the cut by width, both keys, a box wider than the bound, the warning.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D290: with `wrap_width` a scene stays within the bound unless one box, label or title is wider
  on its own: the cut of `rows` counts the labels of a row, and the `(k/m)` titles of cut bands and
  lanes count in their width.
- D271 holds in `MatrixTable` too: no rule keeps a part id in a matrix head on one line.
- D291: `width:default` checks bytes on the fixture packs and the committed site only.
- D292: `width:fit` also runs with a bound that cloudspec's lanes and cards reach.
- D296: a scene may exceed `wrap_width` by a band title that is itself wider than the bound; the
  lanes case asserts that limit, and a case with a bound every title fits asserts the bound.
