---
format: aep.planning-md/3
id: review-result:adversary-reference-ranking-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:reference-ranking
relations:
- reviews: story:reference-ranking
revision: 1
---
# aep:adversary, pass 1, story:reference-ranking


unit: story:reference-ranking, the uncommitted tree at <worktree> (base 830b58c)
verdict: INFEASIBLE
cases: executed 739→741, red 1
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory, <scratch>/rr/adversary/
needs-coordinator: whether finding 1 holds the unit. No pack is known to reach it today, but when it happens the climb never ends.

**1. What I changed** (the implementor's tree also has its own diff here)
```
 crates/metaspec-core/tests/cases/mod.rs | 2 ++        (1 line is mine: mod search_rank_distance_adversary;)
?? crates/metaspec-core/tests/cases/search_rank_distance_adversary.rs   (new)
```
Both paths are test files. I changed no implementation file.

**2. Cases added** (`search_rank_distance_adversary.rs`)
- `rank_distance_adversary_hill_climb_ends_on_a_ring_of_dominance`: **red**, takes 20 s. It uses the grid of `search_climb`, and a simulate stub written into the test's scratch directory gives points 0, 1, 5 and 4 overlapping figure sets (`zz_k1`/`zz_k4`, `zz_k1`/`zz_k2`, `zz_k2`/`zz_k3`, `zz_k3`/`zz_k4`). Under D307 each of these points dominates the one before it, and point 0 dominates point 4, so they form a ring. The case asserts that `hill_climb` ends; it is given 20 s, with `time_limit_seconds: 10`. Red output from the run of this case alone:
  ```
  FAIL [  20.051s] (1/1) metaspec-core::main cases::search_rank_distance_adversary::rank_distance_adversary_hill_climb_ends_on_a_ring_of_dominance
  panicked at crates/metaspec-core/tests/cases/search_rank_distance_adversary.rs:145:23:
  harbor: the hill climb by distance did not end within 20 s (its time limit is 10 s): it moves round the ring 0 -> 1 -> 5 -> 4 -> 0 of points it scored before
  ```
- `rank_distance_adversary_hill_climb_ends_when_the_ring_is_broken`: **green** in 0.81 s. It is the control: point 4 no longer answers `zz_k4`, so the ring is broken. The climb's path is exactly `[0, 1, 5, 4]` and it stops with `no_better_neighbour`. This shows the red case hangs because of the ring, not because of the stubs.

**3. Suite run** (after the cases existed): `cargo nextest run --workspace` (through the slot shim)
```
Starting 741 tests across 3 binaries
FAIL [  20.090s] (741/741) ...rank_distance_adversary_hill_climb_ends_on_a_ring_of_dominance
Summary [  43.168s] 741 tests run: 740 passed, 1 failed, 0 skipped
```
Exit 100.

**4. Findings**

| # | file:line | verdict | origin | finding |
|---|---|---|---|---|
| 1 | crates/metaspec-core/src/search/climb.rs:69 | INFEASIBLE | introduced | A distance-ordered hill climb can loop forever, ignoring `--time-limit` and growing `path` without bound. |
| 2 | scripts/acceptance.d/cloudspec-compare.sh:416 (`compare:front` row), :459 (`compare:read-back` row) | CONFIRMED | introduced | The two new rows are green when `search --reference` fails, because "got" and "want" are both `none`. |

1. **The hill climb can loop forever.**
   - *What was measured:* the red case in part 2. The climb picks its next point from all known neighbours, including points it has already scored. Dominance on distance is not transitive: D307 compares two candidates only over the keys both have, so four candidates can each dominate the next in a ring. Once the ring has been scored, nothing new is scored, so the budget is never reached. `deadline_hit` is only set inside `score_points` (run.rs:604–612), so the time limit is never checked either. Dominance over KPIs is transitive, so the base cannot cycle; the defect comes in with distance ordering.
   - *What reaches it:* any pack whose compare answers a different set of comparable figures for different candidates. The adapter allows this (a figure the answer does not hold is not comparable), and D307 was written for exactly that case. Cloudspec's not-comparable reasons depend on what the simulation reports ("simulate reports no requested_cpu for parts.search"). On cloudspec 5e3fefd, though, all 12 points of `journeys.yaml` have the same comparable key set (one checksum for all of them), so no consumer is shown to reach it. That is why the verdict is INFEASIBLE and not CONFIRMED.
   - *Fix to name:* either `climb.rs` moves only to a point not on `path` (or stops on a revisit), or the loop checks the time limit when nothing was scored.
   - The same non-transitivity also lets `front_by` return an empty front among feasible candidates, and lets a lone front variant miss `best`. That follows from D307 as decided, so it is a note only.

2. **The new acceptance rows cannot fail when the search fails.** I measured this with `rr/adversary/probe/failing-metaspec.sh`, a wrapper that makes `search --reference` exit 1, running only the compare rows:
   ```
   compare:search  0     12     (NO)
   compare:front   none  none   (yes)
   compare:read-back none none  (yes)
   ```
   The acceptance run as a whole still fails through `compare:search`, `compare:failed` and `compare:schema`, so this is a warning. Fix to name: start `cc_front_want` and `cc_read_want` with a value that cannot equal `none`, for example `metaspec search failed`.

3. **Note:** `docs build` does not check the recorded reference digest against the file. This is documented in design/metaspec.md and is the implementor's own choice. Not raised as a finding.

**5. Attacked and could not break**
- D283 byte stability on cloudspec 5e3fefd: base binary against the tree's binary for `search` with enumerate, hill_climb and beam, each with and without `--simulate`. Every result was byte-equal, every `docs build --result` site was `diff -r` equal, and all exit codes matched (`probe/bytes.out`).
- D307 key semantics: keys missing on one side, not-comparable entries, integers against fractions, equal distances keeping both in the front, failed compares never in the front or `best`. The code matches the decisions.
- Read-back: `validate` recomputes `front` and `best` in `result.order()`. Removing `order` gets the result refused at `/front`. A hand-edited `order` with no distances recomputes an empty front, so it is refused unless the recorded front is also empty.
- Schema: `dependentRequired` works under draft 2020-12 with jsonschema 0.58, and the `order` enum and `reference` pattern are enforced.
- Vocabulary check with the three real packs: exit 0 with my file added. rustfmt check: clean.

**6. Paths written outside the worktree**
- <scratch>/rr/adversary/ (case1.log, case2.log, suite.log, head.rs, new.rs, probe/failing-metaspec.sh, probe/rows-probe.sh, probe/rows-probe.out, probe/rows-probe.err, probe/rows-failsearch/, probe/bytes.sh, probe/bytes.out, probe/bytes/)
- The nextest scratch the tests create under the worktree's `target/` (CARGO_TARGET_TMPDIR, `search-rank-distance-adversary-*`, `search-climb-rank-distance-adversary-*`) is inside the worktree.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/search/climb.rs","line":69,"category":"property","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"dominance on distance over shared keys is not transitive, so hill_climb can cycle among already-scored neighbours forever, never scoring, never reaching its budget and never checking --time-limit; no consumer is shown to answer differing comparable key sets today"},
{"file":"scripts/acceptance.d/cloudspec-compare.sh","line":416,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"compare:front and compare:read-back both record none/none and stay green when metaspec search --reference fails, so neither row can fail on its own"}
]
```
