---
format: aep.planning-md/3
id: review-result:pbf-acceptance-pass-4
kind: review-result
status: active
title: aep:plan-critic-acceptance, pass 4, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

**Pass-3 finding: resolved.**
- The draft now copies the blocks directory: `cp -R "$cloud/$bp" "$work/noblock/$bp"` (`.engineering/planning/story/part-block-field.md`, in the `field:aliased_on_page` row).
- `pack.rs:272-276` (a manifest with its own `blocks` inherits none) and `pack.rs:476` (`blocks.path` read in the manifest's own pack directory) no longer refuse. `$work/noblock/blocks` now exists, so `blocks_missing` does not fire.
- The checkout at c095b53 has `<private path>`, with no symlink under it. The `ess-inputs.yaml` `specification` entries are all relative paths inside it, which is what `pack.rs:866-875` reads.
- The row also renders only `groups.yaml`, as the existing `$work/extending` row in `scripts/acceptance.sh:440-446` already does. That row's `trust` step is not needed, because the row reads only the graph.
- The `yq` copy leaves 32 `block`-less parts (stdout only). The kinds are `service` 27, `volume` 1, `human` 2, `http_api` 1 and `smtp` 1.
- The mapping-value tests now use `{ zz_key: zz_word_a }`, which closes the out-of-lane note I carried from pass 3.

**`field:aliased_on_page` fails before the work and passes after.**
- Before the work, `packs/cloudspec.yaml` has aliases only for `group`, `node_pool` and `endpoints`. None of the five kinds in the copy is one of those keys, so the count of aliased parts is 0 and the row fails on "above 0". `blocks.field` is also unread, so the page count is 0.
- After the work, the aliases include `service` and `volume`, so 28 parts qualify. `field: [block, kind]` gives them their block on the page, and the counts are equal.

**New finding, `field:aliased_on_page_default_field`.**
- The row claims it "holds before and after the work". It does not hold before. Its second condition, "the count of such parts in the copy is above 0", uses the alias keys of `$work/cloud-aliases.data`.
- Before the work, that file has no `service` or `volume` key, so the count is 0 and the row fails.
- It runs, but the before-state it describes is wrong. The fix is to say it fails before the work on the "above 0" count and passes after, or to count the copy's parts from a mapping that does not depend on the manifest.

```
story:part-block-field — field:aliased_on_page_default_field says "This row holds before and after the work", but its "count of such parts in the copy is above 0" reads the alias keys of cloud-aliases.data, which before the work have no kind key, so the row fails before the work — .engineering/planning/story/part-block-field.md:382
```

What I read: 2 artifacts, `story:part-block-field` (revision 10) and `review-result:pbf-acceptance-pass-3`, in full, using `aep plan artifact show`. I also read `pack.rs:262-330` and `:410-490`, `pack.rs:860-890`, `scripts/acceptance.sh:215-235` and `:385-475`, and the cloudspec checkout. I ran `yq` and `jq` to stdout only. I did not run `metaspec render`, because that writes output and I am read-only.

What I could not establish:
- I did not render the manifest, so "render succeeds and the page counts are 28 and 28" comes from reading the code and the data, not from a run.
- The `field:aliases_follow_format` `jq -e` is unchanged since pass 3 and I did not re-run it.

```findings
[
{"file":".engineering/planning/story/part-block-field.md","line":382,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"field:aliased_on_page_default_field says it holds before and after the work, but its 'count of such parts in the copy is above 0' reads the alias keys of cloud-aliases.data, which before the work have no kind key, so the row fails before the work"}
]
```
