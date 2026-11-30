---
format: aep.planning-md/3
id: story:metadata-kpis-root
kind: story
status: implemented
title: The metadata acceptance reads inherited KPI catalogues
relations:
- decomposes: epic:spec-quality
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: crates/metaspec-core/tests/cases/quality/metadata.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: cited
  path: fixtures/extends
- confidence: cited
  path: scripts/acceptance.d/spec-quality-metadata.sh
- confidence: cited
  path: scripts/spec-quality-metadata-extends.adversary.test.sh
revision: 12
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 8}
- {from: "proposed", to: "active", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T11:57:41Z", actor: "human:operator", revision: 12, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The metadata acceptance reads inherited KPI catalogues

## Context

Filed 2026-11-30 from the fix round of story:spec-quality-metadata (pre-existing, not built there).
`scripts/acceptance.d/spec-quality-metadata.sh` reads a pack's KPI catalogues from the pack's own
directory. `metaspec quality spec` reads them from `kpis_root`, which is the base pack's directory
when a pack inherits its catalogues. No current pack inherits them, so the two agree today.

## Need

- The acceptance row `quality:metadata.kpis` reads the catalogues from the directory the code
  reads (`kpis_root`).
- A fixture case where a pack inherits its catalogues shows the code and the acceptance agree.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `scripts/acceptance.d/spec-quality-metadata.sh` — cited. The Rust side already reads the base's rows: `metadata.rs:301-324` reads `pack.kpis`, which `pack.rs:601-626` loads from `kpis_place.root`, and `pack.rs:72` (`kpis_root`) gives the base directory when inherited (`pack.rs:296,342-344`).
- **Files:** `scripts/acceptance.d/spec-quality-metadata.sh:255-263` (`yq -e '.kpis' "$md_manifest"`, `md_kdir=$md_dir`, `"$md_kdir/$md_k"`) — cited
- **Files:** `scripts/acceptance.d/spec-quality-metadata.sh:204-232` (`md_metadata` passes only `--manifest`/`--pack`, with no `--extends` or `--base-pack`) and `:223-224` (`md_blocks` read from the extending manifest) — cited
- **Files:** `scripts/acceptance.d/spec-quality-metadata.sh:289-294` (the call list, where a case for the extending pack is added) — cited
- **Fixture:** `fixtures/extends/` (base `lantern`, extending `workshop`, manifests in `fixtures/extends/manifests/`) already exists and is read, not changed. `workshop`'s manifest has no `blocks`, `kpis` or `tool`. `fixtures/extends/lantern/kpis/catalogue.yaml` holds 2 rows without `how`, and `fixtures/extends/workshop/kpis/own.yaml` is a decoy that the manifest never names — cited
- **Symbols:** `Pack::kpis_root`, `Inherited.kpis`, `PackArgs.extends`, `PackArgs.base_pack` (`crates/metaspec/src/main.rs:240-247`) — cited
- **Also likely:** `crates/metaspec-core/tests/cases/quality/metadata.rs` (one Rust case: `metadata.kpis` of the extending pair equals the base catalogue's ids and `#n` names) — inferred, the story asks only for a fixture case in the acceptance
- **Also likely:** `design/metaspec.md` and `CHANGELOG.md` — inferred
- **Documents:** none
- **Confidence:** high for the script, medium for the fixture wiring (the `--extends` path through `pack check` and the `ess` compile of lantern's blocks are not read)
- **Would collide with:** any unit editing `spec-quality-metadata.sh`, or `scripts/acceptance.sh` if the new case adds a `check` call there. Also any unit that appends a decision to `design/metaspec.md` or an entry to `CHANGELOG.md`.
- **Safety fact:** the five current packs keep their rows because none has an `extends:` line (grep of `packs/*.yaml` and `fixtures/manifests/*.yaml` finds none). The added branch runs only when the manifest omits `kpis`, so the own-catalogue path at `:255-263` is untouched. Proof is at level 2, unproven.

## Decisions

Taken on their defaults on 2026-11-30 by the coordinator; numbered D625 to D629 in
`design/metaspec.md`.

- D1: the metadata acceptance resolves both `kpis` and `blocks` from the base manifest when the
  extending manifest omits them.
- D2: the fixture is `fixtures/extends` (base `lantern`, extending `workshop`), unchanged; the
  agreement is carried by the names behind (`wick_burn_hours`, `flame_flicker_count`) against the
  decoy catalogue the manifest never names.
- D3: the extending case runs `pack check --json` itself inside `spec-quality-metadata.sh`;
  `scripts/acceptance.sh` is not edited, and nothing goes under `fixtures/manifests/`.
- D4: one Rust case pins `metadata.kpis` of the extending pair to the base catalogue's ids.

## Acceptance

1. On a pack that inherits its KPI catalogues, `quality:metadata.kpis` of the acceptance equals
   `metadata.kpis` of `metaspec quality spec`, share and names behind.
2. On the five current packs the rows do not change.
## Decisions in delivery (2026-11-30)

- D625 to D629 as decided; one Rust case pins the base rows (0.13 s); harbor and orchard rows unchanged; quality:metadata-report reads "-" in the unit tree only (ajv not installed there).
- Adversary pass 1: two pre-existing INFEASIBLE script disagreements (twice-named catalogue, path with a space); fixed by D630 (paths read per line) and D631 (each resolved path once); D632 the adversary script test stays in check:scripts.
- Fix round: also md_files read per line, deduplicated, names as paths::shown; adversary script test grew to 15 scenarios, about 18 s. Left: exclude globs where * matches / in the script (no pack reaches it).
