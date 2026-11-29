---
format: aep.planning-md/3
id: review-result:pbf-design-pass-1
kind: review-result
status: active
title: aep:plan-critic-design, pass 1, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

The set is acyclic and the manifest syntax and the `format.json` decision hold. Two warnings: a seam with `story:search-candidate-space`, and a drift row that checks less than the decision claims.

- `story:search-candidate-space` — its body reads only a marked `block` and its acceptance tests only that, while `story:part-block-field` hands it the marked word of every listed field. `story:part-block-field` says that sibling "reads the word of every listed field through `unmark`, so a marked `kind` works too". After `cloudspec-architecture/2`, a parts word is `kind`, so the marked places in cloudspec architectures are `kind`. Until the sibling says so, nobody owns marked-word reading across `blocks.field`. Citations: `.engineering/planning/story/search-candidate-space.md:63`, `.engineering/planning/story/part-block-field.md:168-171`. The fix is a line in the `story:search-candidate-space` scope and acceptance. The edge `search-candidate-space depends_on part-block-field` already exists.
- `story:part-block-field` — the drift row that justifies not reading `format.json` checks less than the decision claims. It compares the kind set with the alias keys and block names, so `volume` aliased to `workloads` passes. The first row also lists the seven aliases verbatim, so the check is circular. At c095b53 `format.json` nests kinds under their block (`blocks.workloads.kinds`, `blocks.resources.kinds`). The row should check that each alias target equals that parent block, by `jq`. Citations: `.engineering/planning/story/part-block-field.md:132` and `:246-247`.

What held:
- **Edges.** The `depends_on` and `blocks` edges among stories, epics and blockers have no cycle (`tsort` on 151 edges). The new edges all point backwards in time. `part-block-field` depends on `view-selectors` and `matrix-view`. `focus-pages`, `search-score` and `search-candidate-space` depend on it.
- **Serialising chain.** The edges to `view-selectors` and `matrix-view` have written shared-file reasons (`manifest.rs`, the schema, `design/metaspec.md`), so this is the order-versus-split trade-off. I do not ask to drop them.
- **Surface ownership.** `graph.rs:216` and `Part.fields` are owned by this story, then by `story:search-candidate-space` through an edge. `packs/cloudspec.yaml` is shared with `story:cloudspec-simulate`, which is ordered after it through `search-score`. The body says "not ordered by an edge", which is true only of a direct edge.
- **Manifest syntax.** `blocks.field` sits next to `blocks.aliases`, which already holds the document-side words. `Blocks` is inherited whole under `story:extends-inherits`, and the story keeps that. The cost is one field list per pack, shared by every document class, the same limit `aliases` has. Writing `blocks` without `field` resets it to the default, and a test covers that. `kind` stays in `Part.fields` and `Part.kind`, so `where` selectors work. `block` leaves `fields` only when it is listed, as today.
- **Callers.** Only `pack.rs:987` and `document.rs:127` call `read_with_aliases` in production code, and both have the manifest in hand, so no production caller misses `field`.
- **Decision.** Not reading `format.json` in metaspec code is sound. The manifest is where packs state words, and a second pack would otherwise need a second reader. The story's `field: [block, kind]` and seven aliases match `format.json` at cloudspec c095b53. The one flaw is the second finding above.

What I read: 1 draft story plus `view-selectors`, `matrix-view`, `focus-pages`, `search-score`, `search-candidate-space`, `graph.rs`, `pack.rs`, `manifest.rs`, `check-vocabulary.sh` and cloudspec's `format.json` at c095b53. I ran `aep plan artifact show`, `relations`, `graph` and `validate` (valid). I walked 151 `depends_on` and `blocks` edges across the whole store, not just the set. I traced 6 acceptance reads to a producer in the set, and an edge records all 6, directly or through the chain: harbor and orchard goldens, `packs/cloudspec.yaml` aliases, inherited `blocks`, and the `kpis` section.

What I could not establish:
- Out of my lane: `read_with_aliases` gains a parameter, but its test call sites `crates/metaspec-layout/tests/cases/regions.rs:35` and `regions_hubs.rs:22` are missing from the story's Surfaces. That belongs to the scope and parallel-safety critics.
- Out of my lane: row 2 (every part has the block its first listed field names) does not say how it computes the expected block.
- Unease, not a finding: `view-selectors`, `matrix-view` and this story share `manifest.rs`, the schema and `design/metaspec.md`. The edges serialise them, which is reasonable but costs parallelism.

```findings
[
{"file":".engineering/planning/story/search-candidate-space.md","line":63,"category":"design","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the body reads only a marked `block` while story:part-block-field assigns it the marked word of every field in `blocks.field` (part-block-field.md:168-171), so after cloudspec-architecture/2, where the word is `kind`, no item owns reading a marked listed field; the scope and acceptance must name the listed fields"},
{"file":".engineering/planning/story/part-block-field.md","line":246,"category":"design","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the drift row that justifies not reading format.json compares only the kind set with the alias keys and block names, so a kind aliased to the wrong block passes and the claim at :132 that it catches drift is only half true; compare each alias target with the block that holds the kind in format.json blocks/kinds"}
]
```
