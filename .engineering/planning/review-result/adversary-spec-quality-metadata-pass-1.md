---
format: aep.planning-md/3
id: review-result:adversary-spec-quality-metadata-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:spec-quality-metadata
relations:
- reviews: story:spec-quality-metadata
revision: 1
---
# aep:adversary, pass 1, story:spec-quality-metadata


adversary spec-quality-metadata pass 1

```
unit: story:spec-quality-metadata, uncommitted working tree of <worktree> on bff84fd
verdict: INFEASIBLE (3 red cases, each on a state no current pack has); suite gaps: 16 of 30 mutants survive the implementor's cases
cases: executed 593→608, red 3
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (directory)
needs-coordinator: whether the acceptance script or the code is the contract for numeric KPI ids and for {value, vary} mappings with an invalid vary
```

Charter note: the brief told me to run mutants on `metadata.rs` and restore them byte for byte. That means I mutated `crates/metaspec-core/src/quality/spec/metadata.rs` in place, one mutant at a time, for 32 runs. `adversary.md` says to mutate a copy instead; I followed the brief. Each run restored the file from a backup and checked the sha256. The final file is `9f0053c3c7381be08d683f62172973d35c3a12426a49635399f1283da3a8e4c7`, the same as before I started. The tree holds no lasting change to any implementation file.

**1. Diff**

`git diff --stat` of the tree shows the implementor's 20 uncommitted files. My part of it:
- `crates/metaspec-core/tests/cases/quality/mod.rs`: +1 line, `mod metadata_adversary;`. The stat shows 2 insertions for this file: one is the implementor's `mod metadata;`.
- `crates/metaspec-core/tests/cases/quality/metadata_adversary.rs`: new and untracked, 436 lines.

Both are test files.

**2. Cases added** (`metadata_adversary.rs`; each loads harbor and changes it in memory, about 0.1 s each)

Red now (first run of the file alone; 13 cases then, 10 passed, 3 failed):

- `adversary_metadata_kpis_hold_a_number_id_as_written` (:86). A KPI with `id: 7`, `summary: "7"`, `how: "7."` should describe nothing and be listed behind as `7`. The acceptance script reads the id as written (`nm` turns a number into its text), and so does D571.
  ```
  panicked at .../metadata_adversary.rs:93:5:
  a KPI whose summary and how repeat its id 7 describes nothing, and is named 7: [("kpi", "vessel_unmoored_count"), ("kpi", "tug_wait_minutes"), ("kpi", "crane_lift_rate")]
  ```
- `adversary_metadata_parts_read_a_value_vary_mapping_as_the_acceptance_does` (:103). A part with `summary: {value: "zz_quay text", vary: []}` should count as described: the acceptance's `unmark` takes the value of any mapping that has exactly `value` and `vary`.
  ```
  panicked at .../metadata_adversary.rs:113:5:
  the acceptance reads {value, vary: []} as its value, the measure does not: [("part", "harbors/cove.yaml#north_quay"), ("part", "harbors/cove.yaml#berth_b"), ...]
  ```
- `adversary_metadata_a_text_without_ascii_letters_is_no_echo_of_a_name_without_them` (:122). A link with no `carries` (its name is empty) and a Cyrillic summary should count as described.
  ```
  panicked at .../metadata_adversary.rs:129:5:
  a link without carries has the empty name; a Cyrillic text does not repeat it: [..., ("link", "harbors/cove.yaml#tug_one->skiff:?"), ...]
  ```

Green now. Each one kills at least one mutant that the implementor's suite misses:
- `blank_empty_non_text_and_echo_summaries_describe_no_declaration`: empty, NBSP and whitespace, number, null, list, and the name in upper case with `!`. Exact value 1/24, then 2/24 once one summary is the qualified name.
- `a_field_summary_that_repeats_the_field_name_describes_nothing`: 1/7.
- `a_document_summary_is_held_against_its_name_key_then_its_stem`: the name key as text, number, boolean or mapping, or missing; 2/7.
- `a_link_is_held_against_its_carries_and_a_repeat_is_named_with_its_count`: a summary repeating `carries` counts as none, and a repeated link is listed as `#2`; 2/18.
- `describe_passes_over_a_missing_or_list_field_and_reads_no_unlisted_one`.
- `kpis_need_both_texts_and_name_a_row_without_id_by_its_index`: summary only, a `how` that repeats the id, and a row without id listed as `#3`; 0.25.
- `blocks_name_a_block_without_a_name_by_its_domain`.
- `of_a_model_without_domains_declarations_or_fields_is_a_gap_at_l0` (D573).
- `of_documents_without_parts_or_without_a_mapping_is_a_gap_at_l2`.
- `of_a_manifest_whose_classes_are_all_broken_examples_is_a_gap_at_l2` (D570).
- `kpis_of_a_catalogue_without_rows_is_a_gap_at_l1`: added after the mutant loop and run alone first (green).
- `parts_and_links_of_a_records_document_take_no_part`: added after the mutant loop and run alone first (green).

**3. Suite runs** (after the cases existed)

- `cargo nextest run -p metaspec-core -E 'test(/metadata/)' --no-fail-fast`: exit 100, 23 run, 20 passed, 3 failed (the three above), 1.58 s.
- `cargo nextest run -p metaspec-core --no-fail-fast`: exit 100, 608 run, 605 passed, 3 failed (the same three), 54.3 s.
- The "before" count of 593 comes from a separate run with `-E 'not test(/metadata_adversary/)'`, my 15 cases left out: exit 0, 593 run, 593 passed, 15 skipped, 94.8 s while the host was under load.

