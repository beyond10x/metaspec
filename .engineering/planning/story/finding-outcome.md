---
format: aep.planning-md/3
id: story:finding-outcome
kind: story
status: implemented
title: A finding carries an outcome beyond pass and fail
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: inferred
  path: crates/metaspec-core/src/search/score.rs
- confidence: cited
  path: crates/metaspec-core/src/tool.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/finding_outcome.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/finding_outcome_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/trust.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/matrix.rs
- confidence: inferred
  path: crates/metaspec-layout/src/nests.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: cited
  path: crates/metaspec-layout/src/svg.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases
- confidence: inferred
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/tests/finding_outcome/mod.rs
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/topospec.yaml
- confidence: cited
  path: schema/metaspec-document-1.schema.json
- confidence: cited
  path: schema/metaspec-findings-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/dropped-keys-findings.sh
- confidence: cited
  path: spec/domains/checks.yaml
- confidence: cited
  path: spec/domains/packs.yaml
- confidence: cited
  path: web/ui/src/FindingsList.tsx
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/MatrixTable.tsx
- confidence: cited
  path: web/ui/src/text.ts
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/finding-outcome.test.tsx
- confidence: cited
  path: web/ui/test/pages.test.tsx
revision: 27
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 23}
- {from: "proposed", to: "active", at: "2026-11-30T08:34:59Z", actor: "human:operator", revision: 24}
- {from: "active", to: "implemented", at: "2026-11-30T11:57:44Z", actor: "human:operator", revision: 27, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A finding carries an outcome beyond pass and fail

## Context

Filed 2026-11-30 for an adopter whose check answers UNKNOWN (exit 3) and "excepted". `metaspec-findings/1` has no field for either; the adopter writes `not_run` and `gate: false` warnings meanwhile.

## Need

An optional key on a finding for an unknown or excepted outcome, read and shown without changing what /1 documents mean.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `crates/metaspec-core` (finding model and check adapter) with `schema/metaspec-findings-1.schema.json` — cited
- **Files:**
  - `schema/metaspec-findings-1.schema.json:23` (the `not_run` member this key sits beside; findings items are `additionalProperties:false`) — cited
  - `crates/metaspec-core/src/tool.rs:237` (`Finding`; `not_run: bool` at :246; `Findings`, `findings()` validation against the embedded schema) — cited
  - `crates/metaspec-core/src/adapter.rs:669,730,782` (`unread`, `not_run_findings`, `finding`: the three constructors; `read` at :565 sets `valid` at :585) — cited
  - `crates/metaspec-core/src/manifest.rs:1022,1070` (`CheckAdapter.not_run`, `NotRun`; `FindingList` is where a per-entry outcome would be read) — cited
  - `schema/metaspec-pack-1.schema.json:286` (`tool.verbs.check.not_run`; the `findings` item list above it is `additionalProperties:false`) — cited
  - `crates/metaspec-docs/src/document.rs:35,228` (`Row.not_run`, copied from the finding) — cited
  - `schema/metaspec-document-1.schema.json:45` (row `not_run`; rows are `additionalProperties:false`) — cited
  - `crates/metaspec-docs/src/documents.rs:1123,1277` (rules page: "not run" findings leave the breaking rules; pack-page count of rules broken) — cited
  - `web/ui/src/types.ts:400-408`, `web/ui/src/FindingsList.tsx:41` (`FindingRow`; gate cell reads "gate" / "not run" / "not gated") — cited
  - `packs/topospec.yaml` (`not_run.message` and `ignore: [.., verdict, ..]` carry the workaround) — cited
  - `spec/domains/packs.yaml:235,248` (`CheckAdapter.not_run`, `NotRun`) and `spec/domains/checks.yaml:158,370,540` (`Finding`, `RecordFinding`, `Findings` view): these hold no `not_run` today — cited
  - `design/metaspec.md:485-494` (adapter prose), `:2990-3000` (D-entry that added `not_run`), `CHANGELOG.md` — cited
- **Symbols:** `tool::Finding`, `tool::Findings`, `tool::findings`, `FINDINGS_FORMAT`, `adapter::not_run_findings`, `adapter::finding`, `adapter::unread`, `manifest::NotRun`, `manifest::FindingList`, `Gate`, `document::Row`, `documents::rules_page`, `FindingRow`, `FindingsList` — cited
- **Also likely:**
  - `crates/metaspec-layout/src/nests.rs:88` and 16 `crates/metaspec-layout/tests/cases/*.rs` — inferred: each builds `Finding { .. }` literals with `not_run: false`, so a new struct field breaks them unless the key is optional and every literal gets the new line.
  - `crates/metaspec-core/tests/cases/trust.rs:126` — inferred: same literal reason.
  - `crates/metaspec-core/src/search/score.rs:298` (`gated` counts `f.gate`), `crates/metaspec/src/page.rs:938`, `crates/metaspec-docs/src/document.rs:596` (`check_sentence`) — inferred: where a document answered "valid, UNKNOWN" would be shown, if the outcome is also shown per document.
- **Documents:** `design/metaspec.md` (adapter section and a new D-entry), `CHANGELOG.md` (Unreleased), `README.md` untouched — cited
- **Confidence:** high for the finding model, adapter, schemas, rules page and findings list (the `not_run` precedent names every file and the CHANGELOG lists them); medium for the manifest syntax (the story does not say how an adapter reads an outcome from the tool's answer)
- **Would collide with:** any unit touching `metaspec-core`'s `tool::Finding` or `adapter.rs` check path; `manifest.rs` / `metaspec-pack-1.schema.json` check adapter; `metaspec-docs` `documents.rs` rules page and `document.rs` rows; `web/ui` `FindingsList` / `types.ts`; `metaspec-layout` test literals of `Finding`; `design/metaspec.md` and `CHANGELOG.md` (every story edits them); `packs/topospec.yaml`
- **Safety fact:** `quality/` measures and `kpis/catalogue.yaml` do not read `tool::Finding`. `validity.refusals` and `validity.warnings` read `ess specify validate` output (`quality/spec/static_measures.rs:4-9`), and `values.rs` reads `check_pass.ran()` (`quality/kpis/values.rs:68-78`), which filters on `CheckState::Ran` only. So the quality measures and their baselines (`quality/baselines/*`) do not change. Step 2 (file:line), unproven: `git grep` over `quality/` found no `not_run`, `gate` or `findings` read.

## Decisions

Taken on their defaults on 2026-11-30 by the coordinator; numbered D610 to D619 in
`design/metaspec.md`. The operator's condition (2026-11-30): the change ships additive, or names
the break in the CHANGELOG and tells the consumer before the release.

- D1: the outcome lives on a finding; an adapter can emit a document-level finding with an
  outcome. A verdict row per document on the page and in the score is another story.
- D2: the key is `outcome`, optional, `enum ["unknown", "excepted"]`; absent is an ordinary
  finding. `not_run` stays as it is. The schema says `outcome` present implies `gate: false`.
- D3: an adapter reads it with `outcome: { at: <pointer in the entry>, map: { <text>: unknown |
  excepted } }` on a finding list and `outcome: unknown | excepted` on `not_run`; both optional.
- D4: the gate cell reads "unknown" or "excepted"; the rules page counts such findings in the
  "not run on" column, never among breaks; `valid` and the check sentence do not change.
- D5: additive to `metaspec-findings/1`, `metaspec-document/1` and `metaspec-pack/1`, the versions
  stay, as `not_run` was added. The CHANGELOG states that a metaspec built before it refuses a
  findings answer or a manifest that carries the key.
- D6: the ESS spec gains `not_run` and `outcome` on `checks.Finding`, `RecordFinding` and the
  `Findings` view, and `outcome` on `packs.FindingList` and `NotRun`. If its conformance step then
  breaks the 120 s budget, the spec change is dropped from the unit and named.
- D7: `packs/topospec.yaml` maps topospec's verdicts to the outcome and drops `verdict` from
  `ignore` and its long `not_run.message`.

## Acceptance

1. A findings answer with `outcome: unknown` or `excepted` validates against
   `metaspec-findings/1`; one with `outcome` and `gate: true` does not; every committed findings,
   document and pack file validates unchanged.
2. An adapter mapping reads the outcome from the tool's answer per entry and from `not_run`; the
   unread-members check counts the new pointer as read.
3. The rules page counts a finding with an outcome in "not run on" and never among the breaking
   rules; the findings list shows "unknown" or "excepted" in the gate cell.
4. With no outcome anywhere, every committed golden page, report and recorded answer is byte for
   byte as before.
5. `packs/topospec.yaml` reads topospec 4b30247's UNKNOWN as `outcome: unknown`; `pack check`
   stays L3, valid, no warnings.
6. `task check` is green within its budgets; the CHANGELOG names the refusal by an older metaspec.
## Decisions in delivery (2026-11-30)

- D610 to D619; D612 widens D3: not_run.outcome takes {at, map} relative to the result as well as a constant, so topospec verdict is read and D7 holds; a mapped outcome with gate true is a failed check (D611). ESS spec gained the Finding invariant (136 scenarios, step 15 s).
- Adversary pass 1: D637 a list with gate true and a constant outcome is refused; D638 refusal list names metaspec-result/1; D639 a graph mark of an outcome finding is titled with its outcome; D640 rules page labels outcome rules, sentence only when present; D641 dropped-keys acceptance patch applied, cases stay.
- Fix round: D639 also covers MatrixTable marks (same title); D640 list item reads "TS017 (unknown on 1 document)". Left: D617 CHANGELOG wording names "a document page's data" which no runtime reader validates.
