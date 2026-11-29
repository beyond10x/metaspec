---
format: aep.planning-md/3
id: review-result:adversary-reference-distance-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:reference-distance
relations:
- reviews: story:reference-distance
revision: 1
---
# aep:adversary, pass 1, story:reference-distance


unit: story:reference-distance, the uncommitted tree at <worktree> (base 70336c9) plus my two test-file changes
verdict: NEEDS-CHANGE
cases: executed 699→701, red 2
origin: introduced 2 / pre-existing 0 / undecided 1
wrote-outside-worktree: 1 directory (<scratch>/rd/adversary/)
needs-coordinator: none

**1. Diff stat**

`git --no-pager diff --stat` covers the whole tree, so it also lists the implementor's 24 files. What I changed:
- `crates/metaspec-core/tests/cases/mod.rs`: 1 line added, `mod search_reference_adversary;`. The stat shows 2 because the implementor already added `mod search_reference;`.
- `crates/metaspec-core/tests/cases/search_reference_adversary.rs`: new file.

Both are test files. I edited no implementation file. `cargo build -p metaspec` also refreshed `target/debug/metaspec` inside the tree: that binary was older than `adapter.rs` and `simulate.rs`.

**2. Cases added** (in `search_reference_adversary.rs`; both red now)

The file writes a small POSIX sh compare stub into its scratch directory. The stub answers one figure: difference 1 when the file at `{simulated}` holds a JSON list, 0 when it holds an object. It exits 2 when the file at `{reference}` does not exist.

- **`reference_adversary_a_batch_gives_the_compare_the_answer_one_run_gives`**
  - Asserts: each candidate gets the same distance whether its simulation ran alone or in a batch, and `score_with` gives the same distance as the search's baseline.
  - Red output, run alone before the suite:
    ```
    panicked at crates/metaspec-core/tests/cases/search_reference_adversary.rs:139:13:
    assertion `left == right` failed: harbor v1: the compare of a candidate simulated alone and in a batch
      left: Some([Distance { group: "whole", subject: None, id: "zz_shape", measured: Some(Number(0)), simulated: Some(Number(1)), difference: Some(Number(1)), distance: Some(Number(1)), unit: None, verdict: "[", reason: None }])
     right: Some([Distance { group: "whole", subject: None, id: "zz_shape", measured: Some(Number(0)), simulated: Some(Number(0)), difference: Some(Number(0)), distance: Some(Number(0)), unit: None, verdict: "{", reason: None }])
    ```
- **`reference_adversary_a_placeholder_in_the_reference_path_is_not_replaced_again`**
  - Asserts: a reference named `zz-measured/{simulated}.txt` reaches the tool under that name, and the score is `ran` with 1 distance.
  - Red output, run alone before the suite:
    ```
    panicked at crates/metaspec-core/tests/cases/search_reference_adversary.rs:165:9:
    assertion `left == right` failed: harbor: Some("the compare ended with exit 2, which the adapter names as no answer")
      left: Failed
     right: Ran
    ```

**3. Suite, after the cases existed**

`cargo nextest run --workspace --locked` in the tree:
```
Starting 701 tests across 3 binaries
Summary [   7.527s] 701 tests run: 699 passed, 2 failed, 0 skipped
    FAIL [   0.092s] (411/701) metaspec-core::main cases::search_reference_adversary::reference_adversary_a_placeholder_in_the_reference_path_is_not_replaced_again
    FAIL [   0.315s] (430/701) metaspec-core::main cases::search_reference_adversary::reference_adversary_a_batch_gives_the_compare_the_answer_one_run_gives
nextest exit 100
```
The 699 before is the implementor's reported count. Full log: `.../rd/adversary/suite.log`.

**4. Findings**

