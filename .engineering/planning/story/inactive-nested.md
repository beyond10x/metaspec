---
format: aep.planning-md/3
id: story:inactive-nested
kind: story
status: implemented
title: Inactive dimming reaches nested drawings and the embed element
relations:
- decomposes: epic:graph-library
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: web/site/e2e/element-theme.spec.ts
- confidence: cited
  path: web/ui/README.md
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/element.tsx
- confidence: cited
  path: web/ui/src/inactive.ts
- confidence: cited
  path: web/ui/src/styles.css
- confidence: inferred
  path: web/ui/test/determinism.test.tsx
- confidence: cited
  path: web/ui/test/element.test.tsx
- confidence: cited
  path: web/ui/test/inactive-adversary.test.tsx
- confidence: cited
  path: web/ui/test/inactive-nested-adversary.test.tsx
- confidence: cited
  path: web/ui/test/inactive.test.tsx
- confidence: inferred
  path: web/ui/test/nested-expand.test.tsx
revision: 20
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 16}
- {from: "proposed", to: "active", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 17}
- {from: "active", to: "implemented", at: "2026-11-30T11:57:42Z", actor: "human:operator", revision: 20, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Inactive dimming reaches nested drawings and the embed element

## Context

Filed 2026-11-30 from the merge of story:graph-inactive-parts. `inactive` dims the boxes, edges, badges and direct-edge pills of the top-level drawing (D530 to D542). The boxes and edges a nested drawing draws, the expand buttons, and `<metaspec-graph>` (which takes no `inactive`) are left out.

## Need

- Decide whether the ids of `inactive` also name parts of a nested document, which has ids of its own, and dim them by that rule.
- An expand button on a dimmed part is dimmed with it.
- `<metaspec-graph>` takes `inactive` as a property and an attribute (a list of ids or its JSON text).

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src` (`GraphView.tsx` nested drawing and expand layer, `inactive.ts`, `element.tsx`, `styles.css`) — cited
- **Files:**
  - `web/ui/src/GraphView.tsx:157` — cited, `const off = inactiveParts(scene, inactive)` is computed only for the top-level scene; `NestLayer` is called at `:435` without it
  - `web/ui/src/GraphView.tsx:584-628` — cited, `NestLayer`: the expand button `g.sa-scene__expand` (`:602-622`) has no `--inactive` class, no `data-inactive`, no title line; it takes `boxes` already filtered to the nesting ones (`:586`), so the index into `off.boxes` is lost
  - `web/ui/src/GraphView.tsx:631-755` — cited, `NestedDrawing`: edges `:641-665`, boxes `:696-734`, badges `:737-750` carry no inactive class; it recurses through `<NestLayer>` at `:752`
  - `web/ui/src/GraphView.tsx:262,273,377-381,445-454` — cited, the top-level pattern to copy (`classes.push('sa-scene__*--inactive')`, `data-inactive`, `dimTitle` at `:133-136`)
  - `web/ui/src/inactive.ts:28-46` — cited, `inactiveParts(scene: Scene, ...)` reads only `boxes`, `edges` and `badges`, so a `SceneNested` fits it once the parameter type is narrowed to those three fields (`types.ts:197-209`)
  - `web/ui/src/element.tsx:263,267,281,390,456-462,473-480` — cited, `INPUTS`, `observedAttributes`, the upgrade loop of own properties in `connectedCallback`, the `select` props handed to `GraphSwitch` and `GraphView` in `#render`, and `MetaspecGraphProps`; `inactive` is added at each; the header comment (`:1-14`) lists the inputs
  - `web/ui/src/styles.css:232-233` — cited, the dim rule and its `:focus-visible` rule list three classes; `.sa-scene__expand` (`:238-242`) is added to both, or gets `--inactive` rules of its own
  - `web/ui/src/types.ts:379-384` — cited, `InactiveProps`, read and probably unchanged
  - `web/ui/README.md:46-56` — cited, the table of properties and attributes of the element, plus the sentence on JSON text
  - `web/ui/test/inactive.test.tsx`, `web/ui/test/inactive-adversary.test.tsx` — cited, the tests of the top-level rule; new rows `inactive:nested-*` go beside them
  - `web/ui/test/element.test.tsx:368` — cited, pins `observedAttributes` to `['scene','presentation','selected','follow','min-label-px']`; it breaks on purpose when `inactive` is added
- **Symbols:** `inactiveParts`, `Inactive`, `NestLayer`, `NestedDrawing`, `Nesting`, `dimTitle`, `InactiveProps`, `SceneNested`, `MetaspecGraph`, `INPUTS`, `MetaspecGraphProps`, `readSelected` (the model for a new `readInactive`) — cited
- **Also likely:** `web/ui/test/nested-expand.test.tsx`, `web/ui/test/determinism.test.tsx` (row 10, and the byte-equality of a nested drawing expanded and collapsed again), `web/ui/test/element-adversary.test.tsx`, `web/ui/test/element-jsx.test.tsx` (React types of the element) — inferred, they render these paths and must stay green with no `inactive` set
- **Also likely:** `web/site/e2e/element-theme.spec.ts:190-191` — inferred, its comment says "The element takes no live store or inactive list of its own", which turns false; the specs render `GraphView` themselves, so no behaviour changes
- **Documents:** `design/metaspec.md` (new decisions from D593; the last is D592), `CHANGELOG.md` (Unreleased), `web/ui/README.md` — inferred, by the pattern of the two stories before it
- **Confidence:** high — the story names the three gaps, and the tree shows each site. The id rule for a nested document is a decision (D1), not a lookup.
- **Would collide with:** any unit touching `web/ui/src/GraphView.tsx` (`NestLayer`, `NestedDrawing`, the `Drawing` signature), `web/ui/src/element.tsx` (inputs, `observedAttributes`), `web/ui/src/inactive.ts` or `web/ui/src/styles.css:232-241`. Among the drafts in the store, `story:nested-readable` and `story:scene-nested-interactive` are the likely ones, and `story:graph-theme-tokens` if it is not merged.
- **Safety fact:** with `inactive` absent or empty, `inactiveParts` returns three empty sets at `inactive.ts:30`, so every class and `data-inactive` is skipped and nested drawings keep drawing the same bytes — step 2, unproven (`determinism.test.tsx` row 10 and the `inactive:no-layout` row over `fixtures/expected/site` would show it)
- **Safety fact:** `GraphSwitch` passes `inactive` through its `...select` rest (`GraphSwitch.tsx:13`), so the element needs no change in `GraphSwitch` — step 2, unproven

## Decisions

Taken on their defaults on 2026-11-30 by the coordinator; numbered D600 to D609 in
`design/metaspec.md`.

- D1: the one flat list `inactive` names parts at any depth by id; `inactiveParts` runs on each
  nested scene with its own boxes, edges and badges. A nested id equal to an outer id dims both,
  as D531 does for two boxes with one id.
- D2: a dimmed part does not dim its open nested drawing as a whole; the nested drawing follows
  its own ids (D531 leaves a container's children undimmed).
- D3: the expand button of a dimmed part takes `sa-scene__expand--inactive`,
  `data-inactive="true"` and a last title line `inactive`; it stays operable (D537, D540) and keeps
  full opacity on `:focus-visible`. A nested `NestLayer` takes the nested set.
- D4: edges and badges inside a nested drawing follow their end boxes there (D533); an edge to the
  nesting part is a top-level edge.
- D5: `<metaspec-graph>` takes `inactive` as a property (an array of strings) and an attribute
  (its JSON text), read by `readInactive` beside `readSelected`; any other value is
  `metaspec-error` with its reason and draws no dimming; it is not in `#refused`.
- D6: `inactive` joins `INPUTS` and `observedAttributes`; the pin in `element.test.tsx` moves.

## Acceptance

1. With `inactive` naming a part of a nested document, that part's box, its edges inside the
   nested drawing and its badges are dimmed, with `data-inactive` and the title line.
2. The expand button of a dimmed part is dimmed and still opens and closes its drawing by click
   and keyboard.
3. `<metaspec-graph inactive='["a"]'>` and `el.inactive = ["a"]` dim part `a`; a malformed value
   raises `metaspec-error` and draws no dimming; removing the attribute removes the dimming.
4. With `inactive` absent or empty, every drawing, nested ones included, is byte for byte as
   before (`determinism.test.tsx`).
5. `task check` (vitest of web/ui, check-ui-package) is green and README names the input.
## Decisions in delivery (2026-11-30)

- D600 to D605 are the story decisions D1 to D6; D606 records the byte-equality proof (93 drawings hashed before and after); D607 to D609 unused.
- Adversary pass 1: D607 an attribute is read only when its text changes (all inputs); D608 property set before upgrade wins over markup (guard in attributeChangedCallback, all inputs); D609 cases stay.
