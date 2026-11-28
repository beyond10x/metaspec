---
format: aep.planning-md/3
id: review-result:adversary-block-groups-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:block-groups
relations:
- reviews: story:block-groups
revision: 1
---
# aep:adversary, pass 1, story:block-groups

```
unit: story:block-groups, commit f357a31 plus my uncommitted test files in <worktree>
verdict: CONFIRMED (warnings and notes; no blocker)
cases: executed 241→245, red 4
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 4 paths (part 6)
needs-coordinator: none
```

The acceptance tests hold. I found 4 defects and wrote a failing test for each. None of them blocks the merge.

`executed 241`: nobody gave me a `cases:` line. 241 is the 245-case run below with my 4 named cases taken out.

**1. Diff stat** (every path is a test file)
```
 crates/metaspec-core/tests/cases/mod.rs   |   1 +
 crates/metaspec-layout/tests/cases/mod.rs |   1 +
 crates/metaspec/tests/main.rs             | 127 ++++++++++++++++++++++++++++++
 3 files changed, 129 insertions(+)
?? crates/metaspec-core/tests/cases/groups_adversary.rs
?? crates/metaspec-layout/tests/cases/groups_adversary.rs
```

**2. Cases added** (all red now; each was red on its first run alone)
- `crates/metaspec/tests/main.rs` `group_adversary_two_values_that_differ_by_a_slash_and_a_dot_keep_their_svg_ids_apart`: copies the harbor fixture, sets the group values to `a/b` and `a.b`, renders, and checks that every id on the marina page is unique.
  `every id of the page is one element; the views of the groups a/b and a.b share: [("v-fleets.vessel=a.b-arrow", 2), ("v-fleets.vessel=a.b-b0", 2), ("v-fleets.vessel=a.b-b1", 2), ("v-fleets.vessel=a.b-d", 2), ("v-fleets.vessel=a.b-t", 2)]`
- Same file, `group_adversary_a_value_with_a_space_keeps_the_svg_references_whole`: group value `eu west`. Checks that every `aria-labelledby` token names an element and that no `marker-end` contains whitespace.
  `["aria-labelledby names no element: view-fleets/vessel=eu", "...: west-h", "...: v-fleets.vessel=eu", "...: west-t", ..., "marker-end is no CSS url: url(#v-fleets.vessel=eu west-arrow)"]`
- `crates/metaspec-layout/tests/cases/groups_adversary.rs` `group_adversary_finding_on_an_unknown_id_is_not_marked_on_a_box`: a finding `part:lima`, where no part `lima` exists, must not be drawn on the group box `lima`.
  `a finding about a part `lima` that does not exist is drawn on the group box: findings [1], marks 1`
- `crates/metaspec-core/tests/cases/groups_adversary.rs` `group_adversary_alias_word_with_a_field_its_block_has_is_one_warning`: a group named by an alias word, with a `by` field the target block's parts do have, should give exactly `["view_alias_block"]`.
  `left: ["view_alias_block", "view_unknown_group_field"] right: ["view_alias_block"]` (harbor: the block berth, the field within)

Commands to see them red:
- `cargo nextest run -p metaspec -E 'test(/group_adversary/)'`
- `cargo nextest run -p metaspec-layout -E 'test(/group_adversary/)'`
- `cargo nextest run -p metaspec-core -E 'test(/group_adversary/)'`

**3. Suite run**, `slot --here --timeout 30m task test`: `Summary [6.030s] 245 tests run: 241 passed, 4 failed`, exit 201. The 4 failures are exactly the cases above. The slowest test took 3.2 s; none of mine is over 0.2 s.
- `task check:rust` (fmt and clippy `-D warnings`): exit 0, after I formatted my own files.
- `task check:vocabulary`: exit 0, "37 word(s) of 2 pack(s) ... none in the code".

**4. Findings**
- **`crates/metaspec/src/page.rs:170`**: duplicate SVG ids. warning, CONFIRMED, introduced.
  - **Measured:** the SVG prefix is `v-` plus the view id with `/` turned into `.`. The comment at `:165` says this cannot collide because view keys only use `[A-Za-z0-9_-]`. Group view ids now carry free text from part fields (`lib.rs:259`), so the values `a/b` and `a.b` give the same prefix, and the page has 5 duplicate ids.
  - **What reaches it:** any `by` field whose values differ only by `/` against `.`. Rare in practice.
  - **Likely fix:** make the prefix injective, or number the scenes.
  - **Origin:** the same thing could happen before with region part ids, but field values are the new and far likelier source.
