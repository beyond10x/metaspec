---
format: aep.planning-md/3
id: review-result:adversary-view-selectors-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:view-selectors
relations:
- reviews: story:view-selectors
revision: 1
---
# aep:adversary, pass 1, story:view-selectors

unit: story:view-selectors, commit 2c454a7 (diff against 2024000), tree <worktree>
verdict: nothing found (one note)
cases: executed 271→279, red 0
origin: introduced 1 / pre-existing 0 / undecided 0
wrote-outside-worktree: 2 paths
needs-coordinator: `task check` did not run: slot held it on disk space (37 GB free, it needs 40 GB) for over 6 minutes, and I cancelled it

I found no defect in the change. All 8 tests I wrote pass, and only one wording note is left.

**1. Diff stat** (only test files)
```
 crates/metaspec-layout/tests/cases/mod.rs | 1 +
 1 file changed, 1 insertion(+)
?? crates/metaspec-layout/tests/cases/selectors_adversary.rs
```

**2. Tests I added**

All are in `crates/metaspec-layout/tests/cases/selectors_adversary.rs`, built on invented words. All 8 are green now and were green on their first run (`cargo nextest run -p metaspec-layout -E 'test(/selectors_adversary/)'` gave 8 passed). I ran them once more after rustfmt, which changed whitespace only. Nothing went red, so none of them is a finding. They stay as coverage the change did not have.
- `view_where_reads_a_marked_place_by_its_value`: a `{value: east, vary}` field is matched by its value.
- `view_hubs_in_degree_counts_the_selected_links_only`: with `in_degree: 3`, a part with 2 selected incoming links and 1 deselected one is no hub and gets no `v/edges` view. At 2 it is a hub with 2 badges.
- `view_where_leaving_a_per_host_out_draws_its_guest_alone`: rows layout. The guest is drawn alone and no ghost appears for its host.
- `view_where_leaving_an_in_holder_out_draws_no_box_for_it_in_nested`: the same for `in` in the nested layout.
- `view_pattern_and_exact_entry_select_one_link_once`: `['op.*', op.a, 'op.a*']` selects one link and draws one edge.
- `view_pattern_naming_no_link_shows_every_part_and_no_link`: the "All parts and links" view follows.
- `view_group_by_the_field_where_reads_makes_one_box_of_the_selected_value`: only `mike=east` is made, and there is no view for the west group.
- `view_where_keeps_a_link_to_a_name_no_part_has_as_a_ghost`: a link to a part `where` leaves out is neither shown nor a ghost. A link to a name no part has stays a ghost, as the design says.

**3. Test run** (after my tests existed)
- `SLOT_TIMEOUT=20m cargo nextest run -p metaspec-core -p metaspec-layout -p metaspec`: 279 tests, 279 passed, 6.5 s, exit 0. Before my 8 tests the count was 271.
- The story's acceptance command, `cargo nextest run -p metaspec-core -p metaspec -E 'test(view_)'`: 17 passed, exit 0.
- `slot --here --timeout 30m task check` waited in the queue on disk space ("37.1 GB free … builds need 40.0 GB") and I cancelled it (job 76449). So the gate did not run, and with it the site byte check and `check:spec`.

**4. The note** (commit 2c454a7)
- `crates/metaspec-core/src/pack.rs:1097` (CONFIRMED, introduced, note). A view with `collapse: [X]` whose `where` leaves out the part X gets `view_unknown_collapse`. Its text says X "is a region (a part other parts sit in) of no document of the class", but X does hold parts in the document. It only stops being a region because `where` leaves it out. The implementor's test `view_where_narrows_the_shown_parts_of_collapse_warnings` builds exactly this case. Any author who combines `collapse` with `where` meets the message. A fix: say that the view's selection leaves it out.

**5. What I attacked and could not break**
- **Patterns:** the schema refuses `*` alone, an empty entry, `*` in the middle and `**`. A prefix equal to a full name matches that name and longer ones. Dots and unicode match byte-wise. Matching is case-sensitive. A plain entry and a pattern for the same link select it once.
- **`where` values:** the schema refuses the bare number in `where: {f: [1]}`, so values are always text. That is intended and asserted by the implementor. A part with `1` or `"1"` and a manifest value `"1"` match each other, and `true` matches `"true"`. Null, lists, mappings and an absent field do not match. Several fields must all hold (AND). The schema refuses an empty list and the key `block`.
- **Interactions:** a region whose holder `where` leaves out makes no region, and its members are drawn without it. A deselected `per` host or `in` holder is not drawn as a ghost. Groups, the roll-up and `in_degree` all count the selected parts and links only. `<id>/edges`, `<id>/<region>` and `<id>/<group>` keep both selectors.
- **Findings on deselected parts:** these parts are always drawn in "All parts and links", so "Drawn in" is never empty for them.
- **Words:** a pattern is not a link word. The `harbor.json` count of 2 link words would catch it if the filter were removed.
- **Views without selectors:** `carries_selects` with no `*` gives the old result, and an empty `where` selects every part. `where` is not serialized when empty, and scenes and the orchard goldens are unchanged.
- **Mutants I checked by reading** (removing the `where` copy in `ViewSpec::from`, the words filter, the `pack check` `where` filter, or the number and boolean branches): an existing test catches each one.
- **Known, not re-reported:** `group_view_without_groups_keeps_its_bytes` (`crates/metaspec-layout/tests/cases/groups.rs:507`) reads golden files that a parallel test rewrites under bless.

**6. Paths written outside the worktree**
- <scratch>/view-selectors/adv/gate.log
- <scratch>/view-selectors/adv/suite.log

I took and released the worktree session lease `adv-view-selectors-7692c92a`. Nothing is committed and nothing was written to the planning store.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/pack.rs","line":1097,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"view_unknown_collapse tells a view whose where leaves out the collapsed part that it is a region of no document, though the document has parts inside it; the message should say the view's selection leaves it out"}
]
```
