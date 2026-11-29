---
format: aep.planning-md/3
id: review-result:adversary-search-beam-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-beam
relations:
- reviews: story:search-beam
revision: 1
---
# aep:adversary, pass 1, story:search-beam

No defect found in story:search-beam. I added 9 adversary tests and all pass. The new tests also close two gaps in the unit's own suite, which I report as notes.

```
unit: story:search-beam, uncommitted working tree on febd9d6 (branch search-beam)
verdict: CONFIRMED (3 notes, no red case)
cases: executed 430→439, red 0
origin: introduced 2 / pre-existing 1 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none
```

**1. Diff stat** (tracked files; the implementor's changes are included)
```
 CHANGELOG.md                            |  9 ++++++
 crates/metaspec-core/src/search/mod.rs  |  3 ++
 crates/metaspec-core/tests/cases/mod.rs |  2 ++
 crates/metaspec/src/search.rs           | 20 ++++++++++++-
 crates/metaspec/tests/main.rs           |  1 +
 crates/metaspec/tests/search_run/mod.rs | 53 +++++++++++++++++++++++++++++++++
 design/metaspec.md                      | 33 +++++++++++++++-----
```
What I changed, all test files:
- One `mod` line in each of `crates/metaspec-core/tests/cases/mod.rs` and `crates/metaspec/tests/main.rs`.
- New file `crates/metaspec-core/tests/cases/search_beam_adversary.rs`.
- New file `crates/metaspec/tests/search_beam_adversary/mod.rs`.

No implementation file was touched.

**2. Cases added.** All are green now; nothing was red on the first run. Every expected value was worked out by hand from the story before the first run.

Core tests, in `search_beam_adversary.rs`:
- `search_beam_adv_a_width_wider_than_every_front_keeps_it_as_scored_and_writes_no_seed`: width 4, seed 2. The beams are the fronts uncut: `[0],[1,4],[2,5,8],[6],[10],[14],[15]`. Stops `exhausted` after 16 runs, `seed` null.
- `search_beam_adv_width_1_leaves_the_local_top_where_hill_climbing_stops`: width 1, seed 2 reaches p15. Hill climbing with the same seed stops on p4.
- `search_beam_adv_a_round_without_a_feasible_candidate_is_ranked_before_the_seed_decides`: p1 has 1 gated finding, p4 has 2. The shuffle gives `[p4, p1]`, but `better` picks p1. Beams: `[0],[1],[5],[6],[10],[14],[15]`.
- `search_beam_adv_the_budget_cuts_a_round_and_the_beam_holds_only_what_it_scored`: budget 4, width 4. The beam becomes `[2,5]` and p8 is never scored.
- `search_beam_adv_a_neighbour_killed_at_its_deadline_is_scored_once_and_never_in_a_beam`: p4 is killed at a 1 s deadline. It is scored once and never rescored, even as a neighbour of p5. Stops `no_better_neighbour` after 14 runs, `seed` null.
- `search_beam_adv_the_time_limit_mid_round_stops_after_that_round`: stops `deadline`. Beams `[0],[1]`, 3 runs.
- `search_beam_adv_a_declared_batch_scores_each_round_in_one_run`: same result as case 1 with 7 runs.

CLI tests, in `search_beam_adversary/mod.rs`:
- `search_beam_adv_cli_the_default_width_is_4_and_only_beam_records_it`: without `--beam-width` the result records `beam_width` 4. `hill_climb` writes no `beam_width`.
- `search_beam_adv_cli_width_1_writes_the_same_bytes_to_out_and_stdout`.

Run of these cases alone: core 7 passed, 1.38 s; CLI 2 passed, 0.81 s. Slowest test 1.4 s.

**3. Suite run:** `cargo nextest run -p metaspec-core -p metaspec --locked` gave 439 run, 439 passed, exit 0, 10.8 s. The same run with `-E 'not test(/search_beam_adv_/)'` gave 430 run, 9 skipped (my 9 excluded).

**4. Findings**
- **Ranking without a feasible candidate is not tested** (`crates/metaspec-core/src/search/beam.rs:119`): CONFIRMED, introduced.
  - **Measured:** none. In the unit's case 3 the only round with no feasible candidate is a tie: p1 and p4 have 1 gated finding each. So a mutant that takes the first `width` of the shuffled order and never asks `better` gives the same `[p4]`.
  - **What catches it:** my ranked test. This is from reading, not a run against a mutated copy, because no scratch directory was assigned.
  - **What reaches it:** any round with no feasible candidate whose candidates have different gated counts.
- **No beam test asserts `seed` null** (`crates/metaspec-core/tests/cases/search_beam.rs:237`): CONFIRMED, introduced.
  - Every beam case asserts `Some(2)`, so a mutant that always writes the seed passes them.
  - My width-4 test and the CLI default test catch it.
  - Also, `search_beam.rs:363` `assert_eq!(beam::WIDTH, 4)` only pins the constant. My CLI test now checks that the default reaches the result.
- **`result::validate` does not tie `beam_width` to `strategy`** (`schema/metaspec-result-1.schema.json:33`): INFEASIBLE, pre-existing.
  - From reading the schema and `validate`, not run: a result with `strategy: beam` and no `beam_width` is accepted, and so is `beam_width` next to `hill_climb`.
  - No document states that rule, and the story excludes schema changes (`story:search-dominance` owns the schema), so I wrote no test for it.

**5. Attacked and not broken**
- Width larger and smaller than the front; ties kept in seeded order.
- Neighbours shared by two members are scored once; no point is revisited across rounds.
- The random stream continues across rounds.
- Budget, deadline kill and time limit in the middle of a round.
- A declared batch gives one run per round.
- `front` and `best` of a beam result, and the result validates.
- Same bytes on repeat runs, `--out` and stdout.
- Width 1 compared with hill climbing.
- All 4 goldens match the story's tables value by value.
- The acceptance check `grep -c` on the stop-reasons line prints `1`.
- I did not probe `--simulate`: it goes through the same `score_points` path as the batch case.

**6. Paths written outside the worktree:** none. Test scratch goes under the worktree's `target/` through `CARGO_TARGET_TMPDIR`. I deleted my own log `target/adv-core.log`.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/search/beam.rs","line":119,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the ranking by order::better in a round without a feasible candidate is untested because case 3's only such round is a tie, so a mutant taking the shuffled order alone stays green; search_beam_adv_a_round_without_a_feasible_candidate_is_ranked_before_the_seed_decides covers it"},
{"file":"crates/metaspec-core/tests/cases/search_beam.rs","line":237,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"every beam case asserts seed Some(2) and none asserts seed null for a search that draws nothing, so a mutant that always writes the seed stays green; search_beam_adv_a_width_wider_than_every_front_keeps_it_as_scored_and_writes_no_seed covers it"},
{"file":"schema/metaspec-result-1.schema.json","line":33,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"pre-existing","message":"result::validate accepts strategy beam without beam_width and beam_width beside another strategy; the schema belongs to story:search-dominance, which this story may not change"}
]
```
