---
format: aep.planning-md/3
id: review-result:pbf-acceptance-pass-3
kind: review-result
status: active
title: aep:plan-critic-acceptance, pass 3, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

Pass-2 findings:
1. **Resolved: the kind test is split.** The body now has `block_field_kind_stays_in_part_kind` (D75), checking `Part.kind` equal to `zz_word_a`. It also has `block_field_kind_stays_in_fields` (D75), checking a key `kind` in `Part.fields`. Each states one outcome.
2. **Not resolved: `field:aliased_on_page` is now meant to turn on the change, but as written it cannot run.**
   - **Design is right.** The row builds a copy of `groups.yaml` with `block` deleted from every part that has `kind`.
   - **Copy checked against the checkout.** I ran the `yq` expression at c095b53 (stdout only). It leaves 8 `block:` lines, all on parts with no `kind`. The checkout has 32 parts with a `kind`: 27 `service`, 1 `volume` and 4 others. That matches the draft's "32 … 28 of them `service` or `volume`".
   - **Defect.** The row's manifest `$work/noblock-field.yaml` extends `cloudspec` and writes `.blocks` whole, with `path: blocks`. Its pack directory is `$work/noblock`, and the only thing the row puts there is `architectures/groups.yaml`.
   - **Why the render refuses.** `pack.rs:272-276` shows that a manifest that writes its own `blocks` inherits no blocks. `pack.rs:476` then reads `blocks.path` in the manifest's own directory. There is no `$work/noblock/blocks`, so `metaspec render` refuses with `blocks_missing` before any page exists. Render failure is fatal in `scripts/acceptance.sh`, as the existing extends row's failure branch shows.
   - **Effect on `field:aliased_on_page`.** Because of `blocks_missing` it can never reach its pass condition, either before or after the work.
   - **Effect on `field:aliased_on_page_default_field`.** The same cause makes it fail before and after, while the body says "This row holds before and after the work".
   - **Fix.** The body does not say how `$work/noblock` gets the checkout's `blocks` directory, for example by copying `"$cloud/blocks"` into it.
3. **Resolved: the two regression guards are labelled.**
   - `field:pack_check` is now "regression guard, D75; holds before the work, since the manifest is valid without `field`".
   - `field:kept_on_page` is now "regression guard, D75; holds before the work, since it reads 0 and 0 today and that is a pass".

The new line `search_space_marked_first_field_wins_over_plain_second` in `story:search-candidate-space` is acceptable. It is one sentence with one outcome: with `[block, kind]`, a marked `block` and a plain `kind` give the block of `zz_word_a`. It is not in the existing `search_space_marked_word_in_a_listed_field` filter. It turns on D76, because `story:part-block-field` passes a mapping over to the next field (D73). Without D76 the plain `kind` would win and the part would get the block of `zz_word_b`.

`story:part-block-field` — `field:aliased_on_page` and `field:aliased_on_page_default_field` name a manifest that extends `cloudspec` and writes `.blocks`, over a pack directory `$work/noblock` that holds only `architectures/`. `pack.rs:476` reads `blocks.path` there and refuses with `blocks_missing`. The body does not give the pack directory a `blocks` directory, so neither row can reach its pass condition — `crates/metaspec-core/src/pack.rs:272-276,476`

What I read: 2 ids given, 2 read in full (`story:part-block-field` revision 9, `story:search-candidate-space` revision 21), plus `review-result:pbf-acceptance-pass-2`. I also read `pack.rs` (inheritance and blocks resolution), `scripts/acceptance.sh`, the pack schema and the cloudspec checkout, where I ran the `yq` copy expression. Commands: `aep plan artifact show` and read-only `yq`, `rg` and `cat`.

What I could not establish:
- I did not run `metaspec render` on the draft's manifest, because the code is not written and I am read-only. The `blocks_missing` refusal is from reading `pack.rs`.
- I did not run the `jq -e` of `field:aliases_follow_format` again. It is unchanged from pass 2.
- Out of my lane, carried from pass 2: the scope list omits `scripts/acceptance.d/`.
- Out of my lane, for the design or parallel-safety critics: once `story:search-candidate-space` reads `{ value, vary }` as a marker, `block_field_mapping_value_is_passed_over` must use a mapping that is not exactly `value` plus `vary`. The test text does not say which mapping.

```findings
[
{"file":"crates/metaspec-core/src/pack.rs","line":476,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"field:aliased_on_page and field:aliased_on_page_default_field render a manifest that extends cloudspec and writes .blocks over a pack directory ($work/noblock) holding only architectures/; a manifest with its own blocks inherits none (pack.rs:272-276) and blocks.path is read in its own directory (pack.rs:476), so render refuses with blocks_missing and neither row can pass before or after the work; the body does not give $work/noblock a blocks directory"}
]
```
