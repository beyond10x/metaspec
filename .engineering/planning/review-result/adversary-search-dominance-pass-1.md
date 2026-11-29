---
format: aep.planning-md/3
id: review-result:adversary-search-dominance-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-dominance
relations:
- reviews: story:search-dominance
revision: 1
---
# aep:adversary, pass 1, story:search-dominance

```
unit: story:search-dominance, uncommitted working tree on base 937f169 (worktree search-dominance)
verdict: NEEDS-CHANGE
cases: executed 314→319, red 4
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: F1. The story's Scope says outright that a KPI answered by only one of the two candidates is left out of dominance. The blocker's answer says every KPI with a direction must be at least as good. These conflict, and only you can say which one wins.
```

**1. Diff stat**

`git --no-pager diff --stat` also lists the implementor's uncommitted files. I changed two things, both test files:
- `crates/metaspec-core/tests/cases/mod.rs`: one line, `mod search_order_adversary;`
- `crates/metaspec-core/tests/cases/search_order_adversary.rs`: new, untracked

I edited no implementation file.

**2. Cases added**

File: `<worktree>/crates/metaspec-core/tests/cases/search_order_adversary.rs`. Run alone with `cargo nextest run -p metaspec-core search_order_adv_`: 5 run, 1 passed, 4 failed.

- `search_order_adv_a_candidate_missing_a_kpi_with_a_direction_does_not_dominate` (RED)
  - Setup: the baseline has `zz_x`=1 and `zz_y`=5, both higher-is-better and not gated. The candidate has `zz_x`=2 and no `zz_y`.
  - Expected: `!dominates`. Observed: `dominates` is true.
  - Output: `panicked at …search_order_adversary.rs:82:5: the blocker's answer: every KPI with a direction at least as good; zz_y is not shown to be at least as good, so the candidate does not dominate the baseline`
- `search_order_adv_a_variant_missing_a_kpi_is_not_best_and_keeps_the_baseline_in_the_front` (RED)
  - Output: `left: (["v1"], Some("v1"))  right: (["baseline", "v1"], None)`
  - So `best` names a variant that never answered a KPI the baseline answered.
- `search_order_adv_the_baseline_stays_in_the_front_when_the_lone_member_is_worse_than_it` (RED)
  - Setup: v1 answers only `zz_x`; v2 is better on `zz_x` and worse than the baseline on `zz_y`.
  - Output: `v2 is worse than the baseline on zz_y and v1 does not answer zz_y: nothing dominates the baseline, yet the front is ["v2"]`
  - Leaving one-sided KPIs out makes dominance non-transitive. The baseline is pushed out by v1, which is itself dominated, so the front ends up as a single member that is worse than the baseline.
- `search_order_adv_validate_refuses_a_front_holding_a_variant_that_fails_a_gate_it_omits` (RED)
  - Setup: a variant fails the gated `zz_gate`, records neither `gate_failed` nor `feasible` (the schema allows this), and the result records `front [baseline, v1]`.
  - Output: `panicked at …:168:5: a front that holds a variant failing a gate is a lie the order refuses (an infeasible candidate is in no front)`
  - `validate` accepts it.
- `search_order_adv_validate_refuses_each_lie_of_front_and_best` (GREEN)
  - On the gate result it refuses each of: a missing member, an extra member, an added baseline, a best outside the front, an unknown id, a missing best, and a best without a front.

**3. Suite run**

`cargo nextest run -p metaspec-core`: `Summary [17.655s] 319 tests run: 315 passed, 4 failed, 0 skipped`, exit 100. The 4 failures are the 4 red cases above.

Before count: `cargo nextest run -p metaspec-core -E 'not test(search_order_adv_)'` gave `314 tests run: 314 passed, 5 skipped`, exit 0. That run excludes my 5 cases. No test took over 5 s; the slowest was 7.979 s, an existing batch test.

**4. Findings**

- **F1** `crates/metaspec-core/src/search/order.rs:22`. NEEDS-CHANGE, introduced, blocker.
  - Measured: the three missing-KPI cases above.
  - What reaches it: any pack tool whose answer leaves out an ungated KPI with a direction for one document. `run::result` calls `order::rank`, so it shows up in the `front` and `best` of every search.
  - The rule contradicts the blocker's answer. It also contradicts the reason `story:search-gate` gives for refusing a missing gated value: "a missing value cannot show that the candidate is no worse".
  - It matches the story's Scope text word for word, so you have to choose:
    - **A (default):** a KPI with a direction that the reference answers and the candidate does not counts as not at least as good. Fix at `order.rs:22`.
    - **B:** keep the story's wording and amend the blocker's reading.
- **F2** `crates/metaspec-core/src/search/result.rs:431`. INFEASIBLE, introduced, note.
  - Measured: the gate-omitted case above. `ranking` judges whether a candidate is feasible from the recorded `gate_failed`, and `gates()` skips any variant that records neither field.
  - What reaches it: nothing I found. `run::result` always writes the gate fields, and an older writer never writes `front`. Only a hand-made result builds this state.
  - Fix: recompute `score::gate` for each variant inside `ranking` before calling `rank`.
- **F3** `crates/metaspec-core/tests/cases/search_order.rs:268`. CONFIRMED, introduced, note.
  - The test is self-referential: it computes the expected front with `order::front`, the function under test, and `result::read` already recomputes it. It would stay green if the order were wrong and the goldens were re-recorded with it.
  - I did not run a mutant.
  - I hand-checked all four goldens and they are right: harbor `[baseline, v1]` (incomparable), orchard `[baseline, v1]` (no KPIs, equal), both gate searches `best v1` with `front [v1]`.

**5. Attacked and could not break**

- **Direction and value comparison:**
  - direction `none` is left out;
  - equal scores give no dominance and both stay in the front;
  - an integer compared with a float uses `order()`, and 1 against 1.0 is `same`.
- **Infeasible candidates:**
  - they are never in the front and never better than a feasible one;
  - among themselves they rank: ran, then gated findings, then failed gates;
  - `gated` None with state `ran` cannot occur, because the score schema requires it.
- **The baseline:** one that did not run, or ran and was invalid, is infeasible and leaves the front; the lone variant is then `best`.
- **`best`:**
  - ties for best give no `best`;
  - a single variant that is equal to or incomparable with the baseline gives `[baseline, v1]` and no `best`;
  - the rule for when `best` exists matches the story.
- **Front order and ids:**
  - the front order is deterministic, in list order;
  - ids are forced to v1..vn in evaluation order, so `baseline` cannot clash with one.
- **Schema and validation:**
  - the schema refuses a `best` of `baseline`, duplicates in `front`, and ids outside `^v[1-9][0-9]*$`;
  - `validate` refuses a well-formed but unknown id;
  - `strategy` and `beam_width` are written as absent, and the schema enum and minimum hold.

**6. Paths written outside the worktree**

None. The build output went to the worktree's own `target/`.

```findings
[
{"file":"crates/metaspec-core/src/search/order.rs","line":22,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"dominance leaves out a KPI with a direction that the dominating candidate does not answer, against the blocker's \"every KPI with a direction at least as good\", so a variant lacking a KPI becomes best and the front can drop a baseline that nothing in it dominates"},
{"file":"crates/metaspec-core/src/search/result.rs","line":431,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"ranking trusts recorded gate fields, so a hand-made result whose variant omits gate_failed and feasible gets a front holding a gate-failing variant accepted"},
{"file":"crates/metaspec-core/tests/cases/search_order.rs","line":268,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the golden test computes its expected front with order::front itself and cannot fail if the order and the re-recorded goldens are wrong together"}
]
```
