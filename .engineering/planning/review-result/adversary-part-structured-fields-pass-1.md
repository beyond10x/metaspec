---
format: aep.planning-md/3
id: review-result:adversary-part-structured-fields-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:part-structured-fields
relations:
- reviews: story:part-structured-fields
revision: 1
---
# aep:adversary, pass 1, story:part-structured-fields


unit: story:part-structured-fields, uncommitted worktree on cab601a
verdict: CONFIRMED
cases: executed 593→594, red 1
origin: introduced 5 / pre-existing 1 / undecided 0

Case added: `crates/metaspec-layout/tests/cases/part_fields_adversary.rs`, test `part_fields_adversary_a_group_edge_of_added_links_only_is_drawn_as_added`: one class with `refs: [{field: zz_to}]` and a view that collapses groups of block `zz_lima`, two members naming `zz_t`. Asserts the folded edge keeps `added_by` in the `rows` and `nested` layouts. Red: the folded edge lost `added_by` (left None, right Some("zz_to")); the folded link is built with `added_by: None` at `crates/metaspec-layout/src/lib.rs:801`. Suite: 594 run, 593 passed, 1 failed.

Findings:
- F1 `crates/metaspec-layout/src/lib.rs:801`: an edge folded for a group from added links only loses `added_by`. No pack combines `refs` with group collapse today.
- F2 `scripts/acceptance.d/cloudspec-part-fields.sh:36`: `fields:tables-rows` reads its table list from the pack file under test; with Routes and Devices removed it reads 10 = 10 where the acceptance wants 15.
- F3 `scripts/acceptance.d/cloudspec-part-fields.sh:48`: the row's wants skip a `via` that is a marked `{value, vary}` or a number, which D200 reads as text.
- F4 `schema/metaspec-graph-1.schema.json:44`: `added_by` is still described as the default of the pack that added the link.
- F5 `crates/metaspec-docs/src/documents.rs:254`: the docs class index's links column counts added links (model-gateway 5 where cloudspec counts 4).
- F6 `crates/metaspec-docs/src/kpis.rs:74`: a mapping cell of a focus-page table is written as JSON text (`{"order":"fifo"}`).
- F7 `crates/metaspec-layout/src/nested.rs:381` (pre-existing): a link from a container to a part inside it is drawn as a 6-unit stub with its label up to 62 units away; every cloudspec added link has this shape, and orgspec's `director->board` draws the same way with an own link.

Attacked and could not break: field forms of `refs`, values of the target (empty, list, mapping, marked), self links, `#n` ids, adapter subject checks, search places and edits, docs page marked places, quality and KPI measures, `pack words`, mixed lists, missing columns, HTML and Markdown escaping, byte-for-byte output of orgspec, agenticspec and orchard, the trust digest, the row file without `refs`.

```findings
[
{"file":"crates/metaspec-layout/src/lib.rs","line":801,"category":"contract-drift","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"an edge folded for a collapsed group from links a ref added gets added_by None, so it is drawn as a link the document writes, against D200's \"each scene draws them as added links\""},
{"file":"scripts/acceptance.d/cloudspec-part-fields.sh","line":36,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"fields:tables-rows takes its tables from packs/cloudspec.yaml and passes 10/10 with the Routes and Devices tables removed, where the acceptance wants 15 (10, 3, 2)"},
{"file":"scripts/acceptance.d/cloudspec-part-fields.sh","line":48,"category":"acceptance","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"pf_entries drops a via that is a marked {value, vary} or a number, which D200 reads as a link, so the via rows would go red on a correct implementation"},
{"file":"schema/metaspec-graph-1.schema.json","line":44,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the graph format still describes added_by as the default of the pack that added the link, not the field of the class's refs entry"},
{"file":"crates/metaspec-docs/src/documents.rs","line":254,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the docs class index's links column counts added links (model-gateway 5, cloudspec 4), against D202's reading that an added link is no link of the pack"},
{"file":"crates/metaspec-docs/src/kpis.rs","line":74,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a mapping cell of a focus-page table is written as JSON text, e.g. guarantees {\"order\":\"fifo\"} in cloudspec's Provides table"},
{"file":"crates/metaspec-layout/src/nested.rs","line":381,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"a link from a container to a part inside it is drawn as a 6-unit stub with its label up to 62 units away, the shape of every cloudspec added link"}
]
```
