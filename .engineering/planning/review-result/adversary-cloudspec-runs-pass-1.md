---
format: aep.planning-md/3
id: review-result:adversary-cloudspec-runs-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:cloudspec-runs
relations:
- reviews: story:cloudspec-runs
revision: 1
---
# aep:adversary, pass 1, story:cloudspec-runs


unit: story:cloudspec-runs, the uncommitted tree of its unit worktree on base 1bc48bb, run against cloudspec e48329b
verdict: NEEDS-CHANGE
cases: executed 76→79, red 1
origin: introduced 3 / pre-existing 0 / undecided 0

On cloudspec e48329b, `check --json` gives the same answer for all 12 candidates, so the check-batch rows pass whichever candidate each result is given to. The 74a1185 check and the batch-entry mutations behaved well.

Cases added in `scripts/acceptance.d/cloudspec-search-strict.sh`:
- `runs:check-tells-apart`: red. The candidates' own `check --json` answers take one value on e48329b, so `runs:kpis-check`, `runs:kpis-checked` and `runs:batch-same` stay equal under a check batch that gives its results to the wrong candidates.
- `runs:own-answered`: green, red on a probe whose candidate write is empty; the existing KPI rows then compare the baseline only.
- `runs:variants-original`: green, red on a probe that replaces a variant with the original values; `runs:variants` stays 11=11.

Attacked and could not break: batch entry mutations (`at: /results/0`, `at: /bogus`, `args: [check, --json]` turn 7 rows red; `limit: 1` refused by the schema; bogus simulate `at` turns 3 rows red). Dropping `--binding-beside` and `limit: 2` are caught only by the pin `runs:batch-declared`. On cloudspec 74a1185, 9 of 10 rows fail loudly. Batched and single runs give the same results on every variant.

```findings
[
{"file":"scripts/acceptance.d/cloudspec-runs.sh","line":311,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"on e48329b cloudspec check answers byte-identically for all 12 candidates, so runs:kpis-check, runs:kpis-checked and runs:batch-same cannot fail for a check batch that gives its results to the wrong candidates or checks the original each time (red row runs:check-tells-apart)."},
{"file":"scripts/acceptance.d/cloudspec-runs.sh","line":189,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"cr_own's empty-KPI fallback removes a candidate from both the found and the expected count, so with every variant's own answer missing the KPI rows compare only the baseline and stay green (87=87, 6=6), caught by runs:own-answered."},
{"file":"scripts/acceptance.d/cloudspec-runs.sh","line":226,"category":"mutant","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"runs:variants counts unique in-range vectors and stays 11=11 when a variant equal to the original stands in for a missing point, against its own comment \"none the original\" (built state, caught by runs:variants-original)."}
]
```
