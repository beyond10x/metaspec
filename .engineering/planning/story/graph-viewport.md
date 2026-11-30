---
format: aep.planning-md/3
id: story:graph-viewport
kind: story
status: implemented
title: 'A wide graph on the docs site: fit to width, zoom, pan, and follow one part'
summary: GraphView fits, zooms, pans and dims all but a selected part on the docs site; found by a consumer.
relations:
- depends_on: story:focus-pages
- depends_on: story:graph-renderer-embed
- depends_on: story:graph-select-out
- depends_on: story:graph-nested-expand
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: web/site/e2e/viewport-adversary.spec.ts
- confidence: inferred
  path: web/site/e2e/viewport.spec.ts
- confidence: cited
  path: web/ui/README.md
- confidence: cited
  path: web/ui/src/GraphSwitch.tsx
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: inferred
  path: web/ui/src/ViewportTools.tsx
- confidence: cited
  path: web/ui/src/element.tsx
- confidence: inferred
  path: web/ui/src/follow.ts
- confidence: cited
  path: web/ui/src/index.ts
- confidence: cited
  path: web/ui/src/select.ts
- confidence: inferred
  path: web/ui/src/stops.ts
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/src/types.ts
- confidence: inferred
  path: web/ui/src/viewport.ts
- confidence: cited
  path: web/ui/test/element.test.tsx
- confidence: inferred
  path: web/ui/test/follow.test.tsx
- confidence: cited
  path: web/ui/test/pages.test.tsx
- confidence: inferred
  path: web/ui/test/roving.test.tsx
- confidence: cited
  path: web/ui/test/select-out.test.tsx
- confidence: cited
  path: web/ui/test/viewport-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/viewport.test.tsx
revision: 28
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:37:15Z", actor: "human:operator", revision: 24}
- {from: "proposed", to: "active", at: "2026-11-30T00:37:15Z", actor: "human:operator", revision: 25}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:40Z", actor: "human:operator", revision: 28, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A wide graph on the docs site: fit to width, zoom, pan, and follow one part

## Context

Found 2026-11-28 by a consumer: a graph wider than its frame only scrolls sideways. The pack
renderers' own pages open at 24 to 31 % zoom and were called unreadable by the consumer's owner.
`GraphView` and `GraphSwitch` of `@beyond10x/metaspec-ui` have no zoom, pan or selection; the
static page has no script by design. story:focus-pages draws a page per part with its
neighbourhood (static), which is the no-script form of following one part.

## Consumer gap

Gap 8 of 10 of the embed consumer: 40+ parts readable, with pan and zoom, labels at least
12 px on screen. A roving tabindex for large views comes here from story:graph-select-out.

## Not in this story

