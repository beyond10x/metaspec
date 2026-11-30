---
format: aep.planning-md/3
id: review-result:adversary-graph-viewport-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-viewport
relations:
- reviews: story:graph-viewport
revision: 1
---
# aep:adversary, pass 1, story:graph-viewport


adversary graph-viewport pass 1

```
unit: story:graph-viewport, uncommitted working tree on bb6f20d in <worktree>
verdict: NEEDS-CHANGE
cases: executed 225→257 (vitest, web/ui), red 5; browser 0→4 run alone, red 3 (lane suite not run)
origin: introduced 9 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory (scratch), plus a mirror on build node build-1d
needs-coordinator: whether D524 (native `disabled`) and D525 (an unknown follow id) should change; running the whole UX lane once the disk allows it
```

## 1. `git --no-pager diff --stat`

```
 CHANGELOG.md                 |  15 ++++
 design/metaspec.md           |  80 ++++++++++++++++++-
 web/ui/src/GraphSwitch.tsx   |   7 +-
 web/ui/src/GraphView.tsx     | 180 +++++++++++++++++++++++++++++++++++++------
 web/ui/src/element.tsx       |  56 ++++++++++++--
 web/ui/src/select.ts         |   7 +-
 web/ui/src/styles.css        |  22 ++++++
 web/ui/src/types.ts          |  14 ++++
 web/ui/test/element.test.tsx |   2 +-
 9 files changed, 348 insertions(+), 35 deletions(-)
```

- These lines are the implementor's uncommitted changes. The numbers are the same as before I started.
- I compared all 78 files under `web/` with the copy I took at the start: 0 changed. I did not edit `design/metaspec.md` or `CHANGELOG.md`.
- My two files are new and untracked, so the stat does not show them:
  - `web/ui/test/viewport-adversary.test.tsx`
  - `web/site/e2e/viewport-adversary.spec.ts`
- No implementation file was touched.

## 2. Cases added

**`<worktree>/web/ui/test/viewport-adversary.test.tsx`**: 32 cases. 5 are red; 27 are green and catch mutants the unit's tests miss. The red output below is from the run of this file alone.

- **`adv:swallow` (:139), red.** After a touch drag, which sends no click, the next click on a link (what Enter on it sends) is still cancelled.
  ```
  AssertionError: the click of Enter on a link was cancelled: expected false to be true
  ```
- **`adv:tap-focus` (:159), red.** A touch tap focuses a part after `pointerup`, so the part is panned into view. D523 says a part a pointer presses is not moved.
  ```
  AssertionError: a tap moved the view: expected { x: -65.73, y: +0, s: 1.0909 } to deeply equal { x: +0, y: +0, s: 1.0909 }
  ```
- **`adv:short-frame` (:223), red.** In a frame under 64 px high, the top of a zoomed scene cannot be shown.
  ```
  AssertionError: the top 24 px of the zoomed scene are out of reach: expected -24 to be +0
  ```
- **`adv:follow-unknown` (:353), red.** `follow` with a selected part the drawing does not draw dims everything.
  ```
  AssertionError: expected [ 'zz_a', 'zz_b', 'zz_a->zz_b' ] to deeply equal []
  ```
- **`adv:min-label-blank` (:452), red.** `readMinLabelPx('  ')` is accepted as 0, so the floor turns off and no `metaspec-error` is sent.
  ```
  AssertionError: expected true to be false
  ```
- **Green cases that catch mutants:**
  - pointers and scale: `click-select`, `huge-floor`, `tiny-scene`, `reveal`, `resize` (0 width, no NaN), `hidden-first`, `wheel` (shift and line mode), `region`
  - stops: `roving-12`, `score`, `roving-rerender`
  - follow: `follow-caption-region`, `follow-region`, `follow-ancestors`, `follow-badge`
  - element and switch: `element-follow`, `element-follow-markup`, `min-label-attr`, `switch` (D527 had no test)
  - the second mutant round: `floor-off-least`, `arrows-active`, `mouse-press-focus`, `new-scene`, `alt-key`, `side-not-stop`, `nest-stop`, `mark-stop`

**`<worktree>/web/site/e2e/viewport-adversary.spec.ts`**: 4 cases. I ran them alone against a freshly built site before your instruction to stop the lane.

- **`adv-ux:tap-focus` (:66), red.** A real Chromium touch tap on a part cut off by the frame's edge pans it.
  ```
  Error: the tap panned the view
  Expected: "translate(0 0) scale(1.0909)"
  Received: "translate(-81.64 0) scale(1.0909)"
  ```
