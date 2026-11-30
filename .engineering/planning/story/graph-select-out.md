---
format: aep.planning-md/3
id: story:graph-select-out
kind: story
status: implemented
title: The embedded graph tells the host what was selected
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: design/metaspec.md
- confidence: cited
  path: web/ui/src/GraphSwitch.tsx
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/MatrixTable.tsx
- confidence: cited
  path: web/ui/src/index.ts
- confidence: cited
  path: web/ui/src/select.ts
- confidence: inferred
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/select-out-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/select-out.test.tsx
revision: 16
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:22:43Z", actor: "human:operator", revision: 12}
- {from: "proposed", to: "active", at: "2026-11-29T23:22:43Z", actor: "human:operator", revision: 13}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:35Z", actor: "human:operator", revision: 16, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The embedded graph tells the host what was selected

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 3 of 10.

## Need

Clicking a part or a link emits an event with its id to the host; the component opens nothing itself.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src/GraphView.tsx` (`@beyond10x/metaspec-ui`) — cited, the only
  component that draws a `metaspec-scene/1` as SVG and the only place a click is wired today
- **Files:**
  - `web/ui/src/GraphView.tsx:47-49` — cited, `GraphView` entry. It dispatches to `MatrixTable` when `data.matrix` is set.
  - `web/ui/src/GraphView.tsx:57-91` — cited, `Drawing` props and the `<svg role=...>` at `:87`. Select mode needs a non-`img` role.
  - `web/ui/src/GraphView.tsx:111-171` — cited, box loop. `<a href="#view-…">` at `:160` and `<a href={route(b.focus)}>` at `:165` are the only places a box opens anything.
  - `web/ui/src/GraphView.tsx:173-195` — cited, badge `<g data-id={h.id}>`. This is a link id.
  - `web/ui/src/GraphView.tsx:196-214` — cited, edge `<g data-id={e.id}>`. This is a link id.
  - `web/ui/src/GraphView.tsx:215-227` — cited, finding marks wrapped in `<a href="#finding-n">`.
  - `web/ui/src/MatrixTable.tsx:23` — cited, mark anchors in matrix cells.
  - `web/ui/src/MatrixTable.tsx:39` — cited, collapsed-head anchor in matrix.
  - `web/ui/src/GraphSwitch.tsx:11,30` — cited, must pass the new props through to `GraphView`.
  - `web/ui/src/types.ts` — cited, the shared `Selection` type goes here. `SceneBox`/`SceneEdge` are at `:140`/`:178`, and `links` and `members` at `:192`, `:173`.
  - `web/ui/src/index.ts:9-10` — cited, exports. `export type * from './types.js'` already covers a new type.
  - `web/ui/src/styles.css:188-211` — cited (box and edge rules), selected-state class and a wider hit area for the thin edge path. The exact rule is inferred.
  - `web/ui/test/select-out.test.tsx` — new file, inferred. `web/ui/vitest.config.ts:6` includes only `test/**/*.test.tsx`, so the name must end `.test.tsx`.
- **Symbols:** `GraphView`, `Drawing`, `GraphSwitch`, `MatrixTable`, `route` (`config.tsx:33`), `useScrollRegion` (`scroll.ts:8`) — cited. `viewKey` (`anchor.ts:7`) is read only by the anchors that select mode drops.
- **Also likely:**
  - `web/ui/src/element.ts` or similar: the `metaspec-graph` web component that mounts the React tree and dispatches `metaspec-select` — inferred. It belongs to whichever story picks the component form, probably `story:graph-renderer-embed`. If that story lands it first, this story adds only the dispatch.
  - `web/ui/package.json` — inferred, only if the web-component form needs an export entry.
  - `CHANGELOG.md` (Unreleased) — inferred, every earlier `GraphView` change has an entry.
  - `design/metaspec.md:757` — inferred, the component list.
- **Documents:** `CHANGELOG.md`, `design/metaspec.md` — inferred, small entries only.
- **Confidence:** high for the file set. The story names no file, but the click behaviour is fully visible in `GraphView.tsx` and `MatrixTable.tsx`. Medium for the web-component file, because the form is still open.
- **Would collide with:** any unit editing `web/ui/src/GraphView.tsx` or `GraphSwitch.tsx`.
  - `story:graph-viewport` is the live one. It adds zoom, pan and a selected-part dim in the same files, so it needs the same selection state.
  - `story:scene-nested-interactive` edits the svg role and anchors at `GraphView.tsx:87,160,165,217`.
  - `story:graph-paired-layers` consumes the `selected` prop.
  - The block-groups and region-overview stories also list `GraphView.tsx` in their scope.
- **Safety fact:** the docs site keeps its behaviour because select mode is opt-in with `navigate` as the default. The docs preset reaches `GraphView` only through generated MDX of the form `<GraphView data=… presentation=… />` (`crates/metaspec-docs/src/documents.rs:146,809,824`), which sets no new prop. The scene format needs no change either, since every id a click reports is already in the scene (`schema/metaspec-scene-1.schema.json:47,98,126`). Proof level 2 (pointed at file:line), unproven. The implementor must show that the committed pages still render byte-identically with the default.

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (P1 to P9), with two changes:
P2, the component form, is story:graph-renderer-embed's, so this story ships the React
`onSelect` and `selected` and that story adds the `metaspec-select` event of its form
(acceptance row 11 moves there); P9: story:graph-live-state and this story are built side by
side, each keeping its edits local to GraphView.


- **P1. Form of the mode switch.** Options: (a) an explicit prop `interaction: 'navigate' | 'select'` with navigate as the default; (b) select mode whenever `onSelect` is set. Default **(a)**: it is explicit, and a host can listen without losing docs links in a test.
- **P2. Component form** (open in `story:graph-renderer-embed`). Default: one web component over the React component. This story ships both the React `onSelect` and the `metaspec-select` event, so it does not wait on the pick.
- **P3. What is selectable.**
  - Part boxes emit `part`, and edges and badges emit `link`.
  - Ghosts and `side:` containers are inert.
  - A collapsed region emits `part` with its region id.
  - A `group:` box emits `part` with `members`.
  - The default is as listed here.
- **P4. Rolled-up links.** Emit the synthetic edge id with `links` listing the real ids. Default: yes, because a host with live link state needs the real ids.
- **P5. Duplicate ids.** A part drawn twice (sides, lanes) selects every element with that id and emits one event per click. Default: yes.
- **P6. Matrix layout.** Heads and listed parts emit `part`, and listed links emit `link`. Cells are inert, and select mode renders no anchors. Default: yes, since a no-anchor matrix is needed for the "opens nothing" guarantee.
- **P7. Fix `nested-interactive` here?** Default: no. Select mode gets the no-nesting structure, and `story:scene-nested-interactive` keeps the docs-site fix and the lane baseline.
- **P8. Edge hit area.** Add a wide transparent stroke, or make the pill the target. Default: the pill plus a wide transparent stroke on the path, in `styles.css`.
- **P9. Ordering with `story:graph-viewport`.** Both add selection state in the same files. Default: this story first, with `selected` as the shared prop. Add a `depends_on` edge from `graph-viewport`.

## Acceptance


Stubbed scenes only. Each row is a vitest case in `web/ui/test/select-out.test.tsx`, unless stated otherwise.

1. A click on a part box calls `onSelect` once with `{kind: 'part', id}` for that box.
2. A click on an edge, and on a hub badge, calls `onSelect` once with `{kind: 'link', id}`.
3. A rolled-up edge (with `count` and `links`) emits its id and its `links` array.
4. In select mode the drawing holds no `<a>` and no `href`. `window.location.hash` is unchanged after every click and `window.open` is never called. This covers a box with `focus`, a collapsed box, and a finding mark.
5. The default mode is unchanged. The existing `a[href="#view-v/p1"]` assertion in `pages.test.tsx` passes, and the committed pages render as before.
6. Keyboard: each part, edge and badge is one `role="button"` `tabIndex=0` element, and none has a focusable descendant. Enter and Space emit the same event as a click.
7. A ghost box and a `side:` container emit nothing. A `group:` box emits `members`.
8. A part drawn twice (the sides scene) emits one event per click, and `selected` marks both drawn elements.
9. `selected` marks the named parts and links (`aria-pressed`, selected class). Changing `selected` emits no event.
10. A matrix scene in select mode draws no `<a>`. Clicking a head emits `part`, and clicking a listed link emits `link`.
11. The web component: setting `data` and `interaction` draws the scene. A click dispatches `metaspec-select` on the element with `detail {kind, id}`, `bubbles` true and `composed` true. The host can set `selected`. The component adds no `<a>`.
12. `GraphSwitch` in select mode passes `onSelect` and `selected` to the view it shows, and switching views emits nothing.
13. Any new test over 5 s is named with its time. The whole step stays within the 120 s step budget and the 60 s per-test bound.


## Decisions in delivery (2026-11-30)

- D457: in select mode the edge hit paths lie in one layer beneath the boxes, so a click on a box
  or on another edge's pill reaches that box or pill.
- D458: one press emits one selection: a repeated keydown of Enter or Space is ignored.
- D459: `selected` also marks a rolled-up edge or badge holding a selected link and a group box
  holding a selected part; finding marks take no pointer events in select mode.
- A roving tabindex for large views is left to story:graph-viewport.
