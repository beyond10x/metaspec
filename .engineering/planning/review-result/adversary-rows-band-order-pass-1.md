---
format: aep.planning-md/3
id: review-result:adversary-rows-band-order-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:rows-band-order
relations:
- reviews: story:rows-band-order
revision: 1
---
# aep:adversary, pass 1, story:rows-band-order


unit: story:rows-band-order, uncommitted tree at <worktree> (base 33af574)
verdict: NEEDS-CHANGE
cases: executed 759→761, red 1
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (directory <scratch>/rbo/adversary/)
needs-coordinator: none
```

**1. What I changed in the tree.** Nothing is committed yet, so `git --no-pager diff --stat` shows the implementor's 19 files plus mine. Everything I added is a test file:
```
 crates/metaspec-core/tests/cases/mod.rs            | +1  (mod band_order_adversary;)
 crates/metaspec-layout/tests/cases/mod.rs          | +1  (mod band_order_adversary;)
?? crates/metaspec-core/tests/cases/band_order_adversary.rs     (new)
?? crates/metaspec-layout/tests/cases/band_order_adversary.rs   (new)
```
I did not edit any implementation file. I used rustfmt only on my two new files.

**2. Cases added**

- `crates/metaspec-layout/tests/cases/band_order_adversary.rs::band_order_with_wrap_width_keeps_the_rows_of_each_band` is **red now**.
  - Setup: band `upper` has `u1`; band `lower` has `l1` and `l2`; two links with long labels run from `u1`. The view uses `wrap_width: 700`.
  - It first checks the setup: without `order` the titles are `3 upper | 1 lower (1/2) | 1 lower (2/2)`.
  - It then asserts that with `order: [lower]` the titles are the titles without the key, moved by the list. That is the unit's own claim in its documents and in its `moved()` test helper.
  - Output when run alone, before the suite:
  ```
  panicked at crates/metaspec-layout/tests/cases/band_order_adversary.rs:118:5:
  assertion `left == right` failed: with order the bands are those without it, moved by the list
    left: ["1 lower", "3 upper"]
   right: ["1 lower (1/2)", "1 lower (2/2)", "3 upper"]
  ```
  - rustfmt later moved that assertion to line 123.

- `crates/metaspec-core/tests/cases/band_order_adversary.rs::band_order_takes_the_layer_name_of_the_contract_blocks` is **green on the tree** and catches a mutant.
  - Setup: each fixture pack gets a copy with an invented contract block in an invented layer `zz_contract_layer`, plus a rows view with `order: [zz_contract_layer]`.
  - It checks the setup: without contract blocks, the view gets exactly 1 `view_unknown_band`. With them it gets none.
  - The mutant is a copy of the tree with `.chain(&contracts)` removed from `band_words` (pack.rs:677). The case alone against that copy is red:
  ```
  panicked at crates/metaspec-core/tests/cases/band_order_adversary.rs:66:9:
  assertion `left == right` failed: harbor: the layer of the contract blocks is a band word
    left: ["order names the band zz_contract_layer, which is no layer name, family name or band word of the pack"]
   right: []
  ```
  - On the same mutant the whole workspace ran 761 tests: 759 passed. Only my two cases failed, so no existing test catches the mutant. The acceptance rows don't either: they name only `scope`, `actors` and `zz no band`.

**3. Suite on the tree, after the cases existed**
```
cargo nextest run --workspace --locked --no-fail-fast   (essbin first on PATH)
FAIL [0.113s] (613/761) metaspec-layout::main cases::band_order_adversary::band_order_with_wrap_width_keeps_the_rows_of_each_band
Summary [24.859s] 761 tests run: 760 passed, 1 failed, 0 skipped
exit 100
```
The "before" count of 759 comes from the implementor's run in `rbo/gate2.log`.

**4. Findings**

| file:line | finding | verdict | origin |
|---|---|---|---|
| crates/metaspec-layout/src/rows.rs:289 | The `wrap_width` cut counts the labels from the row above. When `order` changes which band is above, a band's rows change. The documents promise otherwise: rows.rs:23 ("Nothing but the order of the bands changes"), design D340, and the pack schema at :561. Measured by the red case above. What reaches it: a schema-valid rows view with both `wrap_width` and `order`. No real or fixture pack sets `wrap_width` on a rows view today. Possible fixes: cut each band with the row above it that it has without `order`, then reorder; or state in the documents that the cut may change. | NEEDS-CHANGE (warning) | introduced |
| crates/metaspec-core/src/pack.rs:677 | No test guards the layer names of contract blocks as band words, because no fixture pack has contract blocks. The cloudspec band `contracts` relies on it. My added case now guards it. | CONFIRMED (note) | introduced |

**5. What I attacked and could not break**
- **Byte stability without the key:** I rendered orgspec, agenticspec and cloudspec with `rbo/metaspec-base` and with the tree's binary. All three page trees are identical (186, 104 and 698 pages). The base binary is the implementor's; I could not prove what it was built from.
- **False positives on the real packs:** I took every band word from the rendered titles of the rows views, reversed the list and put it on every rows view. `pack check` gave 0 `view_unknown_band` for all three packs. All 8, 13 and 117 rows scenes came out as the titles without the key, moved. Boxes and edges were the same, and the other layouts stayed byte for byte.
- **Fixture packs, same probe:**
  - harbor: 32 rows scenes, covering `rows: family` with `wrap: 3`, collapsed blocks, groups, and the views made of them.
  - orchard: the `hubs` band.
  - All moved correctly, with no warnings.
- **Wrapped bands with `wrap`:** they stay together.
- **The schema refuses** an empty list, a word listed twice, and `''`.
- **Case:** matching is exact in both the check and the layout, so they agree.
- **A word that is both a layer name and a family name:** both bands move together, as D340 says.
- **Focus view:** it takes no `order`.
- **Cards drill-down views:** they take no `order`, consistent with D341.
- **The acceptance rows when metaspec fails:**
  - `row` refuses an empty want.
  - A failed render or check turns `moved`, `kept`, `other` and `warnings` red.
  - Your groups literal `3 scope | 13 actors | ... | block the pack does not have` matches the real render.

**6. Paths written outside the worktree.** All are under `<scratch>/rbo/adversary/`:
- `bytes.sh`, `bytes.log`, `bytes/` (renders by the base and the new binary, plus state)
- `words.sh`, `words.log`, `words/`
- `words-fixtures.sh`, `words-fixtures.log`, `words/harbor`, `words/orchard`, `fx/`
- `mut-contracts/` (mutated copy of the tree with its own `target/`), `mut-contracts.log`, `mut-contracts-suite.log`
- `suite.log`

The tests also wrote under the tree's own `target/`, through `CARGO_TARGET_TMPDIR`.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-layout/src/rows.rs","line":289,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"with wrap_width the cut of a band depends on the band drawn above it, so order changes a band's (k/m) rows, against \"only the order of the bands changes\" in rows.rs:23, design D340 and the pack schema"},
{"file":"crates/metaspec-core/src/pack.rs","line":677,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"removing the contract blocks from the band words leaves all 759 existing tests green, since no fixture pack has contract blocks; band_order_adversary.rs in metaspec-core now catches it"}
]
```
