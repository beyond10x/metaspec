---
format: aep.planning-md/3
id: review-result:adversary-tunability-broken-examples-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:tunability-broken-examples
relations:
- reviews: story:tunability-broken-examples
revision: 1
---
# aep:adversary, pass 1, story:tunability-broken-examples


adversary tunability-broken-examples pass 1

```
unit: story:tunability-broken-examples, uncommitted working tree of <worktree> on base 52d135a
verdict: CONFIRMED
cases: executed 610→611, red 0 (red 1 on a mutant)
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory (6 files)
needs-coordinator: none
```

**1. `git --no-pager diff --stat`** (worktree)

```
 CHANGELOG.md                                       | 11 +++
 .../metaspec-core/src/quality/spec/tunability.rs   | 17 +++--
 crates/metaspec-core/tests/cases/quality/mod.rs    |  1 +
 .../tests/cases/quality/tunability.rs              | 86 +++++++++++++++++++++-
 .../tests/cases/quality/tunability_adversary.rs    |  9 ++-
 design/metaspec.md                                 | 26 ++++++-
 .../harbor/quality/tunability.documents.json       |  6 +-
 kpis/catalogue.yaml                                | 10 +--
 quality/baselines/harbor/tunability.documents.json |  2 +-
 .../baselines/orgspec/tunability.documents.json    |  2 +-
 scripts/acceptance.d/spec-quality-tunability.sh    | 21 +++---
 11 files changed, 156 insertions(+), 35 deletions(-)
?? crates/metaspec-core/tests/cases/quality/tunability_broken_adversary.rs
```

I touched only two files, both test files: the `+1` in `tests/cases/quality/mod.rs` and the untracked `tunability_broken_adversary.rs`. Every other line is the implementor's.

I also changed `src/quality/spec/tunability.rs` in place for one mutant run. That is an implementation file. Your brief allows it with a byte-for-byte restore; the procedure's hard rules forbid it. I restored it and `cmp` against the saved copy matched ("restored"), so its diff stat above is the implementor's own 17 lines.

**2. Case added**

- File: `crates/metaspec-core/tests/cases/quality/tunability_broken_adversary.rs`
- Test: `tunability_broken_adversary_a_share_over_no_document_names_the_broken_examples`
- What it does: on a copy of each fixture pack, it removes every `parts-links/1` document that is not a broken example and keeps the broken ones. It then asserts that `tunability.documents` is an L2 gap whose text contains `parts-links/1` and `apart from classes of broken examples` (D621).
- On the tree as handed over it is green: 1 passed, 610 skipped, exit 0.
- On a mutant that puts back the old share-gap text at `tunability.rs:127`, it is the only red test. All 13 other tunability tests stayed green. Verbatim:
  ```
  FAIL [   0.124s] (13/14) metaspec-core::main cases::quality::tunability_broken_adversary::tunability_broken_adversary_a_share_over_no_document_names_the_broken_examples
  panicked at crates/metaspec-core/tests/cases/quality/tunability_broken_adversary.rs:53:17:
  harbor: the classes of shape parts-links/1 hold no document
  Summary [   3.336s] 14 tests run: 13 passed, 1 failed, 597 skipped
  ```

**3. Suite run** (after the case existed, on the restored tree)

`cargo nextest run -p metaspec-core --test main` → `Summary [  49.064s] 611 tests run: 611 passed, 0 skipped`, exit 0.

**4. Findings** (they cover the working tree on 52d135a)