| file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|
| crates/metaspec-core/src/tool.rs:611 (and :478) | `{simulated}` holds a different JSON shape depending on batching. A single run writes the whole stdout (:478). A batch writes the entry, which has the shape of the value at the simulate adapter's `at` (:611). With `at: /0` the compare tool gets `[{…}]` alone and `{…}` in a batch, so the same candidate gets a different distance. That breaks the search-batch-scoring rule that a batch gives the same result as one run per candidate, and D277's "raw simulate answer". Fix: write the same value both ways, for example the value at `at` for a single run too. | NEEDS-CHANGE | introduced | Any manifest with a non-root simulate `at` plus a `batch`. The harbor fixture pack has both. cloudspec (`at` at the root) is not affected: its search baseline distance equals its score distance byte for byte. |
| crates/metaspec-core/src/tool.rs:687-688 | `{reference}` is replaced first and `{simulated}` second, so a `{simulated}` inside the reference path is replaced too. Fix: replace both placeholders in one pass. | INFEASIBLE | introduced | Nothing found: it needs a measured file named with `{simulated}`. I built it in the case. |
| packs/cloudspec.yaml:167 | cloudspec's compare lists `no_field` figures apart under `/no_kpi` and counts them in `counts.no_kpi`. The adapter reads only overall/journeys/parts/routes, so those figures leave `distance` without a word. The `compare:counts` row compares only within/outside/not_comparable. | INFEASIBLE | undecided | Nothing found: the committed snapshot's answer has no `no_kpi` key. Only a future snapshot with a `no_field` figure reaches it. |

**5. Attacked and not broken**
- **Byte stability:** I ran the base binary (from the keyed-figures tree, same source as 70336c9) with the base manifest, and the new binary with the new manifest, without `--reference`. score `--simulate` (JSON and text), score, search with and without `--simulate`, and hill_climb with `--simulate` are all byte-identical.
- **Sign and sides:** `--measured {reference} --simulated {simulated}` is the right way round, `distance = |difference|`, and the tool's measured and simulated values come through unchanged. The rows check this against cloudspec's own answer.
- **Reference escapes:** `../x`, an absolute path inside or outside the pack, a symlink pointing out, `a/../b`, a directory, `.` and the empty string are all refused (score exit 2, search exit 1). A symlink inside the pack is accepted.
- **Compare failures:** a failed baseline compare leaves the baseline `failed` and the 11 variants `ran` with 10 distances each, and the result is written. Exit 2, empty stdout and unreadable entries all end `failed`, not as numbers.
- **Scratch:** after score, search, beam and climb runs with a reference, no `simulated-*` file and no `<state>/compare/<pid>-<n>` directory is left, and nothing is written into the pack. An absolute document is refused before any run.
- **Schemas:** the score and the search output validate. The not-comparable entries keep their `verdict` and `reason`.
- **Rows:** every want comes from cloudspec. When metaspec fails, `compare:failed`, `compare:search` and `compare:counts` go red. `compare:none` compares metaspec with itself; my comparison against the base binary covers what it does not.

**6. Paths written outside the worktree**

All under <scratch>/rd/adversary/:
- binaries: `bin/metaspec-base`, `bin/metaspec-new`
- probe scripts: `setup.sh`, `bytes.sh`, `refs.sh`, `absdoc.sh`, `basefail.sh`
- pack copies: `pack/`, `pack-wrap/`
- state directories: `state-new/`, `state-base/`
- manifest copies and inputs: `new.yaml`, `base.yaml`, `outside.measured.yaml`
- probe outputs: `bytes/`, `refs/`, `absdoc/`, `basefail/`
- logs: `build.log`, `red.log`, `suite.log`

The tests' own scratch goes under the tree's `target/tmp/metaspec-core/search-reference-adversary-*`.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/tool.rs","line":611,"category":"property","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a batched simulation hands the compare the entry at the adapter's `at` while a single run hands it the whole stdout, so with a non-root `at` the same candidate gets a different distance in a batch"},
{"file":"crates/metaspec-core/src/tool.rs","line":687,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the placeholders are replaced one after another, so a reference path containing `{simulated}` is rewritten to the scratch file and the compare fails"},
{"file":"packs/cloudspec.yaml","line":167,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"undecided","message":"cloudspec's `no_kpi` figures (counts.no_kpi) are read by no group and leave the distance unannounced; the committed snapshot has none"}
]
```
