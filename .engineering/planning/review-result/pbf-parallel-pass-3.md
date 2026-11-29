---
format: aep.planning-md/3
id: review-result:pbf-parallel-pass-3
kind: review-result
status: active
title: aep:plan-critic-parallel-safety, pass 3, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
approve

Revision 9 adds no file overlap that the plan leaves unstated or unordered.

**What changed in revision 9, and why it adds no overlap**

- **Block-less copy rows.** `field:aliased_on_page` and `field:aliased_on_page_default_field` build their copy at run time. It goes in `$work/noblock/architectures/groups.yaml`, with `$work/noblock-field.yaml`, `$work/noblock-default.yaml` and the page directories beside it. Nothing new is written into the repository. The only repository file the rows edit is `scripts/acceptance.sh`, and the scope lists it at `.engineering/planning/story/part-block-field.md:50` (inferred, unchanged since revision 8, which I approved).
- **Stories that also change `scripts/acceptance.sh`.** I took these from the `waves` collision list and the scope lines.
  - Implemented: `cloudspec-manifest`, `cloudspec-warnings`, `extends-inherits`, `part-block-aliases` and `kpi-quality-catalogue-shape`. The rows read `alias_counts`, `$work/extending.yaml` and `cloud-aliases.data`, which these stories already wrote, so no producer is missing.
  - `story:focus-pages` is named and ordered after this story by `depends_on` (`part-block-field.md:194`, `focus-pages.md:15`).
  - `story:cloudspec-simulate` is named. It is ordered through `search-score`, which has `depends_on: story:part-block-field` (`search-score.md:14`, `cloudspec-simulate.md:13`). The body states the section split at `part-block-field.md:209-212`.
  - `story:kpi-quality-values` is draft and not named. It was already unfiled in pass 2, and the new rows don't change that.
- **`story:search-candidate-space`.** The new scope line and the two tests land in `crates/metaspec-core/tests/cases/search_space.rs`, which is in that story's scope. No other story lists that file. This story does not touch it.
  - The one shared source file is `graph.rs`. Both bodies state it (`part-block-field.md:201-207`, `search-candidate-space.md:103`). The edge `depends_on: story:part-block-field` is at `search-candidate-space.md:12`.
  - The D76 text is consistent on both sides.
- **New files.** This story creates none that another story also creates. The baseline fixture files under `fixtures/expected/harbor/` and `fixtures/expected/orchard/` were already in revision 8. `fixtures/expected/space` belongs only to `search-candidate-space`.
- **Reader beside producer.** The row `field:aliased_on_page` reads `packs/cloudspec.yaml` (`blocks.field` and the aliases) and the cloudspec checkout. This story writes the first itself, and the checkout is outside the set. No other story in the set produces what these rows read.

**What I read:** `story:part-block-field` at revision 9, the uncommitted diff of `story:search-candidate-space`, the scope and `depends_on` lines of 11 other stories, and `review-result:pbf-parallel-pass-2`. The commands were `aep plan artifact show`, `aep plan artifact list --kind story`, `aep plan artifact waves --kind story`, `git diff` and `grep`. Part-block-field's surface: 12 of 20 scope entries cited, 8 inferred, none unplaceable. I traced 3 acceptance reads to a producer in the set (the `kpis`-free `packs/cloudspec.yaml` read, the alias map and the `extending.yaml` setup). All 3 come from implemented stories, and `depends_on` records the ordering of the draft ones.

**What I could not establish, or that is outside the verdict**

- **Carried over from pass 2, not filed:** `story:kpi-quality-values` shares `scripts/acceptance.sh`. It has no edge to this story and no mention in the body. The waves order it earlier than this story. I did not file it in pass 2, and revision 9 does not change that.
- **Outside my lane:** `story:search-candidate-space` is `active` but now `depends_on` a draft story. Whether it can start before `part-block-field` lands is a sequencing and design question.
- **Not checked:** the line numbers in the `scripts/acceptance.sh` rows ("after the `alias_row` lines", "before `alias_counts`"). I did not check them against the file. That belongs to the acceptance critic.

```findings
[]
```
