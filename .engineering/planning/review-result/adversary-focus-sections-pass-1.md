---
format: aep.planning-md/3
id: review-result:adversary-focus-sections-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:focus-sections
relations:
- reviews: story:focus-sections
revision: 1
---
# aep:adversary, pass 1, story:focus-sections


unit: story:focus-sections, uncommitted tree on ac0d81b in <worktree>
verdict: CONFIRMED
cases: executed 637→640, red 3
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 4 paths
needs-coordinator: D225 and D226 conflict when one group holds parts of different `by` values; someone has to choose which rule wins.

**Result:** three new test cases fail, and one finding could not be made into a test. Most of what I attacked held. None of the four problems shows up in cloudspec at the default settings. One of them does show up in cloudspec with the acceptance's own scratch manifest (`group_over: 2`).

**1. What I changed**

`git --no-pager diff --stat` lists the implementor's 17 files. My only changes are test files:
- `crates/metaspec-layout/tests/cases/mod.rs`: one line added, `mod sides_adversary;`
- `crates/metaspec-layout/tests/cases/sides_adversary.rs`: new and untracked, so the diff stat does not show it. I formatted it with rustfmt and `cargo fmt --all --check` now passes.

No implementation file was touched.

**2. New cases** (all red now; first run with my cases alone, log `adv-fs/red1.log`)

- `sides_adv_label_listing_carries_first_reads_carries`: with `label: [carries, signal]` and a link that has `carries: flash` and `signal: radio`, the edge should be labelled `flash`.
  ```
  assertion `left == right` failed: `label: [carries, signal]`: carries is listed first and holds a scalar
    left: ["radio"]
   right: ["flash"]
  ```
- `sides_adv_a_grouped_parts_finding_is_marked_on_its_group`: with `group_over: 2`, `w1` and `w2` share `i1`, and there is one finding on part `w2` and one on link `w1->b`. The group's edge gets the link finding (that check passes). The part finding is drawn nowhere:
  ```
  the finding about the grouped part w2 is marked on the scene: marks [2], group box findings []
  ```
- `sides_adv_labels_of_one_neighbours_edges_do_not_overlap` (first run alone, log `adv-fs/red2.log`): one neighbour with n links to the part and n from it, for n from 2 to 6. Fails at n = 3:
  ```
  3 links: the labels of a->b:flash0 and a->b:flash1 overlap: Rect { x: 148.0, y: 49.7, w: 47.4, h: 18.0 } Rect { x: 148.0, y: 67.5, w: 47.4, h: 18.0 }
  ```

**3. Full suite run** (after the cases existed)

`cargo nextest run --workspace --locked --no-fail-fast`:
```
Starting 640 tests across 3 binaries
Summary [   7.519s] 640 tests run: 637 passed, 3 failed, 0 skipped
FAIL cases::sides_adversary::sides_adv_a_grouped_parts_finding_is_marked_on_its_group
FAIL cases::sides_adversary::sides_adv_labels_of_one_neighbours_edges_do_not_overlap
FAIL cases::sides_adversary::sides_adv_label_listing_carries_first_reads_carries
exit 100
```
The "before" count of 637 comes from the implementor's own gate log (`fs/gate.log`).

**4. Findings**

