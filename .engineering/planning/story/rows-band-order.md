---
format: aep.planning-md/3
id: story:rows-band-order
kind: story
status: implemented
title: A rows view orders its bands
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
  path: crates/metaspec-core/tests/cases/band_order.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/band_order_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-layout
- confidence: cited
  path: crates/metaspec/tests/band_order/mod.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: schema
- confidence: cited
  path: scripts/acceptance.d
- confidence: cited
  path: spec/domains/documents.yaml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:36:10Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:36:10Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:34Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A rows view orders its bands

## Context

The bands of a `rows` view follow layer order: `rows.rs:232-233` sorts the keys by layer number
descending, then by title (`rows: family`: by family rank). A consumer wants its own band order
for a layered overview. cloudspec's `layers` view of `architectures/groups.yaml` today draws:
`13 actors | 9 composition | 5 workloads (1/4)..(4/4) | 3 scope | block the pack does not have`.
Nothing but `row_key` and that sort reads a layer number, so a reordered list needs no other change
in `rows`. `sides.order` (`manifest.rs:403-415`) is the precedent: listed values first, the others
after them in default order.

## Decisions (proposed)

- P1: a rows view gains `order: [<word>, ...]`, at least one, unique (as `sides.order`). A band's
  word is its title without the number: a layer name (`actors`), a family name (`rows: family`),
  or one of `hubs`, `names no part has`, `no layer`, `no block`, `block the pack does not have`.
  Bands the list names come first in its order; the others follow in today's order. A band that
  wrapped stays contiguous, its `(k/m)` rows together.
- P2: `pack check` warns `view_unknown_band` for a word that is no layer name, family name or fixed
  word of the pack; `view_order_ignored` on nested, matrix, lanes, cards.
- P3: the views made of a view share `order`; a word that names no band of a drill-down view is
  skipped there. The focus view does not take it. Without `order` the scenes are byte for byte as
  before.
- P4: the layer words come from the manifest at run time; the code names none.

## Scope

Derived 2026-11-29 by `story-scoper`.

- **Primary surface:** `crates/metaspec-layout/src/rows.rs:213-241` (`row_key`, `keys`, `band_of`)
  - cited
- **Files:** `crates/metaspec-layout/src/lib.rs` (`ViewSpec`, `From<&View>` `:284-320`, literal
  `:438-459`) - cited; `crates/metaspec-core/src/manifest.rs:471-516` - cited;
  `crates/metaspec-core/src/pack.rs:745-774` and `view_unknown_block` at `:711-724` - cited;
  `crates/metaspec-docs/src/document.rs:371-390` (literal) - cited;
  `schema/metaspec-pack-1.schema.json:546-560`, `schema/metaspec-pack-check-1.schema.json` - cited
- **Also likely:** `spec/domains/documents.yaml:462-500`, `design/metaspec.md`, `CHANGELOG.md`,
  `scripts/acceptance.d/cloudspec-band-order.sh` (new), the same four `ViewSpec` test literals as
  story 1 - inferred
- **Documents:** design and spec model
- **Confidence:** high (the sort is one expression, read at `rows.rs:233`)
- **Would collide with:** any unit editing `ViewSpec` or `View` fields, `pack.rs` view warnings,
  `rows.rs` band keys
- **Safety fact:** the layer number is read only in `row_key`/`keys` of `rows.rs`, so a new order
  changes no later step - `rows.rs:214-241`, unproven (grep of `layer` in rows.rs only)

## Acceptance

- Without `order`, every page and the committed site are byte for byte as before.
- groups.yaml `layers` with `order: [scope, actors]`: the bands read
  `3 scope | 13 actors | 9 composition | 5 workloads (1/4)..(4/4) | block the pack does not have`;
  the wants are the titles of the render without the key, moved by the list.
- Same boxes, same edge ids, same widths of boxes as without the key.
- A word that names no layer is `view_unknown_band`, naming the view and the word.
- `rows: family` with a family word; `hubs` as a word, on a view with hubs.
- `order` on nested or matrix is `view_order_ignored`.
- Unit tests under 5 s on hand-built graphs.

Accepted 2026-11-29 by the coordinator: the proposed decisions P1 onward are taken as written (a consumer gap of the layered overview).

## Decisions in delivery (2026-11-29)

- D344: `order` moves whole bands and changes nothing else; under `wrap_width` each band is cut
  against the band drawn above it, so a band's split into (k/m) rows may differ from the split
  without `order`.
- The layer names of contract blocks are band words; a case with an invented contract block guards
  it, since no fixture pack has contract blocks.
