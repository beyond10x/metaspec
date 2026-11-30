---
format: aep.planning-md/3
id: story:graph-variant-diff
kind: story
status: implemented
title: 'Two variants of a document: only what differs is marked'
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:graph-renderer-embed
- depends_on: story:graph-nested-expand
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: crates/metaspec-core/src/diff.rs
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/lib.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/diff.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/diff_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: inferred
  path: crates/metaspec-layout
- confidence: inferred
  path: crates/metaspec-layout/src/diff.rs
- confidence: cited
  path: crates/metaspec-layout/src/nests.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: inferred
  path: crates/metaspec/src/diff.rs
- confidence: inferred
  path: crates/metaspec/src/main.rs
- confidence: cited
  path: crates/metaspec/tests/diff/mod.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/diff
- confidence: inferred
  path: schema/metaspec-diff-1.schema.json
- confidence: inferred
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/variant-diff-adversary.test.tsx
- confidence: cited
  path: web/ui/test/variant-diff.scenes.sha256
- confidence: cited
  path: web/ui/test/variant-diff.test.tsx
revision: 23
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:26:48Z", actor: "human:operator", revision: 19}
- {from: "proposed", to: "active", at: "2026-11-30T00:26:48Z", actor: "human:operator", revision: 20}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:40Z", actor: "human:operator", revision: 23, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Two variants of a document: only what differs is marked

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 7 of 10.

## Need

Two documents that differ in one nested part are drawn with the difference marked.

## Scope


Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `crates/metaspec-layout` — inferred, the diff marks a laid-out scene after layout
- **Files:**
  - `crates/metaspec-core/src/graph.rs:72-110` — cited, `Part` and `Link` are what is compared; the diff goes in a new `crates/metaspec-core/src/diff.rs` (inferred)
  - `crates/metaspec-layout/src/scene.rs:185-345` — cited, `SceneBox`, `Edge` and `Badge` get an optional `change`; a new `crates/metaspec-layout/src/diff.rs` marks scenes after layout, as `Scene::link_focus` does (`scene.rs:238`) — inferred
  - `crates/metaspec-layout/src/nests.rs` — cited in the uncommitted nested-expand unit, `Nests::documents` resolves a digest to its graph for the recursive diff; read only — inferred
  - `crates/metaspec/src/main.rs:55-120` and a new `crates/metaspec/src/diff.rs` — inferred, a `metaspec diff` verb beside `Score` and `Search`
  - `schema/metaspec-scene-1.schema.json` (`change`) and a new `schema/metaspec-diff-1.schema.json` — inferred
  - `web/ui/src/GraphView.tsx` (box, edge, badge classes and an outline rect; `:126` is the `on_border` precedent), `web/ui/src/styles.css`, `web/ui/src/types.ts` — cited
  - `design/metaspec.md`, `CHANGELOG.md` — inferred, a "Decided" section and an entry
  - Tests: `crates/metaspec-core/tests/cases/diff.rs`, `crates/metaspec-layout/tests/cases/diff.rs`, `crates/metaspec/tests/diff/`, `web/ui/test/variant-diff.test.tsx`, invented fixtures `fixtures/diff/` — inferred
- **Symbols:** `Part`, `Link` (`graph.rs:72,93`), `SceneBox`, `Edge`, `Badge`, `Nests::documents`, `Nested`, `Scene::link_focus` — cited
- **Also likely:** `crates/metaspec-core/src/lib.rs` (module), `crates/metaspec-layout/src/lib.rs` (`mod diff`) — inferred
- **Documents:** `design/metaspec.md`, `schema/` — inferred
- **Confidence:** medium — the existing surfaces were read in the tree; the new files, the verb and the nested recursion rest on the nested-expand unit, which is uncommitted
- **Would collide with:** `web/ui/src/GraphView.tsx`, `styles.css`, `types.ts`, `crates/metaspec-layout/src/scene.rs`, `schema/metaspec-scene-1.schema.json`, `design/metaspec.md` and `CHANGELOG.md` (all four parallel graph units edit some of these); `crates/metaspec-layout/src/nests.rs` and `lib.rs` (nested-expand)
- **Safety fact:** marks are written after layout and `change` is skipped when absent, so scenes without a diff keep their bytes and no box moves — step 2 (`scene.rs:219-224` `focus` precedent, `documents.rs:79`), unproven

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (A to K, each default):
the diff runs at build time in Rust in a new `metaspec diff` verb that writes
`metaspec-diff/1` and the marked scenes of both documents; no layout runs in the browser.
Design decisions of this story are numbered D490 to D499.


