---
format: aep.planning-md/3
id: story:cloudspec-check-companions
kind: story
status: implemented
title: cloudspec's check runs with the documents beside an architecture
summary: Binding beside, not_run as findings, broken load profiles checked; 8 broken architectures drawn valid today.
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: AGENTS.md
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/src/search/batch.rs
- confidence: cited
  path: crates/metaspec-core/src/search/run.rs
- confidence: cited
  path: crates/metaspec-core/src/search/space.rs
- confidence: cited
  path: crates/metaspec-core/src/tool.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/check_companions.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/check_companions_adversary.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec/tests/check_companions
- confidence: cited
  path: crates/metaspec/tests/check_companions_adversary
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/check/stub-check-companion.sh
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-document-1.schema.json
- confidence: cited
  path: schema/metaspec-findings-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-check-companions.sh
- confidence: cited
  path: scripts/acceptance.sh
- confidence: cited
  path: spec/domains/packs.yaml
- confidence: cited
  path: web/ui/src/FindingsList.tsx
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/pages.test.tsx
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T09:50:07Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T09:50:07Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:35:40Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# cloudspec's check runs with the documents beside an architecture

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112 (goal first,
epic:cloudspec-pack). `metaspec pack check cloudspec` reports 82 broken architectures and 9 of
them come out valid. Eight of them are refused by cloudspec only when the binding beside the
architecture is read: `binding_unknown_part`, `certificate_missing`, the five `program_*` rules and
`session_without_channel`. `packs/cloudspec.yaml` runs `check --json <doc>` without it.
cloudspec then names the eight rules in the answer's `not_run`, and metaspec drops that member.
`cloudspec check --json --binding-beside` refuses them. The ninth, `single_point_of_failure`, is
a warning rule and valid is right.

The five `load_*` broken load profiles (`*.load.yaml`) are excluded from the documents, and
nothing checks them. cloudspec refuses them only as `check --load <profile> <architecture>`.

## Scope

- `packs/cloudspec.yaml`: the `check` verb reads the binding beside an architecture
  (`--binding-beside`, or the form cloudspec main documents).
- A check answer's `not_run` (the rules the tool did not run) reaches the score and the document
  page as a finding that does not gate, through the adapter's existing mapping if it has one,
  else through a manifest pointer in the check adapter. No pack word in the code.
- cloudspec's broken load profiles are checked against the architecture they name, and each is
  refused, through a manifest declaration of the companion documents. The shape is decided when
  the story is scoped, from cloudspec's `check --load` usage. A load profile is not drawn as an
  architecture.
- The acceptance rows of cloudspec (`scripts/acceptance.sh` and `scripts/acceptance.d/`) count
  the broken architectures metaspec reports valid. After this story that count is 1
  (`single_point_of_failure`). They also count the refused broken load profiles: 5.
- `design/metaspec.md` (the cloudspec paragraph), `CHANGELOG.md`.

## Constraints

No test over 60 s, the test step within 120 s, a slot job within 10 minutes. Tests use recorded
fixtures and stubs: no tool run, no network. No Python. No word of a pack in the code.

## Acceptance

`task acceptance -- <orgspec> <agenticspec> <cloudspec main 74a1185 or later>` exits 0, and its
cloudspec rows show: of the broken architectures, exactly 1 is reported valid
(`single_point_of_failure`), and the 8 binding rules each give valid false; the 5 broken
load profiles are each refused; and `metaspec score` of a valid architecture whose check names
rules in `not_run` lists each as a finding that does not gate. A unit test on a stub tool shows
`not_run` becoming non-gating findings.
