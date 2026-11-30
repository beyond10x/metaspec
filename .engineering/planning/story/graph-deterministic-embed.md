---
format: aep.planning-md/3
id: story:graph-deterministic-embed
kind: story
status: implemented
title: The embedded graph draws the same bytes for the same input
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:graph-renderer-embed
- depends_on: story:graph-live-state
- depends_on: story:graph-nested-expand
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: design/metaspec.md
- confidence: inferred
  path: web/site/e2e/determinism.spec.ts
- confidence: inferred
  path: web/ui/README.md
- confidence: cited
  path: web/ui/src/GraphSwitch.tsx
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: inferred
  path: web/ui/src/MatrixTable.tsx
- confidence: cited
  path: web/ui/src/anchor.ts
- confidence: cited
  path: web/ui/src/element.tsx
- confidence: cited
  path: web/ui/src/scroll.ts
- confidence: cited
  path: web/ui/test/determinism-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/determinism.test.tsx
- confidence: cited
  path: web/ui/test/element.test.tsx
- confidence: cited
  path: web/ui/test/live-state.test.tsx
- confidence: cited
  path: web/ui/test/select-out.test.tsx
revision: 17
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:35:31Z", actor: "human:operator", revision: 13}
- {from: "proposed", to: "active", at: "2026-11-30T00:35:31Z", actor: "human:operator", revision: 14}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:40Z", actor: "human:operator", revision: 17, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The embedded graph draws the same bytes for the same input

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 10 of 10.

## Need

The same input gives the same SVG bytes in the embedded component.

## Scope


Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong). "Embed tree", "live tree" and "nest tree" are the
uncommitted sibling trees of graph-renderer-embed, graph-live-state and graph-nested-expand; the
integration tree is the base.

- **Primary surface:** `web/ui/src/GraphView.tsx` (the drawing's id prefix) and `web/ui/src/element.tsx` (the element's id prefix and render timing) — cited
- **Files:**
  - `web/ui/src/GraphView.tsx:64` — cited. `useId()` is the drawing's id prefix `p`. It reaches `:91` (aria-labelledby), `:92-93` (title and desc ids), `:97` and `:229` (marker id and `url(#…)`), `:139` (`-b{i}`), `:206` (`-h{i}`) and `:227` (`-e{i}`).
  - `web/ui/src/element.tsx:87,99-101,159` — cited (embed tree). A module-level `instances` counter is bumped in the constructor, so a created but never connected element shifts the numbering. The result is `identifierPrefix: mg{n}-`.
  - `web/ui/src/element.tsx:157-164` — cited (embed tree). `#render` calls `root.render` with no way to tell when it has settled. The settled signal (D3) lands here.
  - `web/ui/src/element.tsx:148-155` — cited (embed tree). A removal unmounts the root, so a later reconnect gets a new root and new ids under the current code.
  - `web/ui/src/GraphSwitch.tsx:30` — cited. `key={views[shown].view.id}` remounts the drawing on a view switch, which calls `useId` again. No change is needed once the prefix comes from the view id.
  - `web/ui/test/element.test.tsx:149-165` — cited (embed tree). The "two embeds, ids of their own" row asserts `sa-g` ids differ between two embeds. It is rewritten to assert that every reference resolves inside its own shadow root.
  - `web/ui/test/select-out.test.tsx:111-116` — cited. `norm()` strips the `useId` prefix, with a comment that it "differs between two renders". It is dropped.
  - `design/metaspec.md` D475 (embed tree, about line 3209) — cited. It says "each element's React ids carry its own prefix" and is replaced.
- **New:** `web/ui/test/determinism.test.tsx`, `web/site/e2e/determinism.spec.ts` — inferred. The e2e file is separate from `element.spec.ts` (an untracked file of the embed unit) so the two do not conflict.
- **Symbols:** `useId`, `identifierPrefix`, `instances`, `MetaspecGraph#render`, `viewKey` (`web/ui/src/anchor.ts:32`), `view_prefix` (`crates/metaspec-layout/src/svg.rs:106`) — cited
- **Also likely:** `web/ui/src/MatrixTable.tsx` — inferred. Only if its figure id or its ids need the same prefix; I found no `useId` there.
- **Documents:** `CHANGELOG.md` (Unreleased) — inferred. `web/ui/README.md` (embed tree: the snapshot contract) — inferred. `design/metaspec.md` D475 plus one new D-entry for the contract — cited for D475, inferred for the new entry.
- **No change expected:**
  - `web/ui/src/live.ts`, `web/ui/src/LiveMarks.tsx` (live tree) — cited. They hold no clock and no random, and iterate no Map or Set into the DOM.
  - `web/ui/src/text.ts` — cited. Text width is a table, not a DOM measurement.
  - `web/ui/src/select.ts:15` — cited. Set membership only.
  - `web/ui/src/scroll.ts:16-24` — cited. It affects only the frame `div`, outside the svg.
  - `crates/metaspec-layout/src/svg.rs` — cited. The static writer is not changed (D6).
