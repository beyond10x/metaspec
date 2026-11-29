---
format: aep.planning-md/3
id: review-result:adversary-search-enumerate-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-enumerate
relations:
- reviews: story:search-enumerate
revision: 1
---
# aep:adversary, pass 1, story:search-enumerate

unit: story:search-enumerate, uncommitted working tree on base bf12996, worktree `<worktree>`
verdict: CONFIRMED (one INFEASIBLE)
cases: executed 7→13, red 4
origin: introduced 3 / pre-existing 1 / undecided 0
wrote-outside-worktree: none
needs-coordinator: the large-space finding (F3) and the time-limit record (J1) need a change to the story or schema text before code can fix them.

**1. Diff stat**

`git diff --stat` only counts tracked files. Against the implementor's tree I changed two things, both test files: `crates/metaspec-core/tests/cases/mod.rs` gets one line (`mod search_run_adversary;`) and `crates/metaspec-core/tests/cases/search_run_adversary.rs` is new (untracked). No implementation file, fixture or existing test was touched.
```
 CHANGELOG.md                            | 30 ++++++++++++++++++++++++++++++
 crates/metaspec-core/src/search/mod.rs  |  5 +++++
 crates/metaspec-core/tests/cases/mod.rs |  2 ++
 crates/metaspec/src/main.rs             | 29 +++++++++++++++++++++++------
?? crates/metaspec-core/tests/cases/search_run_adversary.rs   (mine)
```

**2. Cases added** (in `crates/metaspec-core/tests/cases/search_run_adversary.rs`; output below is from running only these cases, before the suite)

- **F1 `search_run_adv_a_time_limited_search_writes_the_same_bytes_twice`: RED.** Runs the same seed and document twice with the slow stub and `time_limit_seconds = 1`, and expects the same bytes.
  `harbor: the same seed on the same document gives different bytes; messages [None, Some("the check ran over its deadline of 0.968277898 s and was killed")] vs [None, Some("the check ran over its deadline of 0.974798456 s and was killed")]`
  - Cause: `run.rs:244` passes the fractional time left as the deadline. `tool.rs:368` writes it with `as_secs_f64()`. So the bytes change from run to run, and the message names a deadline that is neither `--deadline` nor `--time-limit`.
- **F2 `search_run_adv_a_space_within_the_budget_gives_the_same_bytes_for_any_seed`: RED.** Seed 7 and seed 8 with budget 50 (the space fits, nothing is drawn) should give equal bytes. The story says "when the space fits, the seed changes nothing", and the schema says `seed` is "null for a search that draws none".
  `harbor: a space within the budget draws nothing, yet seed 7 and seed 8 differ`
  - Cause: `run.rs:300` always writes `seed: Some(self.options.seed)`.
- **F3 `search_run_adv_a_space_too_wide_to_list_is_still_searched_within_the_budget`: RED.** A copy of the marked document with 62 more two-value places, searched with budget 1, should give 1 variant, `runs` 2 and stop `budget`.
  `harbor: a search of budget 1 is refused: the space has 13835058055282163711 candidates, more than this machine can list`
  - This is a fifth refusal reason that the story does not list.
- **F4 `search_run_adv_a_tool_whose_child_keeps_its_output_open_stops_at_the_time_limit`: RED.** The tool starts `sleep 2 &`, answers and exits. With a time limit of 1 s the search should end in under 1.5 s.
  `harbor: a time limit of 1 s, the search took 2.019980045s; baseline Ran, stop deadline`
- **M1 `search_run_adv_a_budget_equal_to_the_candidates_keeps_the_odometer_order`: green.** Budget equal to the number of candidates, seed 2: odometer order, stop `budget`, `runs` 3. It catches the mutant that turns `candidates > budget` into `>=` at `run.rs:375` (with seed 2 that mutant swaps to `[p2, p1]`). No existing test covers this. I reasoned the mutant through; I did not build and run it.
- **M2 `search_run_adv_a_run_killed_at_its_own_deadline_does_not_stop_the_search`: green, 1.2 s.** With `deadline_seconds = 1` and the default time limit, the result is `[Ran, TimedOut]`, stop `exhausted`, `runs` 3. It catches the mutant "any TimedOut sets `deadline_hit`". No existing test covers this.

**3. Suite run** (after the cases existed)

