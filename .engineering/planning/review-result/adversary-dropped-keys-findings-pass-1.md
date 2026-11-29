---
format: aep.planning-md/3
id: review-result:adversary-dropped-keys-findings-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:dropped-keys-findings
relations:
- reviews: story:dropped-keys-findings
revision: 1
---
# aep:adversary, pass 1, story:dropped-keys-findings


unit: story:dropped-keys-findings, its unit worktree (uncommitted tree on b96a1f5)
verdict: NEEDS-CHANGE
cases: executed 579→580, red 1
origin: introduced 3 / pre-existing 0 / undecided 0

Case added: `crates/metaspec/tests/unread_adversary/mod.rs`, test `unread_adversary_a_pack_whose_tool_reports_no_problem_has_no_rule_broken_on_the_rules_page`. A copy of fixture pack harbor whose check stub reports every document valid with no problems, with one unread answer member and one unread document key; `metaspec docs build`; asserts the rules page says "No document breaks a rule." Red: the rules table lists `unread_key` and `unread_member` as rules each of the 5 documents breaks. Suite: 580 run, 579 passed, 1 failed.

Findings:
1. `crates/metaspec-docs/src/documents.rs:917`: `rules_page` skips only `not_run` findings, so every unread finding is listed as a broken rule, and the pack page's rule count (`documents.rs:1068`) counts them. agenticspec's rules page is no longer empty, against `design/metaspec.md:817` and `:641`. No acceptance row reads `rules.json`.
2. `crates/metaspec-core/src/manifest.rs:636`: the check adapter's `ignore` is inside `tool` and enters `tool::digest`, so adding it to `packs/cloudspec.yaml` voids every existing trust of cloudspec; neither CHANGELOG nor design says so.
3. `packs/cloudspec.yaml:80`: `broken-load-profile` pages are checked through `journeys.yaml` at `/0`, so they would get `unread_member` findings for that architecture's `ports` and `resilience`.

Attacked and could not break: nested markers, the class name key, records/1, extends, pointer escaping, false `unread_member` positives for `counts`, `kpis`, `not_run`, `error`, nested `findings[].at`, `classes` and batch `at: /results`, batch zip order, search scores, recorded answers (only `unread_*` entries added), acceptance rows (each catches the mutants tried), the new unit tests.

```findings
[
{"file":"crates/metaspec-docs/src/documents.rs","line":917,"category":"contract-drift","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the docs rules page and the pack page's rule count list unread_key and unread_member as rules each document breaks, so agenticspec's rules page is no longer empty (design/metaspec.md:817, :641) and the red case unread_adversary shows it on a fixture pack"},
{"file":"crates/metaspec-core/src/manifest.rs","line":636,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the check adapter's ignore sits inside tool and enters tool::digest, so adding it to packs/cloudspec.yaml voids every existing trust of cloudspec without the CHANGELOG or design saying so"},
{"file":"packs/cloudspec.yaml","line":80,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"by reading the code, broken-load-profile pages, checked through journeys.yaml at /0, should get unread_member findings for that architecture's ports and resilience, members that do not belong to the load profile"}
]
```
