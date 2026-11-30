---
format: aep.planning-md/3
id: story:graph-live-state
kind: story
status: implemented
title: The embedded graph shows live state per part
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: Taskfile.yml
- confidence: inferred
  path: design/metaspec.md
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: inferred
  path: web/ui/src/LiveMarks.tsx
- confidence: cited
  path: web/ui/src/index.ts
- confidence: inferred
  path: web/ui/src/live.ts
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/live-state-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/live-state.test.tsx
revision: 16
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:04Z", actor: "human:operator", revision: 12}
- {from: "proposed", to: "active", at: "2026-11-29T23:22:04Z", actor: "human:operator", revision: 13}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:36Z", actor: "human:operator", revision: 16, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The embedded graph shows live state per part

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 2 of 10.

## Need

The host passes a stream of events `{part_id, kind, value, at}`; a part shows its status and counters from them.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src/GraphView.tsx` (the `Drawing` function, lines 57-243) — cited
- **Files:** `web/ui/src/GraphView.tsx:110-172` (box loop, `data-id={b.id}` at :123), `:173-195` (badges), `:215-227` (finding marks) — cited
- **Files:** `web/ui/src/types.ts:140-176` (`SceneBox`), `:283-297` (`Scene`), where the event, legend and state types are added — cited
- **Files:** `web/ui/src/index.ts` (export of the new live-state API) — cited
- **Files:** `web/ui/src/styles.css:192-212` (the `sa-scene__mark` and `--marked` rules; new `sa-scene__live` rules go beside them) — cited
- **Files:** `web/ui/src/live.ts` and `web/ui/src/LiveMarks.tsx` (new: a per-part store, and a layer drawn from boxes that subscribes by part id) — inferred
- **Files:** `web/ui/test/live-state.test.tsx` (new, vitest/jsdom, stubbed scene) — inferred
- **Symbols:** `Drawing`, `SceneBox.id`, `SceneBox.findings`, `SceneMark`, `PAD` (GraphView.tsx:11) — cited
- **Also likely:** the component wrapper of story:graph-renderer-embed (a custom element, or a React export). Its form is not picked, so its file is unknown — inferred
- **Documents:** `design/metaspec.md` and `CHANGELOG.md` (story:badge-width lists both) — inferred
- **Not touched:** `crates/metaspec-layout`, `schema/metaspec-scene-1.schema.json`, `fixtures/expected`. The scene stays as the layout makes it, and the static page (`svg.rs`) has no live layer — inferred
- **Confidence:** medium. `GraphView.tsx` and the scene types were read in full. The embed story's component form is open, so the wrapper file and the host-facing API may move.
- **Would collide with:** any unit touching `GraphView.tsx`, `types.ts` or `styles.css` in `web/ui`. Today that means story:graph-viewport (its scope names `GraphView.tsx` and `GraphSwitch.tsx`), story:graph-renderer-embed, and the unscoped graph-select-out, graph-inactive-parts and graph-theme-tokens, which will land in the same files.
- **Safety fact:** the scene is not touched. Live state is a separate layer over `scene.boxes` geometry, so the layout goldens and the static pages stay byte-identical — step 2 (nothing in the live layer feeds `metaspec-layout`; `GraphView.tsx:110-172` reads `b.x`, `b.y`, `b.w` and `b.h` only), unproven

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (P1 to P9); P1, the component
form, is story:graph-renderer-embed's and only its default is used here: the live store and the
marks layer are framework-neutral, so any form reuses them.


- **P1, component form** (it belongs to story:graph-renderer-embed). Default: the web component, which mounts the React `GraphView` inside. The live store and `LiveMarks` stay framework-neutral, so a React export and a Vue wrapper can reuse them.
- **P2, `value` for a counter:** absolute or a delta. Default: absolute, because an event stream that is replayed or dropped stays correct. Newest `at` wins, and an older `at` is ignored.
- **P3, closed list of tones:** whether the component carries a fixed tone set or the host gives colours. Default: a fixed set of five tones, mapped by the host legend, so theming stays with story:graph-theme-tokens.
- **P4, a part with no box of its own** (inside a collapsed region or group, or in a matrix). Default: drop the event and count it. No roll-up in this story, because a region box does not list its parts (`SceneBox.collapsed.members` exists only for a group).
- **P5, a part drawn in several boxes** (`lanes`, `sides`). Default: update every box with that id.
- **P6, stale state.** Default: none. `at` only orders events, and a status never expires.
- **P7, announcements.** Default: no `aria-live` region. The marks have a `<title>` and the host decides on a live announcement.
- **P8, ghost boxes.** Default: they take no live state, because their id is not a part id.
- **P9, order against story:graph-viewport.** Default: this story goes after it or on its branch, because both edit `GraphView.tsx` and `styles.css`.

## Acceptance


Every row uses a stub scene, a stub legend and a stub event stream. No model call, network request or docs build is involved. Before the tests are added, time each one. A test over 5 s goes in the report with its time, and every test stays under 60 s.

- `live:only-x`: in a stub scene of 3 boxes (A, X, B), one event `{part_id: X, kind: <status>, value, at}` changes marks inside X's live group and nothing else. The serialized SVG outside X's group is identical before and after.
- `live:1s`: from `push(event)` to the changed DOM, with real timers, takes less than 1000 ms in the jsdom test.
- `live:no-layout`: after the event, the `Scene` object is the same reference (deep-frozen, so any write throws). `viewBox`, `width`, `height` and the `x`, `y`, `width`, `height` of every `.sa-scene__body` are unchanged.
- `live:mutations`: a `MutationObserver` on the SVG sees mutations only under X's live group, for a status event and for a counter event.
- `live:render-count`: a second event for X re-renders no live mark of another part and does not re-render `Drawing`, counted by a render probe in the test.
- `live:status`: for each of the legend's status values, the box has the tone class the legend gives and the mark's `<title>` holds the legend's word.
- `live:counter`: a counter shows the latest value by `at`. An event with an older `at` for the same part and kind changes nothing. A value above the cap shows `99+`.
- `live:fits`: with findings marks on the same box and with hub badges that wrap, the live strip lies within `b.x..b.x+b.w`, overlaps no finding mark and overlaps no badge, in layout `rows` and layout `nested`.
- `live:drop`: an event for an unknown part, an unknown kind, a ghost box, or a part inside a collapsed box changes no mark and raises the host-readable dropped count by 1.
- `live:duplicates`: in a stub `lanes` scene where X has 2 boxes, an event for X updates both and no other box.
- `live:quiet`: with no event, every scene and page is byte-identical to before. The existing `web/ui` suite and `fixtures/expected` pass unchanged.
- `live:budget`: `task check:web` stays under 120 s, and the ten slowest tests are printed (`Taskfile.yml:126`).


## Decisions in delivery (2026-11-30)

- D445: the live strip covers nothing drawn: it avoids arrow tips, edge label pills, finding marks,
  badges and section and band titles, tries the top border then the bottom border, and with no
  free place shows the status on the box as a class and title text, counted for the host.
- D446: `at` is an RFC 3339 date-time, ordered by its full fractional precision; anything else is
  dropped and counted.
- As built: the strip also keeps clear of edge lines (142 of the 324 overlaps); a box with no free
  place is counted in `store.unplaced`. `check:web` prints its ten slowest tests.
