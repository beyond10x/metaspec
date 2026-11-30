---
format: aep.planning-md/3
id: review-result:adversary-graph-deterministic-embed-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-deterministic-embed
relations:
- reviews: story:graph-deterministic-embed
revision: 1
---
# aep:adversary, pass 1, story:graph-deterministic-embed


adversary graph-deterministic-embed pass 1

```
unit: story:graph-deterministic-embed, uncommitted working tree on bb6f20d at <worktree>
verdict: NEEDS-CHANGE
cases: executed 223→230, red 2
origin: introduced 7 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory tree (<scratch>/gde/adv/), the assigned scratch
needs-coordinator: none
```

### 1. Diff stat

`git --no-pager diff --stat` lists only the unit's 9 files, the same list as before I started. My only addition is the untracked file `web/ui/test/determinism-adversary.test.tsx` (`git status`: `?? web/ui/test/determinism-adversary.test.tsx`). I edited no implementation file. I mutated copies in scratch, never the tree. I did not write `web/site/e2e/determinism-adversary.spec.ts`: no case needed a browser.

### 2. Cases added (`web/ui/test/determinism-adversary.test.tsx`, 7 cases)

| line | asserts | now |
|---|---|---|
| 129 | two `GraphView`s of one view id in one React page (two documents, side by side) share no svg id, and each resolves its refs inside itself | **red** |
| 151 | two sibling nesting parts, each expanded to depth 2: markers `n0arrow`, `n0n0arrow`, `n1arrow`, `n1n0arrow`, each nested edge points at its own marker | green, kills a mutant |
| 178 | scene set, attached and removed in one task: `updateComplete` settles, nothing is drawn, a re-add draws the fresh bytes | green, kills a mutant |
| 191 | a promise taken before a further set settles, and the last scene is drawn | green, kills a mutant |
| 200 | scene set to `undefined` or to non-JSON text: the svg is gone once `updateComplete` settles | green, kills a mutant |
| 213 | a host's `metaspec-error` listener swaps in a fallback scene: the fallback is drawn once `updateComplete` settles | green, kills a mutant |
| 235 | narrow frame: the shadow root after `await updateComplete` equals the shadow root 50 ms later | **red** |

Red output of line 129, run alone (`slot npx vitest run --maxWorkers=4 test/determinism-adversary.test.tsx -t "two GraphViews"`):
```
AssertionError: ids of the two drawings that occur twice in the document: expected [ 'v-zz_v-t', 'v-zz_v-d', …(6) ] to deeply equal []
+   "v-zz_v-t", "v-zz_v-d", "v-zz_v-arrow", "v-zz_v-b0", "v-zz_v-b1", "v-zz_v-b2", "v-zz_v-e0", "v-zz_v-e1",
 ❯ test/determinism-adversary.test.tsx:143:7
```
The first version of this case also counted the figure's `view-zz_v` id, which was duplicated at the base too. I narrowed it to the svg's ids before the suite ran. Run against a scratch copy of the base sources (`git show HEAD:web/ui/src/*`), this case passes, so the defect is introduced.

Red output of line 235, run alone with the whole file (first run):
```
AssertionError: the shadow root after updateComplete and 50 ms later: expected '<style>:host {…' to be '<style>:host {…'
- …<div class="sa-graph__frame"><svg class="sa-scene" …
+ …<div class="sa-graph__frame" tabindex="0" role="region" aria-label="zz V, drawing"><svg class="sa-scene" …
 ❯ test/determinism-adversary.test.tsx:244:96
```

### 3. Suite run, after the cases existed

