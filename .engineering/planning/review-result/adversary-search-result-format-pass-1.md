---
format: aep.planning-md/3
id: review-result:adversary-search-result-format-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-result-format
relations:
- reviews: story:search-result-format
revision: 1
---
# aep:adversary, pass 1, story:search-result-format

Three of my six new tests fail, so the work goes back for changes. The implementation itself is untouched.

```
unit: story:search-result-format, uncommitted working tree of branch search-result-format (base 8ac7b59)
verdict: CONFIRMED
cases: executed 382→388, red 3
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: 3 paths (the scratch directory and 2 logs in it)
needs-coordinator: decide whether the reader/writer should check verdicts against compare and the order of variant ids, or the story should drop those claims
```

**1. Diff stat**
```
 CHANGELOG.md                                       | 20 +++++++++++++++++
 crates/metaspec-core/src/search/mod.rs             |  4 ++++
 crates/metaspec-core/src/search/score.rs           | 25 ++++++++++++++++------
 crates/metaspec-core/src/tool.rs                   |  2 +-
 crates/metaspec-core/tests/cases/mod.rs            |  2 ++
 crates/metaspec-core/tests/cases/search_score.rs   |  1 +
 .../tests/cases/search_score_adversary.rs          |  1 +
 schema/metaspec-score-1.schema.json                |  7 +++++-
?? crates/metaspec-core/tests/cases/search_result_adversary.rs   (mine, new)
```
Everything except two items was already in the tree from the implementor. Mine: one line `mod search_result_adversary;` in `tests/cases/mod.rs`, and the new untracked test file. I changed no non-test path and created no fixture files.

**2. The tests I added**, in `<worktree>/crates/metaspec-core/tests/cases/search_result_adversary.rs`. This run was the tests alone, before the suite: `cargo nextest run --locked -p metaspec-core -E 'test(/search_result_adv/)'` gave 6 run, 3 passed, 3 failed, exit 100.

- `search_result_adv_a_verdict_that_disagrees_with_compare_is_refused`: **red**. It changes v1's `zz_cost` verdict to `worse`, and separately empties v1's `verdicts` to `{}`. It also builds a `SearchResult` with a wrong verdict. Both `read` and `write` accept all of these.
  `left: ["wrong word: read passes", "wrong word: write passes", "no verdicts: read passes", "no verdicts: write passes", "a built result with a wrong verdict: write passes"]` (search_result_adversary.rs:112)
- `search_result_adv_variant_ids_are_v1_v2_in_order_and_unique`: **red**. Variant ids `[v1,v1,v3]`, `[v1,v2,v5]` and `[v3,v2,v1]` (trace changed to match) all pass `validate`.
  `left: ["a repeated id [\"v1\", \"v1\", \"v3\"]: validate passes", "a gap [\"v1\", \"v2\", \"v5\"]: validate passes", "reversed [\"v3\", \"v2\", \"v1\"]: validate passes"]` (:134)
- `search_result_adv_validate_and_read_agree_on_integral_floats`: **red**. JSON Schema counts `3.0` and `1e20` as integers, and `-0.0` too where the minimum is 0. So `validate` passes them, but `read` then fails while decoding into `u64`/`usize` and names `/` instead of the member.
  `left: ["/budget = 3.0: validate passes, read refuses with {\"/\"}", "/budget = 1e+20: ...", ... "/seed = -0.0: ...", "/stop/evaluated = ...", "/trace/0/eval = ...", "/baseline/score/gated = ...", "/baseline/score/findings/counts/zz_rule_a = 1.0: validate passes, read refuses with {\"/\"}"]` (:69)
- `search_result_adv_a_refused_member_is_named_by_an_escaped_pointer`: green. Keys containing `~` or `/` are escaped correctly, both in a verdict word and in an unexpected property.
- `search_result_adv_an_unknown_member_is_refused_at_every_level`: green. An unknown member is refused at 22 places (root, baseline, both scores, findings, a finding, a KPI, variant, patch, all 10 ops, trace, stop), each named by its own pointer.
- `search_result_adv_odd_numbers_round_trip_through_the_writer_and_reader`: green. These values come back identical through write → read → write: 1e300, -1e300, -0.0, 0.1, 5e-324, u64::MAX and i64::MIN as KPI and field values, plus seed and budget set to u64::MAX.

**3. Suite, run after the tests existed**
`cargo nextest run --workspace --locked --no-fail-fast` gave `Summary [ 5.148s] 388 tests run: 385 passed, 3 failed, 0 skipped`, exit 100. The only failures are the 3 above. Log: `.../srf-adv/suite-run.log`.

**4. Findings** (they cover the working tree above)

| # | file:line | verdict | origin | what was measured | what reaches it |
|---|---|---|---|---|---|
| 1 | crates/metaspec-core/src/search/result.rs:182 | CONFIRMED | introduced | `read` and `write` accept verdicts that differ from `compare`'s, or none at all, against the story's "computed once in Rust by compare… A page reads it and computes nothing" | `Variant`'s fields are public. A producer that builds a variant directly instead of through `Variant::new` gets no check from `write`. The producer (`story:search-enumerate`) does not exist yet |
| 2 | schema/metaspec-result-1.schema.json:65 | CONFIRMED | introduced | repeated, gapped and reversed variant ids are accepted, against the story's "Variant ids are v1, v2, ... in evaluation order". This is not in the brief's known-not-checked list | any future producer. Nothing writes a result yet |
| 3 | crates/metaspec-core/src/search/result.rs:166 | INFEASIBLE | introduced | `validate` passes integral floats that the typed reader then refuses, naming `/` | the writer never emits them. Only a hand-written or foreign file does |

Two judgement notes, no test written for either:
- The result schema on its own accepts an invalid nested patch or score, because it checks only their `format`; `result::validate` checks the rest. This copies how `metaspec-score/1` already handles `findings`, so it matches existing practice. It is a problem only for a consumer that validates with the published result schema alone.
- The story says an unscored candidate "has only its `state`". The implementation instead requires a complete score with `message`, `pack` and `document`. That fits what `score::of_check` produces, but it is not what the story's words say.

**5. Attacked, could not break**
- Unknown members, at all 22 levels.
- Pointer escaping of `~` and `/`.
- Odd numbers through the round trip, and whether the writer can emit something its own reader refuses (the round-trip test found no case).
- `verdicts` on the baseline and on an unscored score (already covered by the recorded refusal files).
- Empty arrays: the story requires at least one of nothing, so there was nothing to test.
- A patch op on a path with no marked place: not checkable, because this story applies no patch.

**6. Paths written outside the worktree**
- `<scratch>/srf-adv/` (directory)
- `<scratch>/srf-adv/adv-run1.log`
- `<scratch>/srf-adv/suite-run.log`

I took a worktree session lease (`srf-adversary-7692c92a`) and released it before this report.

```findings
[
{"file":"crates/metaspec-core/src/search/result.rs","line":182,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"read and write accept a variant whose verdicts differ from search::score::compare or are empty, so a page that computes nothing shows verdicts metaspec never computed"},
{"file":"schema/metaspec-result-1.schema.json","line":65,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"repeated, gapped and reversed variant ids pass validate although the story fixes them as v1, v2, ... in evaluation order"},
{"file":"crates/metaspec-core/src/search/result.rs","line":166,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"validate passes integral floats (3.0, 1e20, -0.0) in u64/usize members that the typed reader then refuses, naming \"/\" instead of the member"}
]
```
