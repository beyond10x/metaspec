---
format: aep.planning-md/3
id: review-result:adversary-search-result-best-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-result-best
relations:
- reviews: story:search-result-best
revision: 1
---
# aep:adversary, pass 1, story:search-result-best

unit: story:search-result-best, uncommitted working tree on f0e817f (branch search-result-best)
verdict: NEEDS-CHANGE
cases: executed 45→67 (vitest), red 1
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: none (only the tool runner's own output files under ~/.cache/claude-tmp)
needs-coordinator: none

**1. Diff stat**

```
 CHANGELOG.md                  | 13 ++++++++
 design/metaspec.md            | 12 +++++++
 web/ui/src/ResultSections.tsx | 73 ++++++++++++++++++++++++++++++++++++++++++-
 web/ui/src/styles.css         |  7 +++++
 web/ui/src/types.ts           | 12 +++++++
 5 files changed, 116 insertions(+), 1 deletion(-)
```

These lines are the implementor's uncommitted changes, not mine. My only path is the new untracked file `web/ui/test/result-front-adversary.test.tsx`, which is a test file. No implementation file was touched. I did not take a worktree lease.

**2. Cases added**, in `<worktree>/web/ui/test/result-front-adversary.test.tsx`

- **16 cases, green.** Each renders one result under `fixtures/expected/search/` that records a front or a best: the machine-written beam, climb and gate results, `harbor.json`, `orchard.json` and the two new fixtures. Each asserts:
  - the front block lists exactly `front`, in its order;
  - each row has the "in the front" and "best variant" marks exactly as `front` and `best` say;
  - a row with `feasible` false reads "not feasible" and has no mark;
  - every mark shows a word as well as its name;
  - at most one best mark is in the table;
  - "strategy …" and "beam width …" appear only when the result has them, and `hill_climb` reads "hill climb".
- **5 cases, green.** Each renders a result written before the order (`page/*`) and asserts: no front block, no "front and best" column, no mark cell, no `role=img`, no strategy and no beam width.
- **1 case, red.** It types the other variant's id into the table search, which hides the best variant's row, then expects the front block's link to reach its row, either at once or after a click. The red output, from running this file alone before the suite:

```
 FAIL  test/result-front-adversary.test.tsx > the links of the front block > each link of the front block reaches its row, also when the search of the table hides that row
AssertionError: the link #variant-v1 of the front block reaches no row: expected null not to be null
 ❯ test/result-front-adversary.test.tsx:120:82
      Tests  1 failed | 21 passed (22)
```

**3. Suite run**, after the cases existed: `slot --timeout 30m sh -c 'task web:install && task check'`, exit 201.

- nextest: 523 run, 523 passed.
- `check:docs` and both `tsc` runs passed, so the new test file typechecks.
- vitest: `Test Files  1 failed | 4 passed (5)`, `Tests  1 failed | 66 passed (67)`. The one failure is the red case above.
- `task: Failed to run task "check": task: Failed to run task "check:web": exit status 1`.
- `check:vocabulary` did not run in this pass because it comes after `check:web`. It passed in the implementor's gate, and my file is not under `src/`.
- Slowest test: 409 ms.

**4. Findings** (they cover the working tree on f0e817f)

- **The front block's link reaches no row under a filter.** `web/ui/src/ResultSections.tsx:295`, NEEDS-CHANGE, introduced.
  - Measured: the case at `result-front-adversary.test.tsx:120` is red.
  - What reaches it: any user who types in the table's Search box or presses a state chip, and any shared URL with `?q=` or `?state=`. The block still lists the variant, but its `#variant-<id>` link points at a row the filter removed.
  - Fix, not applied: clear `q` and `state` when the link is clicked, or draw the link only when the row is drawn.
- **The implementor's suite misses four mutants.** `web/ui/test/result-front.test.tsx`, CONFIRMED, introduced.
  - Its cases only render results that have a front and a beam width, so these mutants pass it:
    - `marked = true` at :229, which puts a column of marks on old results;
    - drawing the front block when `front` is absent at :277, which says "records no candidate in the front" on an old result;
    - "beam width" or "strategy" drawn when absent at :220–221;
    - `hill_climb` shown without its underscore removed.
  - My green cases kill them. That is from reading the code: I did not run them against a mutated copy.
- **The CHANGELOG claims the fixtures are read by `search::result::read`, but nothing in the gate reads them.** `CHANGELOG.md:17`, CONFIRMED, introduced.
  - I checked by hand that both fixtures pass `result::read`, including the recomputed `front` and `best` and the gate test, through `target/debug/metaspec docs build --result …`. Both built with no refusal.
  - Nothing keeps them consistent if the order or the gate changes later. The `page/` fixtures share this gap from before.
- **An enumerate result names no strategy.** `web/ui/src/ResultSections.tsx:220`, CONFIRMED, introduced.
  - The schema says an absent `strategy` means enumerate, and enumerate searches write none (`run.rs:448`). So `gate/*-search.json` and `harbor.json` show no strategy, while climb and beam results do.
  - The story says "shows `strategy`". It is defensible either way, so this is a note only.

Judgement of the declared departures:
- **Separate "front and best" column:** meets "marks the variants of front in the table". Fine.
- **Infeasible variants left out of the front block:** consistent with "never marked". Through `result::read` the filter never fires, because the ranking check refuses such a front.
- **`role="img"` marks:** every mark across 16 real results has a name and a visible word, so they do not rely on colour alone.
- **Strategy only when present:** the note above.
- **Site not regenerated:** fine. The committed site holds page JSON and MDX, not rendered markup, and `check:docs` passed.

**5. Attacked and could not break**
- The component computes no order. It follows the recorded `front` and `best` in all 16 results.
- A variant with `feasible` false is never marked in any result.
- No row gets a best mark when `best` is absent (climb results, baseline-front).
- The baseline in `front` is drawn as the baseline entry and never as a mark.
- Old results draw no front block and no mark column.
- The hand-written fixtures agree with what `read`/`validate` recompute.
- Dropping the front-block filter or marking every variant is caught by the implementor's own cases.

**6. Paths written outside the worktree:** none. Scratch is all inside the worktree, under `<worktree>/target/adversary/` (`state/`, `site-beam-best/`, `site-baseline-front/`, `case-alone.log`, `gate.log`).

```findings
[
{"file":"web/ui/src/ResultSections.tsx","line":295,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the front block's link to a variant's row reaches nothing when the table's search or state filter (typed, or from the URL) hides that row"},
{"file":"web/ui/test/result-front.test.tsx","line":43,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the suite renders no result without front, best or beam_width, so the mutants marked=true, front block always drawn, beam width or strategy drawn when absent, and hill_climb unformatted all pass it"},
{"file":"CHANGELOG.md","line":17,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the entry says both fixtures are read by search::result::read, but no gate step reads them; they pass today only by a hand check through docs build --result"},
{"file":"web/ui/src/ResultSections.tsx","line":220,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"an enumerate result, which writes no strategy, shows no strategy at all, while the story says the page shows strategy and the schema says absent means enumerate"}
]
```