- **Confidence:** medium. The variation sources are read in code and in React 19.3.1's `mountId`. The embed, live and nest trees are uncommitted and still moving, and nothing was run.
- **Would collide with:** any unit touching `web/ui/src/GraphView.tsx` (live-state and nested-expand both edit it) and `web/ui/src/element.tsx`, and graph-renderer-embed's `element.test.tsx`, `design/metaspec.md` D470-D476 and `CHANGELOG.md`. It collides with `web/ui/test/select-out.test.tsx` only in `norm()`.
- **Safety fact:** React derives a client-created id from a module-global counter, not from tree position, so the id depends on how many `useId` calls happened before it (`web/node_modules/react-dom/cjs/react-dom-client.development.js:9431-9449`, counter at `:28800`; read in the development build, the production build is inferred to match, level 2, unproven). Ids inside a shadow root are scoped to that root, so a prefix derived from the view id cannot collide with another embed. The docs site already needs one view id per document scope, because `GraphView.tsx:83` writes `id="view-<key>"` (level 2, browser behaviour unproven below chromium).

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (D1 to D7, each default):
the drawing's id prefix comes from the view id, as the static page's does, so no counter or
mount order reaches the bytes; the unit of "same bytes" is the svg's outerHTML; the element
gains an `updateComplete` promise. This story lands after story:graph-live-state and
story:graph-nested-expand.
Design decisions of this story are numbered D510 to D519.


- **D1. Where the drawing's id prefix comes from.** Recommended default: from the view id, as `v-<viewKey with / as .>`, the same as `view_prefix` at `svg.rs:106`. Drop `useId` and drop `identifierPrefix` and the `instances` counter. Alternatives: an `id` or `name` attribute, or a counter in document order. The default needs no host input, matches the static page, and cannot drift with mount order. It rewrites ids on the docs site, and `norm()` and D475 change with it. Unproven: that `url(#marker)` and `aria-labelledby` resolve in shadow roots on Firefox and WebKit.
- **D2. The "same bytes" unit.** Recommended default: the svg `outerHTML`, not the shadow root's `innerHTML`.
- **D3. Settled signal.** Recommended default: a `updateComplete` promise on the element, resolved after the pending render and one microtask flush. No `toSVG()`. Alternative: `flushSync` inside `#render`, which does not cover live events.
- **D4. Expanded state and switch state as input.** Recommended default: both stay internal. The nest unit keeps the expanded set in `useState` (nest tree `GraphView.tsx:255`) and `GraphSwitch` keeps `shown`, so neither is a property of the element. Rows cover click sequences and path independence, not setting them from outside. Setting them from outside is a story of its own.
- **D5. Live input and the story's edges.** The embed tree's element has only `scene`, `presentation` and `selected` (`element.tsx:109-134`), and no live surface. The story's `depends_on` names only `story:graph-renderer-embed`. Recommended default: add `depends_on` edges to `story:graph-live-state` and `story:graph-nested-expand`, and write the live and expand rows against what they merge. Without the edges, drop those rows.
- **D6. Static SVG writer.** Recommended default: not required to match, no shared fixture beyond the id scheme.
- **D7. Raw versus rounded attributes.** Recommended default: leave as is. The output is deterministic, and the change would alter the docs-site HTML.


## Acceptance


1. Two elements of one stub scene (`zz_v`: 3 boxes, 2 edges, 1 mark) mounted one after the other in one document give byte-equal `svg.sa-scene` `outerHTML`.
2. The same stub in a second Playwright page load gives the same `outerHTML` as the first.
3. Constructing and discarding a detached element before the first mount does not change the bytes.
4. Removing and re-adding the element, and moving it to another parent, give the same bytes as before.
5. A `GraphSwitch` stub switched to the edges view and back gives the same bytes as a fresh mount of the first view.
6. Two elements of the same stub in separate shadow roots on one page each resolve every `aria-labelledby` and `url(#…)` inside their own root, and no id occurs twice within a root.
7. Selection of the same refs, given as an array in two orders, gives the same bytes. An unknown ref changes nothing.
8. After `await el.updateComplete`, a property set and a re-set to the same value give the same bytes.
9. The same ordered list of stub live events applied twice gives the same bytes. Events with different `at` applied in the other order give the same bytes. The result of events one by one equals a fresh element given the final state.
10. A nested stub (`zz_nest`) expanded and collapsed again gives the same bytes as never expanded. The same click sequence twice gives the same bytes.
11. The `outerHTML` holds no `r_` counter text, no `mg` prefix, no timestamp and no value that depends on mount order. A stub with `at` values drawn nowhere shows none of them.
12. The svg `outerHTML` is the same when the host gives the element a narrow width (the frame becomes a scroll region) and a wide one, while the frame's own attributes differ.
13. The docs-site `GraphView` and `GraphSwitch` render the same bytes twice with no normalising step, and `norm()` is gone from `select-out.test.tsx`.
14. The new tests make no network call and no model call. Each runs under 60 s, the vitest step under 120 s, and the ten slowest are printed. Any test over 5 s is reported with its time.


## Decisions in delivery (2026-11-30)

- D517: `GraphView` takes an optional `idPrefix`; one drawing per view id per document scope otherwise.
- D518: `updateComplete` settles after the frame measurement of the last render.
- D519: the test headers cite D510 to D519.
- The adversary's cases in `determinism-adversary.test.tsx` stay.
