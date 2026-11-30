---
format: aep.planning-md/3
id: review-result:adversary-graph-predicates-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-predicates
relations:
- reviews: story:graph-predicates
revision: 1
---
# aep:adversary, pass 1, story:graph-predicates


adversary graph-predicates pass 1

```
unit: story:graph-predicates, uncommitted working tree <worktree> on bff84fd
verdict: CONFIRMED (one gap in the test suite, no defect in the code)
cases: executed 32→43, red 0
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory (<scratch>/gpr/adv/)
needs-coordinator: none
```

**1. What I touched**

`git --no-pager diff --stat` lists only the unit's tracked files: `CHANGELOG.md | 20`, `Cargo.lock | 8`, `Cargo.toml | 3`, `design/metaspec.md | 48`. The crate itself is untracked (`?? crates/metaspec-graph/`), so it does not show there. Inside it I changed two test paths:
- new: `<worktree>/crates/metaspec-graph/tests/cases/adversary.rs`
- one added line `mod adversary;`: `<worktree>/crates/metaspec-graph/tests/cases/mod.rs`

No non-test path changed. `diff -r` shows `src/` is byte-identical to my pristine copy, and no mutant was applied inside the worktree.

**2. Cases added, all in `adversary.rs`, all green now**

I ran them alone first: `cargo nextest run -p metaspec-graph -E 'test(/^cases::adversary::/)'` gave `11 tests run: 11 passed, 32 skipped`. None was red on the real code, so there is no red output to quote. Each asserts a documented rule against the code:
- `the_witness_is_least_by_the_whole_node_sequence_not_by_the_least_next_node` (D6/D585): the tie where choosing the least next node greedily gives the wrong path.
- `node_ids_decide_before_types_and_then_the_least_type_per_step` (D6).
- `a_chain_of_50000_nodes_runs_on_a_128_kib_stack` (README "Size", D588): cycles, tree, path, reachable and reaching on a thread with a 128 KiB stack. Takes 0.87 s.
- `unicode_ids_are_ordered_by_their_bytes`: U+FFFF sorts before U+1F600; NFD and NFC forms are different nodes.
- `json_with_unknown_fields_and_null_ends_reads_in` (D581/D3): unknown fields at every level, `null` ends, a numeric link `id`, duplicate part ids, `#2` repeats.
- `a_link_end_that_is_no_part_reaches_nothing_and_is_reached_by_nothing`: P2 and P3 from a node that is not a part.
- `layers_name_only_edge_ends_and_list_same_layer_pairs_explicitly` (D7).
- `an_empty_only_set_follows_no_edge_anywhere` (D4), checked across every predicate.
- `parallel_links_from_one_parent_are_one_parent_in_both_orientations` (D8).
- `an_edge_whose_end_part_is_removed_is_a_removed_edge` (P7).
- `a_dense_core_a_long_ring_and_a_fan_out_answer_in_time`: 138² core + 1,000-node ring + fan-out, plus 20,000 repeated links. Takes 0.84 s, each predicate under 5 s.

No test runs over 5 s.

**3. Suite run, after the cases existed**

`cargo nextest run -p metaspec-graph`: `Starting 43 tests across 1 binary` … `Summary [5.500s] 43 tests run: 43 passed, 0 skipped`, exit 0. The test step budget holds.

Mutants: 31 hand-made mutants, applied to a copy of the crate in scratch. Each ran the unit's own suite (my cases deselected, 32 tests), built in the worktree's `target/`.
- **Killed (27):** M01–M05 (order and dedup), M07, M09–M13, M30 (on-stack test, self-loop, both sorts, low-link, and `<=` in the root test), M15–M19 (BFS order, reversed adjacency, reverse search, last parallel edge as witness), M20, M21, M29 (layers), M22–M25 and M28 (the parent check: dedup, wrong end, self-parent, roots, types used for cycles), M26 (diff), M27 (empty `Only` follows everything).
- **Survived, equivalent (3):**
  - M06: `low[v].min(low[w])` is still a correct Tarjan for strongly connected components.
  - M08: `low >= order` in the root test means the same as `==`, since low never exceeds order.
  - M14: dropping the early stop in `path` changes only speed, not output.
