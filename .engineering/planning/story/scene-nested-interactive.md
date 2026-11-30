---
format: aep.planning-md/3
id: story:scene-nested-interactive
kind: story
status: implemented
title: Scenes pass the accessibility check nested-interactive
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-layout/src/svg.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases
- confidence: cited
  path: crates/metaspec/tests/focus/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected
- confidence: cited
  path: web/site/e2e/static-pages-adversary.spec.ts
- confidence: cited
  path: web/site/e2e/viewport.spec.ts
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: inferred
  path: web/ui/test
- confidence: cited
  path: web/ui/test/nested-expand-adversary.test.tsx
- confidence: cited
  path: web/ui/test/select-out-adversary.test.tsx
- confidence: cited
  path: web/ui/test/select-out.test.tsx
revision: 18
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:34:58Z", actor: "human:operator", revision: 14}
- {from: "proposed", to: "active", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 15}
- {from: "active", to: "implemented", at: "2026-11-30T11:57:43Z", actor: "human:operator", revision: 18, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Scenes pass the accessibility check nested-interactive

## Context

Found 2026-11-29 by the implementor of story:document-links, pre-existing on main 33af574: the UX
lane (`scripts/ux.sh`) reports 38 passed, 34 failed, the same on main and on the change. All 34
failures are the axe rule `nested-interactive` (serious) on the SVG scenes of the harbor pages and
of three orchard focus pages: an interactive element (a link or a focusable box) holds another.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src/GraphView.tsx` — cited, the role of the scene's svg
- **Files:**
  - `web/ui/src/GraphView.tsx:318` — cited, `role={select || scene.marks.length > 0 || scene.boxes.some((b) => b.nested) ? 'group' : 'img'}`. A scene with no marks, no select and nothing nested gets `img` while lines 422 and 427 wrap its boxes in `<a>`. This is the node axe flags in all 34 failures.
  - `crates/metaspec-layout/src/svg.rs:117` — cited, the static svg of `metaspec render` and the HTML pages has a hard-coded `role="img"` around `<a>` at `:245`, `:248` and `:384`. The UX lane does not load it (the docs site draws through `GraphView`), so it is the same defect outside the lane.
  - `web/site/e2e/viewport.spec.ts:302-304` — cited, the `ux:axe` test filters `nested-interactive` out of the whole-page check. The filter and its comment go.
  - `web/ui/test/select-out-adversary.test.tsx:96-99` — cited, pins `role` `group` in select mode and `img` for `plain()`. `plain()` has no `focus` and no `collapsed`, so the pin survives a rule of "group when the scene draws a link".
  - `web/ui/test/nested-expand-adversary.test.tsx:29-35` — cited, pins that no expand button sits inside `[role="img"]`.
  - `web/ui/test/select-out.test.tsx:196` — cited, pins that `role` is not `img` in select mode.
  - `web/site/e2e/gates.spec.ts:129` — cited, the 34 failing tests (axe at 1440x900, `:98-104`). It changes nothing and is the acceptance test.
- **Symbols:** `GraphView` (the `<svg className="sa-scene" role=…>` expression), `svg()` in `svg.rs`, `NestLayer` — cited
- **Also likely:**
  - `web/ui/test/` (a new vitest case) — inferred. For a scene with `focus` or `collapsed` boxes and no marks, assert `role` is `group`. Scenes with no links stay `img`.
  - `crates/metaspec-layout/tests/cases/` (a new case) — inferred, `svg::svg` emits `role="group"` when it emits an `<a>`. No existing test pins the static role (grep of `role=` in `crates/*/tests` found nothing).
  - `fixtures/expected/harbor/pages/**`, `fixtures/expected/orchard/pages/**` and the other `fixtures/expected/*/pages` — inferred. 48 files hold 81 `role="img"` svgs. They change byte for byte if `svg.rs` changes, and they are regenerated and compared by `scripts/acceptance.d/cloudspec-cards.sh:40,270` and the `metaspec` render tests.
  - `CHANGELOG.md` (Unreleased) — inferred, every earlier `GraphView` change has an entry.
- **Documents:** `design/metaspec.md:3550` — cited. D452 says "The nesting of links on the docs site stays as it is (`story:scene-nested-interactive`)". It is rewritten to say the nesting is gone. `CHANGELOG.md` — inferred.
- **Confidence:** high for the cause and for `GraphView.tsx:318` as the one-line fix. The failing nodes are the svg root in all 34 failures, and marked scenes with `<a>` inside `role="group"` already pass in the same run. Medium for `svg.rs` and the fixture churn, which is a decision (D1).
- **Would collide with:** any unit editing `web/ui/src/GraphView.tsx`, which includes the draft `story:inactive-nested` (its scope says "To be scoped" and it dims boxes, expand buttons and the element). Any unit that regenerates `fixtures/expected/*/pages` or edits `crates/metaspec-layout/src/svg.rs` also collides if D1 includes `svg.rs`. Any unit editing `web/site/e2e/viewport.spec.ts` collides at `:302-304`.
  - `story:graph-select-out` P7 (`.engineering/planning/story/graph-select-out.md:104`) deferred this fix here on purpose. It is implemented, so there is no live edit conflict.
  - `story:graph-nested-expand` P8 (`graph-nested-expand.md:155`) warned about a collapsed region's link. The button is already outside the link, so it needs no change.
- **Safety fact:** `role="group"` hides nothing that `role="img"` showed, since the accessible name still comes from `aria-labelledby` on the same `<title>` and `<desc>`. The scenes with marks already use `group` and pass the same axe run (38 passed). Step 2 (`GraphView.tsx:318`, and the 38 passing tests), unproven. The implementor must run `scripts/ux.sh` and expect 0 `nested-interactive` failures, and must check that `svg-img-alt` and every other serious rule still pass on the pages that change from `img` to `group`.

## Decisions

Taken on their defaults on 2026-11-30 by the coordinator; numbered D593 to D599 in
`design/metaspec.md`.

- D1: `crates/metaspec-layout/src/svg.rs` changes too: the static svg says `role="group"` when it
  draws any `<a>` (a box with `focus` or `collapsed`, or a finding mark); the committed pages are
  regenerated in the same change.
- D2: a scene that draws no link keeps `role="img"`; `group` when there is any select, mark,
  nested part, `focus` or `collapsed` box, in `GraphView` and in `svg.rs` alike.
- D3: the `nested-interactive` filter in `web/site/e2e/viewport.spec.ts` goes.
- D4: the UX lane has no baseline file for the axe count; nothing is ratcheted.
- D452's sentence on the nesting of links on the docs site is rewritten.

## Acceptance

1. `task ux` reports 0 `nested-interactive` failures and every test of the lane passes.
2. The `nested-interactive` filter of `viewport.spec.ts` is gone and `ux:axe` passes without it.
3. A scene with a `focus` or `collapsed` box and no marks has `role="group"` in `GraphView` and in
   the static svg; a scene with no link keeps `role="img"`.
4. Every box link and keyboard stop is still reachable (`ux:keys-focus`, `stops.ts`).
5. The committed pages under `fixtures/expected` are regenerated and `task check` is green; no
   other serious axe rule (`svg-img-alt` among them) fails on a page whose role changed.
## Decisions in delivery (2026-11-30)

- D593 to D599; D594: the static svg takes group only where it draws <a> (it draws no nested part). Also pinned old bytes outside the scope: crates/metaspec/tests/focus/mod.rs helper, web/ui/test/variant-diff.scenes.sha256 (58 digests, role only). UX lane 78/34 to 112/0.
- Adversary pass 1: nothing found; its cases stay (static-pages axe spec, harbor 13.2 s).
