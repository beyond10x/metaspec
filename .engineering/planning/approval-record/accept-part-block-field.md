---
format: aep.planning-md/3
id: approval-record:accept-part-block-field
kind: approval-record
status: draft
title: The coordinator accepted story:part-block-field of epic:cloudspec-pack
relations:
- decides: story:part-block-field
revision: 1
---
# The coordinator accepted story:part-block-field of epic:cloudspec-pack

cloudspec's architecture documents name a part's kind in a field `kind`, and the kind words map to
cloudspec's blocks. metaspec read the block word from the field `block` only. story:part-block-field
lets a manifest name the field, or an ordered list of fields, that carries the block word
(`blocks.field`, default `[block]`), and `packs/cloudspec.yaml` writes `field: [block, kind]` with
`blocks.aliases` for the kind words. The epic's Outcome gained the bullet for it.

Story acceptance is delegated to this repository's coordinator by the operator session
(2026-11-28, "decide yourself from now on and report it as decided").

The plan-critic panel approved it: review-result:pbf-scope-pass-2,
review-result:pbf-design-pass-3, review-result:pbf-parallel-pass-3 and
review-result:pbf-acceptance-pass-5. The earlier passes are recorded as
review-result:pbf-<lane>-pass-<n>.

Decisions the coordinator took on the critics' findings: D70 (`blocks.field: [block, kind]`, the
first listed field the part has wins), D71 (order: after story:matrix-view, before
story:focus-pages, story:search-score, story:search-candidate-space and story:placement-overlay),
D72 (an acceptance row checks each alias target against the parent block in cloudspec's format
file; metaspec itself reads no pack format file), D73 (a mapping or list field value is passed
over), D74 (an acceptance row renders a copy of a cloudspec architecture with `block` removed from
parts that have `kind`, so it fails without `blocks.field`), D75 (single-outcome tests; rows that
hold before the work are labelled regression guards), D76 (in story:search-candidate-space a marked
word in a listed field counts as that field's word in listed order; that story's body gained the
rule and a test).
