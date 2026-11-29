---
format: aep.planning-md/3
id: review-result:adversary-search-orgspec-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-orgspec
relations:
- reviews: story:search-orgspec
revision: 1
---
# aep:adversary, pass 1, story:search-orgspec

unit: story:search-orgspec, uncommitted working tree of <worktree> (base f12807a)
verdict: CONFIRMED
cases: executed n/a→n/a (no case added, suite not run), red 0
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none

1. `git --no-pager diff --stat` (all of it is the implementor's; I wrote nothing under version control):
```
 CHANGELOG.md       |  9 +++++++++
 design/metaspec.md | 13 ++++++++++++-
 packs/orgspec.yaml |  2 ++
```
plus the implementor's untracked `fixtures/answers/orgspec/` and `scripts/acceptance.d/search-orgspec.sh`. There is no non-test path of mine in it.

2. **No cases added.** None of the findings is a defect in the code as it stands that a committed test could hold without orgspec content. The real catalogue and tool cannot be committed, and a test built from the manifest's own word lists would check the manifest against itself. So the evidence is script results. The scripts are under the worktree's `target/adv/` (git ignores that folder): `harness.sh` sources the row file under `set -eu` the way `acceptance.sh` does, `mutant-root.sh` runs it against a mutated `packs/orgspec.yaml` through a `--manifest` wrapper, and `mutants.sh` scores one example under each mutant.

3. **Suite not run.** I added no case, so a suite run would only measure the tree I was handed. The coordinator runs it.

4. **Findings** (all cover the working tree above):

- **F1. A swapped direction mapping passes every check.** `scripts/acceptance.d/search-orgspec.sh:112`, `:115` (category: mutant, warning, CONFIRMED, introduced)
  - Measured: with `directions: { higher: [lower], lower: [higher] }`, the row file prints all 11 rows equal (8/8, 263/263, 2/2), the same as the control run.
  - `score:directions` builds its expected value from the same manifest metaspec reads. `score:named` and `search:named` accept "higher or lower".
  - The replay test (`search_score.rs:508`) uses an empty catalogue and asserts `Unordered` for every KPI, so `task check` stays green as well. Deleting `directions:` is caught only by `score:named` (0/8) and `search:named` (0/2).
  - What reaches it: any edit to `kpis.directions`. Under the swap, `reporting_cycle` scores `"direction":"higher"` (seen in `mutants.sh`), so a search would prefer more rule violations.
  - Fix to name: `score:named` should require `lower` for `$so_kpi` (its catalogue row says lower). Or `score:directions` should also compare against the catalogue's literal word, since orgspec's words are exactly `higher` and `lower`.

- **F2. The recorded answers are hand-trimmed.** `fixtures/answers/orgspec/organization/valid.stdout.json`, `refused.stdout.json` (category: contract-drift, warning, CONFIRMED, introduced)
  - Two script headers promise they are not: `scripts/record-answers.sh:9` says "stdout, byte for byte", and `replay-answers.sh:8` says the same.
  - The story's Surfaces name `scripts/record-answers.sh orgspec <dir>` as the recorder. That script passes the absolute case path, and orgspec echoes it back in a `file` field: `cd <org> && orgspec check --json <abs>/valid.yaml` answered `"file":"<worktree>/fixtures/answers/orgspec/organization/valid.yaml"`.
  - Re-recording therefore writes a home path into the committed fixture. `check-public` (home check) would catch it, but no document describes the trim; only CHANGELOG mentions it.
  - Apart from the trimmed fields, the recording matches today's tool: I ran it on copies of the cases and compared `{kpis, refusals, valid, violations}` sorted, which is identical for both cases, and the exit codes are 0 and 1 as recorded. The removed fields are `defaults, file, links, measures, organization, parts, types`.
  - What reaches it: the next re-recording of orgspec answers.

- **F3. A missing `types/` or a non-relative tool path aborts the whole acceptance run.** `scripts/acceptance.d/search-orgspec.sh:206`, `:207` (category: boundary, note, INFEASIBLE, introduced)
  - Measured on a pack copy without `types/`, under `set -eu`: the harness exits 1 at `cp: cannot stat '.../org/types'`.
  - The four `search:*` rows are never written, and in `acceptance.sh` the table and `check-vocabulary` would never run either. It is red, but with no table, unlike every other failure in this file, which becomes a failed row with a message.
  - `cp "$org/$sr_tool"` has the same problem if `tool.run[0]` were a bare program name or an absolute path.
  - What reaches it: nothing today. orgspec main has `types/`, and the manifest says `target/debug/orgspec`. I built the state myself.

- **F4. The `measures` gap line names 5 of the answer's 8 measures.** `design/metaspec.md:730` (category: judgement, note, CONFIRMED, introduced)
  - The line lists "(units, positions, seats, reporting depth, span)". All 8 example answers also carry `agent_seats`, `subjects` and `subjects_with_accountable`.
  - None of the 8 has a catalogue row, so what the line claims holds; only the list is incomplete.

5. **Attacked and could not break:**
- **Privacy:** `check-public` with the deny list found 0 in 888 files. The fixtures are an invented kiosk, and no `file` field is committed.
- **Vocabulary:** `check-vocabulary --pack <org> --name orgspec` found none of 219 pack words in `crates/`. The row file adds no pack word under `crates/`.
- **Direction words:** the catalogue writes only `higher` (35) and `lower` (76), which matches the mapping.
- **Design counts:** 111 KPIs; 19 `checked`, all `lower` and gated; 85 `planned`, holding all 35 `higher` ones; 7 `simulated`; 3 examples with `vary:` (agent-shop, notes-company, studio). All as written.
- **KPI ids with no catalogue row:** across the 8 examples there are 46 type-rule ids and 7 reader ids. The row file names them on stderr and they score `none`, as the design says.
- **Acceptance:** at the base manifest the score has 0 KPI entries. In this tree `reporting_cycle` scores `{"value":0,"direction":"lower","gate":true}`.
- **Row file, normal run:** all 11 rows are equal against the checkout, and it writes nothing into the checkout (`find -newer` found no file there).
- **Row file without ajv:** both schema rows print `-`, which is red in the table, like `search-score.sh`.
- **Row file on the base adapter** (no `kpis: /kpis`): `score:named` 0/8, `score:kpis` 0/263, `search:named` 0/2, all red.
- **No collisions:** the `so_`/`sr_` variables and the `$work/score/orgspec/` folder are used by no other row file.
- **Search copy:** a full real copy of the pack runs green (the tool is copied, so it resolves inside the pack). A symlinked copy is refused by metaspec (`path_leaves_pack`), as the row file's comment expects.

6. **Paths written outside the worktree:** none. Everything is under `<worktree>/target/adv/` (about 70 MB, ignored by git).

7.

```findings
[
{"file":"scripts/acceptance.d/search-orgspec.sh","line":112,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"swapping kpis.directions to { higher: [lower], lower: [higher] } leaves every acceptance row and the replay test green, because score:directions derives its expectation from the same manifest and score:named accepts either direction"},
{"file":"fixtures/answers/orgspec/organization/valid.stdout.json","line":null,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the recorded orgspec answers are hand-trimmed while record-answers.sh and replay-answers.sh promise byte-for-byte stdout, and re-recording with the named command writes the absolute case path into the fixture's file field"},
{"file":"scripts/acceptance.d/search-orgspec.sh","line":206,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a pack without types/ (or a tool.run[0] that is not pack-relative) makes the unguarded cp abort acceptance.sh under set -eu with no search rows and no table, instead of a failed row"},
{"file":"design/metaspec.md","line":730,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the gap line lists five of the eight measures orgspec answers, leaving out agent_seats, subjects and subjects_with_accountable"}
]
```
