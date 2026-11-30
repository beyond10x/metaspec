---
format: aep.planning-md/3
id: story:spec-quality-tunability
kind: story
status: implemented
title: metaspec quality spec reports how much a pack offers to optimize
relations:
- decomposes: epic:spec-quality
- depends_on: story:quality-ratchet
- depends_on: story:spec-quality-static
- depends_on: story:quality-catalogue
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/quality
- confidence: cited
  path: crates/metaspec-core/src/search/run.rs
- confidence: cited
  path: crates/metaspec-core/src/search/space.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/quality
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_space_adversary.rs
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
  path: quality/baselines
- confidence: cited
  path: schema/metaspec-quality-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/spec-quality-tunability.sh
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T21:26:59Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T21:27:00Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:36Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# metaspec quality spec reports how much a pack offers to optimize

## Context

`initiative:measure-quality`, `epic:spec-quality`. The owner asked for a measure of how much a
pack offers to optimize.

What a search varies is declared in documents only: a `parts-links/1` document marks a place
`{ value, vary }`, `vary` a list or `{ min, max, step }` (design "Decided: shared search"). The
manifest names no dimension: it has no search, space or variants section, `search` is not a verb of
the manifest, and a search needs only `tool.verbs.check` (L3). `batch.limit` and `simulate.args`
are not dimensions. `metaspec_core::search::space::Space::read` is the one function that turns a
document into its places (`space.rs:89`), `Space::size` the points (`space.rs:145`) and
`Space::ignored` the marks a search passes over (malformed `vary`, a mark in a link's `from`, `to`
or `carries`, a second place at a path already taken). All of it is countable without running the
tool.

Not countable without a run: which dimension reaches a KPI (see Open).

## Decisions

- P1. Source: the measure calls `Space::read` on every `parts-links/1` document of the pack, with the
  manifest's `blocks.fields()` and `blocks.aliases`, exactly as `search::run` does
  (`run.rs:236`). Measure and search cannot disagree. No manifest key, no YAML read of its own.
- P2. Four rows of the question `specification`:
  `tunability.dimensions` (count, higher_is_better): marked places over all documents;
  `tunability.documents` (share, higher_is_better): documents with at least one place over
  `parts-links/1` documents;
  `tunability.space` (count, higher_is_better): the sum over documents with a place of
  `Space::size` (points, the original included), saturating at u64::MAX;
  `tunability.ignored` (count, lower_is_better): `Space::ignored` over all documents, with the
  reason.
- P3. Direction: more dimensions, more documents with places and a wider space count as better, so
  the ratchet only forbids a pack losing what it offers. No row sets `gate`; no threshold is
  invented. Reversible: one catalogue field per row.
- P4. Documents: every class of shape `parts-links/1`, broken examples included (no class flag
  exists, and a pack word may not be read). `records/1` classes and documents whose value is not a
  mapping take no part. Cloudspec's 96 broken architectures lower its `tunability.documents`; that
  is the reading, not a defect.
- P5. Gaps (never a silent zero): a manifest without `tool.verbs.check` makes all four rows gaps,
  `needs: L3`; a manifest with no `parts-links/1` class makes all four gaps, `needs: L2`. A pack
  with documents and no mark scores 0 on dimensions and space, a true zero.
- P6. Behind, names never blank:
  `tunability.dimensions`: kind `place`, `<document>#<subject>:<path>` (subject as `Place::subject`,
  `part:<name>`, `link:<id>` or `document`), one per place, naming `<n> values`;
  `tunability.documents`: kind `document`, the documents without a place;
  `tunability.space`: kind `document`, `<document> <points>`;
  `tunability.ignored`: kind `place`, `<document>#<subject>:<path> <reason>`.
  `place` is added to the enum of `behind.kind` in `schema/metaspec-quality-1.schema.json`.
- P7. Rows land `status: measured`. The function and the rows land in one change, and the registry
  check refuses `measured` without a built function, so it proves them. This is an exception to
  `story:quality-catalogue` ("only `story:spec-quality-self` sets `measured`"); it avoids a second
  writer of the status column. `story:spec-quality-self` gains `depends_on` this story.
- P8. Reach of a KPI is not in v1: a proxy through a part's block would guess. Follow-up named: a
  `slow`-lane measure over a `metaspec-result/1` (a dimension whose single-edit variants change a
  KPI value). Not started here.
- P9. Order: after `story:quality-ratchet` and before `story:spec-quality-metadata`, which edits
  the same five shared files.

## Scope

- `crates/metaspec-core/src/quality/spec/tunability.rs`: `MODULE`, `built`, `measure` for the four ids.
- Four rows in `kpis/catalogue.yaml`, after `drift` (block `quality`, measure `specification`,
  `modes: {}`, `reads: []`, `status: measured`, no `gate`):
  | id | unit | direction | summary |
  |---|---|---|---|
  | `tunability.dimensions` | count | higher_is_better | Places of the pack's documents a search may vary. |
  | `tunability.documents` | share | higher_is_better | Share of the pack's `parts-links/1` documents that mark at least one place. |
  | `tunability.space` | count | higher_is_better | Points of the spaces of the pack's documents, summed. |
  | `tunability.ignored` | count | lower_is_better | Marks a search passes over, with the reason. |

  `how`: each row says it is read with `Space::read` over the documents of the classes of shape
  `parts-links/1`, and names the quantity (places; documents with a place over documents; the sum
  of `Space::size`; `Space::ignored`).
