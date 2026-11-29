---
format: aep.planning-md/3
id: review-result:adversary-search-gate-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-gate
relations:
- reviews: story:search-gate
revision: 1
---
# aep:adversary, pass 1, story:search-gate

```
unit: story:search-gate in the metaspec worktree search-gate (base f12807a plus the uncommitted change; design/metaspec.md left alone)
verdict: NEEDS-CHANGE
cases: executed 296→301, red 5
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: whether a baseline with no KPI values (its check or its simulation did not answer) should make every candidate infeasible; the Scope says it should not, so I did not write it as a failing case
```

All 5 new cases fail on the defect they name. The answer to your question is yes: a recorded result can lie about `gate_failed` and `feasible`. `result::read` (and so `metaspec docs build --result`) accepts it, and the page shows it without computing anything.

**1. What I changed** (only test files)

```
 crates/metaspec-core/tests/cases/mod.rs | 2 ++     (1 line is the implementor's `mod search_gate;`, 1 is mine)
?? crates/metaspec-core/tests/cases/search_gate_adversary.rs   (new, 161 lines)
```

**2. The cases, each run alone first** (`cargo nextest run -p metaspec-core search_gate_adv`: 5 run, 0 passed, 5 failed, exit 100). Each case first checks that the unchanged recorded file still reads, then changes one member.

| Test | Expected | Observed (red output, verbatim) |
|---|---|---|
| `search_gate_adv_read_refuses_feasible_true_on_a_variant_worse_on_a_gated_kpi` | In `gate/<pack>-search.json`, remove `gate_failed` from v2 (verdict `worse` on the gated KPI) and set `feasible: true`: `read` refuses it | `:39 … harbor-search.json: a variant whose verdict on a gated KPI is worse than the baseline's, recorded with no gate_failed and feasible true, is read as it is` |
| `search_gate_adv_read_refuses_feasible_true_on_an_invalid_variant` | In `<pack>.json`, a variant that ran with `valid: false` gets `feasible: true`: refused | `:69 … harbor.json: a variant whose check found it not valid, recorded with feasible true, is read as it is` |
| `search_gate_adv_read_refuses_gate_failed_on_a_variant_better_on_every_kpi` | v1 (verdict `better`) gets `gate_failed: [its KPI]` and `feasible: false`: refused | `:94 … harbor-search.json: a variant better than the baseline on its gated KPI, recorded as failing that gate and not feasible, is read as it is` |
| `search_gate_adv_read_refuses_a_baseline_with_gate_failed_or_feasible` | The baseline score gets `feasible`, or `gate_failed`: refused (the story says "the score of the baseline has none", and so does the schema description) | `:113 … harbor-search.json: the baseline's score has no feasible (story, schema), yet one is read` |
| `search_gate_adv_score_schema_refuses_feasible_true_with_gate_failed_or_not_valid` | A `zz_` score with state `ran`, `gate_failed: ["zz_g"]` and `feasible: true` breaks `metaspec-score/1`, as the CHANGELOG line says | `:153 feasible true beside a gate_failed is valid against metaspec-score/1` |

**3. Suite run** (after the cases existed): `cargo nextest run -p metaspec-core` gave `Summary [6.400s] 301 tests run: 296 passed, 5 failed`, exit 100. The 5 failures are the cases above. Run again with `-E 'not test(/search_gate_adv_/)'` (my file left out): `296 tests run: 296 passed`, exit 0. No test over 5 s.

**4. Findings**

- **F1 (NEEDS-CHANGE, introduced, warning): a recorded result can lie.** `crates/metaspec-core/src/search/result.rs:191` (`validate`) recomputes the verdicts but never checks `gate_failed` or `feasible`. A result with a false value passes `read`.
  - Reached by: `crates/metaspec/src/docs.rs:34` (`metaspec docs build --result <file>`) puts it into the page. Later, `story:search-dominance` reads `feasible` to rank candidates.
  - Fix: after `verdicts(&result)`, run `score::gate(&baseline, &mut copy)` on each variant and refuse any difference, the same way verdicts are refused. That only calls the predicate, it does not restate it.
  - Tests: the first three rows above.
