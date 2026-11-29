---
format: aep.planning-md/3
id: review-result:adversary-focus-pages-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:focus-pages
relations:
- reviews: story:focus-pages
revision: 1
---
# aep:adversary, pass 1, story:focus-pages

unit: story:focus-pages, uncommitted working tree on branch focus-pages (base 2e6371f) at <worktree>
verdict: CONFIRMED
cases: executed 337→345, red 5
origin: introduced 5 / pre-existing 0 / undecided 0
wrote-outside-worktree: 4 paths (part 6)
needs-coordinator: The story says "each part on a document page links to its focus page" and "the docs site shows the focus page of the part clicked". Does that require the boxes in the drawing to link too? The design defers it (design/metaspec.md:1637). Finding 5 depends on the answer.

## 1. Diff stat (my part)

The worktree diff also holds the implementor's uncommitted change (36 files, 130 with the new goldens). Only these two are mine, and both are test paths:
```
 crates/metaspec/tests/main.rs                  | +1   (mod focus_adversary;)
?? crates/metaspec/tests/focus_adversary/mod.rs   (new)
```
I changed no implementation file.

## 2. Cases added

All are in `crates/metaspec/tests/focus_adversary/mod.rs`. Command for this first run: `cargo nextest run --locked -p metaspec -E 'test(/^focus_adversary/)'`, result 8 run, 3 passed, 5 failed. Each test took under 0.25 s.

**Red (5):**
1. `focus_adversary_docs_focus_names_avoid_docusaurus_index_names` (mod.rs:111). Parts named `Index`, `README` and `focus` keep those file names. Docusaurus 3.10.2 treats a doc as its folder's index when its name is `index`, `readme` (any case) or the folder's own name (`isCategoryIndex`, slug.js:30). Such a page gets the route of `.../focus` instead of the route `site.json` gives it.
   `focus pages Docusaurus routes as their directory's index: ["plan/zz_idx/focus/Index", "plan/zz_idx/focus/README", "plan/zz_idx/focus/focus"]`
2. `focus_adversary_docs_focus_names_do_not_start_with_an_underscore` (mod.rs:137). A part `_zz_part` gets the file `_zz_part.mdx`. Docusaurus's default exclude list (`**/_*.{...,mdx}`) leaves that file out. The document page then has a broken link, and the site sets `onBrokenMarkdownLinks: throw`, so the site build fails.
   `focus pages Docusaurus does not build: ["plan/zz_under/focus/_zz_part"]`
3. `focus_adversary_case_only_different_ids_get_distinct_files_ignoring_case` (mod.rs:166). Parts `zz_A` and `zz_a` get file names that differ only in case.
   `focus file names that are one file on a disk that ignores case: ["zz_A.html", "zz_a.html"]`
4. `focus_adversary_a_long_part_id_does_not_fail_the_render` (mod.rs:189). A part id of 303 bytes makes the whole render exit 1. At the base the same pack renders.
   `.../plan/zz_long/focus/zz_zzz….html cannot be written: File name too long (os error 36)`
5. `focus_adversary_the_box_of_a_part_in_the_drawing_links_its_focus_page` (mod.rs:355). The boxes in the drawing do not link to the part's focus page.
   `the box of north_quay in the first drawing links cove/focus/north_quay.html`

**Green (3), kept:**
- `focus_adversary_matrix_first_view_draws_no_part_outside_the_neighbourhood`: matrix first view with `targets.parts: [north_quay]`.
- `focus_adversary_odd_ids_self_link_and_ghost_stay_in_the_focus_folder`: ids with `/`, `..`, umlauts and `<b>`, a self-link, and a link to a name no part has (a ghost).
- `focus_adversary_a_second_render_removes_only_stale_focus_pages`: renders twice into the same folder, then once with `focus: false`, with a document stem `focus` and a user file beside the focus folder. The implementor's suite never checks that `render` removes the old focus folder (every test uses a fresh folder). This case is the only one that covers that code.

## 3. Suite run (after the cases existed)

`cargo nextest run --locked --workspace --no-fail-fast` → `Summary [7.901s] 345 tests run: 340 passed, 5 failed, 0 skipped`, exit 100. The 5 failures are exactly the cases above. The 337 is the gate's count from the implementing state.

