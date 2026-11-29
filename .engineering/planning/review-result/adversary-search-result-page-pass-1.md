---
format: aep.planning-md/3
id: review-result:adversary-search-result-page-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-result-page
relations:
- reviews: story:search-result-page
revision: 1
---
# aep:adversary, pass 1, story:search-result-page

unit: story:search-result-page, the uncommitted working tree of <worktree> (base ec31531)
verdict: NEEDS-CHANGE
cases: executed 117→124, red 7 (Rust 87→88 in `-p metaspec`, vitest 30→36 in `web/ui`)
origin: introduced 7 / pre-existing 1 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none

**1. What I changed**

`git --no-pager diff --stat` shows the implementor's 19 files plus my one tracked change:
- `crates/metaspec/tests/main.rs`: one line, `mod search_page_adversary;`.

My two new files:
- `crates/metaspec/tests/search_page_adversary/mod.rs`
- `web/ui/test/result-sections-adversary.test.tsx`

All three are test files. No implementation file and no existing test was changed.

**2. The cases I added (all red now; each was run alone first)**

`web/ui/test/result-sections-adversary.test.tsx`, run alone with `slot npx vitest run --maxWorkers=4 test/result-sections-adversary.test.tsx`: 6 failed of 6.

| Case | What fails, verbatim | Where |
|---|---|---|
| `a variant whose check did not run sorts last by a KPI column in both directions` | `descending: expected [ 'v2', 'v1', 'v3' ] to deeply equal [ 'v1', 'v3', 'v2' ]` | `compare`, `ResultSections.tsx:99`. The sort direction multiplies the "missing value last" result too, so a failed variant jumps to the top when sorting descending. The code's own comment says such a row sorts last. |
| `a state filter of the address that no variant has can be seen and cleared` | `0 rows drawn, 0 pressed filter controls` | `readView`, `ResultSections.tsx:64`. A shared link with `?state=failed` opened after the result changed shows no rows, and there is no button to clear the filter. |
| `every column header of the variants has a name, the empty KPI id included` | `variant ▲ \| edits \| state \| valid \| gated findings \| : expected [ '' ] to deeply equal []` | `ResultSections.tsx:262`. The score schema allows an empty KPI id ("the empty one included"); its sort button then has no name. |
| `a KPI id that is a member of an object prototype gets the direction of its score` | `Received: "constructor1function Object() { [native code] } is better"` | `ResultSections.tsx:143`. The `??=` lookup into a plain `{}` hits inherited names like `constructor`. |
| `a KPI id __proto__ without a catalogue unit renders` | `Error: Objects are not valid as a React child (found: object with keys {}).` | `ResultSections.tsx:217`. `units['__proto__']` returns the object prototype, and React throws. |
| `two different KPI values below the third decimal are drawn as different values` | `baseline 0.000, variant 0.000 worse` | `number()`, `ResultSections.tsx:8` (`toFixed(3)`). 0.0002 and 0.0004 both show as `0.000`, next to a recorded "worse". |

`crates/metaspec/tests/search_page_adversary/mod.rs`, run alone with `cargo nextest run -p metaspec --locked -E 'test(search_page_adv_)'`:
- `search_page_adv_a_result_whose_scores_are_of_another_document_is_refused` fails with `left: Some(0) right: Some(1)` at `mod.rs:41`.
- The case keeps the result's top-level pack, document and digest, and changes only the score `document` of the baseline and of each variant to `zz_dir/zz_other.yaml`.
- `results()` in `crates/metaspec/src/docs.rs:41-67` checks only the top-level fields, so the build accepts it and draws scores of another document.

What reaches each case:
- **Sort, URL filter, small values:** any page with a result. A failed variant is in the committed fixture `harbor-failed.json`. Old URLs survive a re-recorded result. KPIs below 0.001 are an ordinary range.
- **Empty and prototype KPI ids:** the score schema admits any key the tool answers. I found no pack that answers one, so these are INFEASIBLE.
- **Scores of another document:** `metaspec search` always writes matching fields. Only a hand-edited or spliced result reaches it, so it is INFEASIBLE.

Fixes, named but not applied:
- `compare`: return the missing-value order before applying the sort direction.
- URL filter: drop unknown states from `view.state`, or show them as pressed chips.
- Empty KPI id: give the header a fallback name, for example `(empty id)`.
- Prototype ids: use `Object.hasOwn`, or a `Map`/`Object.create(null)`.
- Small values: format with significant digits instead of fixed decimals.
- `results()`: also refuse when a score's `pack` or `document` differs from the result's.

