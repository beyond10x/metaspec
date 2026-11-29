---
format: aep.planning-md/3
id: review-result:adversary-matrix-view-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:matrix-view
relations:
- reviews: story:matrix-view
revision: 1
---
# aep:adversary, pass 1, story:matrix-view

unit: story:matrix-view, uncommitted tree `<worktree>` (base 6bedb5b)
verdict: CONFIRMED (2 red cases, both warnings, no blocker)
cases: executed 289→295, red 2
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 4 paths
needs-coordinator: none

**1. What I touched.** I added 3 test files and 1 module line each to three test entry files. No implementation file was changed.
- New: `crates/metaspec-layout/tests/cases/matrix_adversary.rs`, `crates/metaspec-core/tests/cases/matrix_adversary.rs`, `crates/metaspec/tests/matrix_adversary/mod.rs`.
- One added line each: `crates/metaspec-layout/tests/cases/mod.rs`, `crates/metaspec-core/tests/cases/mod.rs`, `crates/metaspec/tests/main.rs`.
- `git diff --stat` on those three files also shows the implementor's own edits (`main.rs` +376, of which 2 lines are mine).
- The CLI module lives in a folder because a plain `tests/*.rs` file would have become a second test binary.

**2. Cases, each run alone before the suite.**
- **Red:** `cases::matrix_adversary::matrix_adv_finding_on_a_name_no_part_has_is_marked` (layout). A finding on a name that links point to but no part has (`part:zz_ghost`):
  - the `rows` layout marks it on the dashed box (asserted first);
  - the matrix marks it nowhere.
  - Output: `the matrix marks the finding on the name no part has: marked {}, listed links [Listed { id: "zz_a->zz_ghost:zz_op", ... findings: [], ...}]`
- **Red:** `cases::matrix_adversary::matrix_adv_group_hub_warning_matches_the_matrix` (core). A matrix view that has the same block in `hubs.blocks` and `collapse.groups`.
  - Output: `harbor: [Issue { code: "view_group_hub", ..., message: "... its parts stay hubs and make no group" }, Issue { code: "view_hubs_matrix", ... }]` / `left: ["view_group_hub", "view_hubs_matrix"]` / `right: ["view_hubs_matrix"]`
- **Green, closes a gap:** `matrix_adv_default_in_degree_takes_a_part_with_exactly_three_links`. Your existing test only has parts with 2 and 4 incoming links, so changing `MATRIX_IN_DEGREE` from 3 to 4 would pass it. This case fails under 4. I worked that out by reading the code; I did not build the mutant.
- **Green, closes a gap:** `matrix_adversary::matrix_adv_page_without_a_matrix_has_no_matrix_css` (CLI). It renders both fixture packs with their matrix views removed and asserts no page carries the matrix CSS. Every fixture document page now has a matrix, so before this nothing would notice the CSS written on every page.
  - Its first run was red, but because of a bug in my test, not the code: indexing `class["views"]` added `views: null` and the manifest was refused. Fixed with `get_mut`.
- **Green, found nothing:** `matrix_adv_self_link_of_a_target` (a target that links to itself is both a row and a column, and the link sits in its own cell) and `matrix_adv_hub_block_in_groups_makes_a_group_in_a_matrix` (proves the matrix does make that group; supports finding B).

**3. Suite, run after the cases existed.**
- `cargo nextest run --locked --workspace --no-fail-fast`: `295 tests run: 293 passed, 2 failed`, exit 100. The two failures are the red cases above. 5.0 s.
- The before count comes from a second run with `-E 'not test(/matrix_adv_/)'`: `289 tests run: 289 passed`, exit 0.

**4. Findings**

| # | file:line | verdict | origin | what was measured | what reaches it |
|---|---|---|---|---|---|
| A | `crates/metaspec-layout/src/matrix.rs:190` | CONFIRMED | introduced | The marks are built only from heads, cells and listed links. A finding on a name no part has is not marked even though the link to it is listed, so `Scene::marked()` is empty and the findings list no longer names the matrix under "Drawn in". In `rows` the dashed box carries the mark. | The default `unknown: keep` keeps `part:<id>` for an id the graph lacks. A tool reporting a dangling link target as a part gets this. A class whose only view is a matrix shows the finding as drawn nowhere. |
| B | `crates/metaspec-core/src/pack.rs:652` | NEEDS-CHANGE | introduced | On a matrix view, `view_group_hub` says "its parts stay hubs and make no group". `ViewSpec::from` drops `hubs`, so the parts do make a group. The two warnings contradict each other. | A pack author switches a `rows` view that has hubs plus groups over to `layout: matrix`. |

Suggested fixes, not applied:
- **A:** list the ghost names of the selection under the matrix (or attach their findings to the listed links that name them), and include them in `marks`.
- **B:** skip `view_group_hub` when `layout == Matrix`.
- **Same pattern as B, not tested because it is obscure:** the `view_region_edges` member count at `pack.rs:1089` leaves out hub parts for a matrix too.

**5. Attacked and could not break**
- Order of the steps (selection, then collapse/roll-up, then matrix), including the `carries` and `where` filters.
- A rolled-up link counts once toward `in_degree`. This matches `hubs_of`.
- `count` equals the number of `links`; the `×<n>` names.
- Grouping by block (block order of first part, then document order) for targets and callers.
- A target that links to itself.
- `>=` against `in_degree` (your in_degree-2 case already pins it).
- Non-matrix scenes: `matrix` is skipped in JSON; the refactor of `draw` gives the same `rows`/`nested` output (read: `collapsed_box` and `rolled_link` match the old inline code); `head()` bytes unchanged.
- Escaping in page heads and cells uses `esc` with quotes.
- React keys in `MatrixTable` are unique.
- I did not run a byte-for-byte render against the base goldens: slot builds on a remote node and the binary does not come back. The CSS case covers only the CSS part of that claim.

**6. Paths written outside the worktree**
- `<scratch>/matrix-adv/base/` (base copies of `harbor.yaml` and `orchard.yaml`; not used)
- `<scratch>/matrix-adv/core.log`
- `<scratch>/matrix-adv/cli.log`
- `<scratch>/matrix-adv/suite.log` and `suite-before.log`
- My worktree session lease `adversary-matrix-view` was taken and released.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-layout/src/matrix.rs","line":190,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a finding on a name no part has (part:<ghost>, kept by the default unknown policy) is marked in no head, cell or listed link of the matrix, though rows marks it on the dashed box, so Scene::marked and drawn_in drop the view"},
{"file":"crates/metaspec-core/src/pack.rs","line":652,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"on a view of layout matrix view_group_hub claims the hub block's parts stay hubs and make no group, while the matrix drops hubs and does make the group"}
]
```
