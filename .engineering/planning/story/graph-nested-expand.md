---
format: aep.planning-md/3
id: story:graph-nested-expand
kind: story
status: implemented
title: A part that nests a document expands in place
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/check_companions.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-layout/src/cards.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/nested.rs
- confidence: cited
  path: crates/metaspec-layout/src/nests.rs
- confidence: inferred
  path: crates/metaspec-layout/src/rows.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: inferred
  path: crates/metaspec-layout/src/svg.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases
- confidence: inferred
  path: crates/metaspec/src
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: crates/metaspec/tests/nests/mod.rs
- confidence: cited
  path: crates/metaspec/tests/nests_adversary/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected/nests/harbor-nests/outer.layout.json
- confidence: cited
  path: fixtures/expected/nests/harbor-nests/outer.rows.json
- confidence: cited
  path: fixtures/expected/nests/orchard-nests/outer.nested.json
- confidence: cited
  path: fixtures/expected/nests/orchard-nests/outer.work.json
- confidence: inferred
  path: fixtures/expected/site
- confidence: inferred
  path: fixtures/manifests
- confidence: cited
  path: fixtures/nests/harbor-nests/basins/inner.yaml
- confidence: cited
  path: fixtures/nests/harbor-nests/basins/outer.yaml
- confidence: cited
  path: fixtures/nests/harbor-nests/basins/stray.yaml
- confidence: cited
  path: fixtures/nests/manifests/harbor-nests.yaml
- confidence: cited
  path: fixtures/nests/manifests/orchard-nests.yaml
- confidence: cited
  path: fixtures/nests/orchard-nests/plots/inner.yaml
- confidence: cited
  path: fixtures/nests/orchard-nests/plots/outer.yaml
- confidence: cited
  path: fixtures/nests/orchard-nests/plots/stray.yaml
- confidence: inferred
  path: fixtures/packs
- confidence: cited
  path: schema/metaspec-graph-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/src/types.ts
- confidence: inferred
  path: web/ui/test
revision: 29
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:23:20Z", actor: "human:operator", revision: 25}
- {from: "proposed", to: "active", at: "2026-11-29T23:23:20Z", actor: "human:operator", revision: 26}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:37Z", actor: "human:operator", revision: 29, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A part that nests a document expands in place

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 4 of 10.

## Need

A part that nests another document (by its digest) expands and collapses in place.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `crates/metaspec-layout` (layout `nested`, plus `rows`) — cited, `nested.rs:238-262` sizes a container from its inner parts
- **Files:** `crates/metaspec-layout/src/nested.rs:142` (layout; size and place) — cited
- **Files:** `crates/metaspec-layout/src/scene.rs:94-112` (`SceneBox`; add `nested` and reserved size) — cited
- **Files:** `crates/metaspec-layout/src/lib.rs:854` (`layout` entry) and `lib.rs:77` (`Style::of_pack`) — cited
- **Files:** `crates/metaspec-core/src/graph.rs:72-90` (`Part`) and `graph.rs:826-845` (reader) — cited, a part gets the digest it nests
- **Files:** `crates/metaspec-core/src/manifest.rs:243-270` (`DocumentClass`, add `nests`, beside `refs`) — cited
- **Files:** `crates/metaspec-core/src/pack.rs:31-36` (`Document` keeps no bytes; digest source) — cited
- **Files:** `crates/metaspec-docs/src/document.rs:164-277` (builds each page's graph and scenes; resolves the digest in the pack's documents) — cited
- **Files:** `web/ui/src/GraphView.tsx:171` (`Drawing`) and `web/ui/src/types.ts:150-175` (`SceneBox`) — cited, expand and collapse state, inner drawing
- **Files:** `schema/metaspec-scene-1.schema.json`, `schema/metaspec-graph-1.schema.json`, `schema/metaspec-pack-1.schema.json` (one optional key each, `refs` is at line 698) — cited
- **Files:** `crates/metaspec-layout/src/svg.rs:128` (static SVG of the same scene; shows collapsed only) — inferred
- **Files:** `crates/metaspec-layout/src/rows.rs` (same reserve rule for rows) — inferred
- **Files:** `crates/metaspec-layout/tests/cases/` (new geometry cases), `web/ui/test/` (new component test), `fixtures/packs/`, `fixtures/manifests/`, `fixtures/expected/site` (blessed) — inferred
- **Symbols:** `Part`, `SceneBox`, `DocumentClass::refs`, `result::digest`, `views_of_checked`, `nested::layout` — cited
- **Also likely:** `crates/metaspec/src/` (the verb `story:graph-renderer-embed` names, to take the pack) — inferred
- **Documents:** `design/metaspec.md` (a "Decided: a part that nests a document" section, the format lines at 368-375) — cited, the rule requires design first
- **Confidence:** medium — the layout, scene and component files are read; no nesting concept exists, so the file list rests on my design
- **Would collide with:** any unit touching `web/ui/src/GraphView.tsx`, `SceneBox` in `scene.rs`/`types.ts` or the scene schema (`story:graph-renderer-embed`, `story:graph-viewport`, `story:graph-live-state`, `story:graph-select-out`, `story:graph-inactive-parts`, `story:scene-nested-interactive`, `story:badge-width`), and any unit touching `nested.rs` or `rows.rs` (`story:nested-readable`)
- **Safety fact:** layout is pure over `Graph`, `ViewSpec` and `Style`, so the reserve rule changes only scenes of documents that nest — step 2, `lib.rs:854`, `nested.rs:142`, unproven

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (P1 to P9): the room is
reserved at build time in Rust (option a), so no layout runs in the browser and no format
changes its version. P8: the expand button sits outside any link of the box.