**3. Suite runs (after the cases existed)**

- `cargo nextest run -p metaspec --locked`: `88 tests run: 87 passed, 1 failed`; the failure is `search_page_adv_a_result_whose_scores_are_of_another_document_is_refused`. Slowest test under 1 s; the step took 3.8 s.
- Same with `-E 'not test(search_page_adv_)'`: `87 tests run: 87 passed`.
- `slot npx vitest run --maxWorkers=4` in `web/ui`: `Tests 6 failed | 30 passed (36)`, exit 1, 2.1 s.
- Same with `--exclude test/result-sections-adversary.test.tsx`: `30 passed (30)`.
- `slot npx tsc -p tsconfig.json --noEmit` (`web/ui`, tests included): exit 0, after I fixed a type annotation in my own file.
- `rustfmt --check` on my Rust file: exit 0.

**4. Judgement finding**

- `crates/metaspec/tests/main.rs:1511` `scratch("docs-state-usage")` and `crates/metaspec/tests/search_score/mod.rs:211` `trusted_state("usage")` use the same scratch directory. `scratch()` deletes it first, and nextest runs both tests at once.
- This is the same kind of flaky pair that D110 fixed. It exists at base ec31531. CONFIRMED, pre-existing.

**5. Attacked and could not break**

- **Refusals:** unknown pack, another document, invalid result, digest mismatch, two results for one document, unreadable file. Each exits 1 and names the file, and the refusal comes before anything is written.
- **Escaping:** the MDX holds only `page.data["result"]`, so no result text reaches it; JSON is written by serde, and React escapes text.
- **Determinism:** the page holds the result in its file's key order (`preserve_order`). Results are matched by pack and document, so the order of `--result` flags does not change the bytes.
- **Edit "from" values:** `written` uses the same graph walk as the search space, so subjects and paths match for parts, links (`#n` suffix included), `document` and repeated paths.
- **Edit ops:** the TypeScript `Edit` type matches the 10 ops and members of `metaspec-patch/1`.
- **Stop reasons:** all four sentences, `seed: null`, `time_limit_seconds`, and the `timed_out`/`refused`/`failed` states without values are drawn as specified.
- **Wiring:** `check:docs`, `acceptance.sh` and the tests that compare with the committed site all pass the recorded results. `check:web` picks up the new vitest file.

**6. Paths written outside the worktree:** none. The Rust case's scratch is under the worktree's `target/` (`CARGO_TARGET_TMPDIR/metaspec-cli/search-page-adv-scores` and `docs-state-search-page-adv-scores`).

**7. Findings**

```findings
[
{"file":"web/ui/src/ResultSections.tsx","line":99,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"compare multiplies the missing-value order by the sort direction, so an unscored variant sorts first in a descending KPI sort, against its own comment."},
{"file":"web/ui/src/ResultSections.tsx","line":64,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a state filter in the address that no variant has hides every row and has no pressed control to clear it."},
{"file":"web/ui/src/ResultSections.tsx","line":262,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the empty KPI id the score schema admits gives a column sort button with no name; no pack shown to answer it."},
{"file":"web/ui/src/ResultSections.tsx","line":143,"category":"property","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the direction lookup on a plain object makes a KPI id like constructor read \"function Object() { [native code] } is better\"; no pack shown to answer such an id."},
{"file":"web/ui/src/ResultSections.tsx","line":217,"category":"property","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a KPI id __proto__ makes units[id] return the object prototype and React throws while rendering; no pack shown to answer it."},
{"file":"web/ui/src/ResultSections.tsx","line":8,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"number() rounds to three decimals, so KPI values 0.0002 and 0.0004 both draw as 0.000 beside a recorded verdict worse."},
{"file":"crates/metaspec/src/docs.rs","line":41,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"docs build accepts a result whose baseline and variant scores name another document, because only the top-level pack, document and digest are checked; only a hand-edited result reaches it."},
{"file":"crates/metaspec/tests/main.rs","line":1511,"category":"concurrency","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the scratch directory docs-state-usage is shared with trusted_state(\"usage\") in search_score/mod.rs:211 and both tests run at once under nextest, the same kind of flaky pair D110 fixed."}
]
```
