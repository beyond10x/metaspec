---
format: aep.planning-md/3
id: review-result:adversary-search-simulate-adapter-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-simulate-adapter
relations:
- reviews: story:search-simulate-adapter
revision: 1
---
# aep:adversary, pass 1, story:search-simulate-adapter

unit: story:search-simulate-adapter, uncommitted working tree on base ec31531 in the search-simulate-adapter worktree
verdict: CONFIRMED
cases: executed 10→12, red 2
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: F1. The story says the shipped pack's exits 1 and 2 are failed runs. The adapter's own documented rule says an error text refuses the run whatever the exit code. One of the two has to change.

**1. What I changed** (on top of the implementor's uncommitted tree)
```
 crates/metaspec-core/tests/cases/mod.rs                          | +1 (mod search_simulate_adversary;)
 crates/metaspec-core/tests/cases/search_simulate_adversary.rs    | new, 98 lines
```
Both are test files. No implementation file and no existing test was edited.

**2. Cases added**, each run alone before the suite, red now:

- **`search_simulate_adv_a_shipped_simulate_adapter_fails_the_exits_it_maps_to_failed_runs`** (F1)
  - What it does: reads every `packs/*.yaml` that has a simulate adapter. It feeds an exit outside the adapter's `exit` list (1, 2), with a text at its `error` pointer.
  - Expected: a failed run. The story says "`exit` mapping 0 to answered, 3 to refused and 1 and 2 to failed runs", and CHANGELOG.md:32 says "1 and 2 failed".
  - Observed:
    ```
    agenticspec.yaml: exit 1 with an error answer {"error":{"message":"zz_fixed_arguments_unreadable"}} is a failed run, got Refused("zz_fixed_arguments_unreadable")
    ```
  - Cause: `result_of` (adapter.rs:82) reads `error` before it looks at the exit code.
  - What reaches it: the agenticspec tool on main, `sim score`. When it cannot read its `--profile`, it exits 1 and prints `{"error":{"code":"profile_refused",…}}` on stdout (its test `score_exits_1_with_the_error_of_a_profile_it_cannot_read`). metaspec then reports a pack argument fault as a refusal of the document. In a search, every candidate ends up `refused`.
  - Fix: either `simulate` checks the exit list before reading `error`, or the story and CHANGELOG line drop "1 → failed". Changing the manifest alone cannot fix it.

- **`search_simulate_adv_a_kpi_mapping_takes_a_plain_number_beside_an_object_entry`** (F2)
  - What it does: uses an adapter with `kpis: {at: /zz_kpis, value: /zz_mean}` and the answer `{"zz_plain": 1, "zz_object": {"zz_mean": 2}}`.
  - Expected: both values are read. The story's Scope says the mapping goes from an id "to a number or to an object", with `value` a "pointer inside an object entry".
  - Observed:
    ```
    a number entry beside an object entry: Failed("the value of the KPI zz_plain at \"/zz_mean\" is no number")
    ```
  - Cause: adapter.rs:204 applies `value` to every entry.
  - What reaches it: nothing I found. Both stubs and the shipped tool use one shape per mapping, so this is INFEASIBLE.

**3. Suite run** (after the cases existed): `cargo nextest run -p metaspec-core -p metaspec search_simulate --no-fail-fast`
```
Summary [2.461s] 12 tests run: 10 passed, 2 failed, 355 skipped
FAIL search_simulate_adv_a_kpi_mapping_takes_a_plain_number_beside_an_object_entry
FAIL search_simulate_adv_a_shipped_simulate_adapter_fails_the_exits_it_maps_to_failed_runs
exit 100
```
The "before" count of 10 is this same run without my 2 cases, which are named above. All 10 cases of the implementor passed. The slowest test took 2.46 s.

**4. Judgement findings** (no test written; they cover the same tree):

- **F3**, crates/metaspec-core/src/search/simulate.rs:65. Note, CONFIRMED, introduced.
  - `join` only attaches per-part values to ids that are also in `values.kpis`. Ids answered only per part are dropped without a word.
  - What reaches it: agenticspec `sim score` emits per part 17 names that are not in its run KPIs, for example `utilization`, `busy_share`, `calls`. The score format has no place for them.
- **F4**, packs/agenticspec.yaml:13. Note, INFEASIBLE, introduced.
  - The story's Context says "directions are read from both catalogues; a count is no KPI and scores nothing".
  - The manifest names one `kpis.path`, and metaspec-pack/1 allows only one. So `false_completions_shipped` and `merge_conflicts` get direction `none`, and the 14 count ids enter the score as KPIs.
  - This can't be fixed in this story.

**5. Attacked and could not break**
- Two JSON documents on stdout, or no JSON at all, give a failed run (probe green).
- Malformed adapters are refused by `manifest::parse`. I tried 9 shapes: `{}`, empty `kpis`, a pointer without a slash, `per_part` without `at`, `exit: []`, an empty argument, an unknown field at two levels, and null (probe green).
- `search --simulate` writes the same bytes twice for both packs (probe green).
- A simulation killed at the search time limit (2 s) behaves right: the candidate is `timed_out`, the check's validity is kept, the message is fixed, `stop.reason` is `deadline`, and `runs` is 6 (probe green, 4.2 s for 2 packs). No implementor test covers the time-limit branches of `Run::check` for the simulation; the probe would catch a mutant there.
- I removed the probes because they passed. A refused or failed simulation gives no verdicts, does not fail `validate`, and counts 1 simulate run.
- `source` and `per_part` pass the score schema and the `written_floats` and verdict checks in result.rs.
- The "all or none" rule holds: `join` always keeps all three of the check's fields.
- The L4 level is accepted by every schema that lists levels. The trust digest stays stable for manifests without `simulate`.
- `score --simulate` exits 1 for a flag the manifest does not declare, 1 when the simulation did not answer, 2 for a bad path.
- The acceptance script's three rows can each fail: it reads the shipped tool's real answer shape, one line on stdout, error at `/error/message`.

**6. Paths written outside the worktree:** none. Two scratch files I wrote under the worktree's `target/` (a source copy and a suite log) are deleted. I acquired and released my lease `adversary-search-simulate-adapter-p1`.

**7. Findings**

```findings
[
{"file":"crates/metaspec-core/src/adapter.rs","line":82,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"an exit the shipped pack's simulate adapter does not list (1, the tool's unreadable-arguments exit) with an error answer on stdout is mapped to refused, while the story and CHANGELOG.md:32 say exit 1 and 2 are failed runs"},
{"file":"crates/metaspec-core/src/adapter.rs","line":204,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"kpis.value is applied to every entry, so a plain-number entry beside an object entry fails the run although the story reads value only inside an object entry; no pack or stub answers mixed shapes"},
{"file":"crates/metaspec-core/src/search/simulate.rs","line":65,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"per-part values of ids the simulation answers only per part are dropped without a word; the shipped tool emits 17 such names"},
{"file":"packs/agenticspec.yaml","line":13,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"one kpis.path means the two directed KPIs of the second catalogue get direction none and the 14 count ids enter simulated scores as KPIs, against the story's Context"}
]
```
