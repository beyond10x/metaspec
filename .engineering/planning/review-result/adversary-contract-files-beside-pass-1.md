---
format: aep.planning-md/3
id: review-result:adversary-contract-files-beside-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:contract-files-beside
relations:
- reviews: story:contract-files-beside
revision: 1
---
# aep:adversary, pass 1, story:contract-files-beside


unit: story:contract-files-beside, uncommitted working tree on b96a1f5 in its unit worktree
verdict: CONFIRMED
cases: executed 573→574, red 1 (plus 1 acceptance row, red on cloudspec 7cc0c24)
origin: introduced 1 / pre-existing 0 / undecided 0

Cases added:
- `crates/metaspec-core/tests/cases/contract_files_beside_adversary.rs`, test `contract_files_beside_adversary_the_planned_measure_counts_no_kpi_of_a_contract_block`: on scratch copies of each fixture pack, one contract under `path`, one matched by `also` with `strip`, and three KPI rows naming them and an unknown word. Asserts the quality measure `planned` has only the unknown word's row behind it. Red: left ["zz_kpi_path", "zz_kpi_beside", "zz_kpi_none"], right ["zz_kpi_none"].
- `scripts/acceptance.d/cloudspec-quality-planned.sh`, row `contracts:quality-planned`: the ids behind `planned` from `metaspec quality kpis cloudspec --json` against the KPI rows whose block is neither a domain of `blocks/system.yaml` nor a contract file. Red at 7cc0c24 (25 against 0), green at e48329b.

Suite: 574 run, 573 passed, 1 failed.

Finding 1: `crates/metaspec-core/src/quality/kpis/catalogue_measures.rs:49`: the measure `planned` still checks KPI rows against `pack.blocks` only. On cloudspec 7cc0c24 `pack check --json` gives `planned_blocks` 0 while `quality kpis --json` gives `planned` 25 (12 `credential_pool` rows, 13 `model_endpoint` rows). This breaks the contract of `scripts/acceptance.d/kpi-quality-catalogue-shape.sh:11-15`, whose rows run only on packs without contracts. Fix: chain `pack.contracts` into the name set for `planned`, reword its `how`, add `pack.contracts` to `source_digest`, update the design.

Attacked and could not break: globs with `..` or a leading slash, symlinks out of the pack, directory and non-YAML matches, `strip` leaving an empty stem or applied to `path` files, stem collisions between `also`, `path`, block names and domains, `also` without `path`, `extends`, `pack words`, the presentation table, the KPI page, the site, the UI, search scores, trust digests, the new acceptance rows on broken variants.

```findings
[
{"file":"crates/metaspec-core/src/quality/kpis/catalogue_measures.rs","line":49,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the quality measure planned still checks KPI rows against pack.blocks alone, so on cloudspec 7cc0c24 it reports 25 planned KPIs while pack check reports 0 planned blocks, against D208 and the existing quality:planned-kpis/planned-blocks contract"}
]
```
