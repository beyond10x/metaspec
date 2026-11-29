---
format: aep.planning-md/3
id: review-result:pbf-parallel-pass-1
kind: review-result
status: active
title: aep:plan-critic-parallel-safety, pass 1, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

- story:part-block-field — it shares `crates/metaspec-core/src/manifest.rs` and `schema/metaspec-pack-1.schema.json` with story:placement-overlay (both inferred). No `depends_on` edge orders the pair. Neither body names the other, and the "Shared and not ordered by an edge" paragraph lists only story:cloudspec-simulate. Name the pair there with the files as the reason, add an ordering edge, or split the surface so they no longer share it. placement-overlay is a draft that decomposes no epic, and `waves` already puts it in wave 15. Citation: `.engineering/planning/story/part-block-field.md:172`, `.engineering/planning/story/placement-overlay.md:12`, `.engineering/planning/story/placement-overlay.md:16`.

The pairs D71 names are ordered. In the waves the order is view-selectors (17) and matrix-view (16), then part-block-field (18), then focus-pages (19), search-score (20) and search-candidate-space (24).
- **Direct edges:** part-block-field `depends_on` view-selectors and matrix-view. focus-pages, search-score and search-candidate-space each `depends_on` part-block-field.
- **Bodies:** each of those three bodies cites D71 and the shared files (`focus-pages` line 53, `search-score` line 116, `search-candidate-space` line 85). The part-block-field body lists them too, at lines 135-153.
- **Other pairs:** the remaining stories that share files with part-block-field are ordered after it through those edges. They are journey-lanes, focus-sections, region-overview, search-batch-scoring, search-simulate-adapter, the other `search-*` stories and cloudspec-simulate. Their order is sound, but the part-block-field body does not name them. I did not file this, because the edges already prevent a concurrent wave.
- **cloudspec-simulate:** the body calls it "not ordered by an edge", but it is ordered transitively through search-score. That is a wording slip only.
- **Out of scope:** kpi-quality-values and the spec-quality-conformance, spec-quality-drift and spec-quality-page stories belong to other epics and are draft.

What I read: 25 stories and two commands, `aep plan artifact show` and `aep plan artifact waves --kind story`. I also used `aep plan artifact graph` and `list`, `git grep` on the integration tree, and the markdown under `.engineering/planning/story/` for the line numbers.
- **Placement:** part-block-field is cited. The 24 partners were placed by their scope entries from `waves`. Most of those entries are cited, but placement-overlay's are inferred, and I did not tally the rest. None was unplaceable.
- **Reads traced:** 2 acceptance reads traced to a producer in the set, view-selectors and matrix-view, both recorded by `depends_on`. They are the `packs/cloudspec.yaml` check and the manifest and schema reads. The rest read the cloudspec checkout, the fixtures or implemented stories.

What I could not establish:
- **Unlisted callers (not a collision, outside my lane):** the signature change of `graph::read_with_aliases` also touches `crates/metaspec-layout/tests/cases/regions.rs:35` and `regions_hubs.rs:22`. The scope does not list either file, and no other planned story lists them. This is for the scope and design critics.
- **Other branches:** I did not check whether view-selectors or matrix-view on the integration branch add callers of `read_with_aliases`.

```findings
[
{"file":".engineering/planning/story/part-block-field.md","line":172,"category":"parallel-safety","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"story:part-block-field and story:placement-overlay both land on crates/metaspec-core/src/manifest.rs and schema/metaspec-pack-1.schema.json (inferred, from placement-overlay's scope at .engineering/planning/story/placement-overlay.md:12 and :16), no depends_on edge orders them and neither body names the other; the body's 'Shared and not ordered by an edge' paragraph names only story:cloudspec-simulate. Name the pair there with the files as the reason, add an ordering edge, or split the surface; placement-overlay is a draft with no epic and its scope is to be refined"}
]
```
