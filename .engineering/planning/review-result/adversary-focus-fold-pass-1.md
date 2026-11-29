---
format: aep.planning-md/3
id: review-result:adversary-focus-fold-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:focus-fold
relations:
- reviews: story:focus-fold
revision: 1
---
# aep:adversary, pass 1, story:focus-fold


unit: story:focus-fold, uncommitted working tree on base 3fbe0d9 in <worktree>
verdict: CONFIRMED (4 test gaps that let a broken build pass, 2 notes); no red case, I found no defect in the implementation
cases: executed 684→687, red 0
origin: introduced 5 / pre-existing 0 / undecided 1
wrote-outside-worktree: 1 directory (<scratch>/ff-adv/)
needs-coordinator: none

**1. `git --no-pager diff --stat`**
```
 CHANGELOG.md                                 | 10 ++++
 crates/metaspec-core/src/manifest.rs         | 25 +++++++++-
 crates/metaspec-core/tests/cases/manifest.rs | 67 +++++++++++++++++++++++++
 crates/metaspec-docs/src/documents.rs        | 30 +++++++++--
 crates/metaspec/src/page.rs                  | 74 ++++++++++++++++++++--------
 crates/metaspec/src/render.rs                |  7 ++-
 crates/metaspec/tests/main.rs                |  2 +
 design/metaspec.md                           | 26 +++++++++-
 schema/metaspec-pack-1.schema.json           |  5 +-
 spec/domains/documents.yaml                  | 17 ++++++-
```
My changes are only test files: one line `mod focus_fold_adversary;` in `crates/metaspec/tests/main.rs` and the new file `crates/metaspec/tests/focus_fold_adversary/mod.rs`. All other lines in the stat are the implementor's. No non-test path is mine.

**2. Cases added** (`crates/metaspec/tests/focus_fold_adversary/mod.rs`). All three are green now. Each one catches a broken version of the code that the unit's own cases let through.
- `focus_fold_adversary_fold_of_one_class_folds_only_the_pages_of_that_class` (:169): a pack with two parts-links classes, `fold` on one class at a time. Pages of that class have 2 `<details>`, pages of the other class have 0, on the static pages and on the docs site. The unit's cases fold every class the same way.
- `focus_fold_adversary_docs_site_folds_only_the_table_it_names` (:217): docs site with `fold: [links]` and then `[parts]`. Only the named table is folded and the other section has no details. The unit tests the docs site with both tables only.
- `focus_fold_adversary_static_table_is_inside_its_details_not_after_it` (:258): on the static page, each section must match exactly `<h2>…</h2><details><summary>T · n</summary><div class="table-wrap"><table>…</tbody></table></div></details></section>`, with n taken from the page data. It also checks itself: the same check, run on a copy of the page whose `</details>` follows the summary directly, must fail.

The run of these cases alone, right after I wrote them:
```
    Starting 3 tests across 1 binary (125 tests skipped)
        PASS [   0.768s] (1/3) metaspec::main focus_fold_adversary::focus_fold_adversary_static_table_is_inside_its_details_not_after_it
        PASS [   0.945s] (2/3) metaspec::main focus_fold_adversary::focus_fold_adversary_fold_of_one_class_folds_only_the_pages_of_that_class
        PASS [   1.303s] (3/3) metaspec::main focus_fold_adversary::focus_fold_adversary_docs_site_folds_only_the_table_it_names
     Summary [   1.304s] 3 tests run: 3 passed, 125 skipped
```
A probe in scratch (`acc-probe.sh`) ran the row file's own `ff_rows` function, its `sed` unfold step and its `<details>` count on a cloudspec page and on a mutant of it. In the mutant the details closes right after the summary, so the table sits below it and stays open. The mutant passes every check:
```
== …/mutant.html
fold-default: same
details: 2
rows: inside, equal
S parts Parts · 8 rows
S links Links · 7 rows
<section id="links" aria-labelledby="links-h"><h2 id="links-h">Links</h2><details><summary>Links · 7 rows</summary></details><div class="table-wrap"><table>…
```

**3. Suite run, after my cases existed**
`cargo nextest run --workspace` in the worktree:
```
    Starting 687 tests across 3 binaries
     Summary [  44.251s] 687 tests run: 687 passed, 0 skipped
exit 0
```
The count before my cases (684) comes from the implementor's `ff/suite-after.log`. The run took 44 s, under the 120 s budget. `scripts/check-vocabulary.sh` reports no pack words in the code, and `cargo fmt --all --check` passes after I ran `rustfmt` on the new file.

**4. Findings**

