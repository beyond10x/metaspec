---
format: aep.planning-md/3
id: review-result:adversary-kpi-quality-values-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:kpi-quality-values
relations:
- reviews: story:kpi-quality-values
revision: 1
---
# aep:adversary, pass 1, story:kpi-quality-values


unit: story:kpi-quality-values, the uncommitted tree at <worktree> (base 10343a8 plus 66 changed files)
verdict: NEEDS-CHANGE
cases: executed 514→518, red 1
origin: introduced 7 / pre-existing 0 / undecided 0
wrote-outside-worktree: 2 places (one scratch directory, one managed worktree)
needs-coordinator: a story decision on findings 1, 5 and 7. The story text asks for `counts` only, includes broken examples, and expects agenticspec to have no check adapter.

**1. Diff stat**

```
 crates/metaspec-core/tests/cases/quality/mod.rs | 1 +
 1 file changed, 1 insertion(+)
```
There is also one new untracked file, `crates/metaspec-core/tests/cases/quality/values_adversary.rs` (270 lines). Both are test files. I changed no implementation file.

**2. Cases added** (`tests/cases/quality/values_adversary.rs`)

| case | asserts | now | red when |
|---|---|---|---|
| `a_kpi_the_check_answers_a_value_for_by_kpi_id_is_not_behind_alive` | A KPI the tool reports at the adapter's `kpis` pointer is not behind alive | **red** | now |
| `a_kpi_counted_zero_on_every_document_that_has_it_is_alive` | A KPI counted 0 is alive and flat | green | under mutant `alive_nonzero` |
| `two_flat_kpis_equal_on_every_document_are_no_pair` | Two flat KPIs that agree everywhere are not a redundant pair | green | under mutant `pairs_alive` |
| `a_check_that_answers_on_no_document_makes_the_three_readings_gaps` | A tool that cannot start gives three gaps at L3, not values | green | under mutant `no_answer` |

The red case run alone (`cargo nextest run -p metaspec-core -E 'test(/quality::values_adversary::/)'`, exit 100):
```
FAIL [   0.289s] (3/4) metaspec-core::main cases::quality::values_adversary::a_kpi_the_check_answers_a_value_for_by_kpi_id_is_not_behind_alive
panicked at crates/metaspec-core/tests/cases/quality/values_adversary.rs:266:5:
the tool answers a value for ["berth_idle_share", "crane_lift_rate"] at the adapter's kpis (/gauges), and alive lists them behind: ["berth_idle_share", "tug_wait_minutes", "crane_lift_rate"]
Summary [   1.048s] 4 tests run: 3 passed, 1 failed, 514 skipped
```

How the mutants were run: a copy of the unit's tree in the managed worktree `adv-kqv-mutant`, with `values.rs` switched by the environment variable `ADV_M`. The test filter was `quality::values(_adversary)?::`. Under each mutant all 12 of the unit's own cases passed (14 of 16 passed: the 12 plus 2 of mine). Only my guard caught it:
```
alive_nonzero: values_adversary.rs:173:5: assertion `left == right` failed: alive: ["berth_idle_share", "vessel_unmoored_count", "tug_wait_minutes", "crane_lift_rate"]
pairs_alive:   values_adversary.rs:199:5: assertion `left == right` failed
no_answer:     values_adversary.rs:219:9: alive: value 0.0
```

**3. Suite run** (after the cases existed)

`slot --tokens 8 --timeout 30m cargo nextest run -p metaspec-core --locked --no-fail-fast`
```
Starting 518 tests across 1 binary
FAIL [   0.297s] (281/518) ...values_adversary::a_kpi_the_check_answers_a_value_for_by_kpi_id_is_not_behind_alive
Summary [  16.479s] 518 tests run: 517 passed, 1 failed, 0 skipped
exit 100
```
The same command with `-E 'not test(/quality::values_adversary::/)'`: 514 tests run, 514 passed, exit 0, 20.3 s. An earlier run with the default single token hit the 120 s global timeout after 304 of 518 tests. That was the token count, not this unit. No test took over 5 s except `search_batch_with_simulate_each_verb_counts_its_own_batch_runs_and_baseline` (8.5 s), which this unit did not touch.

**4. Findings**

