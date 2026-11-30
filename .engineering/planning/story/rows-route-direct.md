---
format: aep.planning-md/3
id: story:rows-route-direct
kind: story
status: implemented
title: A rows view can draw its links as direct curves, weighted by count
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:rows-band-order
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
  path: crates/metaspec-core/tests/cases/route_direct.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-layout
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: crates/metaspec/tests/route_direct/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected/route-direct/rolled.json
- confidence: cited
  path: fixtures/expected/route-direct/rolled.svg
- confidence: cited
  path: fixtures/expected/route-direct/tangled.json
- confidence: cited
  path: fixtures/expected/route-direct/tangled.svg
- confidence: cited
  path: schema
- confidence: cited
  path: scripts/acceptance.d
- confidence: cited
  path: spec/domains/documents.yaml
- confidence: cited
  path: web/ui/src
- confidence: cited
  path: web/ui/test/route-direct.test.tsx
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:36:10Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:36:10Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:36Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A rows view can draw its links as direct curves, weighted by count

## Context

A consumer's layered overview (`layout: rows`, `collapse.blocks`, `collapse.groups`, 57 links) fills
the page: the summed links are routed through label rows and gaps. `svg.rs:344-358` already draws
every rows edge as cubic curves (vertical runs straight). What fills the page is `rows.rs:337-398`:
one label pill per edge in a label row, one 8 px gap (`DUMMY_W`) in every box row the edge crosses.

Measured on metaspec 33af574, cloudspec 812f2e8 (scene JSON of the page):
- `architectures/groups.yaml`, view `layers`: 31 links, 31 pills, 28 gaps, 1595 x 972; the widest
  row by its boxes alone is 1399 px.
- an invented 55-link document (3 groups of 5 services, 8 stores, scratch): without `wrap_width`
  2945 px, 55 pills, 56 gaps; with `wrap_width: 1190` 2028 px and 158 gaps (more rows, more
  crossings); its boxes alone need 1127 px.
- the same document collapsed: 21 rolled links, 21 pills of 1413 px in all against 1159 px of boxes.
- straight chords port to port: 130 crossings for 55 links against 277 for the routed polylines;
  groups.yaml `layers` 10 against 18. Cost: 20 of 55 chords (4 of 31) pass through a box.

## Decisions (proposed)

- P1: a view gains `route: layered | direct`, layout `rows` only. Default `layered` is today's
  drawing; a view without the key keeps its scenes, pages and sites byte for byte. The views made
  of a view share it. `pack check` warns `view_route_ignored` for nested, matrix, lanes, cards.
  The focus view does not take it (copying it edits `document.rs` `focus_view`).
- P2: `direct` draws each link as one curve (two points) from a port on the lower side of the
  upper box to a port on the upper side of the lower box; no label items and no gaps in any layer,
  so a row is as wide as its boxes and `wrap_width` is exact. A link inside one row is an arc
  above the row. The sweeps order a box by the barycentre of every neighbour, not only the
  adjacent layer's.
- P3: `direct` draws no pill; the label stays in the edge's `<title>` and in the page tables. An
  edge with a finding keeps a pill at the middle of its curve (`attach`, `lib.rs:1454-1470`, puts
  the mark at `label_at`).
- P4: line width by count: stroke 1.4 + 0.8 * log2(count), at most 6 px, 1.4 for one link. The
  arrowhead is `markerUnits="userSpaceOnUse"` so a heavy line keeps a small head.
- P5: on a direct scene the edges are drawn before the boxes, so a curve that passes a box goes
  behind it.
- P6: scene format `metaspec-scene/1` gains an optional `weight` on an edge (links it stands for,
  written only for direct edges). Default: additive, same version (an old scene stays valid).
  The alternative is `metaspec-scene/2`; flag it to the owner.

## Scope

Derived 2026-11-29 by `story-scoper`. Every line is cited or inferred.

- **Primary surface:** `crates/metaspec-layout/src/rows.rs` (routes `:329-410`, ports `:622-656`,
  edges `:691-746`) - cited
- **Files:** `crates/metaspec-layout/src/svg.rs:26-32,175,344-377` - cited;
  `crates/metaspec-layout/src/scene.rs` (Edge) - cited; `crates/metaspec-layout/src/lib.rs`
  (`ViewSpec` `:217-265`, `From<&View>` `:284-320`, literal `:438-459`) - cited;
  `crates/metaspec-core/src/manifest.rs` (`View` `:471-516`) - cited;
  `crates/metaspec-core/src/pack.rs:745-774` (neighbouring warnings) - cited;
  `crates/metaspec-docs/src/document.rs:371-390` (`focus_view` is a full struct literal, so it
  must name the new field) - cited;
  `web/ui/src/GraphView.tsx:192-210`, `web/ui/src/types.ts:178`, `web/ui/src/styles.css:198-204`
  (the studio draws the same scene) - cited;
  `schema/metaspec-pack-1.schema.json` (view properties `:546-560`),
  `schema/metaspec-scene-1.schema.json` (edges), `schema/metaspec-pack-check-1.schema.json` - cited
- **Also likely:** `spec/domains/documents.yaml:462-500`, `design/metaspec.md`, `CHANGELOG.md`,
  `scripts/acceptance.d/cloudspec-route.sh` (new), layout tests (`ViewSpec` literals at
  `tests/cases/contain_edges.rs:18`, `hubs.rs:312`, `wrap.rs:23`, `wrap_adversary.rs:17`) - inferred
- **Documents:** design section and spec model, as above
- **Confidence:** high for the surface, medium for P2 (the sweeps over non-adjacent layers are
  not prototyped)
- **Would collide with:** any unit editing `rows.rs` routing or placement, `svg.rs` edge drawing,
  `ViewSpec` or `View` fields, `pack.rs` view warnings, `document.rs` `focus_view`
- **Safety fact:** without `route` the layered code path runs unchanged. Pointed at
  `rows.rs:329-410`; the byte check `width:default` proves it (unproven until run)

## Acceptance

- Without the key every cloudspec page and the committed site are byte for byte as before.
- groups.yaml `layers` with `route: direct`: 31 edges, the same ids as without the key; each has 2
  points; 0 pills; scene width at most the widest row by its boxes alone, read from the scene
  without the key (1399); height at most the height without the key (972).
- Crossings counted on the points at most those of the render without the key (18).
- A collapsed view of groups.yaml: each edge's `weight` equals the `count` of the same edge without
  the key; the stroke of a weight-4 edge is wider than a weight-1 edge's.
- An edge with a finding keeps its pill and mark.
- `route: direct` on nested or matrix is `view_route_ignored`.
- Unit tests on hand-built graphs, each under 5 s; no pack word in the code.

Accepted 2026-11-29 by the coordinator: the proposed decisions P1 onward are taken as written (a consumer gap of the layered overview).

## Decisions in delivery (2026-11-30)

- D366: a direct edge with a finding keeps its pill and mark visible: the pill sits at the first
  point along its curve where it overlaps no box, and pill and mark are drawn above the boxes.
- D367: a marked direct edge is drawn at least 2.4 px wide, whatever its weight.
- D368: crossings are counted on the curves as drawn, arcs of in-row links included, in the sweeps,
  the tests and the rows; in-row links pull on the box order.
- D369: an arc stays clear of a band's title, and a marked arc's pill never covers one.
- As built: an arc bends over or under its row (optional scene field `bend`); drawn crossings on
  cloudspec groups.yaml `layers` are 8 against 17 layered. The adversary case on two-link strokes
  asserts "not thinner" (>=): both lines meet the 2.4 px floor of D367.