- **Same line, `page.rs:170`** (and `:122` for the section's `aria-labelledby`): spaces break the page's references. warning, CONFIRMED, introduced.
  - **Measured:** a group value with a space puts whitespace into the view id. The `aria-labelledby` lists split apart, and `marker-end="url(#... west-arrow)"` is not valid CSS, so edges in that group's view lose their arrowheads.
  - **What reaches it:** any split field whose values contain spaces, a common thing for a field value to hold.
- **`crates/metaspec-layout/src/lib.rs:510-511`** (`name_groups`) together with `attach` at `:1185`: findings on unknown ids land on group boxes. note, CONFIRMED, introduced.
  - **Measured:** box names are checked against part ids and ghost names, but not against finding subjects. A finding about an id that no part has is drawn on a group box with that id. The page then lists the view under "Drawn in" instead of "not drawn".
  - **What reaches it:** the default `unknown: keep`, plus a tool reporting on an id equal to a block word. I was shown no real pack doing that.
- **`crates/metaspec-core/src/pack.rs:1014`**: a false second warning for alias words. note, CONFIRMED, introduced.
  - **Measured:** `with_field` compares the alias word with the parts' blocks, which are already resolved through the aliases. So besides `view_alias_block`, it also emits `view_unknown_group_field`, saying no part of the block has the field, which is false.
  - **Likely fix:** skip the field check for an alias word, or check against the alias's target.
- **Residue, no test:** `metaspec-docs/src/documents.rs:329` pairs a scene with the next one whose id is `<id>/edges`. Group values `x` and `x/edges` that sit next to each other would be merged into one view with a switch. INFEASIBLE: I built that case myself and saw no data that reaches it.

**5. Attacked and could not break**
- `collapse.blocks` and `groups` naming one block: the regions collapse, the other parts group, and links roll up between the two boxes.
- `per` hosts, members that host a part of another block, and cycles: nothing panics in rows or nested.
- A group box that is a hub by `in_degree` in its view: in `<view>/edges` it is still the group, with the same drill-down link, not a hub, and with plain edges.
- Box names against ghosts, `#2` and `#3` chains, and a value like `a#2` against a renamed id: stays unique and deterministic.
- Box ids never cross between blocks: block words cannot contain `=`.
- No-value parts: null, list, mapping and empty text all go to `<block>=`.
- Members only in the drill-down view; links to ghosts stay there; region views get no nested groups.
- Findings are not counted twice between a region and a group; the scene schema matches what is written (`members` and `by`); a manifest without groups keeps its serialised form.
- The parser refuses an empty `by` through the schema; the box id `edges` is filtered before renaming, consistently with pack check.
- Parts named by `hubs.parts` stay out of groups in `<view>/edges` as well (`apart`).

**6. Paths written outside the worktree**
- `<scratch>/block-groups/` (directory), holding:
  - `rust.log`
  - `test.log`
  - `vocab.log`
  - `ga.rs`, a temporary copy used while trimming the probe file
- The CLI tests also wrote scratch under `target/` (`CARGO_TARGET_TMPDIR/metaspec-cli/group-adv-*`), which is inside the worktree.

**7. Findings block**

```findings
[
{"file":"crates/metaspec/src/page.rs","line":170,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"group values differing only by '/' and '.' (a/b, a.b) give one SVG prefix, so the page carries five duplicate element ids; the comment at :165 claiming view keys keep prefixes apart no longer holds once field values enter view ids"},
{"file":"crates/metaspec/src/page.rs","line":122,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a group value with a space puts whitespace into view ids, splitting every aria-labelledby list and making marker-end url(#...) invalid CSS, so the group's view loses its accessible name and its arrowheads"},
{"file":"crates/metaspec-layout/src/lib.rs","line":511,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"name_groups avoids part ids and ghost names but not finding subjects, so a finding on an id no part has is marked on a group box of that id and listed as drawn"},
{"file":"crates/metaspec-core/src/pack.rs","line":1014,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a group named by an alias word with a by field its target block has emits a false view_unknown_group_field beside view_alias_block, because parts carry the resolved block"},
{"file":"crates/metaspec-docs/src/documents.rs","line":329,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"adjacent group views for values x and x/edges are paired as a view and its edges switch; constructed only, no data shown to reach it"}
]
```