- **Survived, real gap (1):** M31, a recursive Tarjan in place of the iterative one. The unit's suite stays green. My chain case kills it:
  ```
  SIGABRT [   0.792s] (10/11) metaspec-graph::main cases::adversary::a_chain_of_50000_nodes_runs_on_a_128_kib_stack
  thread '<unknown>' (3439489) has overflowed its stack
  fatal runtime error: stack overflow, aborting
  ```

**4. Findings**

| # | file:line | verdict | origin | what was measured | what reaches it |
|---|---|---|---|---|---|
| 1 | `crates/metaspec-graph/README.md:82` | CONFIRMED | introduced | Nothing in the unit's suite checks the README and D588 promise that a long chain does not overflow a small stack. Its deepest search is the 1,000-node chain in `size.rs` on a 2 MiB test thread, and a recursive Tarjan (M31) passes it. `adversary.rs::a_chain_of_50000_nodes_runs_on_a_128_kib_stack` closes the gap. | Windows targets and adopter threads with small stacks, named in D588. |
| 2 | `crates/metaspec-graph/src/model.rs:12` | CONFIRMED | introduced | `Graph`, `Part` and `Link` have all-public fields and no `#[non_exhaustive]`. Adding a field later (a link's `id`, a part's `inside`) breaks every adopter that builds them with struct literals, as the crate's own tests do (`tests/cases/model.rs`). | The outside adopter who depends on a git tag; the public API is the contract. |

**5. Attacked and not broken**
- Acceptance row 1: `cargo tree -e normal` shows only `serde`; none of the barred crates appear.
- Acceptance row 2: a `HashMap` added to a scratch copy fails `cargo clippy --all-targets -D warnings` with `disallowed_types`.
- `check-public.sh` and `check:vocabulary` pass. One label in my file, `"tree"`, was a pack word; I renamed it.
- Duplicate part ids, unknown ends, missing or null fields, identical parallel links, self-loops, and an empty `Only` set.
- The witness tie-break: I checked the proof that BFS gives the least path by hand, and it held against tie shapes the suite does not have.
- P4 with an unmapped end and with same-layer edges.
- P6 in both orientations, a forest, two parents through parallel links, and a cycle that uses another edge type.
- P7 with `#n` repeats and reordered input.
- Unicode and byte order of ids.
- A 50,000-node chain on a 128 KiB stack.
- The dense-core, long-ring and fan-out shape at 20,000+ edges.
- JSON with unknown fields.
- The README example, which `model.rs` already tests.

**6. Paths written outside the worktree**
- `<scratch>/gpr/adv/`, which holds:
  - `ws/`: a scratch workspace with a copy of the crate, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.config/nextest.toml`, and `fixtures` as a symlink to the worktree's fixtures.
  - `pristine/src/`, `mutants.txt`, `run-mutants.sh`, `scc-recursive.rs`, `mutants.log`, `mutants-unit-suite.log` and `out-M*.txt`.
- Also new, inside the worktree but gitignored: `<worktree>/target/` (91 MB). The mutant builds put it there; it did not exist before.

```findings
[
{"file":"crates/metaspec-graph/README.md","line":82,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no case of the unit runs a deep chain on a small stack, so a recursive Tarjan (mutant M31) passes the whole suite; the case a_chain_of_50000_nodes_runs_on_a_128_kib_stack in tests/cases/adversary.rs kills it"},
{"file":"crates/metaspec-graph/src/model.rs","line":12,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"Graph, Part and Link expose every field with no non_exhaustive, so adding a field after 0.3.0 breaks any adopter that builds them by struct literal"}
]
```
