---
format: aep.planning-md/3
id: review-result:pbf-parallel-pass-2
kind: review-result
status: active
title: aep:plan-critic-parallel-safety, pass 2, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
approve

I found no collision between `story:part-block-field` and another open story that its body leaves unstated or unordered. I read its body at revision 8.

**Pass-1 findings**

- **Resolved: `story:placement-overlay` shares `manifest.rs` and the schema, with no edge and no mention.** The edge now exists as `- depends_on: story:part-block-field` at `.engineering/planning/story/placement-overlay.md:10`. The body names the pair, with the files as the reason, at `.engineering/planning/story/part-block-field.md:182` and `:193-194`. `aep plan artifact waves` now puts placement-overlay in wave 20 and part-block-field in wave 18. The edit to placement-overlay is uncommitted in the working tree, but `aep plan artifact show story:placement-overlay` already prints the edge.
- **Resolved, wording: "cloudspec-simulate not ordered by an edge".** It now reads "Shared, ordered through story:search-score" at `part-block-field.md:200-203`. `cloudspec-simulate` has `depends_on: story:search-score`, and `search-score` has `depends_on: story:part-block-field`. The other pass-1 pairs are unchanged: view-selectors and matrix-view are `depends_on` edges, and focus-pages, search-score and search-candidate-space each depend on part-block-field.
- **Resolved, unlisted callers.** The scope now lists `crates/metaspec-layout/tests/cases/regions.rs` and `regions_hubs.rs` (lines 29-32), and line 122 names both callers.
- **Resolved, other branches.** I ran `git grep read_with_aliases` in the `matrix-view` and `view-selectors` trees. Neither adds a caller beyond `pack.rs`, `document.rs`, the two core tests and the two layout tests. The signature change reaches no new site.

**Overlap with the other open stories**

I compared the 20 scope paths against every other story. All open stories that share a file and are named, or ordered through an edge, are ordered after part-block-field:
- The ones the body names are matrix-view, view-selectors, focus-pages, search-score, search-candidate-space, placement-overlay and cloudspec-simulate.
- The ones it leaves unnamed are journey-lanes, focus-sections, region-overview, search-simulate-adapter, search-batch-scoring and the other `search-*` stories. They `depends_on` a named successor, so a wave cannot hold them beside part-block-field. Pass 1 judged these the same way.
- `CHANGELOG.md` is shared with many stories. Every one of them is edge-ordered.

**What you read:** 1 story body, the pass-1 report, the scope and `depends_on` lines of 38 other stories, and the files changed in the `matrix-view` tree. The commands were `aep plan artifact show story:part-block-field`, `aep plan artifact show story:placement-overlay`, `aep plan artifact waves --kind story`, `git grep` and `git diff --name-only`. Part-block-field's surface is cited in 12 of its 20 scope entries. I placed all 38 partners from their scope entries, with none unplaceable. I did not count their cited and inferred entries one by one. I traced 2 acceptance reads to a producer in the set: the `packs/cloudspec.yaml` check and the manifest and schema reads. Both go to view-selectors and matrix-view, and `depends_on` records both.

**What I could not establish, or that I noticed outside the verdict**

- **Not filed, same call as pass 1:** `story:kpi-quality-values`, `story:spec-quality-conformance` and `story:spec-quality-drift` are drafts in other epics. Each cites `manifest.rs` and the schema. `kpi-quality-values` also cites `scripts/acceptance.sh`. No edge links them to part-block-field and no body names it. Waves 9, 11 and 13 put them before part-block-field's wave 18. I did not file this because they are other epics and the waves already serialize them. If you want every sharing story named in the body, add them to the `Surfaces` list.
- **Wording slip:** `part-block-field.md:195` says search-candidate-space shares `spec/domains/documents.yaml`. Part-block-field does not change that file (`:93` says "unchanged"), and its scope does not list it. It is harmless, since graph.rs is the real overlap.
- **Incomplete list, not a collision:** the "Before it, sharing files" list at `:183-187` omits files that the matrix-view tree already changes: `document.rs`, `pack.rs`, `crates/metaspec/tests/main.rs`, `CHANGELOG.md` and `fixtures/manifests`. The edge orders them.
- **Stale line anchors after matrix-view lands:** in the `matrix-view` tree the `read_with_aliases` call in `pack.rs` is at `:1014`, not `:987`. The body's `pack.rs:987-991`, `manifest.rs` and `design/metaspec.md` line numbers will shift, so the implementor should re-grep.

```findings
[]
```