- **`adv-ux:pan-then-enter` (:78), red.** After a one-finger pan, Enter on a part link of the docs site does nothing. Without a pan, Enter does open the page: the unit's `ux:keys-focus` passes.
  ```
  Expected substring: "/harbor/plan/cove/focus/skiff"
  Received string:    "/harbor/plan/cove"
  ```
- **`adv-ux:zoom-in-keyboard` (:102), red.** Pressing Enter on Zoom in up to scale 4 disables the button, and the keyboard focus falls to `<body>`.
  ```
  Error: where the keyboard focus went
  Expected pattern: /^button /
  Received string:  "none (document: body)"
  ```
- **`adv-ux:plain-wheel` (:119), green.** A plain wheel over a drawing scrolls the page and zooms nothing.

## 3. Suite run, after the cases existed

```
$ cd web/ui && slot --here npx vitest run --maxWorkers=4
     × adv:swallow ...  × adv:tap-focus ...  × adv:short-frame ...  × adv:follow-unknown ...  × adv:min-label-blank ...
 Test Files  1 failed | 26 passed (27)
      Tests  5 failed | 252 passed (257)
   Duration  57.30s
exit 1
```

- Count before: `slot --here npx vitest run --maxWorkers=4 --exclude test/viewport-adversary.test.tsx` gave `Tests 225 passed (225)`, exit 0.
- No case takes over 1 s.
- The whole UX lane was not run: you stopped it because of the disk. I cancelled its queued job (79408).
- Typecheck (`tsc`) of the two new files was not run, because you limited me to vitest.

## 4. Findings

| # | file:line | what was measured | what reaches it | verdict / origin |
|---|---|---|---|---|
| 1 | web/ui/src/viewport.ts:267 | `#swallow` is cleared only by a click or the next `pointerdown`. A touch pan or pinch sends no click, so the next click is cancelled, even one made by the keyboard or a screen reader. Red: `adv:swallow`, `adv-ux:pan-then-enter`. | The docs site on a touch screen: pan with one finger (`touch-action: none`), then Enter on a part link. Fix: ignore clicks with `e.detail === 0`, or clear `#swallow` right after `pointerup`. | NEEDS-CHANGE / introduced |
| 2 | web/ui/src/GraphView.tsx:153 | `viewport.pressed` is false by the time a touch tap focuses a part (focus comes after `pointerup`), so the part is panned. Red: `adv:tap-focus`, `adv-ux:tap-focus` (-81.64 px). | Any tap on a part cut off by the frame's edge, in the element or the docs site. Fix: remember the last pointer press until its click arrives, or pan only when `:focus-visible` matches. | NEEDS-CHANGE / introduced |
| 3 | web/ui/src/viewport.ts:334 | Native `disabled` on the focused Zoom in or Zoom out button drops the keyboard focus to `<body>`. Red: `adv-ux:zoom-in-keyboard`. | A keyboard user pressing Enter on Zoom in up to 4, or Zoom out down to the floor. D524 asks for `disabled`; `aria-disabled` plus ignoring the click would keep the focus. | NEEDS-CHANGE / introduced |
| 4 | web/ui/src/GraphView.tsx:123 | A `follow` selection that matches no box dims every box, edge and badge. Red: `adv:follow-unknown`. | An element host whose `selected` names a part this view does not draw as a box: one rolled up in a collapsed region (which has no `members`), or one from another view on the page. D525 does not cover it. Fix: no dimming when no box is kept. | CONFIRMED / introduced |
| 5 | web/ui/src/element.tsx:244 | `Number(' ')` is 0, so `min-label-px=" "` silently turns the floor off instead of sending `metaspec-error` as D520 asks. Red: `adv:min-label-blank`. | A host template that writes spaces into the attribute. Fix: trim the value first. | CONFIRMED / introduced |
| 6 | web/ui/src/viewport.ts:70 | `ky = min(64, h)` ignores the frame's own height. With a frame under 64 px the pan bounds cross, and the top of a zoomed scene is out of reach. Red: `adv:short-frame`. | Not on the docs site: the smallest drawn scene with content is 81 px high, and the only one under 64 is an empty 32×32 view. Only a host that sets `--sa-graph-height` under 64 px reaches it. | INFEASIBLE / introduced |
| 7 | design/metaspec.md:3744 | D528 says a frame with no width has "every stop tabindex 0", then says "the stops of D523 apply once mounted". The code and `roving.test.tsx` follow the second sentence (in jsdom, width 0, 39 of 40 stops are -1). | Any reader of D528. The text needs fixing, not the code. | CONFIRMED / introduced |
| 8 | web/ui/test/viewport.test.tsx | Of 36 mutants applied to viewport.ts, stops.ts and follow.ts, the unit's tests catch 7. The 29 they miss include: the stop panned into view, shift+wheel and wheels counted in lines, the drag threshold, the right button, keeping the zoom on resize, a floor above 4, the boundary at 12 stops, the weight of the arrow score, side boxes, the stop keys of expand buttons and marks, `collapsed.members`, containers more than one level up, and badge `to`. My file now catches 35 of 36. | The unit's tests. | CONFIRMED / introduced |

