---
format: aep.planning-md/3
id: review-result:adversary-graph-variant-diff-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-variant-diff
relations:
- reviews: story:graph-variant-diff
revision: 1
---
# aep:adversary, pass 1, story:graph-variant-diff


adversary graph-variant-diff pass 1

```
unit: story:graph-variant-diff, uncommitted working tree of <worktree> at bb6f20d
verdict: CONFIRMED (3 red cases; 1 untested decision; 11 mutants the unit's suite missed)
cases: executed 28→40 (rust 21→32, web 7→8), red 3
origin: introduced 7 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory tree (part 6)
needs-coordinator: none
```

**1. What I changed in the tree**

`git --no-pager diff --stat` of the worktree mixes my lines with the implementor's uncommitted work. For the paths I touched:
```
 crates/metaspec-core/tests/cases/mod.rs   | 2 ++   (1 line is the implementor's `mod diff;`, 1 is my `mod diff_adversary;`)
 crates/metaspec-layout/tests/cases/mod.rs | 2 ++   (same split)
?? crates/metaspec-core/tests/cases/diff_adversary.rs    273 lines
?? crates/metaspec-layout/tests/cases/diff_adversary.rs  328 lines
?? web/ui/test/variant-diff-adversary.test.tsx            59 lines
```
- Every path I touched is a test file. I made no change to any implementation file.
- I made mutants only in a scratch copy, never in the tree.
- **Two departures from the brief:**
  - The module list is in `tests/cases/mod.rs`, not in `tests/main.rs` (that file only says `mod cases;`). I put the one-line wiring there in both crates.
  - I added a third file, the layout one. The layout marking (D496) cannot be tested from metaspec-core, which does not depend on metaspec-layout.

**2. Cases added. Each was run alone first; red output as captured.**

*Core file*, `cargo nextest run -p metaspec-core -E 'test(/diff_adversary/)'`, result 4 pass, 2 fail:

- `vdiff_adv_swapped_repeats_of_one_link_are_no_change` — **RED**
  ```
  panicked at crates/metaspec-core/tests/cases/diff_adversary.rs:154:5:
    left: [Entry { kind: Link, path: ["zz_a->zz_b:zz_op"], change: Changed, fields: ["zz_rate"] }, Entry { kind: Link, path: ["zz_a->zz_b:zz_op#2"], change: Changed, fields: ["zz_rate"] }]
   right: []
  ```
- `vdiff_adv_a_second_field_with_the_nested_digest_text_still_counts` — **RED**
  ```
  panicked at crates/metaspec-core/tests/cases/diff_adversary.rs:175:5:
    left: []
   right: [Entry { kind: Part, path: ["zz_outer"], change: Changed, fields: ["zz_pin"] }]
  ```
- Green, and each one catches a mutant:
  - `..._a_chain_that_closes_on_one_side_only_is_cut_there`
  - `..._border_and_added_by_are_named_fields`
  - `..._summary_counts_each_change_in_its_own_place`
- Green probe: `..._reordered_keys_parts_and_links_are_no_change`.

*Layout file*, `slot --here ... cargo nextest run -p metaspec-layout -E 'test(/diff_adversary/)'`: all 5 green. Each one catches a mutant:
- `..._a_group_box_and_a_rolled_edge_take_the_shared_change_else_inside` (D496, which had no test)
- `..._a_collapsed_region_is_inside_when_only_a_link_between_its_parts_changed`
- `..._a_badge_takes_the_change_of_its_link`
- `..._an_inner_part_with_an_outer_id_marks_only_the_nested_box`
- `..._two_nesting_parts_mark_only_the_drawing_whose_document_differs`

*Web file*, `slot npx vitest run --maxWorkers=4 test/variant-diff-adversary.test.tsx`, exit 1:

