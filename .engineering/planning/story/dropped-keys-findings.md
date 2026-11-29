---
format: aep.planning-md/3
id: story:dropped-keys-findings
kind: story
status: implemented
title: Document keys metaspec does not read surface as findings
summary: Unread document keys and check-answer members become non-gating findings (D203-D206).
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/unread.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec/tests/unread
- confidence: cited
  path: crates/metaspec/tests/unread_adversary
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/answers
- confidence: cited
  path: fixtures/manifests/harbor.yaml
- confidence: cited
  path: fixtures/manifests/orchard.yaml
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-graph-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/dropped-keys-findings.sh
- confidence: cited
  path: scripts/acceptance.sh
- confidence: cited
  path: spec/domains/documents.yaml
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:10:10Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-29T13:10:10Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-29T14:37:35Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Document keys metaspec does not read surface as findings

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112, counted again on
cloudspec main 7cc0c24. A silently dropped field should at least surface as a finding (the
operator's direction, 2026-11-29).

- `read_found` reads `parts`, `links`, `border` and the class name key, the page reads `summary`;
  every other top-level key vanishes unless it holds a marker. In the 23 architectures of 7cc0c24:
  `journeys` 5, `parity` 4, `contracts` 4 (and `format` 23). In the 88 broken ones: `contracts`
  8, `telemetry` 2, `parity` 2, `journeys` 2.
- Part keys are read: every part key but `block` lands in the part's fields (Fields column,
  hover title, view `where`). Part `ports` (45 parts) is read.
- The check answer's top-level members `ports` (every architecture) and `resilience` (the 5 with
  `journeys`) are dropped, beside the echoes `file`, `architecture`, `parts`, `links` and
  `binding`.

## Decisions (2026-11-29)

- D203: `Graph` gains `unread`, one JSON pointer per top-level document key that is not
  `format`, `summary`, `parts`, `links`, `border` or the class name key, not in the class's
  `ignore`, and holds no marker. `adapter::read` turns each into a finding `{ rule: unread_key,
  gate: false, subject: document }` whose message names the pointer. `format` is a known key, so
  committed fixture pages stay as they are.
- D204: a document class gains `ignore: [<key>, ...]`, keys left unread on purpose.
- D205: the check adapter gains `ignore: [<member>, ...]`. A top-level member of the tool's answer
  outside the first segment of the adapter's declared pointers (`valid`, `error`, `counts`,
  `kpis`, `findings[].at`, `not_run.at`) and outside `ignore` gives a finding
  `{ rule: unread_member, gate: false, subject: document }`. `packs/cloudspec.yaml` ignores the
  echoes `file`, `architecture`, `contract`, `parts`, `links`, `binding`, `load`. Members of a
  violation entry are out of this story.
- D206: the findings are non-gating: a page's validity and a search score do not change. The
  acceptance helper `rules()` and the `journeys:warnings` row skip `unread_key` and
  `unread_member`.
- No change of `metaspec-findings/1`; the pointer is in the message. Findings exist only when the
  tool ran. No pack word in the code.

## Scope

Primary surface `crates/metaspec-core/src/adapter.rs` and `crates/metaspec-core/src/graph.rs`
(`read_found`, `Graph`), with `manifest.rs` (`DocumentClass.ignore`, `CheckAdapter.ignore`),
`schema/metaspec-pack-1.schema.json`, `schema/metaspec-graph-1.schema.json`,
`crates/metaspec-docs/src/document.rs`, `packs/cloudspec.yaml`, `scripts/acceptance.sh`, a new
`scripts/acceptance.d/dropped-keys-findings.sh`, tests in `metaspec-core`, `metaspec` and
`metaspec-layout` (a `Graph` literal), `spec/domains/documents.yaml`, `design/metaspec.md`,
`CHANGELOG.md`. Collides with story:part-structured-fields (`read_found`, `DocumentClass`, the
pack schema, `scripts/acceptance.sh`); this story goes first.

## Acceptance

On cloudspec main 7cc0c24 or later, over the 23 pages of class `architecture`, wants read with yq
or jq at run time:

- `unread:keys`: `unread_key` findings equal the top-level keys outside the known ones (13 at
  7cc0c24: journeys 5, parity 4, contracts 4).
- `unread:named`: the (file, key) pairs of the findings equal those read with yq.
- `unread:not-gated`: every page's validity equals cloudspec's `valid` and no unread finding gates
  (23).
- `unread:ignore`: a manifest copy with `ignore: [journeys]` gives 8; with all three keys, 0.
- `unread:part-keys`: parts with `ports` in the source equal parts whose fields hold `ports` (45),
  and no unread finding names a path under `/parts`.
- `unread:members`: `unread_member` findings equal the members of cloudspec's check answers
  outside the declared pointers and the ignore list (28 at 7cc0c24 by reading cloudspec's source:
  ports 23, resilience 5).

## Decisions in delivery (2026-11-29, adversary pass 1)

- D209: `unread_key` and `unread_member` are metaspec's findings, not the tool's rules: the docs
  rules page and the pack page's count of rules broken leave them out, as they leave out rules
  only not run; a document's page lists them.
- D210: the check adapter's `ignore` lies in `tool` and enters the trust digest; cloudspec is
  trusted again after upgrading, as the CHANGELOG says.
- D211: an answer read through an entry of the adapter's `classes` describes another document and
  gives no `unread_member` (row `unread:classed-members`).
