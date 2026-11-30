---
format: aep.planning-md/3
id: story:spec-quality-metadata
kind: story
status: implemented
title: metaspec quality spec reports whether a pack carries meaningful metadata
relations:
- decomposes: epic:spec-quality
- depends_on: story:quality-ratchet
- depends_on: story:spec-quality-tunability
- depends_on: story:spec-quality-static
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/quality
- confidence: cited
  path: crates/metaspec-core/tests/cases
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected/harbor/pages/quality.html
- confidence: cited
  path: fixtures/expected/harbor/quality
- confidence: cited
  path: fixtures/expected/orchard/pages/quality.html
- confidence: cited
  path: fixtures/expected/orchard/quality
- confidence: cited
  path: fixtures/quality-reports/harbor/spec.json
- confidence: cited
  path: fixtures/quality-reports/orchard/spec.json
- confidence: cited
  path: kpis/catalogue.yaml
- confidence: cited
  path: packs/orgspec.yaml
- confidence: cited
  path: quality/baselines
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-quality-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/spec-quality-metadata.sh
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:27:00Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:27:00Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:42Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# metaspec quality spec reports whether a pack carries meaningful metadata

## Context

`initiative:measure-quality`, `epic:spec-quality`. The owner asked whether a pack carries meaningful
metadata.

Where a description lives:
- ESS compiled model (`ess specify compile --format json`, loaded as `Pack.model`): `naming.summary`
  on domains, entities, commands, events, types and entity fields. There is no `description` and no
  `refs`. Errors carry `summary` (ESS requires it, so it never discriminates). Views, actors and
  the `.State` types an entity's `state_type` names are derived; lifecycle state and transition
  summaries are dropped by the compile.
- Documents: a top-level `summary`, read by the graph and shown as the page lede.
- Parts and links: no neutral key. The packs write `summary` (cloudspec) or `purpose` (orgspec);
  agenticspec writes none.
- KPI rows: shared columns `summary` and `how`. `unit`, direction, modes and gate are
  `completeness.fields`.
- Manifest: titles are required by the schema, so a measure would be 1 by construction.

## Decisions

- P1. Blocks and declarations are read from `Pack.model`, which pack loading already holds: no new
  `ess` call, no synthesis, no cache, no YAML read of the blocks. A `#` comment is not metadata:
  the compile drops it.
- P2. Meaningful: a text that is not blank after trimming and whose letters and digits are not
  those of the declaration's own short name (a summary that repeats the name is not a
  description). Placeholders and length are not judged: no real pack has one (checked: 0 short, 0
  placeholder, 0 equal to its name).
