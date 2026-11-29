---
format: aep.planning-md/3
id: review-result:adversary-search-hill-climb-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-hill-climb
relations:
- reviews: story:search-hill-climb
revision: 1
---
# aep:adversary, pass 1, story:search-hill-climb

I found no defect in the hill climb: none of the six cases I added fails. The metaspec-core suite ran 332 tests, all passing. The one finding is a gap in the tests: nothing runs `metaspec search --strategy hill_climb`.

```
unit: story:search-hill-climb, uncommitted working tree of <worktree> (base d559158)
verdict: CONFIRMED (one judgement finding, warning; no red case)
cases: executed 326→332, red 0
origin: introduced 1 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: design/metaspec.md:514 still says "`--strategy` takes `enumerate` only"; I left the file alone as told, so check whether the other session's patch fixes it
```

**1. Diff stat**
```
 CHANGELOG.md                             | 10 ++++++++++
 crates/metaspec-core/src/search/mod.rs   |  4 ++++
 crates/metaspec-core/src/search/rng.rs   | 11 +++++++++++
 crates/metaspec-core/src/search/space.rs | 24 +++++++++++++++++++++++-
 crates/metaspec-core/tests/cases/mod.rs  |  2 ++
 crates/metaspec/src/search.rs            | 16 ++++++++++++++--
 design/metaspec.md                       | 21 ++++++++++++++++++---
```
- **Mine:** one `mod search_climb_adversary;` line in `tests/cases/mod.rs`, plus the new untracked file `crates/metaspec-core/tests/cases/search_climb_adversary.rs`.
- **Not mine:** every other path in the stat was already changed by the implementor or the prose session. I changed no implementation file.

**2. Cases added**, all in `<worktree>/crates/metaspec-core/tests/cases/search_climb_adversary.rs`. All are green now. Each was run on its own first; the longest took 1.2 s.

| Test | What it asserts |
|---|---|
| `search_climb_adv_a_declared_batch_scores_each_neighbourhood_in_one_run` | Case 1 with a check batch of limit 4: points 1, 4, 2, 5, `runs` 3, `no_better_neighbour` |
| `search_climb_adv_a_neighbour_killed_at_its_deadline_is_scored_once_and_ranks_below` | Seed 2, `--deadline 1`, p4 sleeps: p4 is `timed_out`, scored once, moves 0 → 1, `runs` 5, `front` v1, v3, v4 |
| `search_climb_adv_the_time_limit_mid_step_stops_before_the_move` | Seed 1, time limit 1 s, p4 cut: stop `deadline`, path [0], no move although p1 is better |
| `search_climb_adv_a_climb_that_scores_every_point_ends_exhausted_without_a_seed` | 2-point space: stop `exhausted`, `seed` null, `front` baseline and v1 |
| `search_climb_adv_a_climb_to_the_single_top_writes_best` | Both originals at 2: the climb ends on (3, 3), `best` is that variant, `front` is that variant alone, 6 variants, `runs` 7 |
| `search_climb_adv_a_neighbour_failing_the_gate_like_the_current_one_is_no_move` | Infeasible original with a gated KPI, every neighbour fails the gate: moves 0 → 4, then no move |

The exhausted and gate cases cover two changes the existing tests would not catch:
- **`seed` written by every climb:** the exhausted case fails if `run.drew |= ordered.len() > 1` becomes `run.drew = true`.
- **Gate test dropped:** the gate case fails if `score::gate` is removed from the climb's own score table.

I did not run either against a changed copy of the code, because no scratch directory was assigned. Neither is a finding.

**3. Suite run** (after the cases existed):
```
cargo nextest run -p metaspec-core --locked --no-fail-fast
    Starting 332 tests across 1 binary
     Summary [   6.765s] 332 tests run: 332 passed, 0 skipped
exit 0
```
The before count of 326 comes from the run of my cases alone: 5 selected, 326 skipped.

**4. Judgement finding**
- **Where:** `crates/metaspec/src/search.rs:85-87`.
- **What:** no test in `crates/metaspec/tests` runs `metaspec search --strategy hill_climb`. If `Strategy::HillClimb` called `run::enumerate`, or if the value name `hill_climb` changed, every test would stay green.
- **What reaches it:** the CLI flag the story's Scope names.
- **Verdict:** CONFIRMED, introduced. I could not write it as a case because you limited me to the core test file. The fix is a CLI test in `crates/metaspec/tests/search_run` with `--strategy hill_climb --seed 1` on the grid stub, asserting `"strategy": "hill_climb"` and `runs` 5.

**5. Attacked, could not break**
- **Move rule:** the first neighbour `order::better` ranks above the current one, in the order of `shuffle`. Neighbours are taken in ascending order before the shuffle, and the stream continues across steps.
- **Revisits:** `better` is transitive, so the climb cannot return to a point it left.
- **Scoring:** no point is scored twice. `runs` and `stop.evaluated` are right with and without a batch.
- **Stops:** `stop_reason` runs after scoring and choosing, and a move happens only when it returns none. Budget and time limit mid-step behave as the story says.
- **Runs that did not answer:** a neighbour killed at its deadline ranks below every answer.
- **Infeasible original:** handled, including the gate.
- **Neighbours:** right at both edges of a range, for a one-value range, and for an original in the middle of a range (checked by hand).
- **Result:** `front`, `best` and `strategy` pass `result::validate`.
- **Goldens:** all six match the story's table on variants, `runs`, `stop`, `front` and `best`. `climbed` already checks byte equality on a second run.
- **CLI flags:** none of them is meaningless for a climb.

**6. Paths written outside the worktree:** none. All probe scripts go to `scratch()`, under `target/` in the worktree.

**7. Findings block**

```findings
[
{"file":"crates/metaspec/src/search.rs","line":85,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no CLI test runs `metaspec search --strategy hill_climb`, so sending HillClimb to enumerate, or renaming the value, would leave the whole suite green"}
]
```
