---
format: aep.planning-md/3
id: review-result:adversary-contract-blocks-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:contract-blocks
relations:
- reviews: story:contract-blocks
revision: 1
---
# aep:adversary, pass 1, story:contract-blocks

unit: story:contract-blocks, uncommitted working tree on base 5f7070e (`<worktree>`)
verdict: CONFIRMED (two warnings, the rest notes; no blocker)
cases: executed 562→566, red 3
origin: introduced 6 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: whether the pack-words exclusion stands, given the measurement in finding 1

**1. Diff stat**

`git --no-pager diff --stat`: 12 files changed, 268 insertions(+), 18 deletions(-). That is the implementor's 12 files plus my 2 lines. All my changes are test files:
- `crates/metaspec-core/tests/cases/mod.rs`: +1 line, `mod contract_blocks_adversary;`
- `crates/metaspec-layout/tests/cases/mod.rs`: +1 line, the same
- new, untracked: `crates/metaspec-core/tests/cases/contract_blocks_adversary.rs`
- new, untracked: `crates/metaspec-layout/tests/cases/contract_blocks_adversary.rs`

No implementation, `packs/` or `scripts/` file was touched.

**2. Cases added** (each run alone first; red output verbatim)

- **core `contract_blocks_adversary_pack_words_name_the_contract_blocks_and_their_layer`: RED.** It loads a pack with one contract and a contract layer, then asserts that `words()` contains the contract block and the layer name.
  `harbor: the contract block is no word of the pack`
- **core `contract_blocks_adversary_a_stem_that_is_the_domain_of_a_block_adds_no_block`: RED.** A file `harbor.ledger.yaml` is the domain of block `ledger`. The case asserts it adds no block (or that the pack is refused, as such an alias is).
  `harbor: the contract block harbor.ledger is the domain of the block ledger`
- **layout `contract_blocks_adversary_a_contract_layer_on_a_used_number_is_told_apart`: RED.** The contract layer reuses a block layer's number under another name.
  `harbor: the groups "0 zz_contract_layer" and "0 bedrock" share the colour blue`
- **core `contract_blocks_adversary_paths_and_names`: GREEN** (probe):
  - a `..` path is refused by the schema;
  - a path that is a symlink to a directory outside the pack is refused with `path_leaves_pack`;
  - an empty directory gives no contracts and the pack loads;
  - the same stem in two subdirectories gives one block;
  - a dotted stem is kept (`zz.dotted`);
  - a hidden file and a symlinked directory are skipped.

**3. Suite run**

Command: `slot --timeout 30m sh -c 'task web:install && task check'`.

The first two runs stopped on my own files, before any test ran: `cargo fmt --check`, then clippy `single_element_loop`. I fixed both inside my test file. Third run, `target/adv-cb/gate3.txt`:
```
Summary [   8.708s] 566 tests run: 563 passed, 3 failed, 0 skipped
FAIL metaspec-core::main cases::contract_blocks_adversary::contract_blocks_adversary_pack_words_name_the_contract_blocks_and_their_layer
FAIL metaspec-core::main cases::contract_blocks_adversary::contract_blocks_adversary_a_stem_that_is_the_domain_of_a_block_adds_no_block
FAIL metaspec-layout::main cases::contract_blocks_adversary::contract_blocks_adversary_a_contract_layer_on_a_used_number_is_told_apart
exit 201
```
The slowest test took 5.3 s; none of mine took over 0.3 s.

**4. Findings** (they cover the working tree on 5f7070e)

1. **`crates/metaspec-core/src/words.rs:43`: CONFIRMED, introduced, warning.**
   - Measured: `pack words` leaves out the contract blocks and the contract layer. So `scripts/check-vocabulary.sh` cannot catch a contract word written into metaspec's code, though the story says "No word of a pack in the code".
   - The design gives the reason as "`queue` and `stream` are common words of code". That does not hold under the check's own rules: a letters-only word is matched only as a `"word"` literal, a word with `_` as a whole word. I grepped `crates/` and `web/*/src` for all 17 cloudspec contract stems under those rules: 0 hits. Including them would flag nothing today.
   - What reaches it: the vocabulary gate on every run.
   - Fix to name: chain `pack.contracts` in `words()`.
