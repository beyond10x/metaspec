---
format: aep.planning-md/3
id: review-result:pbf-acceptance-pass-1
kind: review-result
status: active
title: aep:plan-critic-acceptance, pass 1, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

- story:part-block-field — `block_field_pack_words_unchanged_without_field`: "the output for each fixture pack is byte-equal to the output before" names no stored baseline. `fixtures/expected/` holds `harbor.json`, `orchard.json` and `site/`, and `git grep` finds no committed `pack words` output. Once the code changes, "before" cannot be run again. Commit the expected output for both fixture packs and compare against it. — acceptance, line "block_field_pack_words_unchanged_without_field".
- story:part-block-field — `block_field_default_is_block`: "byte-equal to the graph before the change" has the same gap. Name the committed file it compares to, which is probably `fixtures/expected/<pack>.json`. Say which part of that file is the graph, or add the graph if it is absent. — acceptance, first Core bullet.
- story:part-block-field — Several lines carry more than one independent outcome, so one half can pass while the other fails:
  - "`block_field_empty_list_is_refused` and `block_field_repeated_name_is_refused`" are two tests and two refusals in one line.
  - `block_field_word_field_stays_in_fields` asserts "`block` is not in `Part.fields`" with `[block, zz_field_a]` and "`block` is a field" with `[zz_field_a]` alone.
  - `block_field_inherited_with_blocks` asserts the inherited `field` and the default when `blocks` is written without `field`.
  - `block_field_part_without_the_field_has_no_block` covers a part with no listed field and a part whose field is a mapping.
  - Split each into its own line, one state and one outcome. — acceptance, the Core bullets.
- story:part-block-field — The first cloudspec row bundles four checks: `field: [block, kind]`, the seven aliases, the three existing aliases, and `pack check` exiting 0. The third row ("kind word the manifest could have aliased") does not say what fails: "compares … with the keys … and the block names" gives no pass condition. One checkable form is "every kind that `format.json` lists is a key of `blocks.aliases` or a block name, else the row fails". The jq path `blocks/kinds` is ambiguous. Give one pass condition per row and the exact jq expression. — acceptance, "The cloudspec rows".
- story:part-block-field — The closing paragraph ("A separate row, gated on the cloudspec sha … written when that sha is adopted; the story is not complete for it") is not an acceptance line of this story. It has no command and no state to check, and the story says it does not wait for it. Move it to "Not in this story" or to the later story that adopts that sha. — acceptance, last paragraph.
- story:part-block-field — Three Scope commitments have no acceptance line:
  - The schema refuses `field: []` and a repeated name. Only the loader path through `pack check` is tested. Add a schema validation case, or drop "by the schema".
  - `pack check --json` of every existing pack stays byte-equal because an empty `field` is left out of the serialized manifest.
  - `kind` stays in `Part.kind` and in `Part.fields` with `[block, kind]`.
  - Add one line per commitment you keep, or take the commitment out of Scope.
- story:part-block-field — The preamble sentences "The tests leave `fixtures/manifests/` alone" and "Each test runs well under 60 s" are not tied to a command. "Well under" is not a bound. The first can be checked with `git diff --exit-code -- fixtures/manifests`. The second is enforced by the nextest `slow-timeout` in `.config/nextest.toml`, so cite that. — acceptance, preamble.

The commands themselves are sound. The filter `test(/::block_field_/)` matches `cases::…::block_field_…` in the core binary. `test(/^block_field_/)` matches the top-level `#[test]` functions in `crates/metaspec/tests/main.rs`. `task check:docs`, `scripts/check-vocabulary.sh` and `task acceptance` all exist in `Taskfile.yml`. The unit tests would also fail before the change, because `Blocks` has `deny_unknown_fields`.

Read: 1 of 1 ids given (`story:part-block-field`, whole body), plus the tree for `Taskfile.yml`, `scripts/acceptance.sh`, `.config/nextest.toml`, `fixtures/expected/`, the test layout and `manifest.rs`. I could not run the cloudspec rows or the nextest filters, because there is no cloudspec checkout and I am read-only. I did not establish whether `fixtures/expected/<pack>.json` contains the graph. Out of my lane: the scope list omits `scripts/acceptance.d/`, which holds acceptance rows (parallel-safety).

```findings
[
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"block_field_pack_words_unchanged_without_field compares to 'the output before' with no committed baseline (fixtures/expected has no pack words output); after the change 'before' cannot be re-run. Commit expected output and compare to it. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"block_field_default_is_block compares to 'the graph before the change'; name the committed file (fixtures/expected/<pack>.json?) and the part of it that holds the graph. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"undecided","message":"Several lines hold more than one independent outcome: empty_list and repeated_name refusals in one line; word_field_stays_in_fields asserts two states; inherited_with_blocks asserts two; part_without_the_field covers absent and mapping. Split to one outcome each. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"undecided","message":"Cloudspec rows: row 1 bundles field list, seven aliases, three aliases and pack check exit 0; row 3 gives no pass condition ('could have aliased') and an ambiguous jq path 'blocks/kinds'. One pass condition and exact jq expression per row. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"The closing 'separate row' for cloudspec-architecture/2 is not an acceptance of this story (no command, the story does not wait for it); move it to Not in this story or the later adopting story. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"Scope commitments with no acceptance line: schema refusal of field: [] and repeats; byte-equal pack check --json of existing packs (empty field omitted from serialization); kind kept in Part.kind and Part.fields with [block, kind]. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"note","verdict":"NEEDS-CHANGE","origin":"undecided","message":"'Tests leave fixtures/manifests/ alone' and 'each test runs well under 60 s' have no command; use git diff --exit-code -- fixtures/manifests and cite the nextest slow-timeout in .config/nextest.toml. (origin draft)"}
]
```