- The studio (dependency-blocker:metaspec-studio).

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src` (the drawing, its CSS, its types, three new pure modules) — cited
- **Files:**
  - `web/ui/src/GraphView.tsx:49-51,59-64,83-91,113-122,124-190,192-216,217-237,238-259` — cited. `GraphView` passes props through. `Drawing` holds the frame ref and `useScrollRegion`. The `svg` carries `viewBox`/`width`/`height` (:87-89). Boxes, badges and edges are built as `selectable(...)` groups with fixed class lists. Finding marks take `pointerEvents`. The toolbar goes before the frame (:84).
  - `web/ui/src/GraphSwitch.tsx:11,30` — cited. The prop type gains the viewport props. `...select` already forwards them. `key={views[shown].view.id}` remounts the view on a switch, so zoom resets.
  - `web/ui/src/select.ts:70-82` — cited. `selectable()` hard-codes `tabIndex: 0` (:73). It takes the tab index as a parameter for the roving stop.
  - `web/ui/src/styles.css:183-185,213-219,275` — cited. These are `.sa-graph`, `.sa-graph__frame { overflow-x: auto }`, `svg.sa-scene`, the focus and selected rules and the frame focus ring. The toolbar and dim rules go beside them.
  - `web/ui/src/types.ts:305,314,325` — cited. `Interaction`, `Selection` and `SelectProps` sit here. A new `ViewportProps` goes next to them.
  - `web/ui/src/scroll.ts:8-25` — cited, read only. The sideways-scroll region stops applying once the frame is `overflow: clip`.
  - `web/ui/src/index.ts` — cited. The one export list.
  - `web/ui/src/element.tsx` (`graph-renderer-embed` unit, uncommitted) — cited. The element passes `follow` and `minLabelPx` through; its `View`/`Switch` casts sit at :71-72.
  - `web/ui/test/select-out.test.tsx:198-209` — cited. Row 6 expects `tabindex="0"` on all 9 buttons. It stays valid only with the roving threshold in D4.
  - `web/ui/test/pages.test.tsx:181` — cited. It expects the svg `width` attribute to equal `scene.width`. It stays valid if the viewport applies only after a measured frame (jsdom measures 0).
  - `design/metaspec.md:3232-3233` and a new "Decided" section after D459 — cited
  - `CHANGELOG.md` (Unreleased) — inferred
- **New:** `web/ui/src/viewport.ts` (pure math: fit, floor, open, zoom-at, clamp, pan; the hook; the wheel/pointer/keyboard handlers) — inferred
- **New:** `web/ui/src/ViewportTools.tsx` (zoom in, zoom out, fit, follow) — inferred
- **New:** `web/ui/src/stops.ts` (the stops of a scene with their centres, and the arrow-key step) — inferred
- **New:** `web/ui/src/follow.ts` (the neighbourhood: kept box, edge and badge indexes) — inferred
- **New:** `web/ui/test/viewport.test.tsx`, `roving.test.tsx`, `follow.test.tsx` — inferred
- **New:** `web/site/e2e/viewport.spec.ts` (the `task ux` lane; docs site and element) — inferred
- **Symbols:** `Drawing`, `GraphView`, `GraphSwitch`, `selectable`, `selectMode`, `useScrollRegion`, `SelectProps`, `Interaction`, `Scene.width/height`, `SceneBox.x/y/w/h`, `SceneEdge.label_at/from/to/links`, `SceneBadge.at/from/to/links` — cited
- **Documents:** `design/metaspec.md`, `CHANGELOG.md` — inferred
- **Not touched:** `crates/**`, `fixtures/expected/site/**`, `web/docusaurus/src/index.ts`, `web/ui/src/MatrixTable.tsx`, `scripts/ux.sh`, `web/site/playwright.config.ts` — cited. The committed MDX is `<GraphView data=… presentation=… />` only, and `pages.test.tsx:44` pins that form.
- **Confidence:** medium — every surface is read, but the behaviour has open decisions (D1 to D8). Nothing was built or run, and the 823 px frame is taken from the brief.
- **Would collide with:** any unit touching `web/ui/src/GraphView.tsx` (the `Drawing` signature, the class lists of boxes, badges and edges, the wrapper `<g>`), `web/ui/src/styles.css`, `web/ui/src/types.ts`, `web/ui/src/select.ts`, `web/ui/src/index.ts`, `web/ui/src/element.tsx`, `design/metaspec.md` or `CHANGELOG.md`. In particular `graph-live-state` (adds `LiveMarks` inside the svg), `graph-nested-expand` (adds `NestLayer` with more `role="button"` stops, and edits `GraphView.tsx` and `styles.css`), `graph-inactive-parts` (same class lists, a second dim) and `graph-renderer-embed` (`element.tsx`, `index.ts`).
- **Safety fact:** the docs site cannot change a byte of `fixtures/expected/site`, because the committed pages pass only `data` and `presentation` (`pages.test.tsx:44`). `check:docs` compares those pages, produced by Rust from the scene JSON. The viewport is a default of the component, so the generator, the scene and the static page (`crates/metaspec-layout/src/svg.rs:117`) stay as they are — step 2 (file:line), unproven

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (D1 to D10, each default):
the drawing opens fitted to its frame but never below the scale at which 11 px text draws at
12 px, zoom and pan change one transform with no re-layout, and `fixtures/expected/site`
keeps its bytes. Design decisions of this story are numbered D520 to D529.

Proposed by `story-scoper`; each has a recommended default.

- **D1, which text counts for 12 px, and where the floor lives.**
  - Default: all scene text of 11 px or more (boxes, lines, edge labels, band titles). The floor is 12/11 = 1.091, on both the docs site and the element, prop `minLabelPx` (default 12; 0 turns it off). Open at fit, but never below the floor. Zoom-out is clamped at the floor.
  - Alternatives: the host picks the opening zoom and the element does not enforce; or the docs site is exempt.
- **D2, finding marks (10 px).**
  - Default: exempt, since a mark is a number on a pill. Counting it would put the floor at 1.2.
- **D3, how a wheel zooms.**
  - Default: ctrl or meta plus wheel (and trackpad pinch) zooms, and a plain wheel scrolls the page. Shift plus wheel pans sideways.
  - Alternative: a prop `wheel="always"` for the element (a full-screen console canvas).
- **D4, roving tabindex threshold.**
  - Default: on when the drawing has more than 12 stops, in navigate and select mode; at or under 12 every stop stays `tabIndex 0`. Row 6 of `select-out.test.tsx` (9 buttons) then needs no change.
  - Alternative: always on (changes that test and every docs page's tab order).
- **D5, follow on the docs site.**
  - Default: a Follow toggle in the toolbar; follow mode is select-mode behaviour with local state and a "open its page" link in a caption. In the element, `follow` is an opt-in attribute and `selected` stays the host's.
  - Alternative: a modifier-click (Shift) on a part.
- **D6, follow dim.**
  - Default: its own `--sa-follow-dim` (0.35) and `--dim` classes, with no title line. It is not tied to `graph-inactive-parts`.
- **D7, size of the frame.**
  - Default: height = scene height × open scale, at most 70 vh, host-overridable by `--sa-graph-height`. When capped, the reader pans vertically too.
- **D8, zoom range and a GraphSwitch toggle.**
  - Default: maximum scale 4, button and key step 1.25, and a switch of hubs/edges re-fits (state is not kept, because the two views differ).
- **D9, touch.**
  - Default: `touch-action: none` on the frame, so one finger pans the drawing, and the toolbar is always reachable. The reader scrolls the page by touching outside the drawing.
- **D10, order.**
  - Default: build after `graph-renderer-embed` and `graph-nested-expand` merge, and take decision numbers at merge, because `design/metaspec.md` and `GraphView.tsx` are shared with four units.

## Acceptance

Every row uses a hand-written scene in invented `zz_` words, or a committed fixture scene read from `fixtures/expected/site`. No network is needed. Vitest files are `web/ui/test/viewport.test.tsx`, `roving.test.tsx` and `follow.test.tsx`; the lane file is `web/site/e2e/viewport.spec.ts`. A test over 5 s is named with its time.

Viewport (vitest):
- [ ] `viewport:fit`: with a stubbed frame of 823 px and a scene 1487 px wide, the world transform scale is the floor 1.091 (not 0.553), and the translation is 0. With a scene 600 px wide it opens at 1.091. With 700 px wide frame and scene 650 px, it opens at max(1.091, 1) and the view is not panned.
- [ ] `viewport:no-measure`: in jsdom with no measured frame, the svg keeps `width=scene.width`, has no toolbar and no world transform; `pages.test.tsx` passes unchanged.
- [ ] `viewport:zoom-keys`: with focus in the frame, `+` multiplies the scale by 1.25 up to 4. `-` stops at the floor. `0` returns to the open scale.
- [ ] `viewport:zoom-about`: `zoomAt` keeps the scene point under the cursor fixed (checked at three points), and clamps pan so at least 64 px of the scene stays in view.
- [ ] `viewport:tools`: the toolbar has three native buttons with names (zoom in, zoom out, fit); each does what its key does; zoom out is `disabled` at the floor and zoom in at 4.
- [ ] `viewport:no-render`: a wheel or key zoom changes only attributes of the svg and the world `<g>` (MutationObserver), and `Drawing` renders once.
- [ ] `viewport:min-label`: the computed scale times 11 px is at least 12 at every scale the clamp allows, and `minLabelPx={0}` lets the scale go below.
- [ ] `viewport:static`: `renderToString` of a scene is the same as before the story, apart from nothing; no `<script>`.

Roving (vitest):
- [ ] `roving:one-stop`: with 40 boxes, edges and badges, exactly one element has `tabindex="0"` and the rest `-1`; with 9 or fewer stops all stay `0`.
- [ ] `roving:arrows`: on a 3 × 3 grid, ArrowRight/Left/Up/Down move focus to the nearest stop in that direction, do not wrap, and Home/End go to the first/last in reading order. An edge's pill and a badge are reachable by the same keys.
- [ ] `roving:state`: focusing a stop makes it the tab stop; `aria-pressed` is unchanged by arrows; Enter and Space emit as before; a ghost and a `side:` box are not stops.
- [ ] `roving:navigate`: in navigate mode a box with `focus` is a stop, and Enter follows its link.

Follow (vitest):
- [ ] `follow:set`: with boxes A, X, B, C, edges A->X, X->B, B->C and a badge X->hub, following X keeps A, X, B, the hub, A->X, X->B and the badge, and dims C and B->C.
- [ ] `follow:parent`: a kept child keeps its container box.
- [ ] `follow:group`: a group box whose `members` holds the selected id is kept; a rolled-up edge follows its end boxes only.
- [ ] `follow:off`: with `follow` unset, no `--dim` class and no change to classes of the select-mode tests.
- [ ] `follow:docs`: the Follow toggle sets `aria-pressed`, removes the box `<a>`s, and shows a caption link to the part's focus route; toggled off, the page is as before.

UX lane (Playwright, `task ux`):
- [ ] `ux:wide-fits`: on the widest committed docs scene at 1440 × 900, the frame has no scrollbar, the page does not scroll sideways, and every label measures at least 11.99 px on screen.
- [ ] `ux:wheel-drag`: ctrl+wheel up grows the scale about the cursor; ctrl+wheel down never goes below the floor; a drag of 100 px moves the world by 100 px; a click after a drag emits nothing.
- [ ] `ux:keys-focus`: Tab reaches the drawing once; ArrowRight moves along parts; a part off screen is panned into view and `frame.scrollLeft` stays 0.
- [ ] `ux:embed-45`: a stub scene of 45 parts in `<metaspec-graph>` (host width 900 px) opens with every label at least 12 px, can be zoomed and panned, and `follow` plus `selected` dims the rest.
- [ ] `ux:pinch`: two pointers moving apart scale the world by the distance ratio.
- [ ] `ux:axe`: no serious or critical violation on the pages with the toolbar, light and dark.

Whole:
- [ ] `fixtures/expected/site` is byte-identical (`task check:docs` green) and `crates/` has no diff.
- [ ] `task check:web` passes within the step budget, and `task ux` within 120 s.
- [ ] Neither vitest nor the lane starts a server per test.

## Decisions in delivery (2026-11-30)

- D548: a keyboard or assistive click is never swallowed after a drag.
- D549: a stop focused by a pointer press, touch included, is not panned.
- D550: zoom buttons at the end of the scale use `aria-disabled`, focus stays.
- D551: a `follow` selection no drawn box stands for dims nothing.
- D552: a blank `min-label-px` is an error.
- D553: the pan bounds never cross in a low frame.
- D554: D528's text matches the code.
- The adversary's cases in both `viewport-adversary` files stay.
