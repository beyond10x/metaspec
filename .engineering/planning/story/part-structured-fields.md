---
format: aep.planning-md/3
id: story:part-structured-fields
kind: story
status: implemented
title: Structured part fields are drawn, not shown as text
summary: provides.via becomes a drawn link; provides, routes and devices get focus-page tables (D200-D202).
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:dropped-keys-findings
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/part_fields.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec-docs/src/md.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/part_fields_adversary.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/tests/part_fields
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected
- confidence: cited
  path: fixtures/manifests/harbor.yaml
- confidence: cited
  path: fixtures/packs/harbor/charts
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-document-1.schema.json
- confidence: cited
  path: schema/metaspec-graph-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-part-fields.sh
- confidence: cited
  path: scripts/acceptance.sh
- confidence: cited
  path: spec/domains/documents.yaml
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:10:10Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-29T13:10:10Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-29T14:37:35Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Structured part fields are drawn, not shown as text

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112, counted again on
cloudspec main 7cc0c24 (23 architectures, 88 broken). Format /2 fields of cloudspec appear only as
JSON text in the Fields column and the hover title:

- `provides: [{contract, via: <part>.<port>}]` on a group: 2 entries in 2 architectures (2 in
  broken), e.g. `architectures/model-gateway.yaml` (`llm` provides `model_endpoint/1` via
  `gateway.models`). `via` names a part and a port and is drawn as nothing: `llm` has no link to
  `gateway`, so `gateway` is not on `llm`'s focus page.
- `provides: [{contract, port, guarantees?}]` on a workload: 10 entries in total on 10 parts of 4
  architectures.
- gateway `routes: [{model, upstream, upstream_model?}]`: 3 entries, 1 part; `upstream` names a
  port, not a part.
- part `devices: [{kind, count, memory?, optional?}]`: 2 entries on 2 parts.

No manifest mechanism turns a part field into a link today (`contain` nests, `blocks.field` reads
the block word, `link_when_contains` types a finding's subject); `Link.added_by` exists and the
generic reader sets it nowhere. `tables` exist only on `records/1`.

## Decisions (2026-11-29)

- D200: a `parts-links/1` class gains `refs: [{ field, carries?, split? }]`. `field` is `<name>`
  or `<name>[].<key>`, any other form refuses the manifest. Each value makes a link from the
  holding part to the part the text names (before the first `split`, the whole text without);
  `carries` names a sibling key whose value is the link's `carries`; the link's fields are the
  record's other keys. A name no part has is a ghost end. The link's `added_by` is the
  declaration's `field`, so it is drawn as an added link. A marked `{value, vary}` target is read
  as its value.
- D201: `tables` are allowed on `parts-links/1`, with `at` naming a part field: a part whose field
  holds a non-empty list of records gets one table of those rows on its focus page, nothing
  otherwise. The document page, the Fields column and the hover title stay as they are, so a pack
  without `refs` or `tables` draws byte for byte as before.
- D202: the link-count rows of the acceptance (`examples:parts-links`, `broken:parts-links`)
  compare only links without `added_by` with cloudspec's own links.
- `packs/cloudspec.yaml` declares `refs: [{field: "provides[].via", carries: contract, split: "."}]`
  and tables Provides, Routes and Devices on both drawn classes. No pack word in the code.

## Scope

Primary surface `crates/metaspec-core` (manifest and graph reader) with
`schema/metaspec-pack-1.schema.json`: `manifest.rs` (`DocumentClass`, `Table`), `graph.rs`
(`read_found`'s link loop), `metaspec-docs/src/document.rs` (`DocumentPage`, `focus_pages`),
`metaspec-docs/src/documents.rs` (`focus_page`, `table_rows`), `metaspec/src/page.rs` (`focus`),
`schema/metaspec-document-1.schema.json`, `packs/cloudspec.yaml`, `scripts/acceptance.sh`, a new
`scripts/acceptance.d/cloudspec-part-fields.sh`, tests in the three crates, a fixture class in
`fixtures/manifests/harbor.yaml`, `design/metaspec.md`, `spec/domains/documents.yaml`,
`CHANGELOG.md`. Collides with any unit touching `DocumentClass`, the pack schema, the graph
reader's link loop or the focus page writers.

## Acceptance

On cloudspec main 7cc0c24 or later, with wants read with yq from cloudspec's files:

- `fields:via-links`: links with `added_by` over all pages of both classes equal the `provides[]`
  entries with `via` (4 at 7cc0c24: 2 and 2).
- `fields:via-ends`: on the example pages each derived link's `from`, `to`, `carries` and
  `fields.via` equal the holder, the text before the first `.`, the contract and the `via` text
  (2 of 2).
- `fields:via-drawn`: edges with `added_by` in the default scene of the example pages (2).
- `fields:focus-neighbour`: the focus page of `llm` in `model-gateway` holds 3 parts and 2 links
  (2 and 1 before).
- `fields:tables-rows`: table rows over every focus page of the examples equal the entries of
  `provides`, `routes` and `devices` over their parts (15: 10, 3, 2).
- `fields:other-links-unchanged`: `examples:parts-links` and `broken:parts-links` stay equal with
  D202, and the orgspec and agenticspec pages hold 0 derived links.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D213: an edge folded for a collapsed group keeps `added_by` when every link rolled into it has
  the same one.
- D214: `fields:tables-rows` names `provides`, `routes` and `devices` itself and checks each
  count, so a table dropped from the manifest turns it red; the `via` rows read a marked or
  numeric `via` as text.
- D215: the docs class index's links column counts the document's own links only.
- D216: a mapping cell of a focus-page table is written as the Fields column writes it.
- A link from a container to a part inside it drawn as a stub is pre-existing and filed as
  story:container-member-links.
