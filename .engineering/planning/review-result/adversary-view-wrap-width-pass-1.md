---
format: aep.planning-md/3
id: review-result:adversary-view-wrap-width-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:view-wrap-width
relations:
- reviews: story:view-wrap-width
revision: 1
---
# aep:adversary, pass 1, story:view-wrap-width


unit: story:view-wrap-width, uncommitted tree on base 3fbe0d9 at <worktree>
verdict: NEEDS-CHANGE
cases: executed 688→690 (nextest workspace) and 74→75 (vitest web/ui), red 3
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: 2 paths
needs-coordinator: whether a scene may stay wider than `wrap_width` because of its label rows or titles (D265 promises only a cut by box width). That decides if findings 1 and 2 hold the unit.

1. Diff stat. `git diff --stat` mixes the implementor's uncommitted change with mine. My part, all test files:
   - `crates/metaspec-layout/tests/cases/mod.rs`: +1 line, `mod wrap_width_adversary;`
   - new `crates/metaspec-layout/tests/cases/wrap_width_adversary.rs`
   - new `web/ui/test/matrix-heads-adversary.test.tsx`

   I changed no implementation file.

2. Cases I added, all three red now. Each was run alone before the suite.
   - `wrap_width_rows_a_row_of_long_labels_stays_within_the_bound` (layout `rows`; 14 short boxes chained in one band; every link carries a long name; bound 700; every box fits in half of it). It asserts the scene is at most 700 px wide. Red output:
     `rows with wrap_width: 700: the scene is 1230 px wide (labels reach 1213.6 px), no box is wider than 152 px`
   - `wrap_width_lanes_title_of_a_cut_lane_stays_within_the_bound` (layout `lanes`; bound = widest box plus its 40 px row margins, plus 20). Red output:
     `lanes with wrap_width: 172: the scene is 238 px wide; titles ["e1 · c0 · 6 links · 0 findings (1/7)", …]`
   - `matrix-heads-adversary.test.tsx`: renders MatrixTable and checks every nowrap rule in styles.css against each head and everything inside it, using `Element.matches`. Red output:
     `+ [".sa-table th code matches <code> in a head", ".sa-table th code matches <code> in a head"]`

3. Suite runs, after the cases existed:
   - `cargo nextest run --workspace --locked --no-fail-fast`: `Summary [11.137s] 690 tests run: 688 passed, 2 failed`, exit 100. The two failures are my layout cases.
   - `cd web/ui && slot npx vitest run --maxWorkers=4`: `Tests 1 failed | 74 passed (75)`, exit 1. The failure is my UI case.
   - The baseline counts (688 and 74) come from the implementor's `gate2.log`.
   - `scripts/check-vocabulary.sh`: no pack word in the code.
   - After the runs, rustfmt rewrapped one line of my layout test file (whitespace only).

4. Findings (tree as above):
   - **F1, `crates/metaspec-layout/src/rows.rs:244`, NEEDS-CHANGE, introduced.** The cut adds up box widths and `CARD_GAP` only. The labels of links inside a row sit in the label row above it, and the pull-in at `rows.rs:505` cannot squeeze them below the bound. So a scene stays wider than `wrap_width` while every box fits.
     - Who reaches it: any `rows` view whose band links its own boxes with long names, or a fan-out to many boxes. cloudspec at 1198 does not reach it, so `width:fit` stays green.
     - Fix: count each row's label widths in `span`, or cut label rows too.
   - **F2, `crates/metaspec-layout/src/lanes.rs:351`, INFEASIBLE, introduced.** The `(k/m)` title of a cut lane is not part of `span`, so a narrow bound gives a scene wider than the bound. The same title code sits in `cards.rs:283`.
     - Who reaches it: only a bound under about 250 px; nobody was shown to set one. That is why it is INFEASIBLE.
   - **F3, `web/ui/src/styles.css:49`, NEEDS-CHANGE, introduced.** D271 is not met in MatrixTable. The existing rule `.sa-table th code {white-space: nowrap}` still applies inside every head, because the frame has class `sa-table` (`MatrixTable.tsx:71`) and the part id is drawn in a `<code>` (`MatrixTable.tsx:32`). Long part names still don't wrap.
     - The unit's own `matrix-heads.test.tsx` misses this: its `reachesHead` looks only at selectors that contain `sa-matrix`.
     - Who reaches it: every matrix in the docs site, which uses the UI (`web/docusaurus/src/index.ts`).
     - On origin: my case also fails at the base, but D271 is this unit's own decision, so I call it introduced.
     - Fix: add `white-space: normal` on `.sa-matrix__head code`, or exclude the matrix from line 49.
   - **F4, `scripts/acceptance.d/cloudspec-width.sh:55`, CONFIRMED, introduced.** The third number of `width:default` compares a render of `packs/cloudspec.yaml` with a render of a copy that has `wrap_width` deleted. The file has no `wrap_width`, so the two inputs are the same and the check cannot fail. The fixture-pack part of the row does test byte stability.
   - **F5, `scripts/acceptance.d/cloudspec-width.sh:154`, CONFIRMED, introduced.** `width:fit` stays green if `wrap_width` is ignored on `lanes` and `cards`, because cloudspec's widest lanes and cards scenes (907 and 558 px) never reach 1198. The unit tests in `wrap_width.rs` do catch that mutant, so this is a note.

5. Attacked and could not break:
   - **Golden diff:** the six fixture pages change only in the matrix CSS rule.
   - **Static page heads:** no nowrap reaches the static page heads or their `<code>`.
   - **Layouts and views:** `wrap_width` on a matrix is dropped; the focus view copies the first view's `wrap_width`, as designed; the warning is on the manifest's own views (`extends` inherits no documents).
   - **Bad values:** the parser refuses 0, negative and non-integer values; a huge bound gives the same bytes.
   - **Mutants:** dropping a box, ignoring lanes or cards in the unit tests, and keeping nowrap on the head rules are all caught.
   - **Acceptance setup:** the rows' state directory is their own.

6. Paths written outside the worktree:
   - `<scratch>/ww/adv-nextest.log`
   - `<scratch>/ww/adv-vitest.log`

7.

```findings
[
{"file":"crates/metaspec-layout/src/rows.rs","line":244,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the rows cut counts boxes and card gaps only, so a band whose row links carry long names stays wider than wrap_width (1230 px at bound 700, every box under 152 px) and the pull-in cannot fit the label row"},
{"file":"crates/metaspec-layout/src/lanes.rs","line":351,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the (k/m) title of a cut lane (and cards band) is outside span, so a bound under about 250 px gives a scene wider than the bound with every box fitting"},
{"file":"web/ui/src/styles.css","line":49,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":".sa-table th code keeps white-space nowrap on the part id inside every MatrixTable head, so D271's wrapping heads are not delivered in the UI and docs site, and matrix-heads.test.tsx cannot see it"},
{"file":"scripts/acceptance.d/cloudspec-width.sh","line":55,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the cloudspec part of width:default renders packs/cloudspec.yaml against a copy with a wrap_width it never had deleted, two identical inputs, so that number cannot go red"},
{"file":"scripts/acceptance.d/cloudspec-width.sh","line":154,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"width:fit passes with wrap_width ignored on lanes and cards because no cloudspec lanes or cards scene reaches 1198 px; only the unit tests guard those layouts"}
]
```