- These findings cover the working tree on bb6f20d as listed in part 1.
- Origin is `introduced` for all of them: the viewport, follow, stops and `readMinLabelPx` code did not exist at bb6f20d.

## 5. Attacked and could not break

- NaN or Infinity from a frame of width 0, a resize to 0, or a frame that has no width yet.
- Zoom limits at the floor, at 4, and with `min-label-px` 60.
- A plain wheel scrolls the page (in Chromium too); ctrl or meta and the wheel zoom.
- A drag that starts on a part selects nothing; a press without moving still selects; a right press does not drag.
- The tab stop after the host draws again.
- A GraphSwitch switch opens the other view fitted again (D527).
- Follow keeps a collapsed group, a group box, every container up to the top, and a badge to a hub; marks are not dimmed; the region caption says "open its view".
- `follow` as attribute, as property, removed, and in the markup; `min-label-px` set, set to 0, and removed.
- The server render. `fixtures/expected/site` has no diff.
- One mutant survives everything: V1, `openScale` with a scene width of 0, which no committed scene has (INFEASIBLE).

## 6. Paths written outside the worktree

- `<scratch>/gvp/adv/`:
  - logs: `install.log`, `install-here.log`, `red-alone-1.log`, `red-alone-2.log`, `survivor-cases.log`, `suite-before.log`, `suite-after.log`, `suite-final.log`, `ux-build1.log`, `ux-build2.log`, `ux-red-alone.log`, `mutants.log`, `mutants2.log`, `mutants3.log`, `mut-install.log`
  - helpers: `mut-files.txt`, `mut-msg.txt`
  - `mut/`: a scratch git copy of `web/` with its own `node_modules` (680 MB), `mutants.sh`, `pristine/` and `run/`. Every mutant was restored; the final check passed.
- Build node build-1d holds slot's mirrors of the worktree and of `mut/`, including the `npm ci` run there for both.
- Inside the worktree, not test files, all ignored output:
  - `web/node_modules`, `web/ui/node_modules`, `web/docusaurus/node_modules` (from `slot --here task web:install`)
  - `web/ui/dist` and `web/site/build/fixtures`, rebuilt with the lane's own build steps, which delete `build/fixtures` first
  - `target/site-ux/test-results`, written by Playwright

## 7. Findings block

```findings
[
{"file":"web/ui/src/viewport.ts","line":267,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a touch pan or pinch leaves the click swallow set, so the next keyboard or assistive click on a link is cancelled and the link does not open"},
{"file":"web/ui/src/GraphView.tsx","line":153,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a touch tap focuses a part after pointerup, so the part is panned into view although D523 says a pointer-pressed stop is not moved"},
{"file":"web/ui/src/viewport.ts","line":334,"category":"judgement","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"native disabled on the focused Zoom in or Zoom out button drops keyboard focus to the body at the end of the scale"},
{"file":"web/ui/src/GraphView.tsx","line":123,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"follow with a selected part that no box stands for dims every box, edge and badge of the drawing"},
{"file":"web/ui/src/element.tsx","line":244,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a min-label-px of only whitespace is read as 0 and turns the floor off instead of raising metaspec-error"},
{"file":"web/ui/src/viewport.ts","line":70,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"in a frame under 64 px high the pan bounds cross and the top of a zoomed scene cannot be shown, reachable only via a host --sa-graph-height"},
{"file":"design/metaspec.md","line":3744,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"D528 says every stop keeps tabindex 0 while the frame has no width, but the code and roving.test.tsx apply the roving tabindex once mounted"},
{"file":"web/ui/test/viewport.test.tsx","line":null,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the unit's tests miss 29 of 36 applied mutants of viewport.ts, stops.ts and follow.ts; the adversary file now catches 35"}
]
```
