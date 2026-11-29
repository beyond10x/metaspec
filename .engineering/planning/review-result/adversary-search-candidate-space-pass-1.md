---
format: aep.planning-md/3
id: review-result:adversary-search-candidate-space-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-candidate-space
relations:
- reviews: story:search-candidate-space
revision: 1
---
# aep:adversary, pass 1, story:search-candidate-space

unit: story:search-candidate-space, uncommitted working tree on branch search-candidate-space (base 4b7d1ef)
verdict: NEEDS-CHANGE
cases: executed 244→257 (metaspec-core binary), red 10
origin: introduced 9 / pre-existing 1 / undecided 0
wrote-outside-worktree: 2 paths
needs-coordinator: finding 4 (100001 values) conflicts with a decision the implementor declared; whether the story text or the code is right is the coordinator's call.

**1. Diff stat**

`git --no-pager diff --stat` lists the implementor's uncommitted files. My only changes are test files:
- one line in `crates/metaspec-core/tests/cases/mod.rs` (`mod search_space_adversary;`)
- the new file `crates/metaspec-core/tests/cases/search_space_adversary.rs`

No implementation path was touched.

**2. Cases added**

All in `<worktree>/crates/metaspec-core/tests/cases/search_space_adversary.rs`. They were run alone first (`-E 'test(/search_space_adv/)'`): 13 run, 3 passed, 10 failed.

| # | Test (red now) | Red output, verbatim |
|---|---|---|
| 1 | `search_space_adv_text_range_starts_at_min_as_written` | `1s, 1.5s, 2s once each: [String("1.0s"), String("1.5s"), String("2.0s"), String("1s")]` |
| 2 | `search_space_adv_range_with_a_tiny_step_keeps_its_values` | `left: [0.0, 0.0, 0.0, 2e-6]  right: [1e-6, 2e-6, 3e-6]` |
| 3 | `search_space_adv_repeated_original_gives_no_noop_candidate` | `point 1 [Number(4), Number(2.0)] is the original [Number(4), Number(2)]` |
| 4 | `search_space_adv_range_form_has_at_most_100000_values` | `100001 values, more than 100000` |
| 5 | `search_space_adv_schema_refuses_a_text_step_of_zero` | `the schema accepts {"min":"1s","max":"3s","step":"0s"}` |
| 6 | `search_space_adv_marked_link_end_is_listed` | `places [], ignored []  left: 0 right: 1` |
| 7 | `search_space_adv_places_have_distinct_paths` | two Places, both `path: "zz_k.zz_j"`, pointers `/parts/a/zz_k.zz_j` and `/parts/a/zz_k/zz_j` |
| 8 | `search_space_adv_range_with_a_large_min_reaches_max` | `[Number(100000000.0), Number(100000000.1), Number(100000000.2)]  left: 3 right: 4` |
| 9 | `search_space_adv_range_of_integers_beyond_2_pow_53` | `left: [9007199254740992, 9007199254740992, 9007199254740994, 9007199254740996, 9007199254740996]` |
| 10 | `search_space_adv_text_range_has_no_negative_zero` | `[..., String("-0.0zz"), ..., String("0.0zz")]` |

Green now; these found nothing and are kept as guards:
- `search_space_adv_range_boundaries`
- `search_space_adv_list_field_nested_marker_and_escaped_keys`
- `search_space_adv_written_candidate_stays_in_the_state_directory`

**3. Suite run, after the cases existed**

`cargo nextest run --locked -p metaspec-core`, exit 100:
`Summary [4.423s] 257 tests run: 247 passed, 10 failed, 0 skipped`. The 10 failures are exactly the cases above. The slowest test took 0.03 s.

**4. Findings**

Each finding names the line where the defect is, the fix I'd suggest (I did not apply any), and whether anyone reaches it.

1. **Text range rewrites min and max** (`crates/metaspec-core/src/graph.rs:303`), NEEDS-CHANGE, introduced.
   - Values are formatted with the decimals of `step`, so `min: 1s, step: 0.5s` gives `1.0s … 2.0s`. The original `1s` is then appended a second time, and its twin `1.0s` becomes a candidate that is really the original.
   - Who reaches it: any author who writes a decimal step with whole-number bounds.
   - Fix: write a value that equals a bound as the bound was written, or compare unit texts by number in `same`.
2. **Decimals read from serde_json's exponent output** (`graph.rs:219`), NEEDS-CHANGE, introduced.
   - serde_json prints `0.000001` as `1e-6`, so the decimal count is 0 and every value rounds to 0.0.
   - Who reaches it: any number range whose min or step is 1e-6 or smaller (learning-rate-like settings).
   - Fix: count decimals as fraction length minus the exponent.
3. **A candidate that changes nothing** (`crates/metaspec-core/src/search/space.rs:188`; the range is built at `graph.rs:179`), NEEDS-CHANGE, introduced.
   - The candidate code compares indices, not values. A list that repeats the original (`[4, 8, 4]`, or `[2, 2.0]`) gives a point equal to point 0 and a `set_field` to the original value. That breaks the `Candidate::edits` doc ("whose value differs") and "original combination left out".
   - Who reaches it: any list form with a repeated value.
   - Fix: remove duplicates from the range using `same`.
