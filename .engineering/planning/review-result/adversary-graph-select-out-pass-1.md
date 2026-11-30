---
format: aep.planning-md/3
id: review-result:adversary-graph-select-out-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-select-out
relations:
- reviews: story:graph-select-out
revision: 1
---
# aep:adversary, pass 1, story:graph-select-out


unit: story:graph-select-out, the uncommitted tree at <worktree> (base 10343a8 plus the unit's diff plus my one test file)
verdict: NEEDS-CHANGE
cases: executed 95→104, red 2
origin: introduced 6 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (scratch directory, part 6)
needs-coordinator: none

**1. Diff stat**

`git --no-pager diff --stat` is unchanged from what I was handed: the same 7 tracked files, all the implementor's (CHANGELOG.md, design/metaspec.md, GraphSwitch.tsx, GraphView.tsx, MatrixTable.tsx, styles.css, types.ts). My only addition is one untracked test file, `web/ui/test/select-out-adversary.test.tsx`. I touched no implementation file.

**2. Cases added**

All 9 are in `<worktree>/web/ui/test/select-out-adversary.test.tsx`. Each test takes 7–862 ms; none is over 5 s.

| # | Asserts | Now |
|---|---|---|
| a | Enter and Space on a box, an edge and a badge are default-prevented; Tab is not | green; catches mutant M1 |
| b | Holding Space (repeated keydown) emits one selection | **red** |
| c | A drawing with no finding marks has `role=group` in select mode | green; catches mutant M2 |
| d | A rolled-up badge emits `links` | green; catches mutant M3 |
| e | A rolled-up link listed below a matrix emits `links` | green; catches mutant M4 |
| f | A host that sets `selected` from `onSelect` sees each click marked, one call per click | green |
| g | `selected` with unknown ids, duplicates, quotes, brackets, `\n` and an empty id marks only what it names | green |
| h | Every committed scene in select mode: no link, the right elements are buttons, nothing focusable inside a button, each click emits its own id once (over 200 clicks) | green |
| i | No edge hit path is painted over the middle of a part box (committed harbor scene, focus page of pontoon_b) | **red** |

Red output of the file run alone, before the suite (`slot npx vitest run --maxWorkers=4 test/select-out-adversary.test.tsx`):
```
 × a held Space emits one selection, as the native buttons of the matrix do 21ms
 × a click on the middle of a part box reaches the box: no edge hit path is painted over it 15ms
AssertionError: expected 6 to be 1 // Object.is equality
 ❯ test/select-out-adversary.test.tsx:91:40
AssertionError: expected [ …(3) ] to deeply equal []
+   "dinghy under schooner->pontoon_b:moors_at",
+   "dinghy under trawler->pontoon_b:moors_at",
+   "schooner under trawler->pontoon_b:moors_at",
 ❯ test/select-out-adversary.test.tsx:220:35
 Tests  2 failed | 7 passed (9)
```

The title of case i overstates a little. Without the hit path, the 1.4 px visible line already crosses the exact centre of these boxes, because the nested layout draws the edge through them. The hit path widens that band to 12 px, about a quarter of a 49 px box.

**Mutants.** Each mutant was applied to a copy in scratch, and both test files were run on it (`mutants.sh`). The implementor's 14 tests stayed green on all four; my file went red on each:

| Mutant | Change | Red in my file |
|---|---|---|
| M1 | `e.preventDefault()` dropped (select.ts:40) | case a |
| M2 | svg role reverted to `marks.length > 0 ? 'group' : 'img'` (GraphView.tsx:90) | case c |
| M3 | `link(h.id, h.links)` changed to `link(h.id)` for badges | case d |
| M4 | `link(l.id, l.links)` changed to `link(l.id)` in the matrix | case e |

The implementor's row 6 role check (`select-out.test.tsx:198`, `not.toBe('img')`) cannot catch M2: its scene has a finding mark, so the role is `group` anyway.

**3. Suite run, after the cases existed**

`cd web/ui && slot npx tsc -p tsconfig.json --noEmit` exited 0.

`cd web/ui && slot npx vitest run --maxWorkers=4` exited 1:
```
 ✓ test/select-out.test.tsx (14 tests) 357ms
 ❯ test/select-out-adversary.test.tsx (9 tests | 2 failed) 980ms
 ✓ test/pages.test.tsx (22 tests) 2285ms
 … 11 other files ✓
 Test Files  1 failed | 13 passed (14)
      Tests  2 failed | 102 passed (104)
   Duration  6.21s
```
The "before" count of 95 is this same run with my file's 9 cases left out.

**4. Findings**

| file:line | Finding | Verdict | Origin | What reaches it |
|---|---|---|---|---|
| web/ui/src/GraphView.tsx:222 | Each edge's 12 px hit path is drawn after the boxes, so it captures box middles and other edges' pills. In Chromium, over all 82 committed select-mode drawings: 11 box centres and 3 pills land on another edge's hit path. Without hit paths it is 10 and 1, all on the thin line itself. Fix: draw the hit paths in a layer beneath the boxes. | NEEDS-CHANGE | introduced | Any host drawing a nested view whose edges run through boxes (harbor focus pages pontoon_a, pontoon_b, skiff, tug_two, berth_d, ferry and others) |
| web/ui/src/select.ts:38 | Space emits on every auto-repeated keydown (6 events for one held press). The native buttons of the matrix emit Space once, on keyup. Fix: ignore `e.repeat`, or emit Space on keyup. | NEEDS-CHANGE | introduced | A keyboard user holding Space on any drawn part, edge or badge |
| web/ui/test/select-out.test.tsx:198 | The suite misses mutants M1 to M4: preventDefault, the svg role, badge `links`, matrix-link `links`. | NEEDS-CHANGE | introduced | Acceptance rows 3, 6 and 10 are not guarded |
| web/ui/src/select.ts:17 | `selected` matches kind and id only. A host that selects a real link hidden inside a rolled-up edge, or a member of a group box, sees nothing marked, although clicks emit `links` and `members`. | CONFIRMED (note) | introduced | Hosts with live link state (story:graph-live-state, story:graph-paired-layers) |
| web/ui/src/GraphView.tsx:232 | In select mode the finding marks are still drawn on top of boxes and edges but have no handler, so a click on a "!n" mark emits nothing. | CONFIRMED (note) | introduced | A click on a mark sitting on a box corner |
| web/ui/src/select.ts:35 | Every part, edge and badge is its own tab stop; there is no roving tabindex. The committed scenes have at most 19, so I could not measure a view with hundreds of parts. | CONFIRMED (note) | introduced | A host page with a large view |

**5. Attacked and not broken**
- **Navigate mode:** the static markup of 81 committed scene components is byte-identical to the base, with no props and with `interaction="navigate"` plus `onSelect` and `selected`.
- **`check:docs`:** exit 0, "71 pages … equal to fixtures/expected/site".
- **axe-core 4.14.1, all rules, in Chromium:** 0 violations on the 82 select-mode drawings, matrices included.
- **Focus ring:** shows in Chromium, as long as the palette defines `--sa-link`.
- **Hit path on the line itself:** 243 of 264 points 5 px off a line select that edge (27 without hit paths).
- **No double emit:** neither from the hit path plus the drawn path, nor from a badge plus the box under it.
- **No anchors:** none anywhere in select mode, including the matrix, its findings marks, the legends and the GraphSwitch.
- **GraphSwitch:** switching views emits nothing and `selected` carries over.
- **Odd ids:** ids with special characters in `selected` cause no problem; no selector is built from an id.
- **Leaking into navigate:** the helper puts nothing into navigate mode.
- **A controlled `selected` changing during a click:** handled.
- **Not attacked:** an `onSelect` that throws.

**6. Paths written outside the worktree**
- <scratch>/gso/adversary/: check-docs.log, mutants.sh, and web/, which holds a node_modules symlink to the worktree, base/ and cur/ copies of the sources, probe/ (render.test.tsx, hit*.mjs, focus.mjs), out/ (82 HTML pages and the hit reports), mut/ (four mutant trees and a fixtures symlink), vitest.config.ts and tsconfig.json.

**7. Findings block**

```findings
[
{"file":"web/ui/src/GraphView.tsx","line":222,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the 12 px edge hit path is painted above the boxes and other edges' pills, so in Chromium 11 box centres and 3 pills of the committed scenes select another edge instead (1 pill and 10 exact centre points without it)"},
{"file":"web/ui/src/select.ts","line":38,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a held Space emits on every auto-repeated keydown (6 events for one press), while the matrix's native buttons emit once on keyup"},
{"file":"web/ui/test/select-out.test.tsx","line":198,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"dropping preventDefault, reverting the svg role to img, and dropping links from badges or matrix links all leave the 14 tests green"},
{"file":"web/ui/src/select.ts","line":17,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"selected matches kind and id only, so a real link inside a rolled-up edge or a member of a group box is never marked although clicks emit links and members"},
{"file":"web/ui/src/GraphView.tsx","line":232,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"in select mode finding marks are still painted over boxes and edges without a handler, so a click on a mark emits nothing"},
{"file":"web/ui/src/select.ts","line":35,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"every part, edge and badge is its own tab stop with no roving tabindex, which scales badly to views with hundreds of parts"}
]
```
