---
format: aep.planning-md/3
id: story:graph-paired-layers
kind: story
status: implemented
title: Two layers of one system side by side, paired by id
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: design/metaspec.md
- confidence: cited
  path: scripts/check-ui-package.sh
- confidence: cited
  path: web/ui/README.md
- confidence: cited
  path: web/ui/src/element.tsx
- confidence: cited
  path: web/ui/src/index.ts
- confidence: inferred
  path: web/ui/src/pair.ts
- confidence: cited
  path: web/ui/test/pair-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/pair.test.tsx
revision: 13
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:04:14Z", actor: "human:operator", revision: 8}
- {from: "proposed", to: "active", at: "2026-11-30T00:04:14Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:39Z", actor: "human:operator", revision: 13, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Two layers of one system side by side, paired by id

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 6 of 10.

## Need

A design document and its deployment translation are drawn side by side, their parts paired by id.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui` (`@beyond10x/metaspec-ui`), one new pure module and its export — inferred
- **Files:**
  - `web/ui/src/pair.ts` — new, inferred. `pairSelection(pairs, side, selection)` returns the `SelectionRef[]` to hand to the other view's `selected`. No React, no DOM, no scene.
  - `web/ui/src/index.ts` — cited, the one export list. One `export {pairSelection, type Pairs, type Side}` line. `export type * from './types.js'` already covers the `Selection` types.
  - `web/ui/test/pair.test.tsx` — new, inferred. The name must end `.test.tsx`: `web/ui/vitest.config.ts:6` includes only `test/**/*.test.tsx`.
  - `design/metaspec.md:757` — cited, the component list. Add `pairSelection` there and a short "Decided: paired views" paragraph (inferred).
  - `CHANGELOG.md:3` — cited, `## Unreleased`. One entry.
- **Symbols:** `Selection`, `SelectionRef`, `SelectProps.selected` (`web/ui/src/types.ts:308-328` in the graph-select-out unit, uncommitted) — cited. `selectMode` (`web/ui/src/select.ts:11-19`, same unit) — cited. `MetaspecGraph.selected` (`web/ui/src/element.tsx:81,116`, graph-renderer-embed unit) — cited.
- **Also likely:** a host recipe of about 10 lines in the README consumer section that graph-renderer-embed adds — inferred, so the recipe may live only in `design/metaspec.md` and the doc comment of `pair.ts`.
- **Prerequisite owned by another story, not edited here:** `MetaspecGraph.selected` is typed `Selection | null | undefined` (`element.tsx:53,81,116`) and is passed straight through as `selected` (`element.tsx:57`). The React props take `readonly SelectionRef[]` (`types.ts:328`), and `selectMode` calls `.map` on it (`select.ts:14`). A single object would throw there. Its own test sets one object (`web/ui/test/element.test.tsx:226`). Several design parts packed in one deployment unit need an array. graph-renderer-embed must accept `SelectionRef | readonly SelectionRef[] | null` and pass an array through — cited.
- **Not touched:** `web/ui/src/GraphView.tsx`, `GraphSwitch.tsx`, `MatrixTable.tsx`, `styles.css`, `crates/*`, `schema/*`, `fixtures/expected`, `packs/*.yaml`. Selection marking already exists (select-out, `GraphView.tsx:126,188,213` in that unit). Scenes come from `docs build` (see the facts below) — cited
- **Documents:** `design/metaspec.md`, `CHANGELOG.md` — inferred small entries
- **Confidence:** medium. The file set is high-confidence because nothing outside `web/ui` is needed. The API shape is inferred from one line of need, plus the `placement-overlay` draft for the map's meaning. The element's `selected` type is unresolved in an uncommitted unit.
- **Would collide with:** `web/ui/src/index.ts` (graph-renderer-embed and graph-live-state both edit it, one line each, so a trivial conflict); the component list and Unreleased in `design/metaspec.md` and `CHANGELOG.md` (select-out, live-state and every `web/ui` story edit these); `web/ui/src/element.tsx` only through the `selected` prerequisite. Not `GraphView.tsx` or `styles.css`.
- **Safety fact:** `pair.ts` is a new module that nothing imports but `index.ts`, and the docs site reaches `web/ui` only through the existing components, so committed pages stay byte-identical — step 2 (`web/ui/src/index.ts` is the only edited existing source file), unproven. A second fact: an id in `selected` that has no box is ignored, because `select.ts:14-17` only looks ids up in a set. Last, `selected` changes emit no event (graph-select-out acceptance row 9), so setting both views from one handler cannot loop — step 1, unproven, and the unit is uncommitted.

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (P1 to P10); P9 is sent to
story:graph-renderer-embed, whose element takes one ref or a list for `selected`.


- **P1. Where the pairing lives.**
  - **Recommended default:** a pure `pairSelection` in `web/ui`, exported from `index.ts`.
  - Alternatives: a `<metaspec-graph-pair>` component, or a two-document scene.
  - Why: layout is the host's grid, and `package.json` has `sideEffects: ["*.css"]` (`web/ui/package.json:21-23`), and the helper is also exported from `./element`, the entry a plain page loads, because the main entry reaches React (D486, found in delivery).
- **P2. Who builds the pair map.**
  - **Recommended default:** the host builds it from its own translation data. This story does not read the coverage file.
  - Alternative: placement-overlay's manifest-mapped reader, later.
  - Why: the format is the translating pack's, and metaspec stays neutral.
- **P3. Cardinality.**
  - **Recommended default:** many-to-many entries. A unit selects all its design parts, and a design part selects its one unit.
  - Why: this is how placement-overlay describes a translation.
- **P4. An id the map does not name.**
  - **Recommended default:** it pairs with the same id (identity). A map entry for an id replaces identity for it.
  - Option: `{identity: false}` for strict mode.
  - Why: the story says "paired by id", and an entry-less id is the common case.
- **P5. Links.**
  - **Recommended default:** a link pairs by identical link id only, never through the part map. A rolled-up selection pairs each of its `links`.
  - Why: a link id is `from->to:name` built from part ids. Deriving one from a part pair is a guess.
- **P6. `members` of a `group:` box.**
  - **Recommended default:** pair the box's own id and each member.
- **P7. A pair whose box is not drawn** (inside a collapsed region, or absent in that view).
  - **Recommended default:** nothing is marked, silently, and there is no roll-up to the region.
  - Why: a region box does not list its parts (`SceneBox.collapsed.members` exists only for a group, `types.ts:150-160`).
- **P8. Deselect.**
  - **Recommended default:** the host toggles. Metaspec emits no deselect event (select-out Need and acceptance).
- **P9. The element's `selected` type.**
  - **Recommended default:** graph-renderer-embed changes it to `SelectionRef | readonly SelectionRef[] | null`, normalized to an array, before this story starts. It is the sibling unit's file and in progress.
  - Why: this story can then ship in only the new files.
- **P10. Neutral vocabulary.**
  - **Recommended default:** sides `a`/`b` and `Pairs`, no layer or pack words. This follows `AGENTS.md` "No pack vocabulary in the code".

## Acceptance


Stub scenes only, invented `zz_` words, no network and no docs build. Each row is a vitest case in `web/ui/test/pair.test.tsx`. Each case is timed, and any over 5 s is named.

1. **Same id.** With `pairs = []`, `pairSelection(pairs, 'a', {kind:'part', id:'zz_p'})` returns `[{kind:'part', id:'zz_p'}]`.
2. **Different id.** With `pairs = [['zz_d1','zz_u1']]`, side `'a'` and `zz_d1` returns `[zz_u1]`, and side `'b'` and `zz_u1` returns `[zz_d1]`. The identity `zz_d1` is not returned alongside.
3. **Many to one.** With `[['zz_d1','zz_u1'],['zz_d2','zz_u1']]`, selecting `zz_u1` on side `'b'` returns `zz_d1` and `zz_d2`. Selecting `zz_d2` on side `'a'` returns `zz_u1` only.
4. **Group and rolled-up links.**
   - A selection with `members: ['zz_d1','zz_d2']` returns the pairs of both plus its own id.
   - A link selection with `links: ['zz_a->zz_b:zz_op']` returns those link ids unchanged, and no link is derived from the part map.
5. **No duplicates, stable order.** The result has no duplicate refs and keeps the order of the pairs.
6. **Pure.** The function does not mutate its inputs (frozen arrays pass) and imports no `react` or `document`. A grep test over the file shows both.
7. **Two views in a host.** Two `GraphView`s in `select` mode, each over a 3-box stub scene, share a host state:
   - Clicking `zz_d1` in the left view sets the right view's `zz_u1` to `aria-pressed="true"` and `sa-scene__box--selected`.
   - The left `zz_d1` is selected, and no other box in either view is.
   - Clicking `zz_u1` on the right selects `zz_d1` and `zz_d2` on the left.
8. **No loop.** Setting `selected` on the other view calls neither `onSelect` handler (spy call counts are 1 and 0).
9. **Unknown id.** A paired id with no box in the other scene marks nothing, raises no error and leaves every other box unselected.
10. **Two elements** (needs D9):
    - Two `<metaspec-graph>` elements with stub scenes. A click in one dispatches `metaspec-select`.
    - The host listener sets `selected` on both. The other element's shadow root shows the paired box selected.
    - Removing the listener leaves the views independent.
11. **Quiet.** Without any pairing call, `web/ui` renders the committed pages as before. `pages.test.tsx` and `fixtures/expected/site` are unchanged, and `task check:docs` is green.
12. **Public and vocabulary gates.** `task check:web` stays under 120 s with the ten slowest tests printed (`Taskfile.yml:126-133`). `scripts/check-public.sh` and `scripts/check-vocabulary.sh` pass, meaning no pack word, customer name or home path in the new files.
13. **Docs.** `design/metaspec.md` lists `pairSelection` and has the host recipe (about 10 lines, the two listeners). It states that metaspec does not read a pack's translation file. `CHANGELOG.md` Unreleased has one entry.


## Decisions in delivery (2026-11-30)

- D486: `pairSelection` is also exported from `./element`; the recipe and README import it from there.
- D487: a side other than `a` or `b` throws a TypeError naming the side.
- D488: a null selection pairs to `[]`.
- D489: the package README names `pairSelection` with the two-element recipe.
- Row 6 test: `pair.ts` may hold one type import from `types.ts`; no runtime import.
- The adversary's cases in `pair-adversary.test.tsx` stay.