- P3. Seven rows of the question `specification`, all share, higher_is_better, a share over
  nothing a gap:
  `metadata.blocks`: domains of the pack (the compiled domains);
  `metadata.declarations`: entities, commands, events and authored types (types other than an
  entity's `state_type`);
  `metadata.fields`: entity fields (`<entity>.<field>`);
  `metadata.documents`: documents of every class whose value is a mapping, with a top-level
  `summary`;
  `metadata.parts`, `metadata.links`: parts and links of `parts-links/1` documents with a
  description field (P4);
  `metadata.kpis`: KPI rows with both `summary` and `how`.
  Left out, and why: errors, views, actors, state types, lifecycle states and transitions, command
  inputs, event fields, entity identity fields, manifest titles.
- P4. The description field of parts and links is declared by the manifest: a new optional
  `describe: [field, ...]` on a document class (`metaspec-pack/1`, version unchanged). The first
  listed field a part or link holds as a non-blank text is its description. Absent: `[summary,
  description]`. `packs/orgspec.yaml` gains `describe: [purpose]`; the others keep the default.
  Alternative without the key: orgspec parts read 0/177, which says nothing about orgspec.
  Reversible: drop the key.
- P5. Gaps: `metadata.kpis` with no `kpis` section, `needs: L1`; `metadata.documents`,
  `metadata.parts`, `metadata.links` with no document class, `needs: L2`; `metadata.links` with no
  link, and `metadata.parts` with no part, a share over nothing.
- P6. Behind: the items without a description, every one, no cap (a cap hides what the pack's owner
  must fix). Kinds: `block`, `declaration` (qualified name as compiled), `field`, `document`
  (path), `part` and `link` (`<document>#<name>`, link by its id), `kpi`. `declaration`, `field`,
  `part` and `link` are added to the enum of `behind.kind` in
  `schema/metaspec-quality-1.schema.json`.
- P7. The question is `specification`, as asked. `metadata.kpis` could sit in `kpi_catalogue` beside
  `completeness.fields` (one column of one row); the fields read are disjoint. Reversible.
- P8. Rows land `status: measured` (the reason of P7 of `story:spec-quality-tunability`).
  `story:spec-quality-self` gains `depends_on` this story.
- P9. Order: after `story:spec-quality-tunability` (shared files) and after `story:quality-ratchet`.

## Scope

- `crates/metaspec-core/src/quality/spec/metadata.rs`: `MODULE`, `built`, `measure` for the seven ids.
  Parts and links come from `graph::read_with_aliases` (`Part.fields`, `Link.fields`; links
  without `added_by`).
- Manifest: `describe` on `DocumentClass` (`manifest.rs:239`, `#[serde(default)]`, validated as a
  non-empty list of non-blank names without repeats, refused with `manifest_invalid`) and on
  `$defs/document_class` of `schema/metaspec-pack-1.schema.json` (line 471); `packs/orgspec.yaml`
  gains `describe: [purpose]`; a test case for both sides (a manifest with and without the key).
- Seven rows in `kpis/catalogue.yaml` after the tunability rows (block `quality`, measure
  `specification`, `unit: share`, `direction: higher_is_better`, `modes: {}`, `reads: []`, `status:
  measured`, no `gate`): `metadata.blocks`, `metadata.declarations`, `metadata.fields`,
  `metadata.documents`, `metadata.parts`, `metadata.links`, `metadata.kpis`. `summary` and `how`
  state the denominator and the P2 rule.
- Registry: `use` line and seven `REGISTRY` entries; `pub mod metadata;` in `quality/spec/mod.rs`.
- Tests: `catalogue.rs` id list and counts (44 to 51, specification 34 to 41), `kpis.rs:101` and
  `REGISTRY.len()` (44 to 51), `mod metadata;`.
- Schema: four values in the enum of `behind.kind` (line 57).
- `design/metaspec.md`: one "Decided" paragraph with P1 to P9.
- Test cases in `tests/cases/quality/metadata.rs` on harbor and orchard, measured on the test's own
  copy. The copy adds a summary to one entity, one field, one command, one event, one type, one
  KPI (summary and `how`) and one part and link; one blank summary and one summary equal to its
  name. The test names each undescribed item behind. A copy with `describe` set and one without
  differ. A manifest without `kpis` gives a gap at L1.
- Goldens `fixtures/expected/{harbor,orchard}/quality/metadata.*.json` (14 files).
- Acceptance row file `scripts/acceptance.d/spec-quality-metadata.sh`.
- Baselines `quality/baselines/{harbor,orchard,orgspec,agenticspec}/metadata.*.json`.

## Surfaces

- new: `crates/metaspec-core/src/quality/spec/metadata.rs`,
  `crates/metaspec-core/tests/cases/quality/metadata.rs`,
  `fixtures/expected/{harbor,orchard}/quality/metadata.*.json`,
  `scripts/acceptance.d/spec-quality-metadata.sh`, `quality/baselines/<pack>/metadata.*.json`
- few lines each: `kpis/catalogue.yaml`, `crates/metaspec-core/src/quality/registry.rs`,
  `crates/metaspec-core/src/quality/spec/mod.rs`, `crates/metaspec-core/src/manifest.rs`,
  `schema/metaspec-pack-1.schema.json`, `schema/metaspec-quality-1.schema.json`,
  `packs/orgspec.yaml`, `crates/metaspec-core/tests/cases/quality/{mod,catalogue,kpis}.rs`,
  `crates/metaspec-core/tests/cases/manifest.rs`, `design/metaspec.md`
- read only: `crates/metaspec-core/src/graph.rs`, `crates/metaspec-core/src/pack.rs`

## Shared files

The catalogue, registry, count tests and schema enum: see `story:spec-quality-tunability`.
`manifest.rs`, `schema/metaspec-pack-1.schema.json` and `packs/orgspec.yaml` are changed by any
story that adds a key to a document class or edits a held manifest.

## Constraints

As `story:spec-quality-tunability`. A manifest key's name is a word of metaspec's own format
(`describe`), so the vocabulary check leaves it out; `purpose` appears only in `packs/orgspec.yaml`.

## Open

- Placeholders ("TODO") and a minimum length are not judged. Whether a summary is true is the
  owner's.

## Acceptance

`task acceptance -- <orgspec-dir> <agenticspec-dir> <cloudspec-dir>` exits 0 with rows showing
`metaspec quality spec --json` for harbor, orchard, orgspec, agenticspec and cloudspec valid against
the schema, the seven metadata readings equal to wants read from the pack files, not from metaspec:
- Blocks, declarations and fields: `jq` over `ess specify compile --path . --format json` run in
  the blocks directory (`naming.summary` of the domains; of entities, commands, events and types
  that no entity names as `state_type`; of entity fields), with the P2 rule (`ascii_downcase |
  gsub("[^a-z0-9]"; "")` against the short name).
- Documents, parts, links: `yq` over the documents `metaspec pack check --json` lists, the field
  list read from the manifest's `describe` (default `summary`, `description`).
- KPIs: `yq` over the manifest's `kpis.path` files (`summary` and `how`).

Today (ess 0.99.14, which hands each pack's blocks to the release they pin):

| pack | blocks | declarations | fields | documents | parts | links | kpis |
|---|---|---|---|---|---|---|---|
| harbor | 5/5 | 0/24 | 0/7 | 7/7 | 0/30 | 0/17 | 0/4 |
| orchard | 6/6 | 0/30 | 0/9 | 2/2 | 0/6 | 0/5 | 0/3 |
| orgspec | 30/30 | 139/554 = 0.2509 | 70/374 = 0.1872 | 14/14 | 30/177 = 0.1695 | 0/174 | 111/111 |
| agenticspec | 24/24 | 190/659 = 0.2883 | 113/459 = 0.2462 | 13/13 | 0/90 | 0/88 | 172/172 |
| cloudspec | 22/22 | 89/938 = 0.0949 | 75/574 = 0.1307 | 122/122 | 17/580 = 0.0293 | 0/194 | 143/143 |

Orgspec parts with the default field list would read 0/177; the 30 come from `describe: [purpose]`.
Every value is held by the ratchet against its committed baseline, and `quality.html` names all
seven rows.

Accepted 2026-11-29 by the coordinator on the owner's request, P1 to P9 as proposed.

## Decisions in delivery (2026-11-30)

- D570 accepted: documents of an `expect: invalid` class are left out, as D416 does for KPI values.
- D574 accepted: the consumer values moved since the table; the measured ones stand.
- Three edits outside the scope are accepted: two report tests take every measured row, the quality page test escapes the name, one struct literal gains `describe: None`.
- D575: a number or boolean KPI id is read as its text (graph name_of).
- D576: a {value, vary} with an invalid vary is no text; the acceptance follows graph::marked.
- D577: a name with no ASCII letter or digit matches no text; non-ASCII repeats are a named gap.
- D578: the adversary cases stay; they kill 16 mutants the suite missed.
