---
format: aep.planning-md/3
id: review-result:adversary-badge-width-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:badge-width
relations:
- reviews: story:badge-width
revision: 1
---
# aep:adversary, pass 1, story:badge-width


unit: story:badge-width, uncommitted tree <worktree> (branch badge-width, base 33af574)
verdict: NEEDS-CHANGE
cases: executed 225→228 (metaspec-layout 149→151, web/ui vitest 76→77), red 3
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: 5 paths
needs-coordinator: web/ui/src/GraphView.tsx is not in the story's Scope, but D313 needs a change there (finding 3)
```

**Bottom line:** the change does not hold yet. The docs site still draws the full label in pills that are now cut, so it misses D313. Badges with finding marks can also spill out of their pill and box. All three come from this diff.

## 1. Diff of my changes

My files only. The 10 other modified paths are the implementor's.
```
 crates/metaspec-layout/tests/cases/mod.rs          |   1 +
?? crates/metaspec-layout/tests/cases/hubs_adversary.rs
?? web/ui/test/badge-width-adversary.test.tsx
```
All three are test files. No implementation file was touched.

## 2. Cases added, each run alone before the suite

**`crates/metaspec-layout/tests/cases/hubs_adversary.rs`**
- `hub_badge_cut_to_its_box_keeps_the_marks_of_five_findings_inside_the_box`: a 112 px box with 5 findings on its link to a hub, in nested and rows layouts. The marks must stay on the pill and in the box. **Red:**
  ```
  Nested a->hub:x: the mark of finding 5 ends at 139.10000000000002 beyond its pill Rect { x: 26.0, y: 63.0, w: 92.0, h: 18.0 }
  ```
- `hub_badge_of_a_part_inside_its_host_draws_its_cut_label_beside_three_marks`: in rows, a part drawn inside its host (72 px of room) with 3 findings. The drawn label must fit in the pill to the right of the marks. **Red:**
  ```
  rows inside a host inner->hub:x: the label "…" (9.68 px) does not fit the 4.109999999999985 px the pill of 72 px leaves right of its marks
  ```
- On a copy of the base tree, the second case passes, and the first fails only on the new width rule (`got 196`). At base the marks fit, so both defects come from this diff.

**`web/ui/test/badge-width-adversary.test.tsx`**
- It renders the committed site fixture (orchard hillside, `scene-1`) with `GraphSwitch`. Each badge's text must match what the committed static page draws, and the title of a cut badge must start with the full label. **Red:**
  ```
  AssertionError: basket->crop:hauls_to: the label drawn in a pill of 82 px: expected '→ crop · hauls_to' to be '→ crop…'
  ```
- The worktree has no `web/node_modules`. I ran this case in a scratch copy of `web/ui` (src, test, config) that links to the integration worktree's `node_modules`; the lock file is identical. tsc typecheck exits 0.

## 3. Suite runs, after the cases existed

- `cargo nextest run -p metaspec-layout`: 151 tests run, 149 passed, 2 failed (the two cases above), exit 100. 3.7 s.
- `slot vitest run --maxWorkers=2` in the scratch copy: 10 files, 77 tests, 76 passed, 1 failed (`badge-width-adversary`).
- "Before" counts: my files deselected.

## 4. Findings

| # | file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|---|
| 1 | `crates/metaspec-layout/src/lib.rs:1343` | `badge_w` cuts the pill to the room and ignores the width of its finding marks. `attach` still lays the marks from `at.x`, so with about 5 marks (about 113 px against 92 px of room) they run past the pill and the caller's box. Before, `grow` widened the box, so marks always fit. This also breaks the design doc's line that a finding is "a mark at the left of its badge". | NEEDS-CHANGE | introduced | Any link to a hub that carries findings, in a narrow box. Not on cloudspec: none of its 42 badges has findings. |
| 2 | `crates/metaspec-layout/src/svg.rs:327` | When marks + 14 px is wider than the pill, `fit` gets a negative room and returns a bare `…` (9.68 px). It is drawn over the last mark and past the pill's end. Reached with 3 marks on a part inside its host in rows. The implementor listed this as a known gap; it is still a defect. | NEEDS-CHANGE | introduced | Same path as #1, from 3 findings on a part drawn inside its host in layout `rows`. |
| 3 | `web/ui/src/GraphView.tsx:184` | The docs site's `GraphView` draws `{h.label}`, the full label, into `at.w`, which is now cut. The committed site fixture already has 2 cut badges (pills of 82 and 102 px). They overflow there, and the title has no full-label line. D313 holds on the static page only. | NEEDS-CHANGE | introduced | Every `metaspec docs build` of a view with hubs and a cut badge: the committed orchard hillside site page today. |

Fixes I would suggest, not applied:
- **#1 and #2:** keep a cut pill at least as wide as its marks plus 14 px plus the width of `…`, or drop the label before the marks overflow. Assert this in a unit case.
- **#3:** cut the label in `GraphView` the same way as `text::fit` (port the width table, or have the scene carry the drawn text, though that is a schema change and D313 rules it out). Prefix the title with the full label when the label is cut.

## 5. Attacked, could not break

- Badges over another box, a child box or the caller's text, in both layouts and with hosts in rows: none on the cloudspec render with hubs (my probe scripts in scratch).
- Space reserved for wrapped rows (`grow`, `child_h`) against what `place_badges` uses: both use the same room. Widths are whole pixels, so rounding cannot add a row.
- Byte identity without hubs: cloudspec base vs new, 698 files, identical. The fixture goldens changed only for the hubs view.
- Acceptance rows: if the render without hubs fails, `badge:host-pool` goes red. `badge:inside` matches the acceptance statement.
- `badge_rows` clipping: cutting a wide badge does not change the row count.

## 6. Paths written outside the worktree

- `<scratch>/bw/adversary/probe.sh`
- `<scratch>/bw/adversary/probe2.sh`
- `<scratch>/bw/adversary/base/` (copy of the base tree plus my cases, with its own `target/`)
- `<scratch>/bw/adversary/base-run.log`
- `<scratch>/bw/adversary/webrun/` (copy of `web/ui`, symlinks to the integration worktree's `node_modules` and to this worktree's `fixtures`, plus `vite-cache/`)

## 7. Findings block

```findings
[
{"file":"crates/metaspec-layout/src/lib.rs","line":1343,"category":"boundary","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a badge cut to its caller's room keeps all its finding marks, which then run past the pill and the box (5 marks in a 92 px room end 47 px beyond), where before the box widened to hold them"},
{"file":"crates/metaspec-layout/src/svg.rs","line":327,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"with marks plus 14 px wider than the cut pill, fit gets a negative room and the bare ellipsis is drawn over the last mark and past the pill's right end"},
{"file":"web/ui/src/GraphView.tsx","line":184,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the docs site draws the full scene label into the now-cut pill with no ellipsis and no full-label title, so D313 holds only on the static page and the committed orchard site fixture already overflows"}
]
```
