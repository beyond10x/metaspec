---
format: aep.planning-md/3
id: review-result:pbf-scope-pass-1
kind: review-result
status: active
title: aep:plan-critic-scope, pass 1, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
Needs-revision.

The epic never promises the field list. Its Outcome has one bullet for aliases (D41) and none for reading a part's block word from `kind` as well as `block`. The story's own Order section ties it to D70 and D71, but neither appears in the epic. The epic's Context and "Found" sections also describe parts as writing `block` only. That is the gap the need asked me to flag.

The rest of the need is claimed. The story delivers `blocks.field` as one name or an ordered list, with first present wins and a default of `[block]`. It declares the kind→block mapping as `blocks.aliases` in `packs/cloudspec.yaml`, with `service`, `process`, `agent`, `frontend`, `snippet` and `ess_system` to `workloads`, and `volume` to `resources`. Dropping `block` for format 2 is explicitly left to a later change.

The story drafts two things beyond the need. Both warn rather than block:
- **`format.json` drift row:** one acceptance row compares `format.json` `blocks/kinds` against the alias keys with `jq`. The need asks only that the mapping be declared in the manifest. The story argues for it as a drift guard, but no sentence in the epic or the need asks for it.
- **Block-word scoping:** the word is taken from the first listed field that reads as one word, and a mapping or list value is passed over. The need says only "first present wins", so this is a narrowing choice the epic does not state.

The graph shows nothing else claiming this outcome. A grep for `blocks.field`, `block_field` and `D70` finds only this story. I did not count promises separately. The three need parts are the field list, the alias mapping in the cloudspec pack, and reading both forms. All three trace to the story, and the epic carries none of them.

Not established: whether the format-2 row's "written when the sha is adopted" deferral is acceptable. That belongs to the acceptance critic. I also did not judge the dependency edges, which belong to the design and parallel-safety critics.

```findings
[
{"file":".engineering/planning/epic/cloudspec-pack.md","line":17,"category":"scope","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the Outcome has no bullet promising that a part's block word is read from `block` or `kind` (blocks.field: [block, kind], D70, first present wins, kind-to-block mapping in blocks.aliases of packs/cloudspec.yaml), so story:part-block-field decomposes an outcome the epic never states; add one bullet naming story:part-block-field after the story:part-block-aliases bullet"},
{"file":".engineering/planning/story/part-block-field.md","line":140,"category":"scope","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the acceptance row that compares format.json blocks/kinds with the alias keys by jq is a drift guard the need does not ask for (the need is that the mapping is declared as blocks.aliases); drop it or have the epic name it as a promise"},
{"file":".engineering/planning/story/part-block-field.md","line":63,"category":"scope","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the word-taking rule passes over a field whose value is a mapping or list, which narrows 'first present wins' beyond what the need states; record it as the drafter's decision or drop it"}
]
```