`cargo nextest run -p metaspec-core search_run`, exit 100:
```
Starting 13 tests across 1 binary (257 tests skipped)
Summary [3.780s] 13 tests run: 9 passed, 4 failed, 257 skipped
FAIL search_run_adv_a_space_too_wide_to_list_is_still_searched_within_the_budget
FAIL search_run_adv_a_space_within_the_budget_gives_the_same_bytes_for_any_seed
FAIL search_run_adv_a_time_limited_search_writes_the_same_bytes_twice
FAIL search_run_adv_a_tool_whose_child_keeps_its_output_open_stops_at_the_time_limit
```
The before count comes from `cargo nextest run -p metaspec-core -E 'test(search_run) - test(search_run_adv_)'` with my 6 cases deselected: 7 tests run, 7 passed, exit 0. No test runs over 2.3 s.

**4. Findings**

| # | file:line | verdict | origin | what reaches it |
|---|---|---|---|---|
| F1 | `crates/metaspec-core/src/search/run.rs:244` | NEEDS-CHANGE | introduced | Every `--time-limit` that cuts a run short; at the default 300 s, any search that runs long. Fix: write the deadline as a whole number of seconds, or a fixed text such as "killed at the time limit". |
| F2 | `crates/metaspec-core/src/search/run.rs:300` | CONFIRMED | introduced | Every enumeration whose space fits the budget (the default budget 50). Fix: write `seed: null` when nothing is drawn, then re-bless the two golden files (they hold `"seed": 7`). The story's Output list names `seed`, so the fix could also go into the schema's wording; severity is warning. |
| F3 | `crates/metaspec-core/src/search/run.rs:372` | INFEASIBLE | introduced | Any document whose places multiply past about 2^60 is refused. Not tested: `vm.overcommit_memory` is `1` on this host, so the reserve succeeds for a space of about 2^33 points (64 GiB) and then `extend` fills it, which risks an out-of-memory kill. The story text ("Fisher-Yates from the end", full shuffle, then the first `budget`) requires O(space) memory and draws, so a fix within this story is not possible. It needs a lazy sampling rule in the story. |
| F4 | `crates/metaspec-core/src/tool.rs:181` | CONFIRMED | pre-existing | Any pack tool that leaves a background process holding stdout or stderr. `tool.rs` is unchanged since bf12996, and `metaspec score` already reaches the same wait. The search makes it break the story's sentence "a tool run never runs past the time limit". Fix: give the stdout/stderr joins a bound of the remaining deadline, and kill the group after the leader exits. |
| J1 | story Scope, "the defaults are printed by `--help` and recorded in the result" | INFEASIBLE | introduced | The time limit is not recorded. `schema/metaspec-result-1.schema.json` has `additionalProperties: false` and no member for it, so the story or the schema must change. |

The tree these findings cover: the uncommitted working tree on bf12996.

**5. Attacked and not broken**
- The rng matches the SplitMix64 constants and the Fisher-Yates loop as written in the story.
- `stop_reason` precedence matches the story's rows, and enumeration passes `moved = true`.
- Budget counting and `runs` counting (baseline + one per check) hold.
- The killed process group: the slow stub's `sleep 10` dies, since the existing test finishes under 5 s.
- The original document's bytes are unchanged.
- The `<state>/search` scratch directory is emptied, including after a kill.
- The CLI validates with `result::write` before writing.
- CLI exit codes, read in the code but not run: refusals give 1, clap errors and bad words give 2, and the `range(1..)` limits give 2.
- Verdicts are computed only for `Ran`, and validation recomputes them.
- The implementor's reading "the cases call `enumerate`, not the binary": no `metaspec search` case runs the binary, so CLI flag parsing and `--out` are untested. This is a gap, not a defect I could make red here.

**6. Paths written outside the worktree:** none. My three logs under the worktree's `target/` were deleted. The tests' own scratch directories are under `CARGO_TARGET_TMPDIR/metaspec-core/search-run-adv-*`, the same place the existing tests use.

```findings
[
{"file":"crates/metaspec-core/src/search/run.rs","line":244,"category":"property","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a run killed at the time limit records the fractional time left in its message, so the same seed on the same document writes different bytes"},
{"file":"crates/metaspec-core/src/search/run.rs","line":300,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"seed is written even when the space fits the budget and nothing is drawn, so two seeds give different bytes against the story and the schema's null rule"},
{"file":"crates/metaspec-core/src/search/run.rs","line":372,"category":"boundary","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"enumeration lists and shuffles every point before scoring, so a wide space is refused outright and a space near 2^33 points can exhaust memory on an overcommitting host, as the story's full-shuffle text requires"},
{"file":"crates/metaspec-core/src/tool.rs","line":181,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"pre-existing","message":"after a tool exits, its output joins wait without a bound for a background child holding the pipes, so the search overruns its time limit"},
{"file":"story:search-enumerate","line":null,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the story says the defaults are recorded in the result, but the time limit has no member in the closed result schema"}
]
```
