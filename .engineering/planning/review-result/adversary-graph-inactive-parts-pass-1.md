---
format: aep.planning-md/3
id: review-result:adversary-graph-inactive-parts-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-inactive-parts
relations:
- reviews: story:graph-inactive-parts
revision: 1
---
# aep:adversary, pass 1, story:graph-inactive-parts


I made the unit red with one failing case: at the default `opacity: 0.4`, a dimmed box fails the contrast rule written in `design/metaspec.md`, even though it stays a working link or button. The other dimming rules I attacked held. One more risk shows up only when this unit is merged with the direct-curve change.

```
unit: story:graph-inactive-parts, uncommitted tree of <worktree> (base c816347) plus one adversary test file
verdict: NEEDS-CHANGE
cases: executed 151→154, red 1
origin: introduced 2 / pre-existing 0 / undecided 1
wrote-outside-worktree: none
needs-coordinator: the merge with integration 68c8c4b (`route: direct`) has to dim the separate pill of a marked direct edge; I could not run that on a merged tree
```

### 1. Diff stat
```
 CHANGELOG.md               | 10 ++++++++++
 design/metaspec.md         | 36 ++++++++++++++++++++++++++++++++++++
 web/ui/src/GraphSwitch.tsx |  7 ++++---
 web/ui/src/GraphView.tsx   | 36 +++++++++++++++++++++++++-----------
 web/ui/src/index.ts        |  1 +
 web/ui/src/styles.css      |  1 +
 web/ui/src/types.ts        |  8 ++++++++
 7 files changed, 85 insertions(+), 14 deletions(-)
?? web/ui/src/inactive.ts
?? web/ui/test/inactive-adversary.test.tsx   <- mine, the only path I wrote
?? web/ui/test/inactive.test.tsx
```
Every tracked change above is the implementor's. My only file is the untracked test file; I edited no implementation file.

### 2. Cases added (`web/ui/test/inactive-adversary.test.tsx`)
- **`adversary:contrast`** (red). It renders X in select mode with `inactive={['X']}` and checks X is still `role=button` with no `aria-disabled`. Then it reads the default opacity from `styles.css` and the colours from `fixtures/expected/site/palette.css`. It asserts, in both themes, that a dimmed label keeps 4.5:1 against its dimmed fill and the focus ring keeps 3:1 against the page. Both limits come from `design/metaspec.md:844` and `:1178`, not from the code. It also asserts the opacity is above 0. Red output from its run alone (`slot npx vitest run --maxWorkers=4 test/inactive-adversary.test.tsx`):
```
AssertionError: expected [ …(28) ] to deeply equal []
+   "light blue: label 2.35:1 at opacity 0.4",
+   "light violet: label 2.37:1 at opacity 0.4",
    ... (all 13 light fills 2.35 to 2.46)
+   "light: focus ring 1.96:1 at opacity 0.4",
+   "dark blue: label 3.06:1 at opacity 0.4",
    ... (all 13 dark fills 2.98 to 3.21)
+   "dark: focus ring 2.62:1 at opacity 0.4",
 ❯ test/inactive-adversary.test.tsx:101:19
      Tests  1 failed | 2 passed (3)
```
- **`adversary:write-kinds`** (green). Each toggle, in both modes, writes only the `class` and `data-inactive` attributes and the text of a `<title>`. The existing mutation test checks only where the writes land, not what they write. This checks the second half of the implementor's claim.
- **`adversary:every-group-of-an-edge`** (green here). Every `g[data-id]` drawn for a dimmed edge must carry `--inactive` and `data-inactive`, including edges with a `weight` and a finding. It guards the merge with integration, where such an edge gets a second group for its pill.

### 3. Suite run (after the cases existed)
- `slot npx tsc -p tsconfig.json --noEmit`: exit 0.
- `slot npx vitest run --maxWorkers=4`: `Test Files 1 failed | 17 passed (18)`, `Tests 1 failed | 153 passed (154)`, exit 1. The one failure is `adversary:contrast`.
- The same run without my file: `Tests 151 passed (151)`.
- Longest file run 7.6 s; no test came near 5 s.

