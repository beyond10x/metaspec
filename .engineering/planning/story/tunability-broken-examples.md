---
format: aep.planning-md/3
id: story:tunability-broken-examples
kind: story
status: implemented
title: Tunability leaves out the documents of broken-example classes
relations:
- decomposes: epic:spec-quality
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/quality/spec/tunability.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/quality/mod.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/quality/tunability.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/quality/tunability_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/quality/tunability_broken_adversary.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected/harbor/pages/quality.html
- confidence: cited
  path: fixtures/expected/harbor/quality/tunability.documents.json
- confidence: cited
  path: fixtures/quality-reports/harbor/spec.json
- confidence: inferred
  path: kpis/catalogue.yaml
- confidence: cited
  path: quality/baselines/harbor/tunability.documents.json
- confidence: cited
  path: quality/baselines/orgspec/tunability.documents.json
- confidence: cited
  path: scripts/acceptance.d/spec-quality-tunability.sh
revision: 17
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 13}
- {from: "proposed", to: "active", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 14}
- {from: "active", to: "implemented", at: "2026-11-30T11:57:41Z", actor: "human:operator", revision: 17, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Tunability leaves out the documents of broken-example classes

## Context

Filed 2026-11-30 from the batch-36 gate. P4 of story:spec-quality-tunability counts every
document, broken examples included, because no class said it holds them. story:kpi-quality-values
added `expect: invalid` and the class `broken` (harbor `broken/no_quay.yaml`, orgspec
`organizations/broken/*.yaml`). `tunability.documents` moved from 1/6 to 1/7 on harbor and from 3/8
to 3/38 on orgspec. The baselines were taken again at those values. `metadata.*` (D570) and
alive, discrimination and redundancy (D416) already leave such documents out.

## Need

- `tunability.documents` and every other tunability share over documents leave out the documents
  of a class whose `expect` is `invalid`, as D570 does.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `crates/metaspec-core/src/quality/spec/tunability.rs` — cited, the only measure code that reads these documents
- **Files:** `crates/metaspec-core/src/quality/spec/tunability.rs:67-72` (the `classes` filter on `Shape::PartsLinks`, no `expect` test), `:73-78` (the all-classes-gone gap), `:110-123` (`DOCUMENTS`), module doc `:1-27` — cited
- **Files:** `scripts/acceptance.d/spec-quality-tunability.sh:116-120` (`st_documents` selects `shape == parts-links/1`), `:162-163` (`quality:tunability-listed` wants `pack check --json` documents per shape) — cited
- **Files:** `crates/metaspec-core/tests/cases/quality/tunability.rs:85` (`documents()` builds the wants from every parts-links document), `:167` (golden test), `crates/metaspec-core/tests/cases/quality/tunability_adversary.rs:59` and `:166` (the gap test, which asserts the gap text contains `parts-links/1`) — cited
- **Files (goldens):** `fixtures/expected/harbor/quality/tunability.documents.json` — cited. The value goes from 0.14285714285714285 (1/7) to 0.16666666666666666 (1/6), and `broken/no_quay.yaml` leaves `behind`. Written by `METASPEC_BLESS=1` (`tests/cases/quality/tunability.rs:8`).
- **Files (baselines):** `quality/baselines/harbor/tunability.documents.json` (0.14285714285714285 to 1/6) and `quality/baselines/orgspec/tunability.documents.json` (0.07894736842105263 to 0.375) — cited. No `expect: invalid` class exists in `fixtures/manifests/orchard.yaml` or `packs/agenticspec.yaml` (the grep finds only `fixtures/manifests/harbor.yaml:62` and `packs/orgspec.yaml:43`), so their baselines stay.
- **Symbols:** `Expect::Invalid`, `DocumentClass.expect`, `Outcome::share`, `Space::read` — cited. The filter pattern is `metadata.rs:188-195` (`classes()`), the same as D570.
- **Also likely:** `kpis/catalogue.yaml:458-459` (the `summary` and `how` of `tunability.documents` say "the documents of the classes of shape parts-links/1") — inferred. Only the embedded catalogue text changes, and no golden carries it (the grep for that phrase finds only the catalogue and a planning story).
- **Also likely:** `design/metaspec.md` (a new decision after D434, about line 2886) and `CHANGELOG.md` (`Unreleased`) — inferred
- **Documents:** none that stand alone; the story is code plus goldens
- **Confidence:** high — the story names the measure, and the metadata code and acceptance already apply the same rule
- **Would collide with:** any unit touching `quality/spec/tunability.rs`, `spec-quality-tunability.sh`, `tests/cases/quality/tunability*.rs`, or the harbor and orgspec tunability goldens and baselines. Also any unit that appends a decision to `design/metaspec.md` or an entry to `CHANGELOG.md`.
- **Safety fact:** `fixtures/expected/harbor/pages/quality.html` and `fixtures/quality-reports/harbor/spec.json` do not move, because the golden page is rendered from the recorded report and never from live output (`crates/metaspec/tests/main.rs:1867-1870`). The other three tunability measures keep their values because `fixtures/packs/harbor/broken/no_quay.yaml` contains no `vary` (grep count 0). The 64 files of orgspec's `organizations/broken/` also contain none, and that checkout is on this machine but is not the acceptance's input. `registry::source_digest` (`registry.rs:243`) covers pack sources, not code, so baseline digests stay. Proof is at level 2, unproven.

## Decisions

Taken on their defaults on 2026-11-30 by the coordinator; numbered D620 to D624 in
`design/metaspec.md`.

- D1: one filter at the top of the tunability measure leaves out classes whose `expect` is
  `invalid`, for all four tunability measures, as D570 does for metadata.
- D2: a manifest whose classes are all broken examples keeps the L2 gap; its text keeps
  `parts-links/1` and adds "apart from classes of broken examples".
- D3: the search still takes broken documents; the design decision says the measure counts a
  narrower set than the search may take.
- D4: the ratchet takes 1/6 (harbor) and 3/8 (orgspec) as better; no baseline is edited by hand.
- D5: `kpis/catalogue.yaml`'s summary and `how` of `tunability.documents` name the left-out
  classes.

## Acceptance

1. On harbor `tunability.documents` reads over 6 documents again, and on orgspec over 8.
2. A manifest whose only classes are `expect: invalid` gives the gap of a share over nothing.
3. The ratchet takes the new values as better or sets them again with a stated reason; no
   baseline is edited by hand.
## Decisions in delivery (2026-11-30)

- D620 to D624 as decided; D624 extended to the how of all four tunability rows, since D620 changes all four; the ratchet took harbor 1/6 and orgspec 3/8 as better.
- Adversary pass 1: D633 its case stays (pins the D621 gap text); D634 the acceptance expects the gap when no parts-links/1 class is left; D635 the recorded fixture reports and quality page move with the unit; D636 P1 amended.