| # | file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|---|
| 1 | crates/metaspec-core/src/quality/kpis/values.rs:158 | alive reads only `counts`. The epic defines alive as KPIs "the pack's tool reports a value for". The adapter already reads those values through its `kpis` pointer, and document pages show them. On harbor, cove's page shows `berth_idle_share` 0.5 and `crane_lift_rate` 0, and both are listed behind alive. On agenticspec, all 11 ids at `/kpis` are catalogue ids and are all read as dead. Its discrimination of 0 comes from rule-violation counts that are 0 on every valid architecture. The row file computes its expected values the same way (`.[0].tally`, `.counts`), so the acceptance shares the defect. | NEEDS-CHANGE | introduced | Every `metaspec quality kpis` run on harbor, agenticspec and cloudspec. orgspec hides it because its `counts` and `kpis` both point at `/kpis`. |
| 2 | values.rs:169 | A mutant where alive needs a nonzero value survives all 12 of the unit's cases. | CONFIRMED | introduced | Only the agenticspec acceptance row would catch it; `task check` does not. |
| 3 | values.rs:123 | A mutant that pairs alive KPIs instead of non-flat ones survives the unit's cases. | CONFIRMED | introduced | Same: only the agenticspec acceptance row would catch it. |
| 4 | values.rs:69 | A mutant without the "no document answered" gap survives: alive reads value 0.0 instead of a gap. That is the silent zero the story forbids. | CONFIRMED | introduced | A pack whose tool is not built yet. orgspec's manifest runs `target/debug/orgspec`, which the consumer checkouts no longer have. |
| 5 | packs/orgspec.yaml:41 | orgspec's discrimination of 1.0 comes only from the 30 broken examples. Over the 8 organizations, 0 of the 19 alive KPIs vary. The committed baseline `quality/baselines/orgspec/discrimination.json` = 1.0 measures examples built to fail. This follows the story text ("every document of every parts-links/1 class"). | CONFIRMED | introduced | Every orgspec run. Measured with jq on target/acceptance/values/orgspec.answers. |
| 6 | crates/metaspec-docs/src/site.rs:489 | `check_summary` does not read `expect: invalid`. The orgspec docs site now says `refused` (8 valid, 30 refused) because of its broken examples. Cloudspec's broken class already behaved this way. The base status of orgspec, `valid`, is inferred, not run. | CONFIRMED | introduced | `metaspec docs build` on orgspec (target/acceptance/docs-orgspec/index.json). |
| 7 | design/metaspec.md:1705 | The acceptance statement asks for agenticspec gaps naming the missing check adapter. D414 replaces this with a manifest the run derives without `tool`, while agenticspec itself reads values. This is the implementor's decision; nobody has approved it. | CONFIRMED | introduced | The acceptance statement as written. |

Fixes I would name, not apply:
- **Finding 1:** read the adapter's `kpis` values next to `counts`. This needs a story change.
- **Findings 2 to 4:** keep the three guard cases.
- **Finding 5:** decide whether `expect: invalid` documents enter the three measures.

**5. Attacked and not broken**
- `broken_documents`: harbor 1, orgspec 30. The schema field is optional and `expect` takes only `invalid`.
- acceptance.sh: `pages:organization` gives the same count as before (8/8). The broken rows match an earlier run: 30/30 and 27/27.
- The extra harbor goldens follow from the new broken class only.
- Gap order: no counts, then no adapter, then untrusted.
- The tool runs once per document per question.
- Redundancy cost: pairs are formed over non-flat KPIs only; 172 ids times 13 documents is trivial.
- The output is deterministic: BTree sets and catalogue order.
- NaN, floats and strings cannot reach the measures: counts are u64. A non-integer count fails that document's check, and no pack emits one.
- No duplicate KPI ids in the real catalogues.
- `scripts/check-vocabulary.sh` is clean with my file in the tree.

**6. Paths written outside the worktree**
- `<scratch>/kqv/adversary/` holds `ag-ids.txt`, `unit.patch`, `untracked.txt`, `mutants.sh`, `suite.sh`, `red1.log`, `mutant-{alive_nonzero,pairs_alive,no_answer}.log`, `suite.log`, `suite2.log`, `suite-before.log`, `mutants.done` and `suite.done`. There is no target/ in it.
- The managed worktree `<worktree>` (id `adv-kqv-mutant`, 13 MB). Its cache is discarded; the tree itself is left for the coordinator.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/quality/kpis/values.rs","line":158,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"alive reads only counts, so KPI values the tool reports through the adapter's kpis pointer (harbor berth_idle_share and crane_lift_rate, agenticspec's 11 /kpis ids) are reported dead, against the epic's definition"},
{"file":"crates/metaspec-core/src/quality/kpis/values.rs","line":169,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a mutant where alive needs a nonzero value survives every case of the unit"},
{"file":"crates/metaspec-core/src/quality/kpis/values.rs","line":123,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a mutant that pairs alive instead of non-flat KPIs for redundancy survives every case of the unit"},
{"file":"crates/metaspec-core/src/quality/kpis/values.rs","line":69,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a mutant without the no-document-answered gap reads alive 0.0 as a value and survives every case of the unit"},
{"file":"packs/orgspec.yaml","line":41,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"orgspec discrimination 1.0 comes only from the 30 broken examples; over the 8 organizations none of the 19 alive KPIs vary, and the baseline commits 1.0"},
{"file":"crates/metaspec-docs/src/site.rs","line":489,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the site check summary ignores expect invalid, so orgspec's docs site now reads refused because of its broken examples"},
{"file":"design/metaspec.md","line":1705,"category":"acceptance","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"D414 replaces the acceptance statement's agenticspec no-check-adapter gap with a gap on a manifest the run derives, and nobody has approved that change"}
]
```
