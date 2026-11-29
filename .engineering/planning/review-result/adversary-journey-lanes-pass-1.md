---
format: aep.planning-md/3
id: review-result:adversary-journey-lanes-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:journey-lanes
relations:
- reviews: story:journey-lanes
revision: 1
---
# aep:adversary, pass 1, story:journey-lanes


unit: story:journey-lanes, the uncommitted working tree of its unit on base 543fd63
verdict: NEEDS-CHANGE
cases: executed 623→625, red 2
origin: introduced 4 / pre-existing 0 / undecided 0

Cases added:
- `crates/metaspec-core/tests/cases/sequences_adversary.rs`, `lane_adversary_extending_manifest_binding_no_inherited_list_maps_is_refused` (red): a copy of `fixtures/extends` whose extending class binds `sequences.findings.by: zz_trip` while its inherited tool maps no fields; expected `manifest_invalid`, got no refusal.
- same file, `lane_adversary_a_step_whose_carries_no_link_has_names_no_link` (red): the only link is `l1->b1:flow` and the step is `l1->b1:drain`; expected no link, got `l1->b1:flow`.
- `scripts/acceptance.d/cloudspec-lanes-key.sh`: `lanes:key-documents` and `lanes:key-journeys` read cloudspec's key `journeys` with yq from its files; green with the real manifest (5 = 5, "8 20" = "8 20"), red with a manifest copy whose `sequences.at` is misnamed.

Suite: 625 run, 623 passed, 2 failed.

Findings:
1. `crates/metaspec-core/src/manifest.rs:1003`: `sequence_issues` skips a manifest that inherits its tool through `extends`, and nothing in `pack.rs` checks it at load, so an extending pack with a misnamed binding is taken and no finding binds.
2. `crates/metaspec-core/src/graph.rs:151`: a step whose `carries` matches no link falls back to a link of another `carries` between the same ends; cloudspec's own rule calls a step matching no link or several links `journey_broken`. 0 of 20 steps at cloudspec 7a52ba1 reach it.
3. `scripts/acceptance.d/cloudspec-lanes.sh:45` and `dropped-keys-findings.sh:49`: the rows take `sequences.at` from the manifest under test; with it misnamed, ten rows pass at 0 = 0 or 14 = 14 and only `lanes:findings` fails.
4. `crates/metaspec-layout/src/lanes.rs:228` against `cloudspec-lanes.sh:154`: a sequence without a start is titled without the start segment while the row expects `<name> · ? · `; unreachable on valid cloudspec architectures.

Attacked and not broken: same `from->to` twice, ids with `#n`, steps naming only added links, paths that do not chain, findings binding to their own lane and first box only, `fields` pointer edge cases, the scene sentence on every non-lanes page, `unread:ignore`, the UI drawing a lanes scene, all 18 cloudspec rows with the real manifest. Not tried: search or score files over a document with sequences.

```findings
[
{"file":"crates/metaspec-core/src/manifest.rs","line":1003,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a manifest that inherits its tool through extends is never checked for sequences.findings names its finding lists do not map, although D218, the pack schema and the code comment promise a manifest_invalid refusal at load"},
{"file":"crates/metaspec-core/src/graph.rs","line":151,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"steps_of resolves a from->to:carries step whose carries no link has to a link of another carries, where cloudspec's own grammar calls it no link (journey_broken), so the lane draws a solid edge with the wrong label and sequence_unknown_step stays silent"},
{"file":"scripts/acceptance.d/cloudspec-lanes.sh","line":45,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"with sequences.at misnamed in the manifest under test, lanes:scenes, sequences, one-band-per-journey, links, within-bound, broken and unread:keys, named, ignore, sequences all pass at 0=0 (only lanes:findings fails), because their wants take the key from the manifest instead of from cloudspec's files"},
{"file":"crates/metaspec-layout/src/lanes.rs","line":228,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a sequence without a start is titled without a start segment while cloudspec-lanes.sh:154 expects \"<name> · ? · \", unreachable on valid cloudspec architectures"}
]
```
