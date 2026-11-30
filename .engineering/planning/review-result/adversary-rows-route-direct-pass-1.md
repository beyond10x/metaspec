---
format: aep.planning-md/3
id: review-result:adversary-rows-route-direct-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:rows-route-direct
relations:
- reviews: story:rows-route-direct
revision: 1
---
# aep:adversary, pass 1, story:rows-route-direct


unit: story:rows-route-direct, uncommitted tree at <worktree> (branch rows-route-direct, base c80a195, implementor's diff plus my 3 test paths)
verdict: NEEDS-CHANGE
cases: executed 183→186, red 3 (plus 1 red acceptance row)
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory (the assigned scratch, listed in part 6)
needs-coordinator: whether "crossings counted on the points" should stay the acceptance measure, since it does not count the in-row arcs (finding 3)

**1. Changes I made in the tree.** All three paths are test or acceptance files. No implementation file was touched.
```
crates/metaspec-layout/tests/cases/mod.rs                 | 1 +   (mod route_direct_adversary;)
crates/metaspec-layout/tests/cases/route_direct_adversary.rs   (new, untracked)
scripts/acceptance.d/cloudspec-routex-drawn.sh                 (new, untracked)
```
`git diff --stat` on mod.rs shows 2 lines because the implementor's `mod route_direct;` is also in it.

**2. Cases added.** All are in `route_direct_adversary.rs` and all are red now. Below is the red output from running each case alone.

- `route_direct_pill_of_a_marked_edge_is_not_under_a_box`. Graph: k0→s0→t0, plus k0→t0 with a finding. The test checks that the pill of the marked edge covers no box except the edge's own ends. In direct mode the pill is drawn before the boxes.
  ```
  the pill of k0->t0:cc at Rect { x: 56.3, y: 146.5, w: 49.4, h: 18.0 } is drawn under the boxes ["s0"], which hide it; its mark at (69.1, 155.5) sits on them
  ```
- `route_direct_marked_edge_of_two_links_is_not_thinner_than_of_one`. A collapsed region gives one rolled edge of weight 2 with a finding, next to a marked edge of weight 1. The test reads the stroke the SVG actually gets: the inline style if there is one, otherwise the CSS rule in `svg::CSS`.
  ```
  marked edge r->f:pipe of 2 links is drawn 2.2 px, marked edge h->f:hose of 1 link 2.4 px
  ```
- `route_direct_draws_an_uncrossable_graph_with_a_link_inside_a_row_without_a_crossing`. It counts crossings on the curves as svg.rs draws them, arcs included.
  - My first version of this case (3 boxes in a row, 1 above) passed. The layout keeps the initial order s0 s2 s1, which has no crossing.
  - I then rewrote the graph: 3 boxes above, 3 below, and s0→s2 inside the row.
  - The first red run had a sampling flaw: the vertical edge went exactly through a sample point, so the touch did not count as a crossing. I changed the sampling from 24 to 23 steps.
  ```
  boxes [("ka", 16.0), ("s0", 16.0), ("k0", 160.0), ("s1", 160.0), ("kb", 304.0), ("s2", 304.0)], edges [..., ("k0->s1:bb", [[216.0, 85.0], [216.0, 131.0]]), ..., ("s0->s2:dd", [[81.0, 131.0], [351.0, 131.0]])]
    left: [("k0->s1:bb", "s0->s2:dd")]
   right: []
  ```
- Acceptance row `route:groups-drawn-crossings` in `cloudspec-routex-drawn.sh`. It sorts after `cloudspec-route.sh` in both the C and en_US locales. I ran it with a scratch harness on the scenes from my own render of cloudspec-f0b6, made with the worktree's binary:
  ```
  cloudspec    route:groups-drawn-crossings        0        1  NO    groups.yaml layers: pairs of edges whose drawn lines cross with route: direct 39, at most those without it (17)
  ```

The final run of the 3 cases after rustfmt: `3 tests run: 0 passed, 3 failed`.

**3. Suite run** (`cargo nextest run -p metaspec-layout --no-fail-fast`, run after the cases existed):
```
Starting 186 tests across 1 binary
Summary [  16.812s] 186 tests run: 182 passed, 4 failed, 0 skipped
FAIL route_direct_adversary::{3 cases above}
FAIL member_links_adversary::member_links_adversary_badges_on_the_container_and_a_member_link   (the known base failure you said to ignore)
exit 100
```
I also ran it with my file deselected (`-E 'not test(route_direct_adversary)'`): `183 tests run: 182 passed, 1 failed, 3 skipped`, exit 100.

The full run synced the tree before two later edits to my file only: comments in two doc comments, and rustfmt. The final run of the 3 cases is on the edited file.

**4. Findings**

| # | file:line | verdict | origin | What was measured | What reaches it |
|---|---|---|---|---|---|
| 1 | crates/metaspec-layout/src/svg.rs:221 (direct `edges()` drawn before the boxes; pill at `label_at` from rows.rs `direct_edge`) | NEEDS-CHANGE | introduced | A marked edge that skips a row has its pill exactly at the centre of the box in that row. The box hides the label, and the `!n` mark, drawn on top, sits on a box that is not its subject. This breaks the acceptance line "an edge with a finding keeps its pill and mark". | My render of cloudspec with `route: direct` shows 6 hidden pills on 5 pages: `unknown_link_parts` `layers` (a declared view: `api->nowhere` under `shop`) and `collapsed/shop`, and `collapsed` of `data_protocol`, `link_declared_twice`, `socket_cross_scope`, `unknown_protocol`. `route:findings` stays green because it only greps that a `class="pill"` exists. Possible fixes: draw the marked edge's pill above the boxes (or in the marks group), or move `label_at` off any box it overlaps. |
| 2 | crates/metaspec-layout/src/svg.rs:439-443 (inline `stroke-width` against CSS `.edge.marked>path{stroke-width:2.4}`) | NEEDS-CHANGE | introduced | For weight ≥ 2 the inline style replaces the 2.4 px that marks an edge with a finding. A marked edge of 2 links is drawn at 2.2 px, thinner than a marked edge of 1 link (2.4). Weight 2 also loses the marked emphasis. GraphView does the same. | cloudspec `link_declared_twice`, scene `collapsed`: `<g class="edge marked" …data-id="customer->shop:http">…style="stroke-width:2.2"`. Possible fix: for a marked edge, use max(2.4, stroke_width(w)). |
| 3 | crates/metaspec-layout/src/rows.rs:395-401 (an in-row direct edge gets no neighbours) and `chord_crossings` (skips `level` routes) | NEEDS-CHANGE | introduced | An in-row link has no pull on the box order. Its arc can span a whole row and cross every edge that enters the tops of the boxes beneath it. The crossing count used by the sweeps, the unit's tests and `route:groups-crossings` treats each arc as a flat line along the box tops, so these crossings are never counted. | `groups.yaml` `layers`: 12 of 31 direct edges are arcs, e.g. `edge-proxy->web` spans x 89→665 and `orders->payments` spans 1075→241. Counted on points: 11 against 18 layered, as reported. Counted on the drawn curves: **39 crossing pairs direct against 17 layered**. Without the arcs, the direct curves cross in 9 pairs. So the "fewer crossings" claim for the consumer view holds only under a measure that drops the arcs. |
| 4 | crates/metaspec-layout/src/svg.rs:221 (arcs drawn after the bands) | CONFIRMED | introduced | An arc that starts at the leftmost box rises through the band title text at x 12 to about 122, and a marked arc's pill covers the title. Not turned into a test. | `groups.yaml` `layers`: `edge-proxy->web:http` leaves at x 89.5 through the title "5 workloads (1/4)". |

**5. Attacked and could not break**
- Byte stability: an explicit `route: layered` gives the same scene and SVG as no key; the unit's test checks this and `route:layered` covers the pages.
- The focus view, cards drill-down views and the implicit view all stay layered.
- `view_route_ignored`: there are only 5 layouts, and the warning is filtered to non-rows, so I found no false positive or false negative.
- Weight: it is ≥ 1 from the roll-up; huge counts are capped at 6; `usize` rules out NaN; the schema minimum is 1.
- GraphView against the static SVG: path, stroke, pill condition, arc test (`< 0.05`) and marker all match.
- Self-loops and parallel links get distinct ports.
- `wrap_width` with direct: the cut counts boxes only.
- Ordering is deterministic: only BTreeMaps, and the sort tie-breaks are total.
- Acceptance script when metaspec fails completely: `set -e` aborts at `rd_size`, so it fails loudly rather than staying green.
- The layered path through `place()` is equivalent to the old inline loop.

**6. Paths written outside the worktree**, all under <scratch>/rrd/adversary/:
- scripts: `pill-overlap.sh`, `render.sh`, `run-row.sh`, `drawn-crossings.jq`
- renders and state: `state/`, `pages-plain/`, `pages-direct/`, `pages-plain.log`, `pages-direct.log`
- scenes: `groups-plain.json`, `groups-direct.json`, `groups-direct-nolevel.json`, `work/`
- logs: `build.log`, `red.log`, `red3.log`, `suite.log`, `suite-before.log`, `final.log`

The build also wrote `target/debug/metaspec` inside the worktree's own `target/`.

```findings
[
{"file":"crates/metaspec-layout/src/svg.rs","line":221,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a direct edge's finding pill is drawn before the boxes, so a link over one row has its pill hidden under that row's box and its mark lands on the wrong box (5 cloudspec pages)"},
{"file":"crates/metaspec-layout/src/svg.rs","line":439,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the inline stroke width of a weight-2 direct edge (2.2) overrides the 2.4 px marked-edge CSS, so a marked edge of 2 links is drawn thinner than a marked edge of 1"},
{"file":"crates/metaspec-layout/src/rows.rs","line":395,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"in-row direct links give the ordering no pull and their arcs are counted as flat lines, so groups.yaml layers crosses in 39 drawn pairs direct against 17 layered while the points metric reports 11 against 18"},
{"file":"crates/metaspec-layout/src/svg.rs","line":221,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"arcs drawn after the bands cross the band title text when they start at the leftmost boxes, and a marked arc's pill covers it"}
]
```
