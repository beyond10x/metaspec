---
format: aep.planning-md/3
id: review-result:adversary-pack-kpi-catalogues-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:pack-kpi-catalogues
relations:
- reviews: story:pack-kpi-catalogues
revision: 1
---
# aep:adversary, pass 1, story:pack-kpi-catalogues

unit: story:pack-kpi-catalogues, uncommitted working tree on 1dc0be2 (<worktree>)
verdict: CONFIRMED. Notes only, nothing that holds the merge.
cases: executed 449→456 (metaspec-core 351→357, metaspec 98→99), red 2
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none

**1. Diff stat (my changes only; everything else in `git status` is the implementor's)**
```
 crates/metaspec-core/tests/cases/mod.rs | 2 ++   (1 line is mine: mod pack_kpi_catalogues_adversary;)
 crates/metaspec/tests/main.rs           | 1 +    (mod kpi_catalogues_adversary;)
?? crates/metaspec-core/tests/cases/pack_kpi_catalogues_adversary.rs   (new)
?? crates/metaspec/tests/kpi_catalogues_adversary/mod.rs               (new)
```
Every path is a test file. No implementation file changed.

**2. Cases added**

In `crates/metaspec-core/tests/cases/pack_kpi_catalogues_adversary.rs`:

| Case | Asserts | Now |
|---|---|---|
| `…declares_neither_inherits_the_counts_of_a_base_without_kpis` (:78) | The base has `counts` and no `kpis`; the child declares neither and inherits the base's tool. The child should get the base's counts. | **red** |
| `…one_catalogue_file_named_twice_is_not_read_twice` (:174) | `[p, ./p]` passes the schema. The file should still be read once. | **red** |
| `…declares_counts_and_no_kpis_keeps_its_own_counts` (:63) | The child keeps its own `counts` and does not take the base's. | green, kills a mutant (finding 3) |
| `…digest_of_one_path_is_the_same_in_every_shape…` (:96) | `[p]`, `counts: []` and both give the plain digest; a non-empty `counts` changes it. | green |
| `…second_catalogue_that_is_missing_or_holds_no_list…` (:143) | The pack is refused with `path_missing` or `kpis_unreadable`, subject `path:<second>`. | green |
| `…gated_row_listed_in_counts_fails_no_gate_and_orders_nothing` (:212) | Without counts: `gate_failed == [id]` and `better` holds. With counts: no KPI, `gate_failed` empty, feasible, no order either way, and `join` drops the value and its per-part values. | green |

In `crates/metaspec/tests/kpi_catalogues_adversary/mod.rs`: a `docs build` of two catalogues. The page lists the rows of both catalogues in order, and its source is the first path. Green.

Red output, the new cases run on their own:
```
assertion `left == right` failed: declares neither kpis nor counts: inherits the base's counts
  left: []
 right: ["base_count"]
assertion `left == right` failed: harbor: one file read once; warnings ["kpi_duplicate", "kpi_duplicate", "kpi_duplicate", "kpi_duplicate"]
  left: 8
 right: 4
```
My first run had three wrong expectations of my own, which I corrected:
- I expected the code `path_unreadable`; the real code is `path_missing`.
- I re-parsed a serialised `Manifest`, which writes nulls the schema refuses.
- I ran schema validation on that same null-bearing value.

The red output above is from the second run. The inherit case was already red with this same message on the first run.

Mutant probe, on a copy at `target/adversary-kpi-cat/mut`: I changed `pack.rs:321` from `if manifest.counts.is_empty()` to `if true` and ran `-E 'test(pack_kpi_catalogues) | test(inherit)'`. Result: 32 run, 3 failed. The only failure caused by the mutant was my case `…keeps_its_own_counts`. All 26 existing tests passed.

**3. Suite runs (after the cases existed)**
- `cargo nextest run --locked -p metaspec-core`: 357 run, 355 passed, 2 failed (the two reds above), exit 100.
- Same command with `not test(pack_kpi_catalogues_adversary)`: 351 passed, exit 0.
- `cargo nextest run --locked -p metaspec`: 99 passed, exit 0.
- `cargo clippy --tests -D warnings` and rustfmt pass on my files.
- Slowest new test: 0.36 s.

**4. Findings**
1. **Base counts are not inherited when the base has no `kpis`.** `crates/metaspec-core/src/pack.rs:318` inherits counts only inside `if inherited.kpis`, and that needs `found.kpis.is_some()`. The schema description of `counts` (`schema/metaspec-pack-1.schema.json:82`), `design/metaspec.md` and the CHANGELOG all say a child that declares neither `kpis` nor `counts` inherits the base's counts.
   - Effect: the base's tool is inherited, so the ids it answers enter the child's scores.
   - Reach: I found no base pack with `counts` and no `kpis`, so this is INFEASIBLE.
   - Fix: inherit counts whenever the child has neither `kpis` nor `counts`, or reword the three texts.
2. **The same file under two spellings is read twice.** `uniqueItems` compares strings, so `kpis/x.yaml` and `./kpis/x.yaml` both pass. The rows are read twice: `counts.kpis` doubles and every row gets a `kpi_duplicate` warning (loader loop at `pack.rs:560`).
   - Reach: nobody is shown writing this, so it is INFEASIBLE.
   - Fix: compare resolved paths in the loader.
3. **A missed mutant.** The `counts.is_empty()` guard at `pack.rs:321` was not covered by the existing tests. My green case now covers it.

**5. Attacked and not broken**
- **Digest:** every shape of `kpis.path` and `counts` round-trips, and the digest matches the fixture-loaded one.
- **Extends:** the child declares nothing, the child declares `kpis`, or the child declares `counts`: all correct.
- **Count id that is a catalogue row:** dropped from the check and the simulation, with its per-part values. `count_is_kpi` stays a warning. It does not fail `gate_failed` and does not change `order`.
- **Second catalogue:** a second path outside the pack is refused. An id in both catalogues gives `kpi_duplicate`. A missing or list-less second catalogue is refused. Directions come from the second catalogue (implementor's test).
- **Docs:** the page lists the rows of both catalogues and names the first path as its source.
- **Acceptance scripts:** I read all five. They are POSIX sh. The yq v4.30.8 expressions give the right output for a string, a list and a missing key. The loops do not consume their own stdin.
  - `check:scripts` runs only `scripts/*.test.sh`. No test covers `acceptance.d`, so nothing tests these scripts until the acceptance run.
  - Not raised: `kpis_ok` splits paths on spaces. This is the same limitation as check-kpis's own output.
- **Raw answer:** `Score.findings.kpis` still holds the count ids. The schema defines that field as the tool's raw answer and nothing reads it, so I did not raise it.

**6. Paths written outside the worktree**
None. My scratch is `target/adversary-kpi-cat/` (logs and the mutant copy, 7.7 MB). The tests write to `target/tmp/…/pack-kpi-catalogues-adversary-*` and `target/tmp/metaspec-cli/kpi-catalogues-adversary*`. Nothing went into `target/acceptance`.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/pack.rs","line":318,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"counts are inherited only together with the base's kpis, so a child of a base with counts and no kpis gets none, while the schema, design and CHANGELOG say a child that declares neither inherits them; no pack reaches it today"},
{"file":"schema/metaspec-pack-1.schema.json","line":58,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"uniqueItems compares path strings, so one catalogue named as p and ./p is read twice, doubling counts.kpis and warning kpi_duplicate on every row"},
{"file":"crates/metaspec-core/src/pack.rs","line":321,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"replacing the counts.is_empty() guard with true survived all 26 existing pack_kpi_catalogues and inherit tests; the added case keeps_its_own_counts now kills it"}
]
```