**Mutants** (30 in place, each run against the implementor's 8 metadata cases and against my file)

The implementor's suite missed 16 of the 30:
- block-blank-name-kept
- field-held-against-entity
- document-held-against-nothing
- document-number-name-dropped
- document-bool-name-dropped
- document-stem-not-cut
- link-held-against-nothing
- kpi-how-against-nothing
- kpi-index-name
- shape-not-filtered
- blocks-share-L2
- declarations-share-L2
- fields-share-L2
- documents-share-L0
- parts-share-L0
- kpis-share-L2

With my cases added, all 30 are killed. The last two (shape-not-filtered, kpis-share-L2) were re-run after the last two cases were added. Killed by the implementor's suite: blank-dropped, lowercase-dropped, short-whole, block-name-never-found, states-not-left-out, describe-blank-not-passed, refs-links-counted, part-held-against-nothing, kpi-or, expect-not-left-out, links-share-L0, documents-gap-L1, kpis-gap-L2, share-whole-swapped.

**4. Findings**

| # | file:line | verdict | origin | what was measured | what reaches it |
|---|---|---|---|---|---|
| F1 | crates/metaspec-core/src/quality/spec/metadata.rs:314 | INFEASIBLE | introduced | red `:93`: a numeric id is read as `""`, the row is listed as `#0`, and a summary `"7"` counts as a description. The acceptance script (`nm`) and D571 ("as written") say the id is `"7"`, so the acceptance would report a different share and a different list behind for such a pack | the loader accepts a row without a text id with a warning `kpi_without_id`; none of the five packs has one |
| F2 | crates/metaspec-core/src/quality/spec/metadata.rs:240 (through `graph::read_with_aliases`) | INFEASIBLE | introduced | red `:113`: the graph keeps `{value, vary}` with an invalid `vary` as a mapping, so there is no text. `scripts/acceptance.d/spec-quality-metadata.sh` (`unmark`) reads its value | only a malformed marker reaches it; no pack writes one |
| F3 | crates/metaspec-core/src/quality/spec/metadata.rs:80 | INFEASIBLE | introduced | red `:129`: a text with no ASCII letters or digits counts as repeating any name with none (a link without `carries`, a non-ASCII part id). This is P2 as written; it fails P2's own reason ("a summary that repeats the name") | no current pack has non-ASCII ids or texts |
| F4 | crates/metaspec-core/tests/cases/quality/metadata.rs:1 | CONFIRMED | introduced | 16 of 30 mutants survive the implementor's suite (list above). There is no repeat-name case for fields, documents, links or KPI `how`, no case for a share over nothing of blocks, declarations, fields, documents, parts or KPIs (D573, P5), and no case for the document-name fallbacks. Its `want_*` helpers re-implement the code they check | every future change to `metadata.rs`; the cases in `metadata_adversary.rs` close all 16 |

Possible fixes; I applied none:
- F1: read the id with the same rule as the graph's `name_of` (a number or boolean as its text). Or change the acceptance and D571 to "text ids only".
- F2: make the acceptance's `unmark` follow `graph::marked`, or document that a malformed marker is not read.
- F3: treat a name with no ASCII letters or digits as matching nothing, or extend P2 to Unicode alphanumerics.

**5. Attacked and could not break**
- Names in another case, with punctuation or whitespace, and as the qualified name: the rule holds as P2 and D571 define it.
- Blank, NBSP, empty and non-text summaries. Rust's `trim` agrees with jq's `\S` on U+00A0, U+0085, U+3000, U+200B, U+FEFF and U+180E.
- `describe` naming a missing field or a list field.
- Link ids with `#n`.
- Links added by `refs` are left out (D572).
- Records documents with `parts`.
- Classes marked `expect: invalid` are left out (D570), including a manifest where every class is one.
- The gap levels of D573 and P5.
- The quality page: behind names go through `esc`.
- Baselines: harbor and orchard match `fixtures/quality-reports/*/spec.json`; the orgspec values match D574 (156/603, 75/421, 30/177).
- The order of `behind` is fixed: it follows the compiled model and the document order.

**6. Written outside the worktree**
- `<scratch>/sqm/adv/`: run logs, `m*.impl.log` and `m*.adv.log`, `mutants.sh`, `mklist.sh`, `mutants.list`, `mutants.full`, `mutants.tsv`, `mutants.tsv.full`, `metadata.rs.orig` (the backup), `harbor-model.json` and the `*.out` files.
- The worktree lease I took (`adversary-sqm-1`) is released.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/quality/spec/metadata.rs","line":314,"category":"contract-drift","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"a KPI row with a numeric id is held against the empty name and listed as \"#<index>\", while the unit's acceptance script and D571 read the id as written (\"7\"), so the two disagree on the share and the names behind for such a row"},
{"file":"crates/metaspec-core/src/quality/spec/metadata.rs","line":240,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a part or link field holding {value, vary} with an invalid vary is no text to the measure (the graph keeps the mapping) but is its value to the acceptance script's unmark"},
{"file":"crates/metaspec-core/src/quality/spec/metadata.rs","line":80,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a text without ASCII letters or digits counts as repeating any name without them, so a non-ASCII summary of a link without carries or of a non-ASCII id never describes it"},
{"file":"crates/metaspec-core/tests/cases/quality/metadata.rs","line":1,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"16 of 30 mutants of metadata.rs survive the implementor's cases (repeat-name checks of fields, documents, links and KPI how, document-name fallbacks, the levels of every share over nothing, the parts-links shape filter), all killed by metadata_adversary.rs"}
]
```