4. **The limit is counted before the original is added** (`graph.rs:293`), CONFIRMED, introduced.
   - The story says "at most 100000 values" and "the original value is always in the range". The code allows 100001.
   - This is the implementor's declared decision; the coordinator decides which side changes.
5. **Schema allows a text step of 0** (`schema/metaspec-graph-1.schema.json:98`), CONFIRMED, introduced.
   - The schema accepts text `step: "0s"`, which the reader refuses. The number form pins `exclusiveMinimum`; the text form does not.
   - Who reaches it: nothing in graph output, because the reader never emits it. It is a mismatch between two documents.
6. **A marked link end is lost silently** (`graph.rs:535`), CONFIRMED, introduced.
   - A `{value, vary}` in a link's `from`, `to` or `carries` is neither a place nor listed as ignored, so the author's mark disappears without a word.
   - Who reaches it: an author marking `carries`. The story does not require it, but `ignored` exists to say what was passed over.
7. **Two places with the same `set_field` path** (`graph.rs:371`), INFEASIBLE, pre-existing.
   - A key containing `.` (`"zz_k.zz_j"`) writes the same path as the nested `zz_k: {zz_j}`. The `.` join and the patch path format are both at the base. The case is one I built; I found no document that has both keys.
8. **`max` not reached with a large min** (`graph.rs:292`), INFEASIBLE.
   - The step count uses an absolute slack of 1e-9, so `min: 1e8, max: 1e8+0.3, step: 0.1` stops before max. No document found that uses such values.
   - Fix: a relative tolerance.
9. **Integers above 2^53 go through f64** (`graph.rs:304`), INFEASIBLE.
   - The range gives values outside `[min, max]` and gives some twice. No document found.
   - Fix: integer arithmetic when min, max and step are integers.
10. **`-0.0zz` in a text range crossing zero** (`graph.rs:303`), CONFIRMED, introduced. It sits next to an appended `0.0zz` (twice the same value).
    - Fix: turn -0 into 0 before formatting.

**5. Attacked and not broken**
- 0.1 steps reach max (0.1–0.3, 0–1 gives 11 values, 0.1 + 0.2 is written 0.3).
- Negative ranges, numbers and units; min == max; step larger than max − min.
- Unit on min only, unit on max only, number mixed with text, a step with no unit, a space before the unit: all refused.
- A marker inside a part's list field, a marker nested in a marker's value, and keys with `/` and `~` all resolve to the right JSON pointer in the candidate.
- File names `..`, `zz_dir/..`, `/` and `""` are refused; `../../x.yaml` stays under `<state>/search/`.
- The guard removes the directory on panic and leaves nothing under `search/`.
- Graph bytes of documents without markers: not re-tested by me. Only the implementor's existing goldens cover this. Its test `search_space_fixture_markers_have_a_pinned_form` says in its comment that the graph is unchanged, but asserts only that nothing is listed as ignored.

**6. Paths written outside the worktree**
- `<scratch>/scs-adv/run1.log`
- `<scratch>/scs-adv/suite.log`
- The written-candidate test also creates `search-space-adv-state` under the cargo target temp directory, inside target.

```findings
[
{"file":"crates/metaspec-core/src/graph.rs","line":303,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a text range formats values with the step's decimals, so min 1s step 0.5s yields 1.0s..2.0s and appends the original 1s as a second copy of the same value"},
{"file":"crates/metaspec-core/src/graph.rs","line":219,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"decimals of a number bound are counted from serde_json's exponent form (1e-6 has 0), so a range with a step of 1e-6 or smaller rounds every value to 0.0"},
{"file":"crates/metaspec-core/src/search/space.rs","line":188,"category":"property","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a list that repeats the original value (4 twice, or 2 and 2.0) gives a point equal to point 0 and a set_field to the unchanged value, because the original is compared by index not by value"},
{"file":"crates/metaspec-core/src/graph.rs","line":293,"category":"acceptance","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the range form yields 100001 values when the original lies outside it, against the story's at most 100000 values"},
{"file":"schema/metaspec-graph-1.schema.json","line":98,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the schema's text form accepts step 0s, which its own description and the reader refuse"},
{"file":"crates/metaspec-core/src/graph.rs","line":535,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a marker in a link's from, to or carries is neither a place nor listed as ignored, so the author's mark disappears silently"},
{"file":"crates/metaspec-core/src/graph.rs","line":371,"category":"property","severity":"note","verdict":"INFEASIBLE","origin":"pre-existing","message":"a key containing a dot writes the same path as a nested key, giving two places with one set_field path"},
{"file":"crates/metaspec-core/src/graph.rs","line":292,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the step count's absolute 1e-9 slack misses max for a large min with a decimal step (1e8 to 1e8+0.3 by 0.1 stops at 1e8+0.2)"},
{"file":"crates/metaspec-core/src/graph.rs","line":304,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"integer ranges above 2^53 go through f64 and yield values outside min..max and some twice"},
{"file":"crates/metaspec-core/src/graph.rs","line":303,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a text range crossing zero writes -0.0zz, and the original 0.0zz is appended beside it as a second copy of the same value"}
]
```