- **A. Pairing and delivery.**
  - Default: a new verb `metaspec diff [NAME|--manifest FILE] --pack DIR BASE OTHER [--out FILE]`. It writes `metaspec-diff/1`: `base` and `other` (document and digest), a `summary`, `changes` (`kind`, `path`, `change`, `fields`) and the annotated `scenes` of both.
  - Alternative: a `docs build` flag. That changes the committed site and its `--check`.
- **B. Where marks live.**
  - Default: `change` in the scenes the verb writes. Nested boxes need no key, because the mark sits on the nested box itself.
  - Alternative: a separate list the browser applies by id. It needs a path key for nested boxes.
- **C. Nested marks.**
  - Default: the inner part is `changed` and its ancestors are `inside`.
  - Alternative: only the nesting part is `changed`, which hides which inner part moved.
- **D. Removed parts.**
  - Default: marked `removed` on the base document's scene.
  - Alternative: a ghost box on the other scene, which changes its layout.
- **E. Markers.** Default: the `vary` range is ignored and only the value counts. Alternative: also count a change of `vary`.
- **F. Matrix view and static SVG.**
  - Default: no marks in the matrix table and none in `svg.rs`. The `changes` list still names them.
  - Alternative: add `change` to matrix heads and cells.
- **G. Collapsed region or group box.** Default: `inside` when any member changed. This uses `Region.inside` (`lib.rs:494`).
- **H. Link identity.** Default: by `Link.id` as it is, so a renamed link is removed plus added.
- **I. Digest-only change.** Default: not a change when the inner graphs are equal.
- **J. Search variants** (patches, `result.rs:122`). Default: out of scope. The story says "two documents".
- **K. Edge.** Default: add `depends_on story:graph-nested-expand`. The story depends only on graph-renderer-embed today, but the nested recursion needs the nests code.

## Acceptance


1. `vdiff:one-nested` — Two hand-built graphs A and B, differing in one inner part of one nested document (stub digests). The diff has exactly one `changed` part, with path `[outer, inner]`. The nesting part is `inside`. No other part or link carries a mark.
2. `vdiff:equal` — The same graph against itself gives no changes, and `summary` is all zeros.
3. `vdiff:added-removed` — An added part and link show as `added` on the other scene. The removed ones show as `removed` on the base scene.
4. `vdiff:digest-only` — A nested digest that differs while the inner graphs are equal is no change. An unknown digest on either side is compared as text and gives `changed` on the nesting part.
5. `vdiff:cycle-depth` — A nested chain that closes or passes `MAX_DEPTH` is cut, with no panic or loop.
6. `vdiff:layout-stable` — The scene with marks, after dropping every `change` key, equals the unmarked scene byte for byte. This is checked for layouts `rows` and `nested`.
7. `vdiff:determinism` — Two runs give identical bytes, and `changes` are in the stated order.
8. `vdiff:schema` — The output validates against `metaspec-diff-1.schema.json` and every scene against `metaspec-scene-1.schema.json`. A scene without `change` is unchanged.
9. `vdiff:cli` — `metaspec diff` on the two invented packs under `fixtures/nests/` (once nested-expand has merged) exits 0 and writes the file. A document outside the pack gives exit 2, and an untrusted tool gives its state, exit 1.
10. `vdiff-web:one-marked` — Vitest: a stub scene with one box `change: 'changed'` and its nesting box `inside` draws one `.sa-scene__box--changed` and one `--inside`. The title says "changed". Every other box has no class and `data-change` is absent.
11. `vdiff-web:no-move` — The `x`, `y`, `width` and `height` of every box and edge are identical with and without `change`.
12. `vdiff-web:old-scene` — A scene without `change` renders byte for byte as before.
13. `vdiff-web:embed` — `<metaspec-graph>` given a marked scene draws the classes in its shadow root. The select and live layers still work on a changed box.


## Decisions in delivery (2026-11-30)

- D543: repeats of one link text pair by equal fields first, then by order.
- D544: only the `nests.field` key is left out as the nesting field.
- D545: a change word outside the enum draws as no change.
- D546: the `<desc>` counts marks inside nested drawings too.
- D547: the exit code of an unwritable `--out` is in the exit list.
- The adversary's cases in the three `diff_adversary` files stay.