- Before count: `slot npx vitest run --maxWorkers=4 --exclude test/determinism-adversary.test.tsx` → `Test Files 24 passed (24)`, `Tests 223 passed (223)`, exit 0.
- After: `slot --here npx vitest run --maxWorkers=4` (`--here` per your node notice; two earlier queued runs on build-1d were stopped without running) → `Test Files 1 failed | 24 passed (25)`, `Tests 2 failed | 228 passed (230)`, 33.5 s, exit 1. The two red cases are lines 129 and 235. No test was over 5 s except `determinism.test.tsx` (6.96 s for 15 tests, the unit's own file).

### Mutants (each on a scratch copy of `web/ui`)

| mutant | unit suite | adversary file |
|---|---|---|
| `anchor.ts` viewPrefix without `/`→`.` | killed (row 11) | — |
| `GraphView.tsx:268` top NestLayer prefix without `-` | killed | — |
| `GraphView.tsx:507` inner NestLayer prefix with `-` | killed | — |
| `GraphView.tsx:384` `n${i}` → `n0` | **survives** | killed by :151 |
| `element.tsx:325` drop settle on unmount | **survives** | killed by :178 (hangs) |
| `element.tsx:332` `#begin` always makes a new promise | **survives** | killed by :191 and :213 |
| `element.tsx:367` empty branch back to `root?.render(null)`, no pending | **survives** | killed by :200 |
| `element.tsx:347` drop `pending.render !== n` | survives | survives |
| `element.tsx:271` drop `.then(() => undefined)` | survives | survives |

On the last two rows:
- **Line 347:** I instrumented the check. A stale settle happens once, in case :213 (`ZZ_STALE_SETTLE 1 2`). React then flushes the fallback render synchronously before any awaiter runs, so the check changes nothing that can be seen. I also tried a click plus microtask construction; it did not kill the mutant, and I removed it. I treat both as equivalent mutants; no finding.
- **`embed-assets.test.tsx`** fails to load in the scratch copies (no `crates/` there). That is an artifact of the copies; its tests are not in the copy counts.

### 4. Findings

1. **`web/ui/src/GraphView.tsx:92`: NEEDS-CHANGE, introduced, warning.**
   - Measured: test :129 red (above). The same case is green on the base sources.
   - Reached by: D450 ("a host page outside metaspec draws a scene with `GraphView`") and the README section "The components". Two drawings of one view id in one document now carry the same ids. The second svg's `aria-labelledby` and `url(#…-arrow)` resolve to the first svg, so it gets the wrong accessible name ("of zz/stored.yaml"), and its arrowheads come from the first drawing's marker. D510 limits the rule to the docs site ("draws each view once"). Nothing tells library hosts. No caller in the repo draws a view twice. Showing a stored and a current drawing side by side is what the story is for.
   - Fix (not applied): document "one drawing per view id per document scope" in the README and D510, or give `GraphView` an optional id-prefix prop that the element leaves unset.
2. **`web/ui/src/element.tsx:270` (getter doc) and `web/ui/README.md:60`: NEEDS-CHANGE, introduced, warning.**
   - Measured: test :235 red.
   - Reached by: any host narrower than its scene. `useScrollRegion` sets the frame's `role`, `tabindex` and `aria-label` in a passive effect after `updateComplete` has settled. During that window `updateComplete` settles at once again. The getter promises "the shadow root holds what the inputs set so far draw", and the README says "drawn in the shadow root". Only the svg (D511) keeps that promise.
   - Fix: narrow the doc to the svg, or have the settle wait for the frame measurement.
3. **`web/ui/src/GraphView.tsx:384`: CONFIRMED, introduced, note.** The unit suite has no expanded siblings, so the `n${i}` → `n0` mutant (duplicate nested marker ids) survives. Case :151 closes the gap.
4. **`web/ui/src/element.tsx:325`: CONFIRMED, introduced, warning.** Removing the settle on unmount survives the unit suite. With that mutant, `await updateComplete` hangs forever after a set, append and remove in one task. Case :178 closes the gap.
5. **`web/ui/src/element.tsx:332`: CONFIRMED, introduced, warning.** A fresh promise per `#begin` survives the unit suite. With it, a promise taken before a further set never settles. Cases :191 and :213 close the gap.
6. **`web/ui/src/element.tsx:367`: CONFIRMED, introduced, note.** The empty branch without a pending render survives the unit suite. With it, `updateComplete` settles while the old svg is still drawn. Case :200 closes the gap.
7. **`web/ui/test/determinism.test.tsx:2` and `web/site/e2e/determinism.spec.ts:4`: CONFIRMED, introduced, note.** Both cite "D510 to D519", but `design/metaspec.md` defines only D510 to D516.

### 5. Attacked and not broken

- `viewPrefix` is injective: `.` escapes to `~2e`, and the suffixes after the last `-` hold no `-`. Views `a` and `a-n0`, and keys with `~`, spaces or `.`, do not collide.
- Nested ids at depth 2 are fine, and so are siblings.
- Two elements in one document and in nested shadow roots are fine.
- Remove and re-add, move, set before connect, error input, Guard recovery, GraphSwitch there and back.
- Neither `Lifecycle` nor `LayerMap` `useId` is reachable from the element.
- No timer, clock or Map/Set iteration reaches the svg.
- `url(#…)` and `aria-labelledby` need no escaping: keys hold no whitespace or `)`.

### 6. Paths written outside the worktree

All under `<scratch>/gde/adv/`:
- `mkcopy.sh`, `mutants.sh`, `mutants.log`
- `base/`, `m-{prefix-slash,nest-index,nest-top-dash,nest-inner-dash,settle-any,unmount-unsettled,empty-unpending,begin-fresh,no-microtask}/`, `probe-settle/`: copies of `web/ui` with `node_modules` symlinked; each copy may hold a `.vite-cache/`
- `m-*.suite.log`, `m-*.adv.log`, `probe-settle.log`, `suite-after.log`

Lease `adv-gde-p1-7692c92a` released.

### 7. Findings block

```findings
[
{"file":"web/ui/src/GraphView.tsx","line":92,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"two GraphViews of one view id in one document now share every svg id, so the second drawing's aria-labelledby and marker-end resolve into the first; base useId kept them apart and nothing tells library hosts of the one-drawing-per-view rule"},
{"file":"web/ui/src/element.tsx","line":270,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"updateComplete settles before useScrollRegion's passive effect makes a narrow frame a region, so the shadow root changes after it settles, against the getter doc and README line 60"},
{"file":"web/ui/src/GraphView.tsx","line":384,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the n${i} to n0 mutant (duplicate nested marker ids for expanded siblings) survives the unit suite; adversary case at line 151 kills it"},
{"file":"web/ui/src/element.tsx","line":325,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"dropping the settle on unmount survives the unit suite and makes updateComplete hang after set, append and remove in one task; adversary case at line 178 kills it"},
{"file":"web/ui/src/element.tsx","line":332,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a fresh promise per"},
{"file":"web/ui/src/element.tsx","line":367,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"rendering the empty branch with no pending render survives the unit suite and lets updateComplete settle while the old svg is still drawn; adversary case at line 200 kills it"},
{"file":"web/ui/test/determinism.test.tsx","line":2,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the test headers here and in web/site/e2e/determinism.spec.ts:4 cite D510 to D519 while design/metaspec.md defines only D510 to D516"}
]
```