| # | file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|---|
| 1 | crates/metaspec/tests/focus_fold/mod.rs:137 | The static check that the table is inside its details only checks that the summary comes before `<table>`. With the `unfolded == before` check and the `<details>` count, it still passes when the details closes before the table (the table outside it and open). My static case above closes the gap. | CONFIRMED | introduced | Any regression in `table_section`/`table_section_end` (page.rs:511–531). The current code is correct. |
| 2 | scripts/acceptance.d/cloudspec-focus-fold.sh:51 | `ff_rows` marks rows as "in" when the section's opening line contains `<details><summary>`, and fold-default removes every `</details>`. The same mutant passes `focus:fold` and `focus:fold-default` (probe output above). The fix is to require `</details></section>` on the last line of the section. | CONFIRMED | introduced | The same regression as #1. |
| 3 | crates/metaspec-docs/src/documents.rs:178 | No case folds just one table on the docs site. A docs build that folds both tables whenever either is named, or swaps the `FocusTable` per section, passes the whole suite and the acceptance rows (all of them use `[parts, links]`). My docs case above closes the gap. | CONFIRMED | introduced | A regression in the fold loop of `focus_page`. |
| 4 | crates/metaspec/src/render.rs:76 | Every case puts the same `fold` on every class. A build that reads the fold of the wrong class (for example the first parts-links class) passes everything. My one-class case closes the gap. Duplicate class names are refused (`class_duplicate`), so the lookup by name in render.rs is sound. | CONFIRMED | introduced | A regression in the class lookup in render.rs or in the zip in documents.rs. |
| 5 | scripts/acceptance.d/cloudspec-focus-fold.sh:110 | The wants (`ff_focus`, `ff_files`, the row counts) are read from metaspec's own plain render, and no row requires them to be above 0. If the plain render writes no focus pages, `focus:fold` passes as `0 0 0 = 0 0 0`. | INFEASIBLE | introduced | Nothing found: other rows of acceptance.sh would fail first. |
| 6 | spec/domains/documents.yaml:147 | The spec says "Empty: the pages are as before", but the schema refuses `fold: []` (D263). An empty list is a refusal, not a no-op. | CONFIRMED | undecided | Documentation only. |

One more note, not in the table because D262 asks for this behaviour: on the cloudspec copy, 276 of the 562 static focus pages get a closed "Links · 0 rows" details around an empty table ("None." on the docs site). Opening it saves no height and shows nothing.

**5. Attacked and could not break**
- MDX validity: I compiled every folded focus page (36 fixture pages, 562 cloudspec pages) with `@mdx-js/mdx` 3.1.1 and `remark-gfm` 4.0.1 from `web/node_modules`. None failed, and each `<details>` parses as a JSX element holding a summary and the table. The docs-system theme passes Docusaurus's `details` component through unchanged. I did not run a full Docusaurus build (`task ux`).
- Summary counts match the rows inside, on both outputs. Empty tables give 0 rows: an empty table body on the static page and "None." on the docs site.
- The row that links two neighbours of the part is still in the folded Links table.
- `extends`: document classes are never inherited (pack.rs:155), so there is nothing to attack there.
- Schema: an empty list, duplicates, unknown names and scalar values are all refused. `focus: {}` was already refused by `minProperties`.
- Without `fold`, the code path writes the same bytes as before. The fixture site `--check` passes, and class `tables` and the document pages are never folded.
- The acceptance rows run in a state directory of their own (`ff_state`).

**6. Paths written outside the worktree**
- <scratch>/ff-adv/ — scripts `probe.sh`, `mdx.mjs`, `acc-probe.sh`; logs `adv-run1.log`, `suite.log`, `site.log`, `site-cloud.log`, `pages.log`; generated `site/`, `site-cloud/`, `pages/`, `state/`, `m/`, `dup.yaml`, `dupstate/`; probe files `mutant.html`, `unf.html`, `p.r`, `m.rows`, `m.r`.

Inside the worktree, the tests also wrote under `target/` (`CARGO_TARGET_TMPDIR/metaspec-cli/focus-fold-adversary-*`).

**7. Findings block**

```findings
[
{"file":"crates/metaspec/tests/focus_fold/mod.rs","line":137,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the static check that the table is inside its details accepts a details closed right after its summary, with the table outside and open"},
{"file":"scripts/acceptance.d/cloudspec-focus-fold.sh","line":51,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"ff_rows counts a row as inside its details when the section line opens one, so focus:fold and focus:fold-default pass a page whose details closes before the table"},
{"file":"crates/metaspec-docs/src/documents.rs","line":178,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no case or row folds one table alone on the docs site, so folding both tables when one is named passes the suite and the acceptance rows"},
{"file":"crates/metaspec/src/render.rs","line":76,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"every case folds every class alike, so reading another class's fold for a focus page passes the suite"},
{"file":"scripts/acceptance.d/cloudspec-focus-fold.sh","line":110,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the wants come from metaspec's own plain render with no floor above 0, so the rows pass as 0 = 0 when no focus page is written"},
{"file":"spec/domains/documents.yaml","line":147,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"undecided","message":"the spec says an empty fold leaves the pages as before, while the schema refuses fold: [] under D263"}
]
```
