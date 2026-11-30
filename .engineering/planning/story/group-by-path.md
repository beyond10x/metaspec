---
format: aep.planning-md/3
id: story:group-by-path
kind: story
status: implemented
title: A group's by reads a path and a list of scalars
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
  path: crates/metaspec-core/tests/cases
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
- {from: "proposed", to: "active", at: "2026-11-29T21:36:11Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:34Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A group's by reads a path and a list of scalars

## Context

`by` reads a scalar field only: `lib.rs:596-605` (`group_value`) gives the empty text for a list or
a mapping, and D65 says so ("a part without the field, with a list or mapping in it ... is in the
box `<block>=`", `design/metaspec.md` block groups; `spec/domains/documents.yaml:118-122`).
`pack.rs:1400-1404` accepts a `by` only when a part has that exact key.

A contract need keeps its engines in a mapping of lists: `engines: {required: [..], refused:
[..]}` (`docs/layers/contracts.md:236-237`, read at `crates/cloudspec/src/render/map.rs:293`).
`required` is "engine names of which the binding must pick one; empty means any", so it may hold
several. The ESS compiled model of `blocks/` (ess 0.99.21) names no `engines` field and no
`record_store`; contracts are documents under `contracts/`. The shape is the architecture file's.

Reproduced on an invented document of 8 `record_store` needs (`engines.required` mysql x3,
postgres x3, sqlite x2) and scratch copies of the cloudspec pack, `collapse.groups: [{ block:
record_store, by: <x> }]`:
- `by: engines.required` and `by: engines.required.0`: warning `view_unknown_group_field`, one box
  `record_store=` of 8 parts.
- `by: engines`: no warning, the same single box.
- a scalar `engine: mysql` with `by: engine`: boxes `record_store=mysql`, `=postgres`, `=sqlite`.

## Decisions (proposed)

- P1: `by` is a path: keys joined with `.`, a number segment is a list position (the convention of
  `Marker.path`, `graph.rs`). An exact key containing `.` wins over a path.
- P2: the value: a scalar is its text; a list of scalars is its items joined with `, ` in document
  order (one item is the item, an empty list has none); a mapping, null or empty text has none.
  So `by: engines.required` gives `mysql`, or `mysql, postgres` for a need open to two engines;
  `engines.required.0` gives the first alone.
- P3: one function in `metaspec-core` next to `where_selects` (`manifest.rs:1279`), read by the
  layout (`lib.rs:646-649`) and by `pack check` (`pack.rs:1400-1404`), so the check and the layout
  cannot differ. `view_unknown_group_field` fires when no part of the block resolves the path
  (key present at every segment; an empty list counts as present).
- P4: `cards.summary` keeps the scalar rule (`cards.rs:181` calls `group_value`); the new reader is
  a second function. Default: unchanged.
- P5: D65 is amended: a list or mapping reached by a path gives a value as P2; a part without it
  stays in `<block>=`, titled `<block> (no <by>)`. The box id is `<block>=<value>`; the scene's
  `collapsed.by.field` is the path text.
- P6: `where` stays scalar-only (`manifest.rs:1279-1292`). Not in this story.

## Scope

Derived 2026-11-29 by `story-scoper`.

- **Primary surface:** `crates/metaspec-layout/src/lib.rs:596-605,646-649` - cited
- **Files:** `crates/metaspec-core/src/pack.rs:1288,1393-1458` - cited;
  `crates/metaspec-core/src/manifest.rs:595-603` (`CollapseGroup`) - cited;
  `crates/metaspec-layout/src/cards.rs:181` (shares `group_value`) - cited;
  `schema/metaspec-pack-1.schema.json:604` - cited; `spec/domains/documents.yaml:118-122` - cited;
  `design/metaspec.md` (block groups, D65) - cited
- **Also likely:** the helper beside `where_selects` in `manifest.rs`;
  `crates/metaspec-layout/tests/cases/groups.rs`, `groups_adversary.rs`;
  `crates/metaspec-core/tests/cases/block_field_adversary.rs`, `fixtures.rs` (both name
  `view_unknown_group_field`); `CHANGELOG.md`;
  `scripts/acceptance.d/cloudspec-group-path.sh` (new) - inferred
- **Documents:** design D65, spec model, schema text
- **Confidence:** high (read, and reproduced on three `by` forms)
- **Would collide with:** only docs files other units edit; no running unit touches `lib.rs`
  groups, `collapse_warnings` or `CollapseGroup`
- **Safety fact:** a `by` that is a plain key resolves to the same text as today for a scalar, so
  existing groups keep their ids - `lib.rs:598-605`, unproven

## Acceptance

- A scalar `by` gives the box ids and counts it gives today on every cloudspec page (bytes
  unchanged for views without a path).
- A scratch pack holding `fixtures/render/shop.yaml` with `in` removed from its needs and two more
  `key_value_store` needs (`engines.required` `[valkey]` x2 and `[memcached]`), `by:
  engines.required`: the box `key_value_store=valkey` holds the parts `yq` lists with that first
  engine; the single `memcached` part stays a plain part.
- A need with `required: [valkey, memcached]` is in the box `key_value_store=valkey, memcached`.
- `by: engines.required` raises no `view_unknown_group_field`; `by: engines.nope` still does.
- A part without the path is in `<block>=`, titled `<block> (no engines.required)`.
- `cards.summary` bytes unchanged.
- Unit tests under 5 s.

Accepted 2026-11-29 by the coordinator: the proposed decisions P1 onward are taken as written (a consumer gap of the layered overview).

## Decisions in delivery (2026-11-29)

- D357: a list position segment is plain ASCII digits equal to the position, as `Marker.path`
  writes it; `+0` and `01` name no position (on a mapping they stay keys).
- D358 (amends P2): a list of scalars is a set: its items are deduplicated and sorted by text before
  they make the group value, so the same engines in another order share one box.
- D359: a group's identity is its sorted item list; the title joins the items with `, `, and the box
  id encodes the items so that two lists with the same joined text stay two boxes.
- D359a: the row `group-path:scalar` checks membership both ways, with `by` read from the manifest.
