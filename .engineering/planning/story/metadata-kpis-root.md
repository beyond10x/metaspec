---
format: aep.planning-md/3
id: story:metadata-kpis-root
kind: story
status: draft
title: The metadata acceptance reads inherited KPI catalogues
revision: 1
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

## Acceptance

1. On a pack that inherits its KPI catalogues, `quality:metadata.kpis` of the acceptance equals
   `metadata.kpis` of `metaspec quality spec`, share and names behind.
2. On the five current packs the rows do not change.