| # | file:line | finding | verdict / origin | what reaches it |
|---|---|---|---|---|
| F1 | `crates/metaspec-layout/src/sides.rs:234` | A group goes into the section of its first member (`value: value_of(p)`). When its members have different `kind` values, the other kinds lose their section. That breaks D225 ("sections per value of `by`") and the acceptance line "sections equal the distinct kind per side". | CONFIRMED / introduced, warning | The acceptance's own scratch render (`target/acceptance/sides/pages-group`): 3 of 5 groups mix kinds. In `host-daemon/pool-daemon`, `group:workstation` sits under `process` and holds a human and a remote_agent, so the `human` and `remote_agent` sections disappear. In `model-gateway/gateway`, `ess_system` disappears. The `sides:sections` row only checks the default setting, where there are no groups, so it stays green. |
| F2 | `crates/metaspec-layout/src/sides.rs:98`, `packs/cloudspec.yaml:49,76` | `carries` is not stored among the link's fields, so `edge_label` never reads it. Listing it in `label` has no effect, and an earlier entry in the list can lose to a later one. The pack's `label: [protocol, carries]` names a field that metaspec never reads. | INFEASIBLE / introduced, warning | Nothing today: cloudspec lists `carries` last, and the fallback gives the same text (the `sides:label` row is green). It breaks for any manifest that puts `carries` before another field. Fix: when the listed field is `carries`, read `link.carries`. |
| F3 | `crates/metaspec-layout/src/sides.rs:380` | A group box gets none of its members' part findings. Its edge does get the members' link findings, and a collapsed group from `fold` keeps its members' findings. The finding still appears in the page's list, with `drawn_in` empty. | INFEASIBLE / introduced, warning | Nothing found: no grouped member has a finding in the cloudspec render with `group_over: 2`. |
| F4 | `crates/metaspec-layout/src/sides.rs:295,573` | Edges from one box are spaced `b.h/(m+1)` apart, and the box height is at least `m·22+8`. From 3 links on, the 18 px label boxes overlap (by 0.2 px at n = 3). | INFEASIBLE / introduced, note | Nothing found: 0 overlapping labels on the 562 cloudspec focus pages (`adv-fs/overlaps.txt`). |

**5. Attacked and held**
- **Callers and callees:**
  - Duplicate links between the same pair are counted once as a neighbour and drawn as one edge each.
  - Links added by refs (`added_by`) are drawn.
  - Self links and links between neighbours are not drawn.
  - A part that is both caller and callee stands on both sides.
  - A part with no links gets a page and a card with 0 and 0.
  - A link to a name no part has is left out. That is pre-existing: `neighbourhood` already drops it (`unknown_link_parts.yaml`).
- **Manifest refusals:** `focus: {}`, `min_links: 0`, `sides: {}` and `order` without `by` are all refused (schema validation in `parse`).
- **Grouping limits:** at `group_over` k and k+1, a holder with 1 part, parts with no holder, and grouping by the direct holder only.
- **Label fallback:** values that are objects, lists, null or empty strings are skipped; numbers and booleans are written out.
- **Section order:** `order` values that no part has, and values not in `order`.
- **Middle card:** card fields the part lacks, and findings without fields.
- **Selector:** only parts with a written page are listed, so no link dangles. The part itself counts as a region when it holds parts.
- **Other pages:** pages without `sides` keep the same output. `members` and `selector` are skipped when empty, `drawn_in` is the same as before, the meta sentence only changes for `sides`, and no fixture golden changed. Focus pages still draw when the only view is lanes. Static page and docs site build their lists the same way.
- **Acceptance rows:**
  - The wants come from cloudspec's files through yq and jq.
  - The scratch manifest is trusted in a state directory of its own.
  - A label mutant would be caught: 26 links have a `protocol` different from `carries`.
  - Swapping callers and callees, dropping a section, or a dangling or missing selector link would all turn a row red.
- A group id that collides with a part id can only be built with a part named `group:…`. Not reached.

**6. Written outside the worktree** (all in `<scratch>/adv-fs/`)
- `overlaps.txt`
- `red1.log`
- `red2.log`
- `suite.log`

**7. Findings block**

```findings
[
{"file":"crates/metaspec-layout/src/sides.rs","line":234,"category":"acceptance","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a group goes into its first member's section, so another by value among its members loses its section (3 of 5 groups in the cloudspec render with group_over 2), against D225 and the sides:sections acceptance line"},
{"file":"crates/metaspec-layout/src/sides.rs","line":98,"category":"boundary","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"edge_label never reads carries because it is not among link.fields, so label [carries, x] labels by x, and the cloudspec pack lists carries in label as if it were read"},
{"file":"crates/metaspec-layout/src/sides.rs","line":380,"category":"judgement","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"a group box gets none of its members' part findings while its edge gets their link findings, so a grouped part's finding is not drawn"},
{"file":"crates/metaspec-layout/src/sides.rs","line":573,"category":"property","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"from 3 links on one neighbour, the edge labels of that box overlap, because spacing b.h/(m+1) can be under the 18 px label height"}
]
```