- `vdiff-web-adv:stray: an unknown change word draws no 'undefined' class or title line` — **RED**
  ```
  AssertionError: expected '<figure class="sa-graph" id="view-zz_…' not to contain 'undefined'
  ... <g class="sa-scene__box sa-c-blue sa-scene__box--undefined" ... data-change="zz_moved"><title>zz_a title
  undefined</title><rect class="sa-scene__change" ...
  ... <g class="sa-scene__edge sa-scene__edge--undefined" ... <title>zz_a to zz_b
  undefined</title>
  ❯ test/variant-diff-adversary.test.tsx:53:22
  ```

**3. Suite run, made after the cases existed, in this host's pool**

- **Rust:** `slot --here --timeout 10m sh -c "SLOT_SHIM_OFF=1 cargo nextest run -p metaspec-core -p metaspec-layout -p metaspec --no-fail-fast -E 'test(/diff/)'"`
  ```
  Summary [7.613s] 32 tests run: 30 passed, 2 failed, 887 skipped
  FAIL cases::diff_adversary::vdiff_adv_a_second_field_with_the_nested_digest_text_still_counts
  FAIL cases::diff_adversary::vdiff_adv_swapped_repeats_of_one_link_are_no_change
  exit 100
  ```
  The same run with `- test(/diff_adversary/)` added (my files left out): `21 tests run: 21 passed`, exit 0.
- **Web:** `slot --here npx vitest run --maxWorkers=4 test/variant-diff.test.tsx test/variant-diff-adversary.test.tsx`
  ```
  Test Files  1 failed | 1 passed (2)
       Tests  1 failed | 7 passed (8)
  exit 1
  ```
  Without my file: `7 passed (7)`, exit 0.
