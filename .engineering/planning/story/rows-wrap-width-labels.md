---
format: aep.planning-md/3
id: story:rows-wrap-width-labels
kind: story
status: implemented
title: wrap_width counts the label rows and gaps of a rows view
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:rows-route-direct
- depends_on: story:rows-band-order
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-layout
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d
- confidence: cited
  path: spec/domains/documents.yaml
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:36:10Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:36:10Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:41Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# wrap_width counts the label rows and gaps of a rows view

## Context

`wrap_width` does not bound a rows scene whose width is made by label rows and route gaps. D290
states the limit: "the labels of longer links and the gaps their routes pass are not counted".
Collapsed regions take the same path as any view (`lib.rs:820-833` folds, `draw` calls
`rows::layout` at `:1037` with the same `view.wrap_width`); the cut is `rows.rs:242-311`
(`span`: boxes, plus the labels of links inside the row and from the row just above) and
`lib.rs:191-213` (`cut_rows` cannot cut a band of one box).

Why a collapsed view shows it most: bands hold 1 to 3 boxes and 20 to 60 rolled links. Label
`link ×n` is wide, and a long link's label sits in the middle gap (`rows.rs:376-378`).

Measured (metaspec 33af574, cloudspec 812f2e8):
- `architectures/groups.yaml`, `collapse.blocks: [architecture]` and a group of block `edge`,
  `wrap_width: 400`: 487 px. A label row holds 8 labels (346 px, with gaps and margins 448 px); no
  box is wider than 384.
- the same file, plain rows, `wrap_width: 600`: 700 px; 96 gaps for 31 links, labels all fit.
- an invented 55-link document, `wrap_width: 1190`: 2028 px (a row of 16 labels ends at 2011).
- at `wrap_width: 1190` every cloudspec rows scene fits; the consumer's 1516 px I could not
  reproduce (its pack is not available).
- the pull-in at `rows.rs:550-586` keeps order and gaps and stops at the left margin, so a layer
  wider than the bound stays wider.

## Decisions (proposed)

- P1: a label row whose labels would pass the bound after the sweeps (`rows.rs:484-549`) stacks
  its pills on lines, left to right, first line that fits; the row grows by one pill height per
  line. A pill avoids the x of a gap that crosses that row. Default: build this.
- P2: after the first layout, a box row whose width with its gaps passes the bound is cut once
  more with the gaps counted (at most 2 passes, deterministic). Split this into its own story
  if P1 alone is delivered first.
- P3: scenes within the bound without the key, and views without `wrap_width`, are byte for byte
  as before. D290's sentence about uncounted labels and gaps is replaced.
- P4: `route: direct` (story 1) has no label rows and no gaps, so `wrap_width` is exact there.
  Land story 1 first.

## Scope

Derived 2026-11-29 by `story-scoper`.

- **Primary surface:** `crates/metaspec-layout/src/rows.rs:242-311,484-596` (cut, placement,
  pull-in) - cited
- **Files:** `crates/metaspec-layout/src/lib.rs:191-213` (`cut_rows`) - cited;
  `design/metaspec.md:2778-2785` (D290) - cited; `schema/metaspec-pack-1.schema.json:556`
  (`wrap_width` text) - cited; `spec/domains/documents.yaml:493-500` - cited
- **Also likely:** `scripts/acceptance.d/cloudspec-width.sh` (extend with the bounds 400 and 600),
  `crates/metaspec-layout/tests/cases/wrap_width.rs`, `wrap_width_adversary.rs`, `CHANGELOG.md`
  - inferred
- **Documents:** design D290 and the schema text
- **Confidence:** medium (cause cited and measured; stacking beside gaps not prototyped)
- **Would collide with:** story 1 (same `layout()` body), badge-width (box widths feed `span`),
  any unit editing `rows.rs` placement
- **Safety fact:** a scene whose every layer is within the bound takes no new branch -
  `rows.rs:553-559` already skips such a layer, unproven

## Acceptance

- Without `wrap_width`, and with one no layer reaches, scenes, pages and site are byte for byte as
  before (`width:default`).
- groups.yaml, collapse as above, `wrap_width: 400`: width at most 400, or a box, label or title
  wider than 360 (the D290 excuse); the boxes equal those without the key (`width:no-box-lost`).
- groups.yaml plain rows, `wrap_width: 600`: width at most 600.
- Every label row within the bound; height grows only by the stacked lines.
- Unit tests under 5 s: one label row of many labels above a one-box band; a gap crossing a stacked
  row; the bound exactly met.

Accepted 2026-11-29 by the coordinator: the proposed decisions P1 onward are taken as written (a consumer gap of the layered overview).

## Decisions in delivery (2026-11-30)

- D561: stacked label lines are 22 px apart, one pill and 4 px.
- D568: the second pass keeps a cut only when it is narrower than the first pass.
- D569: D564 also names a label row holding the gaps of links that span three bands or more.
- The adversary mutated rows.rs in the tree as briefed; restore was checked byte for byte.
- The adversary's cases stay; the D569 case asserts what D569 says.
- No whole-scene backstop (unpinned check, 0 of 5,259 probe scenes wider); D566 cloudspec numbers not re-measured after D568.
