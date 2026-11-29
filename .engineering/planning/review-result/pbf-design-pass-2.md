---
format: aep.planning-md/3
id: review-result:pbf-design-pass-2
kind: review-result
status: active
title: aep:plan-critic-design, pass 2, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

- `story:search-candidate-space` — the marked-word line gives no rule for choosing between a marked listed field and a plain one, and its acceptance tests only a marked field with no earlier field present. `story:part-block-field` passes over a mapping, so a marker in the first listed field falls through to the next. `story:search-candidate-space` then reads a marker as the word. For `[block, kind]` with `block: { value, vary }` and a plain `kind`, nothing says which one gives the block. The body says only "when that field is the one the word is read from". The fix is to add, to the scope and acceptance of `story:search-candidate-space`, that a marker in a listed field counts as that field's word in the listed order, plus a test with a marked first field and a plain second field. The edge `search-candidate-space depends_on part-block-field` already records the order. — `.engineering/planning/story/search-candidate-space.md:83`, `:124`; `.engineering/planning/story/part-block-field.md:195-199`

Pass-1 findings:

1. Marked-word ownership, `story:search-candidate-space`: **resolved in the main**.
   - Evidence: the scope now carries the line "A marked word is read in every field `blocks.field` lists…" (`search-candidate-space.md:83`).
   - Evidence: the acceptance adds `search_space_marked_word_in_a_listed_field` (`:124`).
   - Evidence: a D71 line records the shared `graph.rs` and the `depends_on` (`story:search-candidate-space` D71 line, `Shared files` section).
   - What remains is the selection-order case in the finding above.
2. Drift row compared only the kind set: **resolved**.
   - Evidence: `part-block-field.md:312` now compares each alias target with the parent block in `format.json` (`$a[0][.kind] != .block`).
   - Evidence: `:313` requires every kind to be an alias key or a block name.
   - Evidence: the row states that `volume` aliased to `workloads` exits 1.
   - Evidence: the circular seven-alias list is gone.
3. "Not ordered by an edge" said about `story:cloudspec-simulate`: **resolved**.
   - Evidence: the Surfaces section now reads "Shared, ordered through story:search-score" for `packs/cloudspec.yaml` and `scripts/acceptance.sh`, in separate sections of one file.
   - Evidence: the graph has `story:cloudspec-simulate -> story:search-score` and `story:search-score -> story:part-block-field`.

Cycles, ordering and ownership:
- **Cycle:** none, by `tsort` over the `depends_on` and `blocks` edges.
- **New edges:** `part-block-field` needs `view-selectors` and `matrix-view`. `focus-pages`, `search-score`, `search-candidate-space` and `placement-overlay` need `part-block-field`. All point one way.
- **Shared-file edges:** `view-selectors` and `matrix-view` share `manifest.rs`, the schema, `design/metaspec.md` and `tests/cases/manifest.rs`, and the body says so. This is the trade-off of keeping the order versus splitting the shared files. It is not a finding.
- **Later stories:** `journey-lanes`, `focus-sections` and `region-overview` reach `part-block-field` through `focus-pages`. `search-batch-scoring` and `search-simulate-adapter` reach it through `search-score`.
- **Surface owners:** `graph.rs:216` and `Part.fields` go from this story to `story:search-candidate-space` through an edge. The `blocks` section of `packs/cloudspec.yaml` is this story's; the `kpis` section is `cloudspec-simulate`'s.

What I read: 9 artifacts (`part-block-field`, `search-candidate-space`, `placement-overlay`, `matrix-view`, `focus-pages`, `search-score` and `view-selectors` via grep, `cloudspec-simulate`, plus the pass-1 result), and ten other open stories by grep.
- **Commands:** `aep plan artifact show`, `relations`, `graph` and `validate` (valid).
- **Edges:** I walked 152 `depends_on` and `blocks` edges across the whole store, not only the set.
- **Reads traced:** 7 acceptance reads traced to a producer in the set, 6 with an edge:
  - fixture manifests and pages from `matrix-view`;
  - the `view-selectors` schema and manifest changes;
  - `search-candidate-space` reading `blocks.field`;
  - the `blocks` section of `packs/cloudspec.yaml` read by the `kpis` and `cloudspec-simulate` rows;
  - the aliases from `part-block-aliases` and the inherited `blocks` from `extends-inherits`, both implemented;
  - cloudspec's `format.json`, which is outside the set.

What I could not establish:
- Out of my lane (scope and parallel-safety): `part-block-field.md:195` and the D71 line in `search-candidate-space` say the two stories share `spec/domains/documents.yaml`. This story's own text says the `Part -> Block` entry in that file is unchanged (`:93`), and its Surfaces never list the file.
- Out of my lane (parallel-safety): `kpi-quality-values`, `spec-quality-conformance` and `spec-quality-drift` also edit `manifest.rs` and the schema. They have no ordering edge to this story. They write different sections, so I note it only.
- Out of my lane (acceptance): the `jq` row reads `$work/cloud-aliases.data`, and the story does not say which command in `scripts/acceptance.sh` writes that file.

```findings
[
{"file":".engineering/planning/story/search-candidate-space.md","line":83,"category":"design","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the marked-word line gives no rule for a marked listed field against a plain one, and the acceptance tests only a marked field with no earlier field present; part-block-field passes a mapping over to the next field, so with [block, kind], a marked block and a plain kind nothing says which gives the block; add that a marker counts as that field's word in listed order, with a test of a marked first field and a plain second field"}
]
```
