---
format: aep.planning-md/3
id: review-result:adversary-collapse-one-region-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:collapse-one-region
relations:
- reviews: story:collapse-one-region
revision: 1
---
# aep:adversary, pass 1, story:collapse-one-region


unit: story:collapse-one-region, working tree of <worktree> (base 3fbe0d9 plus the implementor's uncommitted change plus my test files)
verdict: NEEDS-CHANGE
cases: executed 687→690, red 1
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (a scratch directory)
needs-coordinator: none

**1. What I changed (test files only)**
`git diff --stat` shows only the two test-module lists. Each has 2 added lines: the implementor's line and mine.
```
 crates/metaspec-core/tests/cases/mod.rs   | 2 ++
 crates/metaspec-layout/tests/cases/mod.rs | 2 ++
```
Two new files, untracked:
- `crates/metaspec-core/tests/cases/collapse_one_region_adversary.rs` (97 lines)
- `crates/metaspec-layout/tests/cases/collapse_root_adversary.rs` (107 lines)

No implementation file was touched.

**2. Cases added**
- **`collapse_one_region_adv_a_lanes_view_draws_no_region_and_is_not_warned`** (core). **Red now.**
  - Input: a document where one region holds 11 of 12 parts.
  - Control: the same view with layout `nested` gets `view_collapse_one_region`. This passes.
  - Assertion: with layout `lanes` and `collapse: all`, there is no `view_collapse_one_region`. The schema says a lanes view ignores `collapse`, and `ViewSpec::from` drops it.
  - Red output from the run of this case alone:
    ```
    FAIL [   0.117s] (1/1) metaspec-core::main cases::collapse_one_region_adversary::collapse_one_region_adv_a_lanes_view_draws_no_region_and_is_not_warned
    panicked at crates/metaspec-core/tests/cases/collapse_one_region_adversary.rs:90:9:
    harbor: a lanes view ignores collapse and draws no box of a region, yet view_collapse_one_region says it does: ["one collapsed region (the region and the parts inside it) holds more than 90 % of the shown parts of harbors/zz-lanes.yaml; the view draws each of them as about one box"]
    Summary [   0.118s] 1 test run: 0 passed, 1 failed, 429 skipped
    exit 100
    ```
- **`collapse_root_adv_a_cycle_holding_everything_is_no_root`** (layout). **Green.**
  - Input: `u` and `w` sit in each other; `a`, `a1` and `b` sit in `w` at some depth.
  - Assertion: nothing is collapsed in rows, nested, matrix or cards, and `collapse_roots` returns an empty list.
  - This kills a mutant the suite misses (finding 2). The existing cycle case (`u`, `w`, `w1`) stays green with or without the guard.
  - I ran the rule as a jq copy in scratch on this input. With the guard: `{"roots":[],"collapsed":[]}`. Without the guard: `{"roots":["u","w"],"collapsed":["a"]}`.
- **`collapse_root_adv_a_ghost_outside_the_root_keeps_it_and_no_box_is_drawn_twice`** (layout). **Green.**
  - A ghost (a link end that is no part) outside the root leaves the root in place, and `a` is the only collapsed region.
  - Rows, nested and cards each draw `top`, `a` and `c` once (plus the ghost where the layout draws ghosts). `top` is no region box; `a` is one.

**3. Suite run, after the cases existed**
`cargo nextest run --workspace` (through the cargo shim):
```
     Summary [  25.867s] 690 tests run: 689 passed, 1 failed, 0 skipped
        FAIL [   0.110s] (143/690) metaspec-core::main cases::collapse_one_region_adversary::collapse_one_region_adv_a_lanes_view_draws_no_region_and_is_not_warned
exit 100
```
- The "before" count of 687 is from the implementor's gate log (`cor/gate2.log`: "687 tests run: 687 passed").
- `scripts/check-vocabulary.sh`: exit 0, no pack word in the code.
- Clippy with `--tests -D warnings` on metaspec-core and metaspec-layout: exit 0. `cargo fmt --check`: exit 0.

**4. Findings, covering the working tree above**

| # | file:line | verdict | origin | finding | what reaches it |
|---|---|---|---|---|---|
| 1 | `crates/metaspec-core/src/pack.rs:1355` | NEEDS-CHANGE | introduced | `view_collapse_one_region` is computed for a view of layout `lanes`. That layout ignores `collapse`, so the message "the view draws each of them as about one box" is false. | A manifest with `collapse` on a lanes view. The schema allows it and documents it as ignored. |
| 2 | `crates/metaspec-core/src/graph.rs:975` | CONFIRMED | introduced | No existing test fails when the guard `ancestors[&r].iter().all(\|a\| roots.contains(a))` is dropped. Without it, the parts on a cycle of `in` that holds everything become roots and an inner region is collapsed. My cycle case catches this. | A broken document with a cycle of `in` around every other part. cloudspec has `architectures/broken/container_cycle.yaml`, but its cycle does not hold everything. |
| 3 | `crates/metaspec-layout/src/cards.rs:4` | CONFIRMED | introduced | The module doc says "a region (an outermost part a shown part sits `in`) is one card with the lines of a collapsed region". Under `all`, a root fits that description and is now a plain card. | A reader of the cards module. |

Fix for 1: skip `collapse_warnings` (or at least the new warning) when `view.layout == Layout::Lanes`, the same way `ViewSpec::from` drops `collapse` for lanes. `view_region_edges` and the other collapse warnings already fire on lanes views at the base commit; that is a separate, older problem.

**5. What I attacked and could not break**
- **Layout and pack check agree:** both build their parent map from the same shown set (`blocks` and `where`). Neither counts ghosts.
  - The result does not depend on order: at each step at most one part qualifies as a root.
  - A root hidden by `where`, or a part outside the root hidden by the view: both sides give the same answer.
- **Chains of single holders, documents of one or two parts, a root with no region inside:** the result matches the design text.
- **The 90 % boundary:** exactly 90 % gives no warning (integer arithmetic, region counted, nested named regions counted once at the outermost).
- **`edges`:** `edges` as a root, as a region inside a root, and as an expanded holder between the root and inner regions all agree between the two sides.
- **Drill views:** the drill views of regions inside a root exist on the page (`overview/llm`, `regions/llm` on model-gateway-host). Focus views and drill views carry no collapse.
- **Byte stability:** the 104 cloudspec pages without a root are byte-equal to the base render; the 10 with a root differ.
  - No fixture manifest uses `collapse: all`, so the fixture pages cannot change.
- **Rows:** the wants come from the files with yq/jq, and the jq root rule matches the Rust one. Two broken implementations would be caught:
  - a warning computed on the old rule fails `collapse:none`;
  - no passthrough fails `overview:*`.
  - Passthrough one level only is caught only by the unit test, because cloudspec has no root two levels deep.

**6. Paths written outside the worktree**
- `<scratch>/cor-adv/`, holding `cycle.json`, `red-core.log`, `layout-cases.log`, `suite.log`, `vocab.log` and `clippy.log`.

Inside the worktree's own `target/`, the vocabulary check rewrote `target/check-vocabulary`; that is its normal output directory.

```findings
[
{"file":"crates/metaspec-core/src/pack.rs","line":1355,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"view_collapse_one_region fires on a lanes view, which ignores collapse, and says the view draws the document as about one box; red case collapse_one_region_adv_a_lanes_view_draws_no_region_and_is_not_warned"},
{"file":"crates/metaspec-core/src/graph.rs","line":975,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"dropping the guard that a root sits in no part but earlier roots kept the suite green; a cycle of in holding everything then makes roots and collapses an inner region, now caught by collapse_root_adv_a_cycle_holding_everything_is_no_root"},
{"file":"crates/metaspec-layout/src/cards.rs","line":4,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the cards module doc still calls every outermost part a shown part sits in a region card, which a root under collapse all no longer is"}
]
```
