---
format: aep.planning-md/3
id: story:document-links
kind: story
status: implemented
title: A pack links its pages to pages outside it
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/lib.rs
- confidence: cited
  path: crates/metaspec-core/src/links.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/check_companions.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/document_links.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-docs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/tests/document_links/mod.rs
- confidence: cited
  path: crates/metaspec/tests/document_links_adversary/mod.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures
- confidence: cited
  path: schema/metaspec-document-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-page-1.schema.json
- confidence: cited
  path: spec/domains/packs.yaml
- confidence: cited
  path: spec/scenarios/ratchet-equal-lower-is-better.yaml
- confidence: cited
  path: web/site/e2e/gates.spec.ts
- confidence: cited
  path: web/ui/src
- confidence: cited
  path: web/ui/test/page-links.test.tsx
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:26:28Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:26:28Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:33Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A pack links its pages to pages outside it

## Context

A consumer that extends the cloudspec pack (2026-11-29, main 33af574) needs one link per document
from the metaspec page to a page of its own for the same document (an interim drawing). The static
page has no way to link outside the pack: the pack `summary` is rendered as escaped text,
`source_url` is drawn only on the docs site, and there is no link key on a document.

## Decisions (2026-11-29)

- D327: a pack manifest may name `links: [{ title, href }]` at its root (drawn on the pack's index)
  and on a document class (drawn on each document page of the class and beside the document in the
  index). In a class's `href`, `{document}` stands for the document's id as its page path names it
  (the file name without `.yaml`); no other placeholder. `title` is text, escaped like every text.
- D328: an `href` is an absolute `https://` or `http://` URL or a relative path; any other scheme
  (`javascript:`, `data:`, `file:`) refuses the manifest. The link is drawn on the static page and
  on the docs site alike, with `rel="noopener"`.
- D329: a pack without `links` draws every page byte for byte as before.

## Scope

`crates/metaspec-core/src/manifest.rs`, `crates/metaspec-core/src/pack.rs` (refusal),
`schema/metaspec-pack-1.schema.json`, `spec/domains/packs.yaml`, the static page and index
rendering in `crates/metaspec-docs`, the docs site page components in `web/ui/src`, tests, one
fixture manifest with `links`, its goldens, `design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

- A fixture pack with root `links` and class `links` holding `{document}`: the index and every
  document page of that class carry the link with the document's id put in, on the static page
  and the docs site; unit and golden tests.
- `pack check` refuses a manifest whose `href` uses `javascript:`, `data:` or `file:`, naming the
  key.
- A `title` holding `<b>` is drawn escaped.
- Every committed page of the fixture packs without `links`, and every cloudspec page, is
  byte-identical (cloudspec's manifest has no `links`).

## Decisions in delivery (2026-11-29)

- D330: a class's `href` also takes `{path}`, the document's path inside the pack without `.yaml`
  (each segment URL-encoded, `/` kept), so a link can name a page beside the document's directory.
- D376: a relative `href` names a path from the pack's output root; a static document page puts `../`
  before it once per directory level, the docs site puts the pack's route base `/<pack>/` before it,
  so the index row and the document page lead to the same target.
- D377: `{document}` is the id the page path names (the last segment of the page name), URL-encoded.
