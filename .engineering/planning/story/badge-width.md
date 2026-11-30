---
format: aep.planning-md/3
id: story:badge-width
kind: story
status: implemented
title: Badges do not widen the scene
summary: A caller's hub badges stay within the width its box has without them; found after hub-badges.
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:collapsed-regions
- depends_on: story:band-wrap
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/rows.rs
- confidence: cited
  path: crates/metaspec-layout/src/svg.rs
- confidence: cited
  path: crates/metaspec-layout/src/text.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/hubs.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/hubs_adversary.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/text_fit.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected
- confidence: cited
  path: fixtures/text/fit.json
- confidence: cited
  path: scripts/acceptance.d
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/text.ts
- confidence: cited
  path: web/ui/test/badge-width-adversary.test.tsx
- confidence: cited
  path: web/ui/test/text-fit.test.tsx
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:52:45Z", actor: "human:operator", revision: 5}
- {from: "proposed", to: "active", at: "2026-11-29T20:52:45Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:32Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Badges do not widen the scene

## Context

Found 2026-11-28 by a consumer after story:hub-badges, on four private architectures of 95 to 121
parts in layout `rows` with `hubs: { in_degree: 6 }`: the view with hubs is about 1,800 px wider
than its `<id>/edges` view (for example 16,077 px against 14,264 px), because the badges are
drawn inside their caller's box and widen it. Hubs cut the edges (242 to 147 on the largest) but
make the page wider, not narrower.

Reproduced on cloudspec main 7a52ba1 with metaspec 3fbe0d9 and `hubs: { in_degree: 3 }` added to
the `architecture` (nested) and `layers` (rows) views of a copy of `packs/cloudspec.yaml`: 15
nested and 8 rows boxes are wider than without hubs. `grow` (`crates/metaspec-layout/src/lib.rs`)
sets `card.w = card.w.max(widest + 2*PAD)`, and `rows.rs` widens a part drawn inside a host to
`widest + 4*PAD`. Example: `host-pool` `node-refresh` goes from 132 to 184 for a 164 px badge.

## Decisions (2026-11-29)

- D313: a badge never widens its box. Badges wrap onto further lines within the box's width
  without them (`card.w - 2*PAD`); a badge wider than that is clipped, its label drawn with an
  ellipsis, and its `<title>` carries the full label. The scene keeps `Badge.label` as the full
  text, so the scene schema is unchanged. Chosen over a `+N` count badge, which needs a new scene
  field.
- D314: the acceptance is per box, not per scene: a hub scene's width also depends on the order of
  the boxes in `rows` bands, which the remaining edges decide (the `groups` `layers` scene is 401
  wider with no box wider).

## Scope

`crates/metaspec-layout/src/lib.rs` (`grow`, `place_badges`, `badge_rows`, `badges_h`),
`rows.rs` (the host widening and `child_h`), `svg.rs` (clipped label and title), `text.rs` (a fit
function), `tests/cases/hubs.rs`, the goldens a badge sets the width of
(`fixtures/expected/orchard/scenes/layout/hillside.work.json` and the pages and site files that
embed it), `scripts/acceptance.d/` rows, `design/metaspec.md`, `CHANGELOG.md`.

## Not in this story

- Collapsing regions (story:collapsed-regions).
- The order of boxes in `rows` bands.

## Acceptance

On cloudspec main (f0b606e or later), with `hubs: { in_degree: 3 }` on the `architecture` and
`layers` views of a copy of the pack's manifest; each want is the box's width in the same document
rendered without hubs:

- `badge:boxes`: over `groups`, `groups-host`, `host-daemon`, `host-pool` and `host-services`, in
  both layouts, the count of boxes wider than without hubs is 0 (today 15 nested, 8 rows).
- `badge:host-pool`: `node-refresh` and `pool-daemon` are as wide as without hubs (today 184 and
  150 for 132 and 132); the container `workstation` is as wide as without hubs (today 543).
- `badge:inside`: every badge lies inside its caller's box and no two badges overlap.
- `badge:clipped`: a unit case with a badge wider than its box draws an ellipsis and a `<title>`
  with the full label.
- Without `hubs`, every scene and page is byte-identical to before.

## Decisions in delivery (2026-11-29)

- D325: a cut pill is never narrower than its finding marks, 14 px and the width of `…`; when that
  minimum is wider than the room, the pill takes it and the box grows only to hold it.
- D326: the docs site (`web/ui` `GraphView`) cuts a badge label as the static page does, with a
  title that starts with the full label; one shared vector file keeps the Rust and TypeScript cuts
  equal.