- P1. **Reserve the room in the outer layout, in Rust at build time (option a).** This is the recommended default.
   - The alternative is a browser-side layout (b).
   - **Needs the owner:** (b) changes the architecture and the format contract. Choosing (a) does not need him.
- P2. **Digest of what, and where it is read.** Default: SHA-256 of the document's bytes, as `result::digest` does, kept by the loader. A manifest key `nests: { field }` on the class, beside `refs`, names the part field, so no pack word enters the code.
   - The alternative is a digest of canonical JSON.
- P3. **Edges to a nesting part.** Default: anchor on the reserved rectangle in both states, so no edge moves.
   - The alternative is to anchor on the collapsed box and cross the empty room.
- P4. **A digest no document of the pack has.** Default: draw the part as a plain box, with a finding that does not gate, raised by metaspec's reader like `unread_key`.
   - The alternative is to refuse the pack.
- P5. **Cycles and depth.** Default: a nested document that nests itself, directly or through others, is cut where it closes. Depth is capped at 3, and the part past the cap is drawn as a plain box.
- P6. **Which inner view is drawn.** Default: the first view of the nested document's class that is `nested` or `rows`. Layout `nested` lays the inner parts out in the box.
- P7. **Format versions.** Default: optional `nested` on a scene box, optional `nests` on a graph part and `nests` in the pack schema, all inside version 1. Existing `hub` and `focus` keys were added the same way.
- P8. **Expand control.** Default: a button in the box head, `aria-expanded`, with its state in `GraphView`.
   - It conflicts with `story:scene-nested-interactive`, because a collapsed region's box is already wrapped in a link (`GraphView.tsx:171`). Order the two stories, or put the button outside the link.
- P9. **Static SVG and `metaspec render`.** Default: they show the collapsed state with the room reserved.

## Acceptance


Stubbed data only, with fixture digests invented.

| # | Check | Evidence |
|---|---|---|
| 1 | A fixture pack holds a document `outer` with a part `P` whose `nests` field is the digest of the invented document `inner`. | `fixtures/packs/<pack>/` and a manifest with `nests: { field }`. `metaspec pack check` passes. |
| 2 | The graph of `outer` carries `P.nests` as that digest. | A layout test reads the graph and compares it. |
| 3 | The scene box of `P` has `nested` with the inner boxes and the reserved `w` and `h`. The reserved size is at least the size from `nested.rs:238-262` for the inner document. | A layout test compares the geometry. |
| 4 | Every inner box lies inside the border of `P`: `P.x <= x`, `x + w <= P.x + P.w`, and the same on `y`. | A layout test over all inner boxes. |
| 5 | Every box of the outer scene other than `P` has the same `x`, `y`, `w` and `h` in both states. The scene is one scene and expanding changes only client state. | A layout test compares the outer boxes with the state data. A component test expands `P` and compares the rendered rects. |
| 6 | Expanding and collapsing `P` in `GraphView` toggles `aria-expanded` and shows or hides the inner boxes. The other boxes do not move. | A vitest component test on the stub scene. |
| 7 | A document with no `nests` field gives byte-identical scenes before and after the change. | `check:docs` compares with the committed site, and `fixtures/expected/site` is unchanged except for new files. |
| 8 | An unknown digest draws `P` as a plain box and gives one finding that does not gate. | A layout test with a stub digest `sha256:0000…`. |
| 9 | A document that nests itself is cut where it closes, with no loop. | A layout test. |
| 10 | The scene validates against `schema/metaspec-scene-1.schema.json`, the graph against `schema/metaspec-graph-1.schema.json` and the manifest against `schema/metaspec-pack-1.schema.json`, with their new optional keys. | The existing schema checks in the layout tests. |
| 11 | No test in this story runs longer than 5 s. Any that does is named with its time. | The test step stays inside the 120 s budget. |
| 12 | `scripts/check-vocabulary.sh` and `scripts/check-public.sh` pass on both fixture packs. | `task check`. |


## Decisions in delivery (2026-11-30)

- D469 a: the drawing's role is `group` when a box nests a drawing, so the expand button is
  exposed to assistive technology.
- D469 b: a part drawn inside its host by `rows` nests its document like any other box.
- D469 c: an empty `nests` text is no nesting.
- D469 d: an expanded rows drawing keeps its bands and their titles.
- D469 e: no edge of the outer scene enters the room, the stub to a member included.
- The adversary's cases stay; a comparison that could not fail is replaced by one against the
  layout built without nesting.
