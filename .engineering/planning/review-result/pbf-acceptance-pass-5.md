---
format: aep.planning-md/3
id: review-result:pbf-acceptance-pass-5
kind: review-result
status: active
title: aep:plan-critic-acceptance, pass 5, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
approve

The pass-4 finding is resolved. The row's last sentences no longer claim that `field:aliased_on_page_default_field` holds before the work.

The line is now `.engineering/planning/story/part-block-field.md:382-384`: "Before the work the alias keys of `$work/cloud-aliases.data` hold no kind word, so the second count is 0 and the row fails; after it, the row passes."

- **Before the work:** the cloudspec manifest's aliases are only `group`, `node_pool` and `endpoints`. No kind in the copy is one of those, so the count of copy parts with a kind alias is 0, which is not above 0, and the row fails. Deleting `.blocks.field` changes nothing there, because the key is not in the manifest yet.
- **After the work:** the aliases include `service` and `volume`, so 28 copy parts qualify (the count is above 0). The copy has no `block`, and the default `[block]` field finds none. The page count of parts read through a kind alias is 0, so the row passes.
- **One pass condition:** the row stays one condition. Its two counts have the same shape as `field:aliased_on_page`, which I did not flag in pass 4.
- **Rest of the section:** nothing else in the acceptance section fails my lane.
  - `field:declared` fails before the work, because `.blocks.field` prints `null`.
  - `field:pack_check` and `field:kept_on_page` are labelled as regression guards that hold before the work.
  - `field:aliased_on_page` is unchanged since pass 4, where I judged it to fail before the work and pass after.
  - The core and binary test lines each state one outcome.

What I read: 2 artifacts in full with `aep plan artifact show`, `story:part-block-field` (revision 11) and `review-result:pbf-acceptance-pass-4`. I also ran `grep -n` on the worktree copy of the story file to get the line numbers.

What I could not establish:
- I did not run `scripts/acceptance.sh` or `metaspec render`, because I am read-only. The row's before and after counts come from reading the manifest, the story body and the pass-4 data.
- I did not re-run the `field:aliases_follow_format` `jq -e`. It is unchanged since pass 3.
- Nothing is out of my lane.

```findings
[]
```