## 4. Findings

| # | file:line | verdict | origin | what was measured / what reaches it |
|---|---|---|---|---|
| 1 | crates/metaspec-docs/src/document.rs:233 | CONFIRMED | introduced | The file-name guard checks only for exactly `index`. The design gives the reason ("would stand for its directory"), and the same reason covers `Index`, `README` and `focus`. What reaches it: `metaspec docs build` on any pack with such a part id. No real pack has one today. |
| 2 | crates/metaspec-docs/src/document.rs:221 | CONFIRMED | introduced | A leading `_` is kept in the file name, so Docusaurus skips the page. What reaches it: the docs build on any pack with a part id starting with `_`. No real pack has one today. |
| 3 | crates/metaspec-docs/src/document.rs:233 | CONFIRMED | introduced | Repeats are checked case-sensitively. What reaches it: rendering on a case-insensitive disk (macOS, Windows). This Linux host is not affected. |
| 4 | crates/metaspec/src/render.rs:72 | CONFIRMED | introduced | The focus file name has no length limit, and a failed write aborts the whole render. What reaches it: a part id over 255 bytes. No real pack has one today. |
| 5 | design/metaspec.md:1637 | CONFIRMED | introduced | The acceptance text reads as "each part on the document page", and the scope says "the part clicked". Only the Parts table links. What reaches it: every document page. Whether the gap counts is for the coordinator to decide. |

Fix for 1 to 3 (named, not applied): in `focus_names`, compare repeats after lowercasing, add `-<n>` to `index`, `readme` and `focus` in any case, and replace a leading `_`. For 4: cut the name to a fixed length and add `-<n>`, or a short hash.

Judgement only, no test: a part's link to a ghost, and any finding about that link, do not appear on the part's focus page. Yet `min_links` counts that link, so a part with only ghost links gets a page that holds just itself. This matches the design text, but it hides the very finding a reader would come to the part's page for. Severity note, introduced.

## 5. Attacked, could not break

- Self-links, ghost names, and parts in `in`/`per` containment: the earlier implementor test plus my odd-ids case found no gap.
- Ids with `/`, `..`, unicode or markup: every page stays inside its document's `focus/` folder and the id is escaped.
- Stale folder removal: it does not delete a document with stem `focus` or a file beside the focus folder. Class names cannot hold `/`, so it cannot reach another class.
- Matrix first view with a named target outside the neighbourhood: no extra part is drawn.
- Findings numbering: `findings[r.n - 1]` matches how the rows are numbered.
- The `site::rel` change: no other committed golden changed.
- `focus: false` versus the base: I took the focus links out of the 16 changed HTML, MDX and page-JSON goldens and compared them with the base goldens. All are byte-identical. Together with the implementor's on-versus-off test, this covers pages and MDX. `site.json` and `index.json` under `focus: false` are not compared byte for byte by any test.

## 6. Paths written outside the worktree

- <scratch>/fp-adv/run1.log
- <scratch>/fp-adv/suite.log
- <scratch>/fp-adv/strip.sh
- <scratch>/fp-adv/strip/ (base and stripped golden copies)

## 7. Findings block

```findings
[
{"file":"crates/metaspec-docs/src/document.rs","line":233,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"focus_names adds -<n> only to exactly `index`, so parts named Index, README or focus get docs files that Docusaurus routes as the focus folder's index, not at the slug site.json gives"},
{"file":"crates/metaspec-docs/src/document.rs","line":221,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a part id starting with `_` gives a focus file `_<name>.mdx`, which Docusaurus leaves out by default, so the document page links a missing page and the site build fails on broken links"},
{"file":"crates/metaspec-docs/src/document.rs","line":233,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"part ids that differ only in case get focus files that differ only in case, which are one file on a case-insensitive disk"},
{"file":"crates/metaspec/src/render.rs","line":72,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a part id over 255 bytes makes the focus file name too long and the whole render exits 1, where the base rendered the pack"},
{"file":"design/metaspec.md","line":1637,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"only the Parts table links focus pages; the boxes of the drawing do not, against the story's \"each part on the document page links\" and \"the part clicked\""}
]
```
