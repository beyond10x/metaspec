---
format: aep.planning-md/3
id: review-result:adversary-part-block-field-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
# aep:adversary, pass 1, story:part-block-field

unit: story:part-block-field, uncommitted working tree on base 21da006 (branch part-block-field)
verdict: NEEDS-CHANGE
cases: executed 320→329, red 2
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 4 paths
needs-coordinator: whether an empty text counts as a block word (finding 2). Whether the stale "every field but `block`" texts belong to this story (finding 1).

**1. Diff of what I touched** (all test files):
- `crates/metaspec-core/tests/cases/mod.rs`: 1 line added (`mod block_field_adversary;`)
- `crates/metaspec/tests/main.rs`: 1 line added (`mod block_field_adversary;`). The other 114 lines in this file's diff are the implementor's.
- new, untracked: `crates/metaspec-core/tests/cases/block_field_adversary.rs`
- new, untracked: `crates/metaspec/tests/block_field_adversary/mod.rs`

I changed no implementation file. `git diff --exit-code -- fixtures/manifests` exits 0. I ran rustfmt on my two new files only.

**2. Cases added**

Core module (`cases/block_field_adversary.rs`):
- `block_field_adv_graph_schema_names_blocks_field_for_fields`: **red**. Asserts that the graph schema's description of `Part.fields` mentions `blocks.field`. Run alone:
  `panicked at crates/metaspec-core/tests/cases/block_field_adversary.rs:173:5: the graph schema says of Part.fields: Every field but `block`, a marked place read as its value.`
- `block_field_adv_empty_text_is_passed_over`: **red**. With `[zz_field_a, zz_field_b]`, a part with `zz_field_a: ""` and `zz_field_b: zz_word_b` should get `zz_word_b`. Run alone:
  `assertion `left == right` failed: harbor: an empty text in the first listed field  left: Some("")  right: Some("zz_word_b")`
- Green (found nothing):
  - `block_field_adv_null_is_passed_over`
  - `block_field_adv_list_is_passed_over`
  - `block_field_adv_number_and_boolean_take_their_alias`
  - `block_field_adv_field_named_like_an_alias_word`
  - `block_field_adv_alias_of_an_alias_is_refused`
  - `block_field_adv_pack_check_reads_the_listed_field`: with `field: zz_field_a`, every `collapse.groups` entry that has `by` warns `view_unknown_group_field`; the fixture's own manifest does not warn. This kills the mutant that passes `[block]` at `pack.rs:1018`, which no other Rust test catches. I argued this from the code and did not run it against a mutated copy.

Binary module (`block_field_adversary/mod.rs`):
- `block_field_adv_page_reads_the_listed_field`: **green**. `metaspec render` with `field: zz_field_a` draws no part with a block, and a part's `block` shows up in `fields`. This kills the mutant that passes `[block]` at `document.rs:131`; before this case only the cloudspec acceptance row guarded that line. Also argued, not run against a mutant.
- Its first run failed on my own mistake (an HTML file without a data element), not on a finding. I fixed the case and the rerun was green.

**3. Suite run** (after the cases existed):
`cargo nextest run --locked --workspace` gave `Starting 329 tests across 3 binaries`, `Summary [4.439s] 329 tests run: 327 passed, 2 failed`, exit 100. The two failures are the red cases above.

**4. Findings** (they cover the uncommitted tree on base 21da006)

| # | file:line | verdict | origin | what reaches it |
|---|---|---|---|---|
| 1 | `schema/metaspec-graph-1.schema.json:24` | NEEDS-CHANGE | introduced | Any pack whose `blocks.field` leaves out `block` gets `block` in `Part.fields`, and the schema still says "Every field but `block`". The same stale text is in `spec/domains/documents.yaml:383`, `design/metaspec.md:731` and `:1511`, and the doc comment of `where_selects` at `manifest.rs:594`. Only `graph.rs:46` was updated. |
| 2 | `crates/metaspec-core/src/graph.rs:224` (`find_map(name_of)`) | INFEASIBLE | introduced | An empty text in the first listed field wins over the next listed field, and the part gets the block `""`. No view, hub or collapse entry can name that block (each is a `$defs/key`). The docs show it as `` (no block of the pack). I built this state; I found no producer that writes `block: ""`. Possible fix: `name_of(...).filter(|w| !w.is_empty())`. |
| 3 | `schema/metaspec-pack-1.schema.json:315` | INFEASIBLE | introduced | A view's `where` refuses the key `block` even when `blocks.field` leaves `block` out, where `block` is an ordinary field. Meanwhile a listed field (`kind`) can be selected by its raw word. The design text "`where` … read the resolved block" (`design/metaspec.md`, block word field section) is inaccurate: `where` reads the raw field. No pack sets this up today. |

**5. Attacked and could not break**
- Null, list and mapping values are passed over; numbers and booleans are read as words and their aliases apply.
- Field names and alias words do not mix; an alias of an alias is refused.
- Inheritance copies `blocks` whole.
- `pack check` and render both read through `Blocks::fields()`.
- Every manifest goes through `parse`, so the schema check cannot be bypassed.
- None of the new alias words appear as a string literal in `crates/` or `web/*/src`.
- At cloudspec main 08fb5d0 every part that has a `kind` also writes `block`, and the `format.json` kinds match the 7 new aliases.
- I reviewed the acceptance shell rows and did not run them (an acceptance run is going on in this tree).

**6. Paths written outside the worktree**
- `<scratch>/pbf-adv/core-alone.log`
- `<scratch>/pbf-adv/bin-alone.log`
- `<scratch>/pbf-adv/suite.log`
- the directory `<scratch>/pbf-adv/` itself
- I also took and released my own worktree session lease, `pbf-adversary-7692c92a`.

```findings
[
{"file":"schema/metaspec-graph-1.schema.json","line":24,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"Part.fields is still described as every field but block although an unlisted block key is now a field; same stale text in spec/domains/documents.yaml:383, design/metaspec.md:731 and :1511, manifest.rs:594 (test block_field_adv_graph_schema_names_blocks_field_for_fields)"},
{"file":"crates/metaspec-core/src/graph.rs","line":224,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"an empty text in the first listed field wins over the next listed field and yields the block \"\" that no view can name (test block_field_adv_empty_text_is_passed_over; constructed, no producer found)"},
{"file":"schema/metaspec-pack-1.schema.json","line":315,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"where refuses the key block even when blocks.field does not list it and block is a plain field, and the design says where reads the resolved block while it reads the raw word of a listed field"}
]
```
