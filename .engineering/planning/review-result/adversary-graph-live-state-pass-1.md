---
format: aep.planning-md/3
id: review-result:adversary-graph-live-state-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-live-state
relations:
- reviews: story:graph-live-state
revision: 1
---
# aep:adversary, pass 1, story:graph-live-state


unit: story:graph-live-state, uncommitted tree <worktree> (base 10343a8 + implementor's uncommitted change + one adversary test file)
verdict: NEEDS-CHANGE
cases: executed 94→101, red 4
origin: introduced 6 / pre-existing 0 / undecided 0
wrote-outside-worktree: 8 paths, all under the assigned scratch dir
needs-coordinator: whether the sides layout is in scope for live:fits (acceptance names only rows and nested)
```

**1. Diff stat**

I added one file, a test file:

```
?? web/ui/test/live-state-adversary.test.tsx
```

`git --no-pager diff --stat` is unchanged from the implementor's: CHANGELOG.md, Taskfile.yml, design/metaspec.md, GraphView.tsx, index.ts, styles.css. I edited no implementation file.

**2. Cases added** (<worktree>/web/ui/test/live-state-adversary.test.tsx)

Before any suite ran, I ran this file alone (`slot npx vitest run --maxWorkers=4 test/live-state-adversary.test.tsx`): 4 red, 3 green.

| case | asserts | now |
|---|---|---|
| `live-adv:arrowheads` | On the committed rows scene `harbor/scenes/plan/cove.fleets.json`, no edge's arrow tip lies under the live strip of the box it points to. | red: `skiff->berth_a:moors_at: its arrowhead at 72,180 lies under the live strip {"x":26,"y":173,"w":63,"h":14} of berth_a` |
| `live-adv:sides-label` | On `sides/wide-card.json`, the strip of a part inside a side section does not cover the section's title. | red: `a1: {"x":34,"y":35,"w":63,"h":14} over the title "lamp" {"x":26,"y":32,"w":32.5494,"h":7}` |
| `live-adv:at-sub-ms` | An ISO `at` that is older by 1 µs is counted stale (D441). | red: `expected 3 to be 5` |
| `live-adv:at-not-date` | An `at` of `'5'`, `'12'` or `'Nov 30'` is dropped (D444). | red: `expected +0 to be 3` |
| `live-adv:equal-at` | An event with the same `at` as the newest is taken. | green; catches a mutant the suite missed |
| `live-adv:members` | A box with `members` and no `collapsed` gets no live group, and its events are dropped. | green; catches a mutant the suite missed |
| `live-adv:unsubscribe` | The store really ends a subscription. Two GraphViews share one store; unmounting one leaves 2 of 4 subscriptions, and the other view still updates. | green; catches a mutant the suite missed |

Mutants were run on a copy in scratch (`mutants.sh`). All 13 implementor tests stayed green under each one:
- `at < newest` changed to `<=`: only `live-adv:equal-at` goes red. Nothing tests D441 "one of the same `at` is taken".
- `!b.members` removed from `livePart`: only `live-adv:members` goes red.
- The store's unsubscribe made a no-op: only `live-adv:unsubscribe` goes red. The existing "unsubscribes on unmount" test only checks `not.toThrow()`, so it cannot fail.

**3. Suite run, after the cases existed**

`slot task check:web` exited non-zero (task: `exit status 1`, slot wrapper 201). Both tsc steps passed. Result: `Test Files 1 failed | 13 passed (14)`, `Tests 4 failed | 97 passed (101)`, 9.49 s. The four failures are the cases above. The ten slowest tests printed correctly; the slowest was 2.33 s.

The `before` count comes from a run with my file excluded (`--exclude test/live-state-adversary.test.tsx`): `Tests 94 passed (94)`.

**4. Findings**

1. **Arrowheads are covered** (live.ts:178 `liveAvoid`, live.ts:197 strip `y = box.y - 7`). The strip is an opaque pill (`fill: var(--sa-bg)`) drawn last, over the box's top edge. `liveAvoid` lists only finding marks and badges, not edge end points or edge label pills.
   - Measured by probe over all 119 committed scenes: 91 of 211 edges have their arrow tip under a strip (85 in rows, 6 in nested). In nested, the strip also covers 2 px of an edge label pill (`east_quay->berth_d`).
   - What reaches it: any host that gives a rows or nested drawing a store. That is the story's own use.
   - NEEDS-CHANGE, introduced. Fix: add edge end points and `label_at` to `liveAvoid`, or move the strip inside the box below its top edge.
2. **Strip over the section title in sides** (live.ts:197). A section's first item sits at `section.y + 26` (sides.rs `SECTION_TITLE` 26). The title's baseline is at `section.y + 23`, so the strip at `item.y - 7` always covers the lower half of the title. This happens in every sides scene.
   - What reaches it: the sides layout exists, but no committed site page uses it. Only the fixture `sides/wide-card.json` does.
   - NEEDS-CHANGE, introduced, warning.
3. **`at` ordering is lossy** (live.ts:71 `time` uses `Date.parse`). Sub-millisecond precision is cut, so an event 1 µs older (RFC 3339 nano timestamps, as OTel or Go emit) is taken instead of counted stale.
   - What reaches it: a host stream with sub-ms timestamps that arrive out of order within one ms. That is plausible, but I have not seen such a host.
   - CONFIRMED, introduced, warning.
4. **Non-date `at` strings are accepted** (live.ts:71). V8's legacy parser accepts `'5'` and `'12'` (dates in 2001) and `'Nov 30'`, but drops `'13'`. D444 says an `at` that is no date-time is dropped. A host that sends sequence numbers as strings gets accepted events, a wrong order, and drops.
   - CONFIRMED, introduced, warning.
5. **Three guards are untested** (web/ui/test/live-state.test.tsx:342). The equal-`at` rule, the `members` check in `livePart`, and store unsubscribe are each mutable with the suite green. The existing unmount test cannot fail.
   - CONFIRMED, introduced, note. The three new green cases close this.

**5. Attacked and could not break**
- XSS: there is no `dangerouslySetInnerHTML`. Words, values and titles render as React text.
- NaN, Infinity, non-number counters, status words outside the legend: all dropped. A negative counter is accepted, but nothing forbids it.
- 10k-event flood: per-part memory is bounded to parts × legend kinds. There is no coalescing or rAF code at all, and nothing in the story asks for one; React batching gives one render.
- Remount and a store shared by two GraphViews work.
- Box keys use the index, so ids with odd characters are safe in keys. `data-part` is an attribute, not a selector.
- Duplicate boxes: no strip overlaps another strip or another box's body in any committed scene.
- Width 112: 289 boxes, 2 draw no strip, 0 show a dot without the word for "degraded".
- Byte stability without a store holds (`live:quiet`).
- The Taskfile edit keeps vitest's exit status, has no errexit or pipefail trap, and its sed matches vitest's junit attribute order.
- Band titles: the strip misses the baseline by 1 px, which is marginal. Not raised.

**6. Paths written outside the worktree** (all under <scratch>/gls/adversary/)
- `mut/`: a copy of web/ui `src`, `test` (with probes `zz-probe*.test.tsx`), the config files, and symlinks to the worktree's node_modules and fixtures.
- `mutants.sh`
- `mutant-equal-at-stale.log`, `mutant-members-take-live.log`, `mutant-unsubscribe-noop.log`
- `check-web.log`
- `junit.xml`

```findings
[
{"file":"web/ui/src/live.ts","line":178,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"liveAvoid omits edge end points and edge label pills, so the opaque strip hides the arrowhead of 91 of 211 edges in the committed rows and nested scenes"},
{"file":"web/ui/src/live.ts","line":197,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"in layout sides the strip of a section's first part always covers the lower half of the section title, because items start 26 px below the section top and the strip reaches 7 px above them"},
{"file":"web/ui/src/live.ts","line":71,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"Date.parse truncates sub-millisecond ISO times, so an event older by 1 µs is taken instead of counted stale"},
{"file":"web/ui/src/live.ts","line":71,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"Date.parse accepts '5', '12' and 'Nov 30' as dates, contrary to D444's drop of an at that is no date-time"},
{"file":"web/ui/test/live-state.test.tsx","line":342,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the suite stays green when equal at turns stale, when livePart ignores members, and when unsubscribe is a no-op; the unmount test only asserts not.toThrow"}
]
```
