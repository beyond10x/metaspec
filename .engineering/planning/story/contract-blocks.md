---
format: aep.planning-md/3
id: story:contract-blocks
kind: story
status: implemented
title: A part whose kind is a contract of the pack is drawn in a block
summary: Parts of contract kinds land in no block today (3 in architectures, 20 in fixtures).
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/src/words.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/contract_blocks.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/contract_blocks_adversary.rs
- confidence: cited
  path: crates/metaspec-docs/src/site.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/palette.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/contract_blocks.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/contract_blocks_adversary.rs
- confidence: cited
  path: crates/metaspec/tests/contract_blocks
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-check-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-contract-blocks.sh
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T09:50:07Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T09:50:07Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:35:41Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A part whose kind is a contract of the pack is drawn in a block

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112 (goal first,
epic:cloudspec-pack). Parts whose kind is a cloudspec contract, not an entity of a block under
`blocks/`, are drawn in a block the pack does not have:
- in architectures, `groups` (payment-provider, mail-relay) and `model-gateway` (provider,
  kind `model_endpoint`, a contract under cloudspec's `contracts/core/`);
- in fixtures, 20 parts (model 7, key_value_store 4, queue 3, store 2, tool, stream,
  record_store, artifact_store).
metaspec reads only `blocks/`, which holds 20 domains. The design text says contract blocks such
as `queue` need no alias (`design/metaspec.md`, cloudspec paragraph), but that does not hold.

## Scope

- A pack manifest can name where the pack's contracts live (for cloudspec, `contracts/`). A part
  whose block word is a contract there is drawn in a block for that contract, or through
  `blocks.aliases` to the block that provides it. The shape is decided when the story is scoped,
  from cloudspec's `contracts/` layout. It is generic: no pack word in the code.
- `packs/cloudspec.yaml` declares it. Afterwards no part of a valid public architecture or
  fixture document is drawn in a block the pack does not have, except where cloudspec itself has
  no contract or block for the kind (listed in the story's report).
- The design sentence about contract blocks is corrected. `CHANGELOG.md`.
- An acceptance row counts the parts of cloudspec's documents drawn in an unknown block.

## Constraints

No test over 60 s, the test step within 120 s, a slot job within 10 minutes. Tests use recorded
fixtures: no tool run, no network. No Python. No word of a pack in the code.

## Acceptance

`cargo nextest run --locked -E 'test(contract_blocks)'` passes. A fixture pack with a contracts
directory draws a part whose kind is one of its contracts in the declared block, and a part of an
unknown kind still in an unknown block. `task acceptance` with cloudspec main 74a1185 or later
exits 0, and its row of cloudspec parts drawn in an unknown block reads 0 for `architectures/`.
