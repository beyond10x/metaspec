---
format: aep.planning-md/3
id: review-result:adversary-graph-nested-expand-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-nested-expand
relations:
- reviews: story:graph-nested-expand
revision: 1
---
# aep:adversary, pass 1, story:graph-nested-expand


unit: story:graph-nested-expand. Findings cover the uncommitted tree at <worktree> (branch graph-nested-expand, base 10343a8, plus my test files).
verdict: NEEDS-CHANGE
cases: executed 843→847 Rust, 87→92 vitest; red 3 Rust + 5 vitest
origin: introduced 7 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (the scratch directory, listed in part 6)
needs-coordinator: none

**1. `git --no-pager diff --stat`**

Only test files are mine. Tracked: `crates/metaspec-layout/tests/cases/mod.rs | 2` and `crates/metaspec/tests/main.rs | 2`, one `mod` line each. Every other tracked path in the stat is the implementor's change. Untracked files I added:
- `crates/metaspec-layout/tests/cases/nests_adversary.rs`
- `crates/metaspec/tests/nests_adversary/mod.rs`
- `web/ui/test/nested-expand-adversary.test.tsx`

No implementation file was touched.

**2. Cases added. Each was run alone first, and each failed for the reason it names.**

`crates/metaspec-layout/tests/cases/nests_adversary.rs` (run with `cargo test -p metaspec-layout --test main nests_adversary`, 0 passed, 3 failed):
- `an_empty_nests_field_gives_a_graph_that_follows_the_graph_schema`: red.
  `left: ["/parts/0/nests: \"\" is shorter than 1 character"]  right: []`
- `a_part_drawn_inside_its_host_by_rows_holds_the_document_it_nests`: red.
  `part a nests a known document and is drawn with no drawing and no finding: SceneBox { id: "a", … parent: Some("host"), … nested: None }`
- `no_edge_of_the_outer_scene_enters_the_room_of_a_container_that_nests`: red.
  `edge a->m:z has the point [82.0, 155.0] inside the room x 16 y 80 w 304 h 81`

`crates/metaspec/tests/nests_adversary/mod.rs`:
- `a_digest_no_document_has_is_listed_on_its_page_and_left_out_of_the_rules_page`: green. It builds the docs site of both nests packs and checks that the rules page does not count `nest_unknown`.

`web/ui/test/nested-expand-adversary.test.tsx` (run with `slot npx vitest run test/nested-expand-adversary.test.tsx --maxWorkers=4`):
- `no expand button sits inside an element of role img`: red on all 4 committed scenes, for example:
  `AssertionError: annex: expected SVGSVGElement{ …(2) } to be null`
  The rendered svg has `role="img"`.
- `the expanded rows drawing draws its bands and their titles`: red.
  `AssertionError: expected 0 to be greater than 0`

**3. Suite runs, after all cases existed**
- `cargo nextest run --workspace --locked`: `847 tests run: 842 passed, 5 failed`, 1:37 wall, exit 100. The 5 failures are my 3 red cases and the 2 known base failures (`render_with_the_recorded_reports_writes_the_committed_quality_page`, `the_recorded_reports_of_each_fixture_pack_name_the_source_digest_of_the_pack_as_it_is`). My CLI case passed in 0.40 s.
- `slot npx vitest run --maxWorkers=4` in web/ui: `Tests 5 failed | 87 passed (92)`, exit 1. All 5 failures are mine. A first run before my band case existed gave 4 failed of 91.
- `tsc --noEmit` in web/ui: exit 0. No test I added runs over 1 s.

**4. Findings**

1. **The expand button is hidden from assistive technology.** `web/ui/src/GraphView.tsx:87`, NEEDS-CHANGE, introduced.
   - **What was measured:** the svg is `role="img"` whenever the scene has no finding marks. ARIA makes the children of an `img` presentational, so the `role="button"` inside it is not exposed.
   - **What reaches it:** every clean page whose document nests another, which is all 4 committed scenes.
   - **Fix:** use role `group` when a box has `nested`, the same as for marks.

2. **A part drawn inside its host by `rows` silently loses its nesting.** `crates/metaspec-layout/src/nests.rs:184`, NEEDS-CHANGE, introduced.
   - **What was measured:** a part that exists `per` another is drawn as a one-line child. It nests a known document, yet it gets no `nested`, no room and no finding. D461 says "in the layouts nested and rows" with no exception, and the drawing is computed and then thrown away.
   - **What reaches it:** any class with `contain: { per }` and `nests` on a per-part, drawn in a rows view. Orchard-nests has `per: each`.