- **F2 (NEEDS-CHANGE, introduced, warning): the baseline can carry `gate_failed` and `feasible`.** `schema/metaspec-result-1.schema.json:22`: `baseline.score` forbids only `verdicts`.
  - Fix: add `"gate_failed": false, "feasible": false` next to `"verdicts": false`.
  - Test: `search_gate_adv_read_refuses_a_baseline_with_gate_failed_or_feasible`.
- **F3 (CONFIRMED, introduced, note): the CHANGELOG promises a schema rule that does not exist.** The CHANGELOG says `feasible` is "true only when the state is `ran`, the document is valid and there is no `gate_failed`". The schema enforces only the `ran` part (`schema/metaspec-score-1.schema.json:54`).
  - Fix, one of two: the `then` branch gets `if valid=false or gate_failed is present then feasible const false`, or the CHANGELOG line is reworded.
  - Test: `search_gate_adv_score_schema_refuses_feasible_true_with_gate_failed_or_not_valid`.
- **J1 (judgement, no test, note): a baseline with no KPI values makes everything pass the gate.** `crates/metaspec-core/src/search/score.rs:289`. If the baseline's check or simulation did not answer, every valid candidate becomes feasible. With `--simulate`, a timed-out baseline simulation does this. This follows the Scope ("the gated KPIs the baseline answered"). But then "the original is the floor" holds with no floor at all, and `Run::start`/`enumerate` do not refuse that search.
- **J2 (judgement, no test, note): the `gate` flag itself is not checked.** `result.rs:191`. Even with F1 fixed, `read` takes the recorded `gate` of each KPI as given. `docs.rs` has the pack loaded and could compare it with the catalogue.

**5. What I attacked and could not break**

These come from reading the code. I wrote no cases for them because none failed.
- A gated KPI only in the candidate: verdict `not_ordered`, passes, as the Scope says. A gated KPI only in the baseline: fails.
- Direction `none` never fails (tested by the implementor). Equal values give `same` and pass.
- Integer against float compares by value (2 vs 2.0 is `same`). The precision limit above 2^53 is in `compare` from an earlier story, not this one.
- An invalid candidate that passes every gate gets `feasible: false`.
- The catalogue's `gate` is read per KPI in `score::kpi`, and `--simulate` values take the same path.
- A declared batch goes through `Run::result` too, so it is gated the same way.
- The writer only writes `gate_failed` when the state is `ran`, which matches the schema's `else` branch.
- Recorded searches are byte-identical on a second run: no time values, and `seed` is null because enumerate draws nothing when the candidates fit the budget.
- The CLI `search` is `enumerate` plus `write`, the same as the test's path.
- The stub's regex matches only the marked form `field: {value: …}`.

**6. Paths written outside the worktree:** none. The logs are inside the worktree, in its ignored build directory: `<worktree>/target/adv/{alone,suite,before}.log`. I held the worktree lease `adversary-search-gate-1` during the review and released it.

**7.**

```findings
[
{"file":"crates/metaspec-core/src/search/result.rs","line":191,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"validate recomputes verdicts but not gate_failed or feasible, so read and metaspec docs build accept a recorded variant marked feasible while it is worse on a gated KPI or invalid, or marked failing a gate it passes"},
{"file":"schema/metaspec-result-1.schema.json","line":22,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the baseline score forbids only verdicts, so a result whose baseline carries feasible or gate_failed is read although the story and the schema description say the baseline has none"},
{"file":"schema/metaspec-score-1.schema.json","line":54,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the CHANGELOG says feasible is true only when valid and without gate_failed, but the schema enforces only the state ran part and accepts feasible true beside gate_failed or valid false"},
{"file":"crates/metaspec-core/src/search/score.rs","line":289,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a baseline without KPI values (check or simulation not answered) makes every valid candidate feasible, so the original is the floor holds with no floor and nothing refuses that search"},
{"file":"crates/metaspec-core/src/search/result.rs","line":191,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"even with a recompute, read trusts the recorded gate flag of each KPI entry, which only a reader holding the pack catalogue (docs build) could check"}
]
```
