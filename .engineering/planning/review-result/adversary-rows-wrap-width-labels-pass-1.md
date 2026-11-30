---
format: aep.planning-md/3
id: review-result:adversary-rows-wrap-width-labels-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:rows-wrap-width-labels
relations:
- reviews: story:rows-wrap-width-labels
revision: 1
---
# aep:adversary, pass 1, story:rows-wrap-width-labels


adversary rows-wrap-width-labels pass 1

```
unit: story:rows-wrap-width-labels, uncommitted working tree on bff84fd in <worktree>
verdict: NEEDS-CHANGE
cases: executed 227→237, red 2
origin: introduced 1 / pre-existing 1 / undecided 0
wrote-outside-worktree: 1 path (<scratch>/rwl/adv/)
needs-coordinator: one rule conflict, settled by following your brief: mutants were applied to src/rows.rs in the tree and restored, which adversary.md forbids. Restore is proven by cmp. Decide if that stands.
```

**1. `git --no-pager diff --stat`** (this is the implementor's uncommitted diff plus mine; my only changes are 1 line in mod.rs and one new untracked file)
```
 CHANGELOG.md                              |  13 ++
 crates/metaspec-layout/src/rows.rs        | 258 ++++++++++++++++++++++++------
 crates/metaspec-layout/tests/cases/mod.rs |   2 +
 design/metaspec.md                        |  48 +++++-
 schema/metaspec-pack-1.schema.json        |   2 +-
 scripts/acceptance.d/cloudspec-width.sh   |  71 ++++++++
```
- Mine: `crates/metaspec-layout/tests/cases/mod.rs` gets `+mod wrap_width_labels_adversary;`, and the new file `crates/metaspec-layout/tests/cases/wrap_width_labels_adversary.rs`.
- On rows.rs: your brief had me mutate it in the tree and restore each mutant; adversary.md says never. After every batch and at the end, `cmp` against a copy taken before the first mutant showed the file byte for byte as handed to me.

**2. Cases added** (file `crates/metaspec-layout/tests/cases/wrap_width_labels_adversary.rs`; 10 cases, each under 0.2 s)

Red now:
- `wrap_width_adversary_the_second_pass_does_not_widen_the_scene`
  - Shape: band {zz_p, zz_q}, 3 links from the band above to the band below, 20 links zz_p→zz_k, bound = boxes + 4 = 292.
  - The first pass is at most 358 px. The second pass cuts zz_p and zz_q into separate rows, and the 20 links of zz_p then cross the row of zz_q.
  - Red output, run alone:
    ```
    the scene is 566 px wide with wrap_width 292; the first pass is at most 358 px; rows ["3 zz_up", "2 zz_mid (1/2)", "2 zz_mid (2/2)", "1 zz_down"]
    ```
- `wrap_width_adversary_a_row_of_labels_with_more_gaps_than_either_row_of_boxes`
  - Shape: five one-box bands; 12 links r0→r2 and 12 links r1→r4.
  - Each row of boxes holds 12 gaps and fits 400. The row of labels between r1 and r2 holds all 24 gaps and does not fit.
  - None of D564's excuses applies, and nothing in the code handles it.
  - Red output, run alone with the adversary cases:
    ```
    the scene is 454 px wide, over 400: no box, label or title is wider than the bound and every row of one box holds its gaps
    ```

Green now. Each one kills a mutant the implementor's suite let through:
- `pills_on_a_line_keep_ten_px_apart` (D560)
- `pills_keep_ten_px_clear_of_a_gap` (D562: 10 px clear, where the implementor's case checked only 4 px)
- `a_short_pill_goes_back_to_the_first_line` (first fit)
- `the_gaps_of_a_stacked_row_are_pulled_within_the_bound`
- `a_pill_that_fits_only_over_a_gap_stays_within_the_bound` (D562 fallback)
- `a_row_of_boxes_just_past_the_bound_is_cut_again` (`bound - MARGIN`)
- `the_cut_counts_links_from_an_earlier_row_of_the_band`
- `the_cut_counts_links_to_a_later_row_of_the_band`

**3. Suite run** (after the cases existed): `SLOT_TIMEOUT=15m cargo nextest run -p metaspec-layout --no-fail-fast`
```
     Summary [   3.317s] 237 tests run: 235 passed, 2 failed, 0 skipped
        FAIL [   0.051s] (225/237) ... wrap_width_adversary_a_row_of_labels_with_more_gaps_than_either_row_of_boxes
        FAIL [   0.060s] (234/237) ... wrap_width_adversary_the_second_pass_does_not_widen_the_scene
exit=100
```
- "Before" is 227: the 237 cases run minus my 10.
- `cargo clippy -p metaspec-layout --tests -- -D warnings` exits 0, and `rustfmt --check` passes.
- Mutants, run with `-E 'test(/wrap_width/)'`; for M14 the committed-scene test was added to the filter:

| Mutant (rows.rs line) | Result |
|---|---|
| M01 :1599 drop the 10 px gap clearance | killed only by my case |
| M02 :1629 no 10 px between pills | killed (implementor's case and mine) |
| M03 :1616 next-fit instead of first-fit | killed only by my case |
| M04 :1623 no fallback to the left margin | killed only by my case |
| M06 :1595 gaps not pulled in alone | killed only by my case |
| M07 :858 `> bound` | killed only by my case |
| M11 :370 earlier rows not counted as "over" | killed only by my case |
| M12 :371 later rows not counted as "under" | killed only by my case |
| M05, M13, M15, M19 | killed by the implementor's cases |
| M14 :652 `PITCH * lines` | killed only by the committed-scene test |
| M08 :856 `count > 0` | survives; near-equivalent |
| M09 / M10 :376 the extra 8 px for two gaps reduced or dropped | survives |
| M16 :1608 `hi.ceil()` → `hi` | survives; equivalent (integer x) |
| M17 :1586 `>=` | survives; boundary only |
| M18 :1592 `if false` | survives |
| M20 :1616 `<` | survives; boundary only |

- Origin check: I ran my cases once with rows.rs taken from bff84fd, then restored it.
  - The gap-row case is red there too (708 px), so it is pre-existing.
  - The widening case is red there for a different reason (1266 px, because the base does not stack pills). The second pass does not exist at the base, so the widening is introduced.

**4. Findings**

| file:line | Verdict | Origin | What reaches it |
|---|---|---|---|
| crates/metaspec-layout/src/rows.rs:369 | NEEDS-CHANGE | introduced | See below |
| design/metaspec.md:4103 | NEEDS-CHANGE | pre-existing | See below |
| crates/metaspec-layout/src/rows.rs:376 | CONFIRMED | introduced | See below |

- **rows.rs:369 (D563).** The second cut does not count the gaps it creates: links of a box cut into an earlier row now cross the rows after it. The pass can widen the scene by about 60% (358 to 566 px above). D564's "which no cut narrows" is false here, because D290's cut is narrower.
  - What reaches it: any rows view with `wrap_width` and a band of 2–3 boxes where one box has many links to the bands below. The story says collapsed bands look like that (1–3 boxes, 20–60 links).
  - Fix to name: on the second pass, keep the cut only if its widest row with its gaps is narrower than the first pass, or count gaps after the cut.
- **design/metaspec.md:4103 (D564 and the acceptance "Every label row within the bound").** A row of labels can hold more gaps than either neighbouring row of boxes. Nothing narrows it and D564 does not list it.
  - What reaches it: links that span three bands or more, in both directions, past the same row of labels. Built by hand; no real pack shown.
  - Fix to name: list it in D564, or cut the band on the second pass for the gaps of its rows of labels too.
- **rows.rs:376.** D563's "for two of them 8 px more" is pinned by no case: M09 and M10 survive. It only matters when the gaps sit at both ends of a row, and I could not build that placement.

**5. Attacked and not broken**
- Bound exactly met and 1 px under.
- A pill wider than the bound (excused, own line).
- Byte identity:
  - No committed fixture uses `wrap_width`.
  - The committed-scene test is green.
  - The no-key and within-bound paths are untouched: `stack` returns early and `over` stays empty.
- Direct views take neither step.
- Height grows only by stacked lines.
- Same input gives the same scene.
- No box moves between bands (`band_of` is fixed).
- The schema text matches the code, except it says "clear of the routes" while D562 allows a pill over a gap.
- Minor, no case: `scripts/acceptance.d/cloudspec-width.sh` cites "D560 to D569" where the design has D560 to D567.

**6. Written outside the worktree**
- `<scratch>/rwl/adv/` holds the mutant lists, runner scripts, `*.log`, the `rows.rs.*` copies, `crate.log`, `clippy.log` and `base.log`. No `target/` there.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-layout/src/rows.rs","line":369,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the second-pass cut ignores the gaps it creates by moving a box into a later row, so wrap_width 292 draws 566 px where the first pass was at most 358 px (wrap_width_adversary_the_second_pass_does_not_widen_the_scene)"},
{"file":"design/metaspec.md","line":4103,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"pre-existing","message":"a row of labels holding the gaps of both neighbouring rows of one box passes the bound (454 px at 400) with none of D564's excuses (wrap_width_adversary_a_row_of_labels_with_more_gaps_than_either_row_of_boxes)"},
{"file":"crates/metaspec-layout/src/rows.rs","line":376,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no case pins the extra 8 px for two gaps in D563's count; reducing or dropping that term leaves every case green"}
]
```
