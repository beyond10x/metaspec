---
format: aep.planning-md/3
id: review-result:adversary-region-overview-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:region-overview
relations:
- reviews: story:region-overview
revision: 1
---
# aep:adversary, pass 1, story:region-overview


unit: story:region-overview, uncommitted working tree on ac0d81b in <worktree>
verdict: NEEDS-CHANGE
cases: executed 637→647, red 2
origin: introduced 6 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (a scratch directory, part 6)
needs-coordinator: none

**Two of my new cases fail on this tree.** A focus page drawn in a cards view shows none of its links. `pack check` warns `view_group_hub` on a cards view, but the group is still made. I also found that three broken outputs pass all six story rows. My two new rows catch them. Neither fix is applied; the fixes are named in part 4.

**1. Diff** (`git --no-pager diff --stat` covers tracked files only; the implementor's own changes are in it too)
- Tracked files I changed are the three test module lists: `crates/metaspec-core/tests/cases/mod.rs`, `crates/metaspec-layout/tests/cases/mod.rs` and `crates/metaspec/tests/main.rs`. Each gained `+mod cards_adversary;`.
- New untracked files:
  - `crates/metaspec-core/tests/cases/cards_adversary.rs`
  - `crates/metaspec-layout/tests/cases/cards_adversary.rs`
  - `crates/metaspec/tests/cards_adversary/mod.rs`
  - `scripts/acceptance.d/cloudspec-overview-adversary.sh`
- Every path is a test or an acceptance row file. No implementation file was touched.

**2. Cases added** (each run alone before the suite)
- `metaspec::main cards_adversary::overview_adv_focus_page_of_a_class_whose_first_view_is_cards_draws_its_links`: **RED**. Puts a cards view first in a copy of the first fixture pack. It asserts that every focus page with links draws them and that no focus page is drawn as cards.
  ```
  panicked at crates/metaspec/tests/cards_adversary/mod.rs:66:9:
  the focus page …/cards-adv-focus/out/plan/cove/focus/berth_a.html counts 1 link(s) among its parts and draws none: layout "cards"
  ```
- `metaspec-core::main cases::cards_adversary::overview_adv_group_hub_warning_matches_the_cards`: **RED**. A cards view with the same block in `hubs.blocks` and `collapse.groups` should get no `view_group_hub`.
  ```
  panicked at crates/metaspec-core/tests/cases/cards_adversary.rs:44:9:
  harbor: a cards view makes the group its hubs name: [Issue { code: "view_group_hub", subject: "view:plan/layout", message: "the block quay is in hubs.blocks and in collapse.groups; its parts stay hubs and make no group" }]
  ```
- `metaspec-layout` `cards_adversary::*`, 8 cases, all green:
  - a group of 6 members and one of 7 (`+1 more`)
  - a nested region inside an outer card, and a cycle of `in` that makes no region
  - card sequences through an unresolved step, a nested member and two regions
  - a summary that is a number, several lines, a list or blank
  - findings on a link and on its two ends, each counted once
  - a region of an entry block drawn as one card
  - a link the view's `carries` hides reaches no region
  - `overview_adv_hub_block_in_groups_makes_a_group_card`, which shows the group really is made, so the warning above is wrong
- `scripts/acceptance.d/cloudspec-overview-adversary.sh` adds two rows: `overview:findings-extra` (want 0) and `overview:every-card` (want 114). Both are green on this tree: 0/0 and 114/114.
  - I copied the acceptance pages into scratch, changed them, and ran the six story rows plus these two rows against each copy:

  | Changed page | Six story rows | New rows |
  |---|---|---|
  | m1: findings `[1]` added to a region card that has none (`groups` page, card `shop`) | all yes | `findings-extra` 1 against 0: **NO** |
  | m2: part card `payment-provider` dropped | all yes | `every-card` 113 against 114: **NO** |
  | m3: inside part `edge-proxy` drawn as its own card | all yes | `every-card` 113 against 114: **NO** |
  | m4: a sequence name dropped | `overview:sequences` 5 against 6: **NO** | — |
  | m5: an edge added | `overview:no-edges` 1 against 0: **NO** | — |

**3. Suite run** (after the cases above existed)
`cargo nextest run --workspace`, exit 100:
```
FAIL [0.111s] metaspec::main cards_adversary::overview_adv_focus_page_of_a_class_whose_first_view_is_cards_draws_its_links
FAIL [0.157s] metaspec-core::main cases::cards_adversary::overview_adv_group_hub_warning_matches_the_cards
Summary [19.057s] 647 tests run: 645 passed, 2 failed, 0 skipped
```
The 637 before comes from the implementor's gate log (`gate2.log`). `scripts/check-vocabulary.sh`: exit 0, no pack word in the code. Every test is under 1 s.

**4. Findings** (they cover the working tree on ac0d81b)

| # | file:line | Finding | Verdict / origin | What reaches it |
|---|---|---|---|---|
| 1 | `crates/metaspec-docs/src/document.rs:208` | The focus view is the first view that is not lanes, and `focus_view` (`:347`) copies its layout. A cards view draws no link, so the focus page draws none of the links its own text counts. `documents.rs:111` and `page.rs:689` use the same rule. Fix: skip cards as lanes are skipped there, or draw a cards focus view in rows. | NEEDS-CHANGE / introduced | Any manifest whose first view (other than lanes) is a cards view; the schema accepts it. No shipped pack does this today: cloudspec lists `overview` last. |
| 2 | `crates/metaspec-core/src/pack.rs:726` | Only matrix is excluded from `view_group_hub`. A cards view drops `hubs`, so the warning says the opposite of what it draws. This is the same defect a matrix adversary case found earlier. Fix: exclude cards too, and optionally warn that cards ignore `hubs`, as `view_hubs_matrix` does. | CONFIRMED / introduced | `pack check` on a cards view with `hubs.blocks` and `collapse.groups` on the same block. |
| 3 | `scripts/acceptance.d/cloudspec-cards.sh:188` and `:184` | `overview:findings` only counts cloudspec's lines that the cards also have, so extra findings on a card pass. The rows read region cards only, so a part card dropped or drawn twice passes all six rows. Shown by m1–m3; my two new rows close both gaps. | CONFIRMED / introduced | The story's own acceptance run. |
| 4 | `design/metaspec.md:2381` | D232 is built as groups of `collapse.groups`. The amendment says that on format /2 groups are parts of `kind: group` (17 at 7a52ba1). cloudspec's `overview` declares no `collapse.groups`, so on the consumer no group card and no `groups` band is ever drawn, and no row reaches `+k more`. | CONFIRMED / introduced (note) | cloudspec `overview` with `collapse: all` |
| 5 | `crates/metaspec-core/tests/cases/cards.rs:60` | Constant-pin test: it checks that the schema text contains `"cards"`. It stays green whatever `cards` allows or refuses. | CONFIRMED / introduced (note) | the suite |
| 6 | `scripts/acceptance.d/cloudspec-cards.sh` | D235 names the row file `cloudspec-overview.sh`; it was written as `cloudspec-cards.sh`. | CONFIRMED / introduced (note) | the story's own text |

**5. Attacked and could not break**
- One card per outermost region, with nested regions inside it; a cycle of `in` makes no region.
- Group cards at 6 and 7 members.
- A part both in a region and in a group (groups leave out parts that sit `in` or hold one).
- A group whose id equals a part id (renamed `#2`).
- An entries block with no parts: the empty band is not drawn.
- An entry-block region is not drawn twice.
- A reach through a hidden link places the region in `other regions`.
- Sequence names: an unresolved step, a nested member, two regions.
- A summary that is a number, several lines, a list or blank.
- Findings inside counted once each.
- `hubs` on a cards view draws no badge.
- The fixture pages and the committed site stay byte for byte (`overview:fixtures` 45 1).
- All row wants come from cloudspec's files and answers; none is read from metaspec's output.

**6. Paths written outside the worktree**
- `<scratch>/adv-ro/` holds:
  - `bin/rows.sh`, `bin/mutate.sh`
  - `pages-m1` … `pages-m5`, `work-base`, `work-m1` … `work-m5`
  - `rows-*.rows`, `base.out`, `base.err`, `m*.err`
  - `focus.log`, `layout.log`, `layout-hub.log`, `core.log`, `suite.log`, `vocab.log`
- Inside the worktree's `target/`: `target/tmp/metaspec-cli/cards-adv-focus` (the test's own scratch) and `target/check-vocabulary` (the vocabulary script's own directory).

**7.**

```findings
[
{"file":"crates/metaspec-docs/src/document.rs","line":208,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a focus page takes the first view that is not lanes, so a cards view placed first draws the neighbourhood as cards with none of its links"},
{"file":"crates/metaspec-core/src/pack.rs","line":726,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"view_group_hub excludes only matrix, so a cards view, which drops hubs and makes the group, is told its parts make no group"},
{"file":"scripts/acceptance.d/cloudspec-cards.sh","line":188,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"overview:findings is one-sided and no row reads part cards, so extra findings on a card, a dropped part card or an inside part drawn twice pass all six rows"},
{"file":"design/metaspec.md","line":2381,"category":"acceptance","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"groups are built as collapse.groups while the amendment's groups are kind group parts, so on cloudspec no group card, groups band or +k more is ever drawn"},
{"file":"crates/metaspec-core/tests/cases/cards.rs","line":60,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the schema test only checks that the schema text contains \"cards\" and cannot fail on what cards allows or refuses"},
{"file":"scripts/acceptance.d/cloudspec-cards.sh","line":null,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"D235 names the row file cloudspec-overview.sh and it was written as cloudspec-cards.sh"}
]
```
