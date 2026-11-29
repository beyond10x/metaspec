---
format: aep.planning-md/3
id: review-result:adversary-search-batch-scoring-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-batch-scoring
relations:
- reviews: story:search-batch-scoring
revision: 1
---
# aep:adversary, pass 1, story:search-batch-scoring

I wrote three failing tests, and all three are still red. Two findings break the story's promise that a batch gives the same result as one run per candidate, apart from `runs`.

```
unit: story:search-batch-scoring, uncommitted working tree on base c5533bf (<worktree>)
verdict: NEEDS-CHANGE
cases: executed 289→292, red 3
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: finding 1 needs a decision: change the code, the fixture adapters, or narrow the "byte for byte" claim in the contract
```

**1. `git --no-pager diff --stat`**

The stat below is mostly the implementor's uncommitted work. My only changes are one line in `tests/cases/mod.rs` (`mod search_batch_adversary;`) and the new untracked file `crates/metaspec-core/tests/cases/search_batch_adversary.rs`. Both are test paths. No implementation file was touched.
```
 crates/metaspec-core/tests/cases/mod.rs  |   2 +   (1 line is mine)
 ... 12 other files: the implementor's changes, untouched
 13 files changed, 773 insertions(+), 123 deletions(-)
?? crates/metaspec-core/tests/cases/search_batch_adversary.rs   (mine)
```

**2. The cases I added** (run alone with `cargo nextest run -p metaspec-core search_batch_adv_`; all three are red now)

- **`search_batch_adv_a_simulation_the_tool_refuses_scores_as_one_run_per_candidate`** (0.4 s)
  - Setup: a 6-point space. The simulation is the unit's own simulate stub behind a wrapper that hides documents holding `value: zz_refuse`, so the stub refuses them as missing.
  - Single run: the stub exits 2, which the fixture adapter does not list, so the candidate is `Failed`. Batch: the stub answers an entry and exits 0, so the candidate is `Refused`. Both are exactly what the stub documents.
  ```
  left: [(Ran, None), (Refused, Some("no such plan")), (Refused, Some("no such plan")), (Ran, None), (Refused, Some("no such plan"))]
  right: [(Ran, None), (Failed, Some("the tool ended with exit 2, which the adapter names as no answer: no such plan")), ... ]
  ```
- **`search_batch_adv_after_a_simulation_cut_by_the_time_limit_no_later_candidate_is_listed`** (2.1 s)
  - Setup: the check is batched (limit 4), the simulation runs once per candidate, the time limit is 1 s, and the first candidate's simulation sleeps.
  - A run per candidate stops after that candidate. The batch still lists the second candidate, with a simulation that never ran.
  ```
  left: [(TimedOut, Some("the simulation was killed at the time limit of 1 s")), (TimedOut, Some("the time limit of 1 s passed before the simulation ran"))]
  right: [(TimedOut, Some("the simulation was killed at the time limit of 1 s"))]
  ```
- **`search_batch_adv_after_a_simulate_batch_cut_by_the_time_limit_no_later_batch_is_listed`** (1.1 s)
  - Setup: 12 points, check limit 4, simulate limit 2, the first simulate batch is cut by the time limit.
  - The second simulate batch of the group is still listed.
  ```
  harbor: candidates listed after the cut: [(TimedOut, "...killed at the time limit of 1 s") x2, (TimedOut, "the time limit of 1 s passed before the simulation ran") x2]
  left: ["v3", "v4"]   right: []
  ```

**3. Suite run** (after the cases existed)

- `cargo nextest run -p metaspec-core --no-fail-fast`: `Summary [16.383s] 292 tests run: 289 passed, 3 failed, 0 skipped`, exit 100. The 3 failures are the cases above.
- The same run without my file (`-E 'not test(search_batch_adv_)'`): `Summary [7.430s] 289 tests run: 289 passed, 3 skipped`, exit 0.

**4. Findings**

1. **A refused simulation gets a different state in a batch.** `crates/metaspec-core/src/adapter.rs:116` maps an entry's error text to `Refused`. A single simulate run checks the exit code first, so the same refusal with an exit code the adapter does not list is `Failed` with another message.
   - What reaches it: the unit's own stubs and fixture adapters, as soon as a simulation refuses a candidate whose check ran. Exit 2 (harbor) and exit 3 (orchard) are not in the default `exit: [0]`.
   - Possible fixes:
     - state in the contract that a batch can only match a single run whose refusal exit is listed, and add that code to `exit` in `fixtures/search/simulate-*.yaml`;
     - or narrow the "byte for byte" claim.
   - NEEDS-CHANGE, introduced, blocker.