3. **An empty field writes a graph that breaks the graph schema.** `crates/metaspec-core/src/graph.rs:783`, NEEDS-CHANGE, introduced.
   - **What was measured:** a nests field holding `""` makes the graph carry `nests: ""`. The graph schema has `minLength: 1`, and the page data embeds the graph, which the CLI test validates.
   - **What reaches it:** an author's empty placeholder value.
   - **Fix:** drop empty text in the reader (`.filter(|s| !s.is_empty())`).

4. **An expanded rows drawing has no band titles.** `crates/metaspec-layout/src/scene.rs:267`, CONFIRMED, introduced.
   - **What was measured:** `Nested::of` drops `scene.rows`. The inner plot drawn alone in its rows view `work` has the bands "2 hands" and "1 soil" (its own page data). The room is reserved at the full height of that drawing, but the expanded drawing shows the boxes in band positions with no bands. The scene schema `$defs/nested` has no field for them, so the fix needs a schema key.
   - **What reaches it:** every nested drawing whose first nested-or-rows view is rows, here `orchard-nests/outer.*`.

5. **The container-to-member stub starts inside the room.** `crates/metaspec-layout/src/nested.rs:488`, CONFIRMED, introduced.
   - **What was measured:** the stub of a link from a container to its member starts at `card.h - 6`, and `card.h` now includes the room, so the stub begins 6 px inside it. This contradicts D463 ("ends on the part's box, the room inside it").
   - **Severity:** cosmetic. The point falls in the inner drawing's 16 px margin.
   - **What reaches it:** a part that nests, contains other parts, and has a link to one of them. The fixtures have none.

6. **Half of one existing test cannot fail.** `crates/metaspec-layout/tests/cases/nests.rs:363`, CONFIRMED, introduced.
   - **What was measured:** the second half of `no_other_box_moves_or_covers_the_room_…` clones the scene, removes `nested`, and compares x/y/w/h. Removing `nested` cannot change those values, so it would pass whatever the layout does.
   - **What still carries the check:** the room-overlap half of that test, and the vitest rect comparison, are real checks.

7. **One mutant survives the implementor's suite.** `crates/metaspec-core/src/adapter.rs:665`, CONFIRMED, introduced.
   - **What was measured:** apart from my green case, no test reads the rules page of a pack that nests. Removing `NEST_UNKNOWN` from `is_unread` would leave the implementor's suite green.
   - **What I did not do:** I did not build the mutant, to save disk. My green CLI case is the one that would catch it.

**5. Attacked and could not break**
- Byte stability, rerun with the implementor's base and new binaries. My own build of the tree is byte-identical to their new binary (`cmp`), and their base binary refuses `nests` (`manifest_invalid`), so it really is the base. Result: orgspec render identical (186 files); docs site of all 3 packs identical (2192 files, including all 1097 scene and page JSON files).
- Room geometry in nested and rows layouts: a leaf, a container (its children sit below the room), a host with per-children, badges. The room's bottom is at most `card.h`.
- Cycle cut and depth cap: the chain holds the document's own digest, and 3 levels are counted correctly.
- Digest handling: wrong length, upper case, a digest from another pack and a stale digest all give `nest_unknown`. Two documents with the same bytes take the first.
- Determinism: everything is `BTreeMap`, and coordinates are rounded.
- Expand button: it is outside any `<a>`, Space and Enter both toggle it, and its state is separate per nesting level.
- Pack schema: unknown keys inside `nests` are refused.

**6. Paths written outside the worktree**
- <scratch>/gne/adversary/: `cmp.sh` and logs, 240 KB in total. The render and site outputs I made there are already deleted.

**7. Findings block**

```findings
[
{"file":"web/ui/src/GraphView.tsx","line":87,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the svg keeps role img when it has no marks, so the role=button expand control inside it is presentational and unreachable by assistive technology"},
{"file":"crates/metaspec-layout/src/nests.rs","line":184,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a per-part drawn inside its host by rows nests a known document yet gets no nested drawing, no room and no finding, against D461"},
{"file":"crates/metaspec-core/src/graph.rs","line":783,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"an empty nests field is written as nests \"\" and the graph fails metaspec-graph-1 minLength 1"},
{"file":"crates/metaspec-layout/src/scene.rs","line":267,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"Nested::of drops the band rows of a rows drawing, so the expanded drawing lacks its band titles while the room reserves their height"},
{"file":"crates/metaspec-layout/src/nested.rs","line":488,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the stub of a link from a nesting container to its member starts at card.h - 6, six pixels inside the room, against D463"},
{"file":"crates/metaspec-layout/tests/cases/nests.rs","line":363,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the collapsed-state comparison removes nested from a clone and compares rects, which cannot differ"},
{"file":"crates/metaspec-core/src/adapter.rs","line":665,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no implementor test reads the rules page of a nesting pack, so dropping NEST_UNKNOWN from is_unread stays green"}
]
```