2. **`packs/cloudspec.yaml:13` together with `palette.rs:22`: CONFIRMED, introduced, warning.**
   - Measured: in cloudspec's real site, "0 protocols" and "13 actors" are now both blue. Before this change cloudspec had 11 layers, all in distinct colours.
   - The CHANGELOG states this, but no row or test shows it to a reader of the change. A design call for D185.
   - What reaches it: cloudspec's pages and site.
3. **`crates/metaspec-core/src/pack.rs:918`: INFEASIBLE, introduced, note.**
   - Measured: nothing stops a contract layer number from colliding with a block layer. With the manifest mutated to `layer.number: 2`, the site shows "2 contracts" (17 blocks) and "2 infrastructure" both violet, nothing warns, and all 7 acceptance rows stay green.
   - What reaches it: nothing found; cloudspec uses the free number 1.
4. **`crates/metaspec-core/src/pack.rs:924`: INFEASIBLE, introduced, note.** A contract stem that equals a block's domain becomes a second block. An alias key equal to a domain is refused for the same reason. What reaches it: nothing found; cloudspec's stems have no `cloud.` prefix.
5. **`scripts/acceptance.d/cloudspec-contract-blocks.sh:124`: INFEASIBLE, introduced, note.**
   - Read in the script: `contracts:unknown_colour` takes the unknown colour from a box drawn in an unknown block. With no such box it prints `-` against the expected `0`, which is red. So the row would go red once cloudspec has no unknown parts left, which is the direction of this story.
   - What reaches it: today only cloudspec's deliberately broken architecture (kind `relay`) keeps a box there.

Acceptance-row mutants, run with the implementor's `rowrun.sh` against cloudspec 74a1185 (`target/adv-cb/mutants.log`):

| Manifest mutant | Result |
|---|---|
| unchanged (control) | all green |
| `contracts` dropped | red on 6 rows |
| `path: contracts/ci` | red on 6 rows |
| `path: blocks` | red on 4 rows |
| `layer` dropped | red on `unknown_colour` (17) |
| `path: contracts/core` | green; every kind in use is under `core/`, so this is the same drawing |
| `layer.number: 2` | green; this is finding 3 |

`contracts:outside_layers` is derived, not hard-coded: it reads external parts whose word is not a kind or block of cloudspec's `format.json`, not a contract stem and not a block in `pack check`. It compares counts, not sets.

**5. Attacked and could not break**
- A path outside the pack, by `..` or by symlink, a missing path, and a path to a file: all refused.
- An empty directory, duplicate stems, dotted stems, hidden files, symlinked directories: handled as stated.
- An alias to a contract block, and an alias that shadows a contract: the alias wins, as stated.
- `pack check` output for cloudspec is the same before and after apart from the manifest (20 blocks, 11 layers).
- The quality digest stays byte-equal for packs without contracts (`skip_serializing_if`); the gate's goldens are unchanged.
- A `layer_colour` mutant that brings slate back is caught by the implementor's 14-layer test; a shift in colour order is caught by the orchard goldens.
- The cloudspec checkout stayed clean: `git status --ignored` is empty before and after.

**6. Paths written outside the worktree**

None. My probes are in `<worktree>/target/adv-cb/` (`mutants.sh`, `mutants.log`, `m/`, `gate*.txt`; 180K). I removed the rendered `w-*` directories I had made there.

```findings
[
{"file":"crates/metaspec-core/src/words.rs","line":43,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"pack words omits contract block names and the contract layer, so check-vocabulary cannot catch a contract word in code; the design's reason fails, as none of cloudspec's 17 stems matches under the check's rules today"},
{"file":"packs/cloudspec.yaml","line":13,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the contract layer makes cloudspec 12 layers for 11 non-slate colours, so layers 0 (protocols) and 13 (actors) are both blue where they were distinct before"},
{"file":"crates/metaspec-core/src/pack.rs","line":918,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a contract layer number equal to a block layer's number under another name gives two legend groups in one colour with no warning, and every acceptance row stays green"},
{"file":"crates/metaspec-core/src/pack.rs","line":924,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a contract stem equal to a block's domain makes a second block, though an alias key equal to a domain is refused"},
{"file":"scripts/acceptance.d/cloudspec-contract-blocks.sh","line":124,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"contracts:unknown_colour prints \"-\" against 0 (red) when no part is drawn in an unknown block, the very state the story moves cloudspec toward"}
]
```