- Registry: `use` line and four `REGISTRY` entries (`registry.rs:15`, `registry.rs:64`);
  `pub mod tunability;` in `quality/spec/mod.rs`.
- Tests: `catalogue.rs` id list and counts (40 to 44, specification 30 to 34), `kpis.rs:101` and the
  `REGISTRY.len()` assertion (40 to 44), `mod tunability;` in `tests/cases/quality/mod.rs`.
- `schema/metaspec-quality-1.schema.json`: `place` in the enum of `behind.kind` (line 57).
- `design/metaspec.md`: one "Decided" paragraph with P1 to P9.
- Test cases in `tests/cases/quality/tunability.rs` on harbor and orchard, measured on the test's
  own copy: one mark in a part, one in a link field, one with a malformed `vary`, one in a link's
  `to`, one repeated path. They count 2 dimensions and 3 ignored with their reasons (amended in delivery: 2 + 3 covers the five marks, D430), and the point
  product of the space. A manifest without `check` gives gaps at L3. A copy with the mark removed
  gives 0.
- Goldens `fixtures/expected/{harbor,orchard}/quality/tunability.*.json`, one per measure.
- Acceptance row file `scripts/acceptance.d/spec-quality-tunability.sh`.
- Baselines `quality/baselines/{harbor,orchard,orgspec,agenticspec}/tunability.*.json`, written by
  its first acceptance run (`story:quality-ratchet`).

## Surfaces

- new: `crates/metaspec-core/src/quality/spec/tunability.rs`,
  `crates/metaspec-core/tests/cases/quality/tunability.rs`,
  `fixtures/expected/{harbor,orchard}/quality/tunability.{dimensions,documents,space,ignored}.json`,
  `scripts/acceptance.d/spec-quality-tunability.sh`, `quality/baselines/<pack>/tunability.*.json`
- one to few lines each: `kpis/catalogue.yaml`, `crates/metaspec-core/src/quality/registry.rs`,
  `crates/metaspec-core/src/quality/spec/mod.rs`, `crates/metaspec-core/tests/cases/quality/mod.rs`,
  `crates/metaspec-core/tests/cases/quality/catalogue.rs`,
  `crates/metaspec-core/tests/cases/quality/kpis.rs`,
  `schema/metaspec-quality-1.schema.json`, `design/metaspec.md`
- read only: `crates/metaspec-core/src/search/space.rs`, `crates/metaspec-core/src/graph.rs`

## Shared files

`kpis/catalogue.yaml`, `registry.rs`, `catalogue.rs`, `kpis.rs`, the schema enum and the two `mod`
files are also edited by `story:spec-quality-metadata`, which therefore depends on this story.
`kpis/catalogue.yaml` is also written by `story:spec-quality-self` (status column).

## Constraints

- Every measure runs through the manifest for every pack; what a pack cannot supply is a gap
  naming the missing input. No word of a pack under `crates/` (`scripts/check-vocabulary.sh`). No
  Python.
- Tests use the fixture packs; no `ess` synthesis, no tool run, no network. A test is killed at
  60 s and the test step ends within 120 s; a pool job ends within 10 minutes (`slot --timeout`,
  at most 30m). A test over 5 s is named with its time in the report.
- The measure runs no tool and no `ess`; time `quality spec` on orgspec before and after and name
  a jump.

## Open

- `tunability.reach` (see P8). Whether a space is "wide enough" is a threshold nobody has set; the
  ratchet holds the first value.

## Acceptance

`task acceptance -- <orgspec-dir> <agenticspec-dir> <cloudspec-dir>` exits 0 with rows showing
`metaspec quality spec --json` for harbor, orchard, orgspec, agenticspec and cloudspec valid
against the schema, the four tunability readings equal to the wants below, each read from the pack
files with `yq` and `jq` and not from metaspec: the documents are those `metaspec pack check
--json` lists for the classes of shape `parts-links/1`, a place is a mapping of exactly `value` and
`vary` (`yq '[.. | select(tag == "!!map" and length == 2 and has("value") and has("vary"))] |
length'`), a space is the product of the range lengths of a document's places (a list: its distinct
values plus `value`; `{min,max,step}`: `floor((max-min)/step)+1`), and `dimensions + ignored`
equals the `yq` count. Today:

| pack | dimensions | documents | space | ignored |
|---|---|---|---|---|
| harbor | 1 | 1/6 = 0.1667 | 3 | 0 |
| orchard | 1 | 1/1 = 1 | 3 | 0 |
| orgspec | 8 | 3/8 = 0.375 | 201 | 0 |
| agenticspec | 23 | 7/13 = 0.5385 | 1125 | 0 |
| cloudspec | 2 | 1/117 = 0.0085 | 12 | 0 |

Per document: orgspec 99, 18, 84; agenticspec 27, 72, 18, 108, 24, 12, 864; cloudspec 12. Packs
move: the wants are re-read from the checkouts each run. Every value is held by the ratchet against
its committed baseline, and `quality.html` names all four rows.

Accepted 2026-11-29 by the coordinator on the owner's request, P1 to P9 as proposed.

## Decisions in delivery (2026-11-30)

- The adversary's cases in `tunability_adversary.rs` stay: they catch three mutants the story's own
  tests passed.
- The story's "2 ignored" is amended to 3: two places and three passed-over marks cover its five
  test marks (D430).
- D432: a mark nested inside a mark is passed over with its reason, so every mark is a place or
  ignored.
- D433: a document whose space is too large to search is passed over, not counted as offered.
- D434: the acceptance oracle counts range points in integers scaled to the decimals.