### 4. Findings

| file:line | verdict | origin | what was measured | what reaches it |
|---|---|---|---|---|
| `web/ui/src/styles.css:220` | NEEDS-CHANGE | introduced | Dimmed label contrast is 2.35:1 to 2.46:1 in light and 2.98:1 to 3.21:1 in dark (the rule is 4.5:1). The focus ring is 1.96:1 and 2.62:1 (the rule is 3:1). Opacity on the `g` also dims its focus outline and selected stroke. Fix: a higher default (text reaches 4.5:1 at about 0.63 in light, 0.54 in dark), or dim only fill, stroke and lines, and set `opacity: 1` on `:focus-visible`. | Any host page that names a part inactive. The part stays an `<a>` or `role=button` with no `aria-disabled`, so the WCAG exemption for disabled components does not apply. |
| `web/ui/test/inactive.test.tsx:207` | CONFIRMED | introduced | `inactive:css` checks only that opacity is `< 1`. A mutant with fallback `0` hides the part completely and passes. Shown by reading the assertion, not by running a mutated copy. `adversary:contrast` now catches it. | The gate: this test is the only guard on the opacity value. |
| integration `web/ui/src/GraphView.tsx:307` | NEEDS-CHANGE | undecided | In integration, a marked direct edge draws its pill a second time over the boxes as `g[data-id]`. It is built with `.filter(...).map((e, i))`, so `i` is the filtered index, not the scene index. A merge that only adds `off.edges.has(i)` there would dim the wrong pill, and one that adds nothing leaves the pill at full strength. | Any rows view with `route: direct` and a finding on an edge at an inactive part, after the merge. `adversary:every-group-of-an-edge` turns red if the merge misses it. |

### 5. Attacked and could not break
- Edges: one inactive end or both are dimmed, once. Rolled-up edges follow their end boxes and never read `links`. Two edges with one id are both dimmed. Hub badges are dimmed from either end.
- Boxes: a part drawn twice dims both. Ghosts, unknown ids and parts inside a collapsed region change nothing. A group dims only when all its members are named, and `collapsed.members` is set only for groups (`scene.rs:292`). A container's children stay full strength.
- Opacity stacking: box, badge, edge, mark and live groups are siblings, never nested, so 0.16 cannot happen.
- Selected and inactive together: `aria-pressed`, click and Enter still work. The `<title>` is the accessible name (no `aria-label`), so "inactive" is announced.
- Live strip and finding marks are in their own layers and are neither dimmed nor written.
- `useId` stays stable across re-renders, and a new list with the same ids writes nothing.
- Pages that name no part: `data-inactive={undefined}` is not rendered and `dimTitle(t, false)` returns `t` unchanged. Checked by reading; no suite test compares the output with the base render (`check:docs` compares page JSON, not React markup).
- Mutants in `inactive.ts` (drop the ghost guard, `every`→`some`, `||`→`&&`, badge `to` dropped, ends taken from the ids instead of the boxes): each is caught by the existing tests.

### 6. Paths written outside the worktree
None. The scratch directory `<scratch>/gip/adversary/` was created but is empty.

### 7. Findings block

```findings
[
{"file":"web/ui/src/styles.css","line":220,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the default opacity 0.4 puts the label of a still-interactive part at 2.35:1 to 3.21:1 and its focus ring at 1.96:1 and 2.62:1, below the 4.5:1 and 3:1 the design requires in both themes"},
{"file":"web/ui/test/inactive.test.tsx","line":207,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"inactive:css accepts any opacity below 1, so a fallback of 0 that hides the part passes the suite"},
{"file":"web/ui/src/GraphView.tsx","line":307,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"undecided","message":"on merge with route direct, the marks-layer pill of a marked direct edge is a second g[data-id] indexed by a filtered list, so it is left undimmed or the wrong pill is dimmed unless the merge maps it to the scene index"}
]
```
