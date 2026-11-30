---
format: aep.planning-md/3
id: review-result:adversary-group-by-path-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:group-by-path
relations:
- reviews: story:group-by-path
revision: 1
---
# aep:adversary, pass 1, story:group-by-path


unit: story:group-by-path, uncommitted tree at <worktree> (base 33af574)
verdict: NEEDS-CHANGE (one small boundary defect. The main behaviour holds on every input I tried.)
cases: executed 753→754, red 1
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path
needs-coordinator: whether D351 should join list items in a fixed order instead of document order (finding 2 contradicts an accepted decision)

**1. `git --no-pager diff --stat`**

The stat lists the implementor's 10 changed files plus mine. I changed only two files, and both are tests:
- `crates/metaspec-core/tests/cases/mod.rs` (+1 line, `mod group_by_path_adversary;`)
- `crates/metaspec-core/tests/cases/group_by_path_adversary.rs` (new, untracked)

No implementation file was touched.

**2. Case added**

`crates/metaspec-core/tests/cases/group_by_path_adversary.rs::group_by_path_adversary_position_is_written_as_a_marker_writes_it` is red now.

It checks that a list position follows the `Marker.path` convention, as D350 claims. That convention is `i.to_string()` in `graph.rs` `unmark`, so a position is plain digits. On the list `[zz_a, zz_b]`, `nest.list.+0` and `nest.list.01` should not resolve. On a mapping, `01` stays the key `01`.

Run alone (`cargo nextest run -p metaspec-core --test main group_by_path_adversary`), before the suite:
```
FAIL [0.008s] (1/1) metaspec-core::main cases::group_by_path_adversary::group_by_path_adversary_position_is_written_as_a_marker_writes_it
panicked at crates/metaspec-core/tests/cases/group_by_path_adversary.rs:26:5:
assertion `left == right` failed: `+0` is no position of Marker.path
  left: Some("zz_a")
 right: None
Summary [0.010s] 1 test run: 0 passed, 1 failed, 471 skipped
exit 100
```

**3. Suite, run after the case existed**

`cargo nextest run --workspace --locked --no-fail-fast`:
```
Starting 754 tests across 3 binaries
FAIL [0.005s] (239/754) metaspec-core::main cases::group_by_path_adversary::group_by_path_adversary_position_is_written_as_a_marker_writes_it
Summary [24.325s] 754 tests run: 753 passed, 1 failed, 0 skipped
exit 100
```
The suite is red only on my case, so all existing goldens still pass. The before count of 753 comes from the implementor's gate.log.

**4. Findings** (cover the tree above)

1. **Positions too lenient** (`crates/metaspec-core/src/manifest.rs:1310`). NEEDS-CHANGE, introduced, note.
   - Measured: `segment.parse::<usize>()` accepts `+0` and `01`. The same segment on a mapping reads the key `01`, so one segment means two different things. The red case above shows it.
   - What reaches it: only a pack author who writes such a `by`. None found. The fix is to accept a segment only when it is all ASCII digits and equals `i.to_string()`.
2. **Same engines in a different order make two boxes** (`manifest.rs:1326`, `texts.join(", ")`). CONFIRMED, introduced, warning, judgement.
   - Measured: I rendered a probe document with `metaspec-new`. `[valkey, memcached]` and `[memcached, valkey]` became two boxes, `key_value_store=valkey, memcached` and `key_value_store=memcached, valkey`. `[memcached, memcached]` got the value `memcached, memcached` instead of joining `memcached`.
   - What reaches it: cloudspec's `engines.required` means "pick one of these", so it is a set and authors write it in any order. P2 chose document order, so this contradicts an accepted decision and is the coordinator's call.
3. **Join can merge different values** (`manifest.rs:1326`). CONFIRMED, introduced, note.
   - Measured: the same probe put the one-item list `["valkey, memcached"]` into the box of the two-item list `[valkey, memcached]` (members p-ab1, p-ab2, p-joined).
   - What reaches it: an item that contains `, `. None found in cloudspec, so the reach is unproven.
4. **The scalar row is weaker than the acceptance it guards** (`scripts/acceptance.d/cloudspec-group-path.sh:133`, `gp_check`). CONFIRMED, introduced, note, judgement.
   - Measured: the row checks that each drawn box agrees with itself and with the documents. It does not check that each part that should be in a box is in it, and it reads `by.field` from the page under test. A part falling out of its box stays green here. Other rows catch the nearby cases I tried: no box at all (`scalar-reach`), parts with no value skipped (`none`), a box of one part (`memcached`).
   - None of the 5 boxes the row reaches is grouped by a number value: `min_size` never resolves.

**5. Attacked, could not break**
- **Pack check and layout disagreeing:** both call `group_by_value` on the same `fields`, so for any part the check sees, it warns exactly when no part gets `Some`. The two still look at different sets of parts (the check ignores aliases, `where` and `blocks` filters the layout applies), but that was already so before this change.
- **Byte stability:** in the three real pack manifests under `packs/`, `collapse.groups` appears nowhere, so the layout's `groups()` returns early. Only the harbor fixture uses `by: draught`, and its goldens are green.
- **Box id injection:** `=` cannot occur in a block key (schema pattern). View ids with `, `, spaces or `=` are escaped by `view_key` in `page.rs` and `anchor.ts`.
- **Other boundaries:** a negative or out-of-range index gives `None`. A path through null gives `None`. An empty segment gives `None`. An exact key wins only at the top level, as written.
- **Scoped behaviours:** `where` is unchanged. `cards.summary` still uses `group_value`. The title is `<block> (no <path>)`.
- **Mutants:** the unit tests catch dropping the exact-key rule, the empty-item filter, changing the separator, or reverting the check to `contains_key`.
- **Rows:** each row goes red if render or pack check fails.

**6. Paths written outside the worktree**
- `<scratch>/gbp/adversary/` (`pack/`, `m.yaml`, `out/`, `state/`, `render.log`, `case1.log`, `suite.log`)

```findings
[
{"file":"crates/metaspec-core/src/manifest.rs","line":1310,"category":"boundary","severity":"note","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a list position segment accepts `+0` and `01` (usize parse) although D350 names the Marker.path convention of plain `i.to_string()` digits, and the same segment reads the key `01` on a mapping"},
{"file":"crates/metaspec-core/src/manifest.rs","line":1326,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"joining in document order splits needs open to the same engine set into two boxes (`valkey, memcached` vs `memcached, valkey`), and duplicate items make a value of their own"},
{"file":"crates/metaspec-core/src/manifest.rs","line":1326,"category":"property","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the `, ` join is not injective, so the one-item list `[\"valkey, memcached\"]` lands in the box of `[valkey, memcached]`"},
{"file":"scripts/acceptance.d/cloudspec-group-path.sh","line":133,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"group-path:scalar checks only the boxes drawn against the documents, so a part that falls out of its box stays green, and no reached box has a number value"}
]
```
