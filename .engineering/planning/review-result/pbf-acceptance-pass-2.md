---
format: aep.planning-md/3
id: review-result:pbf-acceptance-pass-2
kind: review-result
status: active
title: aep:plan-critic-acceptance, pass 2, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
needs-revision

Pass-1: five of seven findings are resolved, one is only partly resolved, and one is replaced by a new defect (the cloudspec rows are now single-condition, but two of them don't turn on this story).

Pass-1 findings:
1. **`pack words` baseline: resolved.** Scope commits `fixtures/expected/<pack>/words.txt` as the story's first commit. Acceptance line `block_field_pack_words_equal_the_baseline` compares to it byte for byte.
2. **Graph baseline: resolved.** Scope commits `fixtures/expected/<pack>/graphs/<name>.json`, and `block_field_default_graphs_equal_the_baseline` names that path. The draft says `fixtures/expected/<pack>.json` holds `counts` only. I confirmed the tree has no graph or words files, so the baseline is new work this story adds.
3. **More than one outcome per line: partly resolved.**
   - The empty-list and repeated-name refusals, the listed-block-key pair, the inherited pair and the mapping-versus-absent pair are all split into single-outcome tests.
   - `block_field_kind_stays_in_part_kind` still joins two outcomes: "`Part.kind` equal to `zz_word_a` and a key `kind` in `Part.fields`". One half can pass while the other fails.
4. **Cloudspec rows: resolved in form.**
   - Each row now has one pass condition. `field:aliases_follow_format` carries the exact `jq -e`.
   - I ran that expression against `<private path>` at c095b53. It exits 0 with the ten aliases, 1 with `volume` aliased to `workloads`, and 1 with `snippet` left out. All three match the draft.
   - The substance of two rows is a new finding below.
5. **Closing "separate row" paragraph: resolved.** It now sits under "Not in this story", with its gate and its statement that this story neither does it nor waits for it.
6. **Scope commitments with no acceptance line: resolved.**
   - The schema refusal is tested through `manifest::parse`, which validates against the schema first. The story says "no other place checks it".
   - The byte-equal `pack check --json` is covered through `block_field_default_is_not_serialized` and the `check:docs` gate.
   - `kind` staying in `Part.kind` and `Part.fields` has a line, with the defect noted under item 3.
7. **Preamble: resolved.** `git diff --exit-code -- fixtures/manifests` is named. `.config/nextest.toml` has `slow-timeout = { period = "60s", terminate-after = 1 }` and `global-timeout = "120s"`, as cited.

New findings:
- story:part-block-field — `block_field_kind_stays_in_part_kind` — two independent outcomes in one sentence, `Part.kind` and `Part.fields`. Split into `…_kind_stays_in_part_kind` and `…_kind_stays_in_fields`. — acceptance, Core bullets.
- story:part-block-field — `field:aliased_on_page` — "a part whose first listed field that reads as one word (`block`, else `kind`) names an alias key … count above 0 and equals the count on the page" reads the same before the work as after it.
  - At c095b53 every part that has a `kind` also writes `block`. `journeys.load.yaml` has two block-less parts and neither has a `kind`. So `block` is always the first listed field, and no part is ever read through `kind`.
  - The counted parts are the existing `group`, `node_pool` and `endpoints` parts, which story:part-block-aliases already satisfies without `blocks.field`.
  - The row therefore never observes the kind aliases (`service`, `volume` and so on) doing anything on a page. Name a state that turns on the change. One option is a row that fails without `field: [block, kind]`, for example a copy of an architecture with `block` removed from its parts, built in the run. — acceptance, `field:aliased_on_page`.
- story:part-block-field — `field:pack_check` and `field:kept_on_page` — both hold before the work. The manifest is valid today, and `kept_on_page` reads 0 and 0, which the row calls a pass. Neither turns on `blocks.field`. They are acceptable only as regression guards, so say so, or tie `field:pack_check` to a state that needs the new key. — acceptance, the cloudspec rows.
- Minor: `field:aliased_on_page` and `block_field_pack_check_refuses_an_empty_list` each state two facets, "above 0 and equals" and "exits 1 and reports `manifest_invalid`". I do not count these as findings. The existing `alias_row` works the same way and each is one refusal or one equality.

Read: 1 of 1 ids given (`story:part-block-field`, whole body). I also read the pass-1 result, `.config/nextest.toml`, `fixtures/expected/`, `scripts/acceptance.sh`, and the cloudspec checkout at c095b53 (`format.json`, `architectures/`). I did not run the nextest filters, because the code is not written and I am read-only. I did not run `task acceptance`. Out of my lane: the scope list omits `scripts/acceptance.d/` (parallel-safety), carried over from pass 1.

```findings
[
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"block_field_kind_stays_in_part_kind asserts two independent outcomes (Part.kind equals zz_word_a, and key kind is in Part.fields); split into two tests. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"undecided","message":"field:aliased_on_page reads the same before and after the work: at cloudspec c095b53 every part with a kind also writes block (block is the first listed field), so only group/node_pool/endpoints parts are counted, already satisfied by story:part-block-aliases; no kind alias is ever observed on a page. Name a state that fails without field: [block, kind], e.g. a run-built copy of an architecture with block removed. (origin draft)"},
{"file":"story:part-block-field","line":0,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"field:pack_check and field:kept_on_page hold before the work (manifest valid today; kept_on_page is 0 and 0, counted as a pass); they do not turn on blocks.field. State them as regression guards or tie them to a state that needs the new key. (origin draft)"}
]
```