2. **The time limit stops the checks of a group but not its simulations.** In `crates/metaspec-core/src/search/batch.rs:159-182` the simulate loops never check `deadline_hit`. So after a cut, every later candidate of the group gets the "passed before the simulation ran" result and is listed.
   - This contradicts your own stated choice that later candidates are not scored, and it differs from a run per candidate.
   - What reaches it: `--simulate` with a batched check or simulation and a time limit that runs out inside a group.
   - Fix: stop the simulate loop once `deadline_hit` is set, and cut the group at the first candidate whose simulation never ran, as the check side already does.
   - Two tests: `search_batch_adv_after_a_simulation_cut_by_the_time_limit_no_later_candidate_is_listed` and `search_batch_adv_after_a_simulate_batch_cut_by_the_time_limit_no_later_batch_is_listed`.
   - NEEDS-CHANGE, introduced, warning.
3. **Nothing bounds the length of the argument list** (`crates/metaspec-core/src/tool.rs:634`; the schema has no maximum for `limit`).
   - When `limit` times the path length passes ARG_MAX (2 MiB on this host, about 12,000 candidates at the scratch path length these tests use), the start fails and the whole batch is `Failed`. A run per candidate works.
   - What reaches it: nothing found. No pack declares a batch yet, and it needs both `--budget` and `limit` near 12,000. I wrote no test, because the result depends on the host's stack limit.
   - INFEASIBLE, introduced, note.
4. **Two different limits waste runs.** The group size is the largest limit (`crates/metaspec-core/src/search/batch.rs:18`), and each verb splits the group by its own limit (`:124`). With check limit 2 and simulate limit 3, check runs 2+1 per group: 7 batch runs for 11 candidates where 6 would do.
   - The result is still equal (my probe passed); only `runs` is higher than needed.
   - I got this from reading the code; I did not measure `runs`.
   - CONFIRMED, introduced, note.

**5. Attacked and could not break**

- Mixed limits (2/3, 3/2, 2/2, 100/3) and budgets 1, 4, 8 and 9 (seed 7, which draws points) with check and simulate batched: results equal, byte for byte apart from `runs`. This was a probe, removed when green.
- Scratch directory after a batch killed at the deadline, with the state path containing spaces: left empty, and every candidate `timed_out`. Probe, removed.
- A missing, extra or duplicate entry, or a non-JSON answer: the count check fails the whole batch, as the contract says.
- Entries cannot be mapped to the wrong candidate: the zips run over lists of equal length.
- A limit of 0 or 1 is refused by the schema and by `manifest::parse`. In code, `max(1)` guards it.
- Digest: a tool without `batch` serialises without it.

**6. Paths written outside the worktree**

None. Logs are in `target/adv-logs/` and test scratch in `target/tmp/metaspec-core/search-batch-adv-*`, both inside the worktree. My session lease is released.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/adapter.rs","line":116,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a simulation the tool refuses with an exit code outside the adapter's exit list is Failed with one run per candidate and Refused in a batch, so the result differs beyond runs (search_batch_adv_a_simulation_the_tool_refuses_scores_as_one_run_per_candidate)"},
{"file":"crates/metaspec-core/src/search/batch.rs","line":159,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"after the time limit cuts a simulation inside a group, the later candidates of the group are still listed with \"passed before the simulation ran\" instead of not being scored (search_batch_adv_after_a_simulation_cut_by_the_time_limit_no_later_candidate_is_listed, search_batch_adv_after_a_simulate_batch_cut_by_the_time_limit_no_later_batch_is_listed)"},
{"file":"crates/metaspec-core/src/tool.rs","line":634,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a batch's paths go into argv with no bound and the schema has no maximum for limit, so past ARG_MAX the whole batch fails where one run per candidate works; nothing found that reaches it today"},
{"file":"crates/metaspec-core/src/search/batch.rs","line":18,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"with different limits per verb, the group size is the largest limit and the other verb splits each group, so it makes more batch runs than it needs (7 instead of 6 for limits 2 and 3 over 11 candidates)"}
]
```
