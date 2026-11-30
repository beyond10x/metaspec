---
format: aep.planning-md/3
id: review-result:adversary-finding-outcome-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:finding-outcome
relations:
- reviews: story:finding-outcome
revision: 1
---
# aep:adversary, pass 1, story:finding-outcome


adversary finding-outcome pass 1

unit: story:finding-outcome, uncommitted working tree of <worktree> on base 52d135a
verdict: CONFIRMED (contract-drift, note); one red case INFEASIBLE (note); no blocker
cases: executed 1051→1053, red 1
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 2 paths (directories; listed in part 6)
needs-coordinator: the unapplied patch `.../fo/patches/dropped-keys-outcome.patch` for `scripts/acceptance.d/dropped-keys-findings.sh`. I checked its yq expression on a scalar `outcome` and it gives no error (`["/s"]`), so it is safe to apply. Until it is applied, the script's pointer list and comment do not match `unread_members`. No behaviour changes, because the cloudspec manifest has no `outcome`.

## 1. Diff stat (my paths only; every other modified path is the implementor's)

```
 crates/metaspec-core/tests/cases/mod.rs | 2 ++      (one line of the two is mine: `mod finding_outcome_adversary;`)
?? crates/metaspec-core/tests/cases/finding_outcome_adversary.rs   (new, 57 lines)
```
Both are test files. I changed no implementation file.

## 2. Cases added (`crates/metaspec-core/tests/cases/finding_outcome_adversary.rs`)

- `finding_outcome_adversary_a_list_that_always_gates_and_always_has_an_outcome_is_refused`: a finding list with `gate: true` and a constant `outcome` (unknown or excepted) should be refused by `manifest::parse`. **RED.** Run alone:
```
FAIL [0.045s] metaspec-core::main cases::finding_outcome_adversary::finding_outcome_adversary_a_list_that_always_gates_and_always_has_an_outcome_is_refused
panicked at crates/metaspec-core/tests/cases/finding_outcome_adversary.rs:52:9:
gate: true with outcome: unknown on one list is accepted
Summary [0.054s] 2 tests run: 1 passed, 1 failed, 615 skipped
```
- `finding_outcome_adversary_a_map_key_written_as_a_yaml_number_or_boolean_reads_that_value`: a map written `{ 3: unknown, true: excepted }` with unquoted YAML keys parses, and answers 3 and true map to those outcomes. **GREEN** in the same run. No defect, kept as a regression case.

## 3. Suite (after the cases existed)

`cargo nextest run --workspace --locked` (through the slot shim): `Summary [115.524s] 1053 tests run: 1052 passed, 1 failed`. The only failure is my red case above. Exit 100. The 115 s is under host load; the implementor measured 52 s for 1051 tests (`pair-unit2.log`).
`slot task check:spec`: `136 scenarios: 136 passed, 0 known failing, 0 failed`, exit 0.

## 4. Findings

| file:line | verdict | origin | finding | what reaches it |
|---|---|---|---|---|
| crates/metaspec-core/tests/cases/finding_outcome_adversary.rs:52 (code: `schema/metaspec-pack-1.schema.json` finding list, `manifest::parse`) | INFEASIBLE | introduced | A list that always gates and always has an outcome is accepted. Under D611 every entry of it fails the check, so it cannot read any non-empty answer. Fix: an `if gate const true then not outcome` in the pack schema, or an issue in `parse`. | Only a manifest author writing it. No manifest in the tree does. |
| CHANGELOG.md:15, design/metaspec.md:4538 | CONFIRMED | introduced | The refusal list names "a findings answer, a document page's data or a manifest". An older metaspec also refuses a `metaspec-result/1` that holds a finding with an outcome, through `docs build --result`. | `crates/metaspec/src/docs.rs:34` reads a result; `crates/metaspec-core/src/search/result.rs:288-293` checks each score's findings against findings-1; the base schema closes finding items. |
| crates/metaspec-layout/src/svg.rs:387, web/ui/src/GraphView.tsx:497 | CONFIRMED | introduced | A drawn finding with an outcome is labelled "(not gated)" on the graph mark, while the gate cell reads "unknown" or "excepted". The two views of one finding disagree. D615/D616 do not cover the marks. | A finding list whose subject is a part, e.g. topospec's TS017 warnings when evidence is given. Through the committed manifest, only with evidence. |
| crates/metaspec-docs/src/documents.rs:1124,1209 | CONFIRMED | introduced | The rules page puts an `excepted` finding under "not run on" and says "The tool did not run these rules". For excepted, and for TS017 unknown, the tool did run the rule. A document that breaks rule X and excepts another X finding is counted both as breaking X and as "not run on". This follows D4/D614 as decided; the wording is the problem. | Any tool answering `excepted` beside a break of the same rule. |

## 5. Attacked, not broken

- Topospec mapping, run through a stub with each `fixtures/conform/*/expected.json` of 4b30247:
  - FAIL: the break stays gated and TS017 reads unknown.
  - UNKNOWN (missing observation, stale evidence, unresolved target): every TS017 finding reads unknown, valid is true, gated is 0.
  - Error answer: refused.
  - No `unread_member` in any of them.
  - Through the committed args only UNKNOWN and FAIL are reachable, and the implementor's probe covers both.
- Refusal of `gate: true` plus an outcome: `score` prints `check failed: entry 0 of the list at "/violations": the finding is gated and its outcome is excepted` and exits 1. `pack check` stays clean.
- Map misses: a value not in the map, a wrong type (object), a missing pointer, and a number or boolean all behave as D611 says.
- Unread members: `not_run.outcome.at` counts as read, and the list's `outcome.at` does not read the top level.
- Score and search: `gated` and feasibility read only `gate`, which an outcome never sets. The score schema leaves findings open.
- Committed goldens are byte-identical and the suite is green apart from my case. The ESS invariant holds and check:spec passes.

## 6. Paths written outside the worktree

- <scratch>/fo/adv/ (`red1.log`, `suite-build.log`, `suite.log`, `spec.log`, `yq-probe.yaml`)
- <scratch>/fo/adv/topo/ (`manifest.yaml`, `manifest-gated.yaml`, `stub.sh`, `probe.sh`, `answer.json`, `code`, `score-*.json`, `score-*.err`, `state/`)

## 7. Findings block

```findings
[
{"file":"crates/metaspec-core/tests/cases/finding_outcome_adversary.rs","line":52,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a finding list with gate true and a constant outcome is accepted by the pack schema and parse, though every entry of it fails the check under D611"},
{"file":"CHANGELOG.md","line":15,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the named refusals by an older metaspec omit metaspec-result/1, whose embedded findings docs build --result validates against the closed base findings schema"},
{"file":"crates/metaspec-layout/src/svg.rs","line":387,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a drawn finding with an outcome is titled \"(not gated)\" on its graph mark (also web/ui/src/GraphView.tsx:497) while its gate cell reads unknown or excepted"},
{"file":"crates/metaspec-docs/src/documents.rs","line":1209,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the rules page files excepted and unknown findings under \"not run on\" and says the tool did not run the rule, which is false for a rule the tool ran"}
]
```
