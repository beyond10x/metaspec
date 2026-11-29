---
format: aep.planning-md/3
id: story:focus-fold
kind: story
status: implemented
title: Focus pages fold their tables
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/src/render.rs
- confidence: cited
  path: crates/metaspec/tests/focus_fold/mod.rs
- confidence: cited
  path: crates/metaspec/tests/focus_fold_adversary/mod.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-focus-fold.sh
- confidence: cited
  path: spec/domains/documents.yaml
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T18:28:50Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T18:28:50Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T20:45:12Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Focus pages fold their tables

## Context

A consumer that extends the cloudspec pack reported a focus page 7421 px tall, about 5100 px of it
the Parts and Links tables, for a part with 17 callers and 13 callees. On cloudspec main 7a52ba1 the
tallest focus page is 2042 px and the tables take 13 to 46 % of a page (scope, 2026-11-29). The
tables are written by `crates/metaspec/src/page.rs` (about :750) and
`crates/metaspec-docs/src/documents.rs` (`focus_page`, about :163). A link between two neighbours
is not drawn on a `sides` scene and is in the Links table only, so a table may not be dropped.

## Decisions (2026-11-29)

- D262: `focus` gains `fold: [parts, links]`; absent, pages are as before, byte for byte. A listed
  table is written inside a closed `<details>` whose `<summary>` names the table and its row count,
  on the static page and on the docs site's focus page. The class key `tables` keeps its meaning.
- D263: an unknown name in `fold` is refused by the pack schema.
- D264: no new fixture pack; tests on a manifest derived in scratch from a fixture; rows `focus:fold*`
  in `scripts/acceptance.d/cloudspec-focus-fold.sh` on a scratch copy of `packs/cloudspec.yaml`.
  `packs/cloudspec.yaml` is not changed. No pack word in the code.

## Scope

`crates/metaspec-core/src/manifest.rs` (`Focus`), `schema/metaspec-pack-1.schema.json`,
`crates/metaspec/src/page.rs`, `crates/metaspec-docs/src/documents.rs`, `spec/domains/documents.yaml`,
tests, `scripts/acceptance.d/cloudspec-focus-fold.sh`, `design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

- `focus:fold-default`: without `fold`, every page and the committed site byte for byte.
- `focus:fold`: with `fold: [parts, links]` on a scratch manifest, every cloudspec focus page holds
  two closed `<details>`; the rows inside equal the rows written without `fold`; the summary counts
  equal them.
- Unit tests, each under 5 s: one table folded, both, an unknown name refused.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D293: a listed table with no row is written as without `fold`.
- D294: the rows count a row as folded only when its table closes inside the `<details>`; the
  focus pages expected come from cloudspec's files.
- D295: metaspec's own specification says `fold: []` is refused (D263).
- D297: the adversary's tests follow D293: a listed table without rows has no `<details>`.