| # | file:line | Verdict / origin | Finding | What reaches it |
|---|---|---|---|---|
| 1 | `crates/metaspec-core/src/quality/spec/tunability.rs:127` | CONFIRMED / introduced | The unit's suite does not pin the share-gap wording D621 adds. Reverting it leaves the suite green; only the case in part 2 catches it. | Any pack whose `parts-links/1` classes, apart from the broken ones, hold no document. |
| 2 | `scripts/acceptance.d/spec-quality-tunability.sh:186` (also `:196`, `:198`) | INFEASIBLE / introduced | When every `parts-links/1` class is `expect: invalid`, the code gives a gap for all four measures, but the acceptance expects 0 for dimensions, space and ignored. Result: `FAIL harbor quality:tunability.dimensions gap 0`, and the same for space and ignored (probe `all-broken.sh`). On the base both sides counted the broken documents and agreed. A manifest with no `parts-links/1` class at all already had the same mismatch. | Nothing found: no pack the acceptance reads has all-broken classes. I built this state myself. |
| 3 | `fixtures/quality-reports/harbor/spec.json:353`, `fixtures/expected/harbor/pages/quality.html:152` | INFEASIBLE / introduced | The recorded report and the golden page still show 0.14285714285714285 and list `broken/no_quay.yaml`, a value the current code no longer produces. `crates/metaspec/tests/main.rs:1867-1872` says this is intended: it is rewritten only when the page is meant to change. | Only a reader of the fixture page. |
| 4 | `design/metaspec.md:2814` | CONFIRMED / introduced | P1 still says the measure reads "every document of a class of shape `parts-links/1`" and that measure and search "cannot disagree". P4 was amended; P1 was not, so the qualification lives only in D622. | Readers of the design document. |

**5. Attacked and could not break**

- **Classes left out, code against acceptance:** only `invalid` exists. The enum, serde and the schema `enum: ["invalid"]` refuse any other value. A missing `expect` or `null` counts in both the code and the yq filter.
- **Mixed manifests:** harbor and orgspec are mixed, and all rows are ok (implementor's `rows.sh` output).
- **Broken documents with marks:** a place plus a mark in `carries` placed in `broken/no_quay.yaml` (probe `broken-marks.sh`). With `expect: invalid`, all four measures keep 1/0.1667/3/0 and all 7 rows are ok. With `expect` removed, they read 2/0.2857/6/1 and all 7 rows are ok.
- **The second acceptance row:** the `quality:tunability-listed` match by class name cannot double-count, because `class_duplicate` refuses duplicate class names (`pack.rs:500`).
- **`extends` manifests:** `pack::inherit` inherits only blocks, kpis and tool, never document classes. So the raw-manifest yq read and the loaded classes agree.
- **Search against measure:** `search::run::start` (`run.rs:222`) does not read `expect`, as D622 states. No user-facing text claims otherwise, apart from finding 4.
- **Catalogue:** it parses with yq and loads (`catalogue::embedded` tests pass). Its four `how` texts and the `tunability.documents` summary match the filter. No golden carries those texts.
- **Ratchet and baselines:** the implementor's run shows "taken, better than the baseline" for both, with `source_digest` unchanged. Neither file was edited by hand.
- **The unit's own two new tests:** both observe behaviour. Before-and-after equality plus a positive control on dimensions, and literal gap assertions.

**6. Paths written outside the worktree**

- `<scratch>/tbe/adv/`, containing:
  - `broken-marks.sh`, `broken-marks/`
  - `all-broken.sh`, `all-broken/`
  - `tunability.rs.orig`, `tunability.rs.mutant`
  - `case-alone.log`, `mutant.log`, `suite.log`

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/quality/spec/tunability.rs","line":127,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"reverting the D621 wording of the share-over-no-document gap leaves the unit's suite green; tunability_broken_adversary pins it"},
{"file":"scripts/acceptance.d/spec-quality-tunability.sh","line":186,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"for a manifest whose parts-links/1 classes are all expect invalid the code gives gaps while the acceptance wants 0 for dimensions, space and ignored; no acceptance input reaches it"},
{"file":"fixtures/quality-reports/harbor/spec.json","line":353,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the recorded report and golden quality page keep 1/7 with broken/no_quay.yaml behind, a reading the code no longer gives, by the documented rule that they change only with the page"},
{"file":"design/metaspec.md","line":2814,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"P1 still says every parts-links/1 document is read and measure and search cannot disagree, which D620 and D622 now qualify"}
]
```
