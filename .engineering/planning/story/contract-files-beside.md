---
format: aep.planning-md/3
id: story:contract-files-beside
kind: story
status: implemented
title: Contract files beside the documents are contract blocks
summary: blocks.contracts.also reads contract files beside the documents; KPI rows count contracts as known (D207, D208).
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/model.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/src/quality/kpis/catalogue_measures.rs
- confidence: cited
  path: crates/metaspec-core/src/quality/registry.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/contract_blocks.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/contract_files_beside_adversary.rs
- confidence: cited
  path: crates/metaspec-docs/src/catalogue.rs
- confidence: cited
  path: crates/metaspec-docs/src/site.rs
- confidence: cited
  path: crates/metaspec/tests/contract_blocks
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-kpis-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-check-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-contract-blocks.sh
- confidence: cited
  path: scripts/acceptance.d/cloudspec-quality-planned.sh
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:23:13Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T13:23:13Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T14:37:35Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Contract files beside the documents are contract blocks

## Context

Found by the acceptance of story:dropped-keys-findings on cloudspec main 7cc0c24: the row
`contracts:unknown_colour` reads 1 against 0 (0 on e48329b). cloudspec commit 258794f added 12
KPI rows with `block: credential_pool` and 13 with `block: model_endpoint` to
`kpis/catalogue.yaml`.

- `credential_pool` is a contract (`cloudspec-contract/1`) in
  `architectures/credential_pool.contract.yaml`, named by the top-level `contracts:` of
  `model-gateway.yaml` and `model-gateway-host.yaml` and by ports `contract: credential_pool/1`.
  `blocks.contracts` reads only stems under `contracts/`, so it is no contract block. The second
  such file is `architectures/job_queue.contract.yaml`; `architectures/broken/` holds 4 more.
- The catalogue's `block:` is read against `pack.blocks` alone (`pack.rs` `names`, `model.rs`
  `by_name`), so `credential_pool` and `model_endpoint` count as planned blocks
  (`planned_blocks: 2`). The site draws a planned block slate in group "planned", and the planned
  row replaces `model_endpoint`'s contract row (violet, layer 1).

## Decisions (2026-11-29)

- D207: `blocks.contracts` gains `also: [<glob>, ...]` (globs relative to the pack directory) and
  `strip: <suffix>`. Every `.yaml` or `.yml` file a glob matches is a contract block named by its
  stem with `strip` removed from the end, under the same rules as the files under `path`
  (dedupe against `blocks`, the domain rule, the layer). A glob that leaves the pack refuses it.
  `packs/cloudspec.yaml` declares `also: [architectures/*.contract.yaml]`, `strip: .contract`;
  not `broken/`.
- D208: a KPI row's `block:` is known when it names a block or a contract block: planned blocks
  are counted against both, in `pack check` and in the site. This replaces "a KPI row reads the
  first alone" for the planned count.
- No pack word in the code.

## Scope

`crates/metaspec-core/src/manifest.rs` (`Contracts`), `crates/metaspec-core/src/pack.rs`
(`read_contracts`, `contract_stems`, the planned count), `crates/metaspec-core/src/model.rs`
(`by_name` or the planned set), `crates/metaspec-docs/src/site.rs` (the planned rows),
`schema/metaspec-pack-1.schema.json`, `packs/cloudspec.yaml`, tests, `design/metaspec.md`,
`CHANGELOG.md`, `scripts/acceptance.d/cloudspec-contract-blocks.sh`. Collides with
story:dropped-keys-findings only in `manifest.rs` (another struct), `packs/cloudspec.yaml`,
`CHANGELOG.md` and `design/metaspec.md`.

## Acceptance

On cloudspec main 7cc0c24 or later:

- `contracts:unknown_colour` reads 0.
- `contracts:also`: contract blocks from `also` equal the `architectures/*.contract.yaml` files
  (2 at 7cc0c24), and none from `architectures/broken/`.
- `contracts:planned`: `pack check --json` `planned_blocks` equals the catalogue's block words
  that are neither a block nor a contract block (0 at 7cc0c24, 2 before).
- `contracts:kpi-contract-rows`: the site rows of `credential_pool` and `model_endpoint` are in
  the contract layer's group with its colour.
- Every other cloudspec row stays equal on 7cc0c24 and on e48329b.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D212: D208 covers the quality measure `planned` too: it counts a KPI row's block against blocks
  and contract blocks; `coverage.blocks` is unchanged. A quality report's `source_digest` reads
  the contract blocks when a pack has any (row `contracts:quality-planned`).
