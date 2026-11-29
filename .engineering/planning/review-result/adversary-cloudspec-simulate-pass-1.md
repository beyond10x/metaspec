---
format: aep.planning-md/3
id: review-result:adversary-cloudspec-simulate-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:cloudspec-simulate
relations:
- reviews: story:cloudspec-simulate
revision: 1
---
# aep:adversary, pass 1, story:cloudspec-simulate

unit: story:cloudspec-simulate, uncommitted working tree on 6a0a112 (worktree `cloudspec-simulate`), cloudspec checkout 74a1185
verdict: NEEDS-CHANGE
cases: executed 543→543, red 1 (the probe `target/adv/mutate.sh`, which lists 6 mutants that survive)
origin: introduced 5 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none

**1. `git --no-pager diff --stat`**
```
 CHANGELOG.md          | 14 ++++++++++++++
 design/metaspec.md    | 25 ++++++++++++++++---------
 packs/cloudspec.yaml  | 13 +++++++++++++
 scripts/acceptance.sh |  4 ++--
 4 files changed, 45 insertions(+), 11 deletions(-)
```
All of that, plus the untracked `scripts/acceptance.d/cloudspec-simulate.sh`, is the implementor's work. I added files only under `target/adv/`, which git ignores. I touched no file under `packs/`, `scripts/` or `crates/`.

**2. The probe I added: `<worktree>/target/adv/mutate.sh`**

- **How it works:** for each mutated copy of `packs/cloudspec.yaml` it builds a probe root and runs the implementor's `target/cs/harness.sh` in it. metaspec embeds the manifest in its binary, so a wrapper (`target/adv/metaspec-wrapper.sh`) swaps the pack name for `--manifest <copy>`.
- **Two rows I propose (P1, P2):**
  - P1: `score` of `architectures/minimal.yaml --simulate` reads `refused` with `load_unknown_journey`.
  - P2: a simulate that exits 2 reads `failed`. It uses `target/adv/exit2-tool.sh` inside a copied probe pack at `target/adv/pack`.
- **Exit codes:** exit 1 when a mutant leaves every story row green.

First run, control and M5 alone, verbatim:
```
mutant                     story-rows   P1    P2    rows NO
M0-control                 GREEN        ok    FAIL
M5-seed-2                  GREEN        ok    FAIL
  SURVIVED: M5-seed-2 (.tool.verbs.simulate.args[4] = "2" | .tool.verbs.simulate.batch.args[4] = "2") leaves every row of cloudspec-simulate.sh green
exit=1
```
P2 said FAIL there because metaspec refuses an absolute `tool.run` (`path_leaves_pack`). After I moved it into the copied probe pack, P2 is `ok` on the control.

Full run, red now:
```
M0-control                 GREEN        ok    ok
M1-directions-swapped      red          ok    ok    simulate:directions
M2-lower-word-typo         red          ok    ok    simulate:directions simulate:checked
M3-no-batch                red          ok    ok    simulate:batch
M4-kpis-at-wrong           red          ok    ok    simulate:score simulate:schema simulate:directions simulate:checked
M5-seed-2                  GREEN        ok    ok    SURVIVED
M6-batch-at-wrong          GREEN        ok    ok    SURVIVED
M7-per-part-at-journeys    GREEN        ok    ok    SURVIVED
M8-exit-0-error-wrong      GREEN        FAIL  ok    SURVIVED
M9-check-no-kpis           red          ok    ok    simulate:checked
M10-exit-0-1-2             GREEN        ok    FAIL  SURVIVED
M11-limit-145              red          ok    ok    simulate:batch
M12-per-part-at-typo       GREEN        ok    ok    SURVIVED
exit=1
```
The surviving mutants do change the output:
- **M5:** the score's six values become the seed-2 values (`45.27963` instead of `44.964815` for throughput).
- **M7:** per_part is keyed by `browse`, `checkout` instead of the seven parts.
- **M12:** per_part is empty.
- **M8:** `minimal.yaml` reads `failed` with "exit 1, which the adapter names as no answer", and cloudspec's reason is lost.
- **M10:** an exit 2 reads `refused`.

**3. The suite, run after the probe existed**
`slot --timeout 30m sh -c 'task web:install && task check'` gave `Summary [12.465s] 543 tests run: 543 passed, 0 skipped`, then `gate exit=0`. The suite can't select my probe, so the count stays at 543.

**4. Findings** (they cover the working tree on 6a0a112)