- Slowest test: 5.9 s (`vdiff_cli_writes_the_file_on_both_packs...`, the unit's own). None of my cases is over 0.5 s.

**Mutants.** I made them in a scratch copy, built them into the worktree's `target/`, and restored each file byte for byte (checked with `cmp`). They ran against the core and layout `diff` tests; I did not run them against the CLI tests.

| Result | Mutants |
|---|---|
| The unit's suite kills it | K1 depth `<`→`<=`; K4 nesting-field filter dropped; M10 a box's own change ignored |
| Survives the unit's suite, my cases kill it | K2 / K3 one side's chain check dropped; K5 `border` check dropped; K6 `added_by` check dropped; K7 Summary added counted as removed; M1 `shared()` "all have it" condition dropped; M2 group branch dropped; M3 region link check dropped; M4 level `==`→`>`; M5 `starts_with(prefix)` dropped; M9 rolled `links` ignored |
| Survives everything | M6 ghost guard and M8 side filter: each covers for the other, so a redundant pair, not a gap. M7 matrix guard: has no effect, because a matrix scene has no boxes. K8 `da != db` dropped: no effect, my cases only fail for their own reds. |

**4. Findings**

All of them cover the working tree above, and all are `introduced`.

1. **`crates/metaspec-core/src/diff.rs:181` — warning, CONFIRMED.**
   - **What was measured:** links that repeat the same text are matched by their position among the repeats (`#<n>`). Swapping two repeats gives two `changed` entries where nothing changed.
   - **What reaches it:** refs records (`<name>[].<key>`) and repeated `links` entries produce `#n` ids (design, D200 area). Fixtures carry `link:zz_a->zz_b:zz_flow#2`. Reordering a records list, or adding a link in `links` ahead of a link a refs field made (they share one counter), shifts the ids. That breaks "only what differs is marked".
   - **Fix:** within one id text, pair repeats with equal fields first, then pair the rest by position.
2. **`crates/metaspec-core/src/diff.rs:210` — note, INFEASIBLE.**
   - **What was measured:** `is_nesting` leaves out every field whose value equals the two digests, not only the class's `nests.field`. A second field holding the same digest text is hidden.
   - **What reaches it:** nothing found. I built the case; no pack has such a field.
   - **Fix:** leave out only the key the class's `nests.field` names.
3. **`web/ui/src/GraphView.tsx:80` and `:85` — warning, CONFIRMED.**
   - **What was measured:** a `change` word that is not in the enum draws the class `--undefined`, the title line `undefined` and an outline.
   - **What reaches it:** scenes are data a host passes to `GraphView` / `<metaspec-graph>`. A scene from a later release with a fifth word, or from a writer that does not validate, reaches it.
   - **Fix:** treat a word not in `CHANGE_CLASS` as absent.
4. **`crates/metaspec-layout/src/diff.rs:140` and `:179` — warning, CONFIRMED (category mutant).**
   - **What was measured:** D496 (group box, rolled edge) had no test. M1, M2 and M9 survived the unit's suite.
   - **What reaches it:** every view with `collapse: { groups }` and every rolled-up edge.
   - **Fix:** keep `vdiff_adv_a_group_box_and_a_rolled_edge...`.
5. **`crates/metaspec-layout/src/diff.rs:94` and `:160` — note, CONFIRMED (category mutant).**
   - **What was measured:** nested-level id filtering (M4, M5) and the region link rule (M3) were untested.
   - **Fix:** keep my three layout cases for them.
6. **`crates/metaspec-core/src/diff.rs:157`, `:223`, `:232`, `:83` — note, CONFIRMED (category mutant).**
   - **What was measured:** the one-sided chain cut, `border`, `added_by` and the summary counters were untested (K2, K3, K5, K6, K7).
   - **Fix:** keep my core cases for them.
7. **`web/ui/src/GraphView.tsx:142` — note, CONFIRMED (judgement).**
   - **What was measured:** the `<desc>` count looks only at top-level boxes, edges and badges. The unit's own `marked()` scene has 2 elements with `data-change`, and its desc says "1 ... differ". D498 says the desc tells how many differ.

**5. What I attacked and could not break**

- Reordered keys, parts and links: no false change.
- A renamed part, and a link whose endpoints change: both come out as removed plus added, per D493.
- Digests that differ while the inner graphs are equal; the depth cap matches the drawing (3 levels).
- Cycles on both sides; termination.
- Output order and determinism.
- Exit codes 0, 1 and 2 (the unit's CLI tests pass).
- Schema conformance, including nested `change`.
- The embed in a shadow root, which gets styles through `?raw`; no built bundle is committed.
- `variant-diff.scenes.sha256`: I checked it against a copy of the base commit's `web/ui/src`. The test passes there too, so D499's claim that it was written before this story holds.
- Small contract point, not a red case: `crates/metaspec/src/diff.rs:203` exits 1 when `--out` cannot be written, which D490 does not list.

**6. Paths I wrote outside the worktree**

`<scratch>/gvd/adv/`:
- `mut/`: a 12 MB copy of the tree, used for mutants
- `base/`: the base `web/ui` copy, with symlinks to the worktree's `fixtures` and `node_modules`
- `mutants.sh`, `suite.sh`
- the logs `*.log` and `mutants.out`

The mutant builds also left artifacts for the copy's crate paths in the worktree's own `target/`. I took and released my lease `adversary-gvd-1`.

**7.**

```findings
[
{"file":"crates/metaspec-core/src/diff.rs","line":181,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"repeats of one link text are matched by position, so swapping two repeats or adding one ahead of a refs-made link reports changed or added links where nothing changed"},
{"file":"crates/metaspec-core/src/diff.rs","line":210,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"every field equal to the two nested digests is left out, not only the class's nests field, so a second field holding the same digest text is hidden"},
{"file":"web/ui/src/GraphView.tsx","line":80,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a change word outside the enum draws class --undefined, an outline and the title line \"undefined\""},
{"file":"crates/metaspec-layout/src/diff.rs","line":140,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"D496 group box and rolled-edge sharing had no test; mutants M1, M2, M9 survived the unit's suite"},
{"file":"crates/metaspec-layout/src/diff.rs","line":94,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"nested-level path filtering and the region link rule were untested; mutants M3, M4, M5 survived the unit's suite"},
{"file":"crates/metaspec-core/src/diff.rs","line":157,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the one-sided chain cut, border, added_by and the summary counters were untested; mutants K2, K3, K5, K6, K7 survived the unit's suite"},
{"file":"web/ui/src/GraphView.tsx","line":142,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the desc count covers only top-level boxes, edges and badges, so marks inside nested drawings are not counted"}
]
```
