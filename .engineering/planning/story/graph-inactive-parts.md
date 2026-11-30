---
format: aep.planning-md/3
id: story:graph-inactive-parts
kind: story
status: implemented
title: An inactive part is drawn dimmed with its links
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:graph-select-out
- depends_on: story:graph-live-state
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: design/metaspec.md
- confidence: cited
  path: web/ui/src/GraphSwitch.tsx
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: inferred
  path: web/ui/src/inactive.ts
- confidence: cited
  path: web/ui/src/index.ts
- confidence: cited
  path: web/ui/src/styles.css
- confidence: inferred
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/inactive-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/inactive.test.tsx
revision: 16
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:00:40Z", actor: "human:operator", revision: 12}
- {from: "proposed", to: "active", at: "2026-11-30T00:00:40Z", actor: "human:operator", revision: 13}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:38Z", actor: "human:operator", revision: 16, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# An inactive part is drawn dimmed with its links

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 5 of 10.

## Need

A part marked inactive is drawn dimmed, and its links with it.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src` (the drawing component, its CSS and its types) — cited
- **Files:**
  - `web/ui/src/GraphView.tsx:57,110-171,173-195,196-214` — cited, `Drawing` props and the class lists of box, badge and edge groups
  - `web/ui/src/GraphSwitch.tsx:11,30` — cited, passes props to `GraphView`; must pass `inactive` too
  - `web/ui/src/styles.css:188-213` — cited, the rules for `.sa-scene__box`, `__edge`, `__badge`; the dim rule sits beside them
  - `web/ui/src/types.ts:140-212` — cited, `SceneBox`, `SceneEdge`, `SceneBadge`, read and not changed; the new prop type sits at `:301` next to the select props of the select unit — inferred
  - `web/ui/src/index.ts` — cited, the one export list
  - `design/metaspec.md` (new "Decided" section) — inferred
  - `CHANGELOG.md` (Unreleased) — inferred
- **New:** `web/ui/src/inactive.ts` (a pure function: scene and ids to the dimmed box, edge and badge indexes) — inferred
- **New:** `web/ui/test/inactive.test.tsx` — inferred
- **Symbols:** `GraphView`, `GraphSwitch`, `Drawing`, `SceneBox.members`, `SceneBox.collapsed.members`, `SceneEdge.from/to/links`, `SceneBadge.from/to/links` — cited
- **Documents:** `design/metaspec.md`, `CHANGELOG.md` — inferred
- **Rust crates:** none; the scene, the layout and the static page stay as they are — cited (`crates/metaspec-layout/src/scene.rs:186,248` carry from/to and members already)
- **Not touched:** `web/ui/src/MatrixTable.tsx` (default: a matrix draws no dimming), `web/ui/src/live.ts` and `LiveMarks.tsx` — inferred
- **Confidence:** medium — the drawing code, the scene types, the roll-up and both parallel diffs are read; the mark's source and the dim rule for groups are decisions; no build or test was run
- **Would collide with:** any unit touching `web/ui/src/GraphView.tsx` (the `Drawing` signature and the class lists), `web/ui/src/styles.css`, `web/ui/src/types.ts`, `web/ui/src/index.ts`, `web/ui/src/GraphSwitch.tsx`, `design/metaspec.md` or `CHANGELOG.md`. Both parallel units edit the same lines of `GraphView.tsx`, `styles.css`, `index.ts`, `design/metaspec.md` and `CHANGELOG.md`. The select unit also edits `types.ts` and `GraphSwitch.tsx`.
- **Safety fact:** a toggle writes only classes and `data-` attributes on the groups of one part and its links, because React keys (`GraphView.tsx:123,185,204`) and ids are stable and the dimmed set is derived, not stored in the scene — step 2 (file:line), unproven; `useScrollRegion` writes on resize only (`scroll.ts:12-22`)

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (P1 to P12). Built after
story:graph-select-out and story:graph-live-state merge.


Each has a recommended default; none is blocking.

- P1. **Source of the mark.**
   - Default: the prop `inactive: readonly string[]` of part ids, with no live store dependency.
   - Alternatives: a live-store event kind, or a field in the document.
   - Reason: see Findings.
- P2. **Group and region boxes.**
   - Default: a group box is dimmed only when all its members are inactive. A region box is dimmed only by its own id.
   - Alternatives: any member inactive, or an extra `members` check on regions.
   - Reason: the scene lists no region members, and "only that part" argues against a wider rule.
- P3. **Rolled-up edges.**
   - Default: they follow their end boxes. A region with one inactive part inside does not dim its edges.
   - Reason: the scene does not carry the ends of `links`.
- P4. **Children of an inactive container.**
   - Default: they do not dim.
- P5. **Live strip and finding marks on an inactive part.**
   - Default: they stay at full strength.
- P6. **Select mode.**
   - Default: an inactive part stays selectable.
   - It gets no `aria-disabled`.
- P7. **Non-visual signal.**
   - Default: `data-inactive="true"` and a final title line `inactive` on the box, edge and badge.
   - Alternative: the class and `data-` attribute only.
- P8. **Matrix views.**
   - Default: `inactive` is ignored and a matrix draws no dimming (as the live unit does).
   - Alternative: dim the matrix heads.
- P9. **Unknown ids.**
   - Default: an id with no box (or a part inside a collapsed region) is ignored, with no counter.
   - Alternative: report a count, as the live store does.
- P10. **Dependencies and order.**
    - Default: this story depends on `story:graph-select-out`, because both change the `Drawing` props and CSS. It lands after the live-state unit, or the two are merged in one pass.
    - Reason: both parallel units edit the same `GraphView.tsx` lines.
- P11. **Re-render scope.**
    - Default: the whole `Drawing` re-renders on a toggle.
    - Alternative: memoised per-box and per-edge nodes, as `LiveBox` does.
- P12. **Dim opacity value.**
    - Default: `--sa-inactive-opacity` with a fallback of 0.4.

## Acceptance


All rows use stubbed scenes (hand-built boxes, edges and badges) and need no network. Test file: `web/ui/test/inactive.test.tsx`.

- [ ] `inactive:only-x`: with boxes A, X and B and edges A->X, X->B and A->B, setting `inactive=['X']` adds `sa-scene__box--inactive` to X's group and `sa-scene__edge--inactive` to A->X and X->B only. A, B and A->B keep their classes.
- [ ] `inactive:mutations`: a MutationObserver over the svg sees, for the toggle of X, only records whose target is inside X's box group or inside an edge or badge group with X as an end. Run for the toggle on and the toggle off.
- [ ] `inactive:no-layout`: the scene object is deep-frozen and unchanged. Every `x`, `y`, `width` and `height` attribute is identical before and after. The static page and the committed fixtures are byte-identical (a scene with no `inactive` renders exactly as before).
- [ ] `inactive:css`: `styles.css` has a rule that sets `opacity` below 1 on the three `--inactive` classes, and none that changes size or position.
- [ ] `inactive:badge`: a hub badge whose `from` or `to` is the inactive part gets `sa-scene__badge--inactive`. Other badges do not.
- [ ] `inactive:both-ends`: an edge between two inactive parts is dimmed once. An edge between an inactive and an active part is dimmed.
- [ ] `inactive:rolled-up`: a rolled-up edge (`count` and `links` set) between a region box and a part follows its `from` and `to` boxes only. With an inactive part inside the region, the edge is not dimmed (the ids in `links` are not read).
- [ ] `inactive:group`: a group box (`members` set) is dimmed when all members are inactive and not when one is active.
- [ ] `inactive:duplicates`: a part drawn in two boxes with the same id dims both and no other box.
- [ ] `inactive:ghost-unknown`: a ghost box, an unknown id and an id inside a collapsed region change nothing and throw nothing.
- [ ] `inactive:state`: `data-inactive="true"` and the title line `inactive` are on each dimmed group and absent after the part is set active.
- [ ] `inactive:select`: with `interaction="select"` and `selected=[X]`, the dimmed X group keeps `role="button"` and `aria-pressed`. A click and the Enter key on it each call `onSelect` with `{kind:'part', id:'X'}`.
- [ ] `inactive:live`: with a live store and a status event for X, X's live group keeps its tone class and its text, and is not inside a dimmed group. Dimming X changes no mutation under X's live group.
- [ ] `inactive:switch`: `GraphSwitch` passes `inactive` to both views (the hub-badge view and the edge view).
- [ ] `inactive:matrix`: a matrix scene given `inactive` renders as without it (default 8).
- [ ] `inactive:frozen-input`: the `inactive` array is not mutated. A new array with the same ids causes no DOM mutation.
- [ ] `task check:web` passes within the test step budget, and no new test runs over 5 s.


## Decisions in delivery (2026-11-30)

- D540: a dimmed part stays readable and operable: its label keeps 4.5:1 against its fill and its
  focus ring 3:1 against the page in both themes.
- D541: every group drawn for a dimmed edge is dimmed, the pill of a marked direct edge included.
- D542: the test of the dimming rule fails on a fallback that hides the part.
- The adversary's cases in `inactive-adversary.test.tsx` stay.
