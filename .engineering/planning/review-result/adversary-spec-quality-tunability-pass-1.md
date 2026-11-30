---
format: aep.planning-md/3
id: review-result:adversary-spec-quality-tunability-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:spec-quality-tunability
relations:
- reviews: story:spec-quality-tunability
revision: 1
---
# aep:adversary, pass 1, story:spec-quality-tunability


unit: story:spec-quality-tunability, uncommitted tree <worktree> (base 10343a8 plus the unit's diff and its untracked files)
verdict: CONFIRMED (three mutants the unit's suite misses, each now killed); INFEASIBLE for two built inputs (one is red now); no blocker
cases: executed 72→76 (filter `test(/^cases::quality::/)` on metaspec-core; the 72 is the second run with `tunability_adversary` deselected), red 1
origin: introduced 7 / pre-existing 0 / undecided 0
wrote-outside-worktree: 11 paths under <scratch>/sqt/adversary/, plus edits to sqt/mutant-tree that I reverted (its target/ is deleted)
needs-coordinator: the story text says "2 ignored" (finding 7); I took no worktree lease

**1. Diff stat** (`git --no-pager diff --stat` covers tracked files; I changed one tracked test file and added one untracked test file)
```
 crates/metaspec-core/tests/cases/quality/mod.rs    |  2 +   (was +1 from the unit; I added `mod tunability_adversary;`)
?? crates/metaspec-core/tests/cases/quality/tunability_adversary.rs
```
Both are test files. No implementation file was touched.

**2. Cases added**, all in `crates/metaspec-core/tests/cases/quality/tunability_adversary.rs`. Run alone first: `cargo nextest run -p metaspec-core --locked -E 'test(tunability_adversary)'`, exit 100.
- `a_mark_inside_a_mark_is_a_place_or_passed_over_with_a_reason`: **red**. It asserts the story's rule that `dimensions + ignored` equals the yq count, with a mark nested inside a malformed mark.
  ```
  panicked at crates/metaspec-core/tests/cases/quality/tunability_adversary.rs:127:9:
  assertion `left == right` failed: harbor: every mark is a place or passed over with its reason (the story's `dimensions + ignored` = the yq count); ignored names ["harbors/inlet.yaml#part:barge:probe vary is a text, neither a list nor {min, max, step}"]
    left: 2
   right: 3
  ```
- `a_document_that_is_no_mapping_is_not_in_the_share` (P4): green. It goes red on mutant `nomap` (`left: 0.14285714285714285, right: 0.16666666666666666`).
- `classes_without_documents_make_the_share_a_gap_that_needs_l2` (design P5): green. It goes red on mutant `emptyneeds` (`left: None, right: Some("L2")`).
- `the_space_of_two_saturated_documents_is_u64_max` (P2): green. It goes red on mutant `wrap` (`left: Some(18446744073709551614)`).
- The unit's 6 tunability tests stayed green on all three mutants (log: sqt/adversary/mutants.log).

**3. Suite run** (after the cases existed)
```
cargo nextest run -p metaspec-core --locked -E 'test(/^cases::quality::/)'
     Summary [   5.381s] 76 tests run: 75 passed, 1 failed, 436 skipped
        FAIL cases::quality::tunability_adversary::tunability_adversary_a_mark_inside_a_mark_is_a_place_or_passed_over_with_a_reason
error: test run failed
cargo nextest run -p metaspec-core --locked -E 'test(/^cases::quality::/) - test(tunability_adversary)'
     Summary [   3.491s] 72 tests run: 72 passed, 440 skipped
```
The script printed "exit 0", but that was grep's exit status in the pipe. nextest itself failed, as the "error: test run failed" line shows. No test ran over 1 s.

**4. Findings**

| # | file:line | verdict / origin | finding | what reaches it |
|---|---|---|---|---|
| 1 | tests/cases/quality/tunability_adversary.rs:127 (cause: src/graph.rs:585) | INFEASIBLE / introduced | A mark inside a mark is counted neither as a place nor as ignored. The walk stops at the outer mark (`Some(None) => return value.clone()`, and the same for a valid outer mark), so `tunability.ignored` does not count "every mark a search passes over", and the acceptance rule `dimensions + ignored = yq count` breaks. Fix: walk the `value` and `vary` of a mark and list nested marks as `Found` with an `Err` reason. | Nothing found. 35 marks in the 5 packs, none nested. The acceptance probe on a copy of orchard shows 5 red rows (sqt/adversary/oracle/nested). |
| 2 | scripts/acceptance.d/spec-quality-tunability.sh:52 | INFEASIBLE / introduced | The oracle computes `floor((max-min)/step)+1` in jq floats. For `{min: 0.1, max: 0.7, step: 0.1}` it wants 6, while Rust counts 7 exactly, which is correct. The rows `quality:tunability.space` and `-per-document` go red on correct code. D431 names off-grid values and taken paths as not read, but not decimal steps. Fix: count in integers scaled to the decimals, or add an epsilon before `floor`. | Nothing found. Every range in the real packs is integer. Probe output: `RED decimal-step quality:tunability.space got 7 want 6`. |
| 3 | src/quality/spec/tunability.rs:76 | CONFIRMED / introduced | Mutant: count non-mapping documents in the denominator. The unit's suite misses it, and so does the acceptance: no pack has a non-mapping document, and the oracle skips them too. | Killed by case 2. |
| 4 | src/quality/spec/tunability.rs:109 | CONFIRMED / introduced | Mutant: drop `needs: L2` from the share gap over no documents. The branch where the classes hold no document has no test in the unit. | Killed by case 3. |
| 5 | src/quality/spec/tunability.rs:118 | CONFIRMED / introduced | Mutant: `wrapping_add` instead of `saturating_add`. No test of the unit saturates. | Killed by case 4. |
| 6 | src/quality/spec/tunability.rs:117, against src/search/run.rs:242 | INFEASIBLE / introduced | The search refuses a document whose space is `u64::MAX` points, while `tunability.space` counts it as `u64::MAX` points offered. P1 says "measure and search cannot disagree"; here they do. | Nothing found. Only built by case 4. |
| 7 | tests/cases/quality/tunability.rs:286 | CONFIRMED / introduced | The story says the five test marks give "2 dimensions and 2 ignored". 2 + 2 cannot cover five marks, so the story contradicts itself. The code's 3 (D430) agrees with `Space::ignored` and with the `dimensions + ignored` rule. The story text needs amending; the code needs no change. | Story artifact, Decisions/Scope. |

**5. Attacked, not broken**
- `METASPEC_ESS_DEADLINE`: only `ess_answer.rs:122` reads it. In cloudspec's report it changes only the five ess measures (to "needs L0" gaps). honesty 17, adoption_level 4 and the tunability rows do not change. That report is not ratcheted, so the deadline hides no regression in held measures.
- `vary` forms: empty list, null, zero or negative step, min above max, mixed units, and `[2, 2.0, 3]` read the same in Rust and in the oracle.
- Real packs: all 35 marks are plain lists or integer ranges. The four values for each pack equal the story's table and the 16 baselines.
- Schema: `place` is the only new enum value, and no second list of `behind.kind` exists in the code. The page and recorded-report diffs only add rows, plus `visibility` and the base's known specification section.
- Ratchet direction: `catalogue.rs` asserts the direction of all four rows.
- `scripts/check-vocabulary.sh`: no pack word found.

**6. Paths written outside the worktree**
- <scratch>/sqt/adversary/marks.sh
- <scratch>/sqt/adversary/oracle.sh
- <scratch>/sqt/adversary/oracle/ (4 orchard copies with their reports)
- <scratch>/sqt/adversary/mutants.sh and mutants.log
- <scratch>/sqt/adversary/own.log, suite.sh, suite.log
- <scratch>/sqt/adversary/tunability.mutant.rs, tunability.orig.rs, tunability.implementor-mutant.rs
- <scratch>/sqt/mutant-tree/: I edited three files there temporarily and restored them to the implementor's state; its `target/` is deleted.
- One `tail -f` waiting on suite.log was moved to the background and ends by itself at its 580 s timeout.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/tests/cases/quality/tunability_adversary.rs","line":127,"category":"acceptance","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"a mark nested in a mark is neither a place nor ignored (graph.rs:585 stops the walk), so dimensions + ignored falls short of the yq count the story's acceptance requires"},
{"file":"scripts/acceptance.d/spec-quality-tunability.sh","line":52,"category":"contract-drift","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"the oracle floors (max-min)/step in floats, so a decimal range such as {min 0.1, max 0.7, step 0.1} wants 6 points where the exact count is 7 and the rows go red on correct code"},
{"file":"crates/metaspec-core/src/quality/spec/tunability.rs","line":76,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"counting non-mapping documents in the share survives the unit's tests and the acceptance; killed by the new case on a list document"},
{"file":"crates/metaspec-core/src/quality/spec/tunability.rs","line":109,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the share gap over classes holding no document had no test, so dropping its needs L2 survived; killed by the new case"},
{"file":"crates/metaspec-core/src/quality/spec/tunability.rs","line":118,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"wrapping_add in place of saturating_add survives the unit's tests; killed by the new two-saturated-documents case"},
{"file":"crates/metaspec-core/src/quality/spec/tunability.rs","line":117,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a document whose space saturates is counted as u64::MAX points offered while search::run (run.rs:242) refuses to search it, contrary to P1"},
{"file":"crates/metaspec-core/tests/cases/quality/tunability.rs","line":286,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the story says its five test marks give 2 ignored, which cannot satisfy its own rule dimensions + ignored = 5; the code's 3 (D430) is consistent and the story text needs amending"}
]
```