| # | file:line | What I measured | What reaches it | Verdict / origin |
|---|---|---|---|---|
| F1 | scripts/acceptance.d/cloudspec-simulate.sh:121 | `simulate:score` builds its expected command from the manifest's own `args`. With seed 2 every row stays green (M5). Acceptance item 2 asks for equality with `--seed 1`. | Any edit to `tool.verbs.simulate.args`. The batch row has the same flaw. | NEEDS-CHANGE / introduced |
| F2 | scripts/acceptance.d/cloudspec-simulate.sh:139 | No row covers a refused simulation. `exit: [0]` with a wrong `error` stays green (M8). | `metaspec score cloudspec <any architecture but journeys.yaml> --simulate`, the path design/metaspec.md says other architectures take. | NEEDS-CHANGE / introduced |
| F3 | packs/cloudspec.yaml:84 | No row reads `per_part`. `/per_journey` (M7) and `/perpart` (M12) stay green; the reader treats a missing pointer as fine. | Each `score --simulate` (`per_part` in the score output). | NEEDS-CHANGE / introduced |
| F4 | packs/cloudspec.yaml:81 | No row pins that exit 2 is a failed run; `exit: [0,1,2]` stays green (M10). The code is right: the control gives `failed`. | Bad usage of cloudspec, or a cloudspec checkout without the verb. | CONFIRMED / introduced |
| F5 | scripts/acceptance.d/cloudspec-simulate.sh:188 | The batch row hard-codes `.results` and never reads `batch.at`, so `/result` stays green (M6). | Only `metaspec search` reads `batch.at`, and cloudspec search waits for a marked place (story:cloudspec-runs). I found nothing that reaches it today. | INFEASIBLE / introduced |

Changes that should land in the row file. I did not apply them.
- **F1:** compare against the literal `target/debug/cloudspec simulate --load architectures/journeys.load.yaml --seed 1 architectures/journeys.yaml`. Use that same single answer for the byte-equal batch check.
- **F2:** add a row `simulate:refused`: `score` of `architectures/minimal.yaml --simulate` gives `.state == "refused"` and `.message` contains `load_unknown_journey`.
- **F3:** add a row `simulate:per_part`: the per_part keys of each simulated KPI equal cloudspec's own `/per_part` keys for `journeys.yaml`.
- **F4:** add a row on a manifest made in this run from `packs/cloudspec.yaml`, as acceptance.sh already does for orgspec. Drop `--seed 1` from its args (cloudspec then exits 2), trust it, run `score --manifest`, and expect state `failed`.
- **F5:** read the batch entries through `batch.at` (converted to a jq path).

**5. Attacked and not broken**
- **Empty answers:** an empty answer, no catalogue or empty check KPIs all become `none`, so their rows go red.
- **Float compare:** jq compares numbers as doubles and by id, so formatting and order don't matter.
- **Directions:** all 93 catalogue rows are `higher` (1) or `lower` (92), all mapped. A row with no direction maps to `none` and drops out of the count, so its row goes red. A swapped direction or a word typo goes red (M1, M2).
- **`counts` and `kpis` in `check`:** they don't collide. `counts` goes to `findings.counts` and `kpis` to the KPI list (`crates/metaspec-core/src/search/score.rs:203`). Checked is 87, not 174. Dropping `kpis` goes red (M9).
- **Batch limit:** metaspec enforces it in search (`chunks(limit)`, `crates/metaspec-core/src/search/batch.rs:140,184`). cloudspec sets no limit: 145 and 200 documents return exit 0 with 145 and 200 entries. 144 is cloudspec's measured bound for runs under 2 s (`docs/layers/evaluation.md:229` in cloudspec). A limit of 145 goes red (M11).
- **Missing batch or wrong pointer:** a missing `batch` and a wrong `kpis.at` go red (M3, M4).
- **Shell:** no bashisms on reading. I had no linter to run; no dash or shellcheck on the host. Loops read from files and every command inside them takes a file argument; tools run with `< /dev/null`. A missing verb or profile makes the rows go red without an abort.
- **`docs build`:** the KPI page data has 93 rows (1 higher, 92 lower) in `target/cs/hand/docs/cloudspec/pages/kpis.json`.

**6. Paths written outside the worktree:** none. Everything is in `<worktree>/target/adv/` (5.8 MB: `mutate.sh`, `metaspec-wrapper.sh`, `exit2-tool.sh`, `pack/`, `m/`, `gate.log`). `task web:install` also filled the worktree's `web/node_modules`.

```findings
[
{"file":"scripts/acceptance.d/cloudspec-simulate.sh","line":121,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"simulate:score and simulate:batch take their expected answer from the manifest's own args, so a manifest with --seed 2 passes every row although acceptance item 2 requires equality with --seed 1"},
{"file":"scripts/acceptance.d/cloudspec-simulate.sh","line":139,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"no row scores a refused architecture, so exit [0] with a wrong error pointer stays green while score --simulate of every architecture but journeys.yaml turns from refused with cloudspec's reason into failed without it"},
{"file":"packs/cloudspec.yaml","line":84,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"no row reads per_part, so a pointer to /per_journey (journeys as parts) or a misspelt pointer (no per_part values) leaves every row green"},
{"file":"packs/cloudspec.yaml","line":81,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"exit 2 is a failed run with the shipped manifest, but no row pins it and exit [0,1,2], which reads exit 2 as refused, stays green"},
{"file":"scripts/acceptance.d/cloudspec-simulate.sh","line":188,"category":"mutant","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the batch row hard-codes .results instead of reading batch.at, so a wrong batch.at stays green; only metaspec search reads it, which cloudspec cannot reach until story:cloudspec-runs"}
]
```
