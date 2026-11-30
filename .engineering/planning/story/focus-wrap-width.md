---
format: aep.planning-md/3
id: story:focus-wrap-width
kind: story
status: implemented
title: Focus drawings keep to the view's width
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: inferred
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/wrap_width.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-layout/src/lanes.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/sides.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/sides.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/sides_adversary.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected/sides/wide-card.json
- confidence: inferred
  path: schema/metaspec-pack-1.schema.json
- confidence: inferred
  path: schema/metaspec-pack-check-1.schema.json
- confidence: inferred
  path: scripts/acceptance.d/cloudspec-focus-width.sh
- confidence: inferred
  path: spec/domains/documents.yaml
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:14:14Z", actor: "human:operator", revision: 5}
- {from: "proposed", to: "active", at: "2026-11-29T21:14:14Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:34Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Focus drawings keep to the view's width

## Context

A consumer that extends the cloudspec pack, on metaspec main 33af574 (2026-11-29): focus pages
(layout `sides`, story:focus-sections) ignore `wrap_width`, and `sides` has no width key of its
own. 18 of its 545 focus drawings are wider than 1190 px (the widest 1283) and scroll sideways.

D265 already says the views made of a view have its `wrap_width`, "as the focus view has its first
view's"; the `sides` layout does not read it.

The design names 1198 px as the frame of the docs site. On the static page each figure has 4 px of
padding on each side, so a drawing gets 1190 px, and a pack that follows the design with
`wrap_width: 1198` still scrolls by 8 px.

## Decisions (2026-11-29)

- D317: the `sides` layout reads the focus view's `wrap_width` (its class's first view's, D265).
  No new key. With it, a focus drawing stays within the bound unless one box or one label is
  itself wider; how a side narrows is decided when the story is scoped. Without `wrap_width`, or
  with one no focus drawing reaches, every focus scene is byte-identical to before.
- D318: the design states the width a drawing gets on the static page: 1190 px, the 1198 px frame
  less 4 px of figure padding on each side, and names 1190 as the value for `wrap_width`. The page
  keeps its padding.

- D323 (settles the open part of D317): when a focus drawing's natural width is over the bound,
  the card's finding lines are cut to the room the bound leaves, never below the card's width
  without findings, with `…`; the full finding stays in the box's hover text and the page's
  findings table. Card height, line count, sections and edges do not change. A scene is excused
  when its columns alone (sides and label rooms, the card at its width without findings) are wider
  than the bound. Edge labels and side boxes are not narrowed in this story.
- D324: `view_wrap_width_ignored` does not name the first view of a class with `focus.sides`, whose
  bound reaches its focus pages; the docs, schema and spec texts that say nested ignores
  `wrap_width` say so.

## Scope

`crates/metaspec-layout/src/sides.rs` (`layout`, `middle_card`, `cut`),
`crates/metaspec-docs/src/document.rs` (`Draw::Sides` carries the first view's `wrap_width`),
`crates/metaspec-core/src/pack.rs` (the warning), `crates/metaspec-layout/tests/cases/sides.rs`,
`sides_adversary.rs`, `crates/metaspec-core/tests/cases/wrap_width.rs`,
`scripts/acceptance.d/cloudspec-focus-width.sh`, `crates/metaspec-core/src/manifest.rs`,
`schema/metaspec-pack-1.schema.json`, `schema/metaspec-pack-check-1.schema.json`,
`spec/domains/documents.yaml`, `design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

Rows `focus-width:*` in `scripts/acceptance.d/cloudspec-focus-width.sh`, on two scratch copies of `packs/cloudspec.yaml` that set `wrap_width` on the first view of the classes `architecture` and `broken-architecture` (the first view that draws focus, D248): `wide` with 1190 (D318), `narrow` with 750. The wants are read from the render without the key (`$work/pages-cloudspec`) and from the two bounds, never from a copy under test. On cloudspec f0b6 the render without the key has 580 focus scenes, the widest 958 px, none wider than 1190, 13 wider than 750.

A focus scene wider than its bound is excused when its columns alone are wider: `width - card.w + 112` (`MIN_W`) over the bound. At 750 four scenes are excused, the `model-gateway` and `model-gateway-host` pages of `gateway` and `llm`.

- `focus-width:default`: focus pages of the `wide` render equal to those of the render without the key, byte for byte, against the pages without the key (580), and the `narrow` pages that differ equal the scenes wider than 750 without the key and not excused (9), against 9. Plain pages other than focus pages are equal.
- `focus-width:fit`: focus scenes wider than their bound and not excused in `wide` and in `narrow`, against 0 and 0; the excused ones in `narrow`, against 4.
- `focus-width:fit-reach`: scenes without the key wider than 750 whose card is wider than 300 px, against at least 1: a layout that ignores `wrap_width` turns `fit` red.
- `focus-width:no-box-lost`: scenes of both renders whose box ids, edges and card line count equal the scene of the same page without the key, against the scenes without the key (580), twice. Height equal too.
- `focus-width:warning`: `metaspec pack check --json` of the `wide` copy names `view_wrap_width_ignored` for no view, against 0. A copy with `wrap_width` on the `regions` view (matrix, not the first view that draws focus) names it for 2 views, against 2.
- Unit tests, each under 5 s, on hand-built graphs with invented words:
  - a card with a finding line is cut to the room under the bound;
  - without the bound, or with one no scene reaches, the scene equals today's;
  - at the floor the card stays at its width without findings;
  - the line count and the hover text are unchanged;
  - `sides::layout` called without a bound equals today's bytes.
- Without the key, every focus page of cloudspec is byte-identical, and the committed fixture pages and site (`width:default`) stay equal.

The bound 750 is chosen because 3 scenes sit within 29 px of the floor at 700 and none does at 750. A bound below 700 leaves about 41 scenes that only the columns make wide.

## Decisions in delivery (2026-11-29)

- D378: a width-cut card never goes below the larger of the card without findings and the width
  its finding marks need from its top right corner plus the left inset, so every mark stays on the
  card and inside the drawing; the D323 excuse and the row use the same floor (a render at
  `wrap_width: 1`), and the row `focus-width:marks` counts marks off their card.
- D379 (corrects D318): on the docs site a scene, focus pages included, is drawn in `GraphView`
  inside `.sa-graph__frame`, no padding; at a 1400 px window that frame is 823 px wide, so a
  drawing of up to 823 px does not scroll there and one of 1190 px scrolls inside its frame.
