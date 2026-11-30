---
format: aep.planning-md/3
id: review-result:adversary-container-member-links-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:container-member-links
relations:
- reviews: story:container-member-links
revision: 1
---
# aep:adversary, pass 1, story:container-member-links


unit: story:container-member-links, uncommitted tree at <worktree> (base 33af574)
verdict: NEEDS-CHANGE
cases: executed 283→291, red 4
origin: introduced 3 / pre-existing 2 / undecided 0
wrote-outside-worktree: 1 directory (part 6)
needs-coordinator: none

**1. Diff stat.** The stat is the implementor's 15 files, plus my two:
```
 crates/metaspec-layout/tests/cases/mod.rs          |   1 +
?? crates/metaspec-layout/tests/cases/member_links_adversary.rs
```
Both are test files. I edited no implementation file.

**2. Cases added**, in `crates/metaspec-layout/tests/cases/member_links_adversary.rs`. Each was run alone first (logs `cases-red*.log`). I ran the same file against a `git archive 33af574` copy to set each origin.

| case | now | at base |
|---|---|---|
| `..._the_member_label_sits_beside_its_stub_after_sibling_labels` | **red** | green |
| `..._a_sibling_label_placed_first_leaves_the_member_label_its_gap` | **red** | red |
| `..._a_link_from_outside_placed_first_leaves_the_member_label_its_gap` | **red** | red |
| `..._a_label_wider_than_its_container_still_lies_inside_it` | **red** | red |
| `..._nested_containers_with_member_links_at_both_levels` | green | red |
| `..._four_members_with_long_labels` | green | red |
| `..._badges_on_the_container_and_a_member_link` | green | red |
| `..._a_grandparent_label_covers_no_box_text_and_no_label` | green | red ("covers the text of mid") |

Red output from the single-case runs:
```
label Rect { x: 21.0, y: 67.0, w: 121.9, h: 18.0 } lies across its own stub at x=82: [{"id":"first->third:third_pool/1",...,"label_at":{"x":177.8,"y":72.0,"w":80.3,"h":18.0}}, ...]
hold->left:member_contract_name/1: label Rect { x: 4.0, y: 155.0, w: 155.9, h: 18.0 } not inside hold (16.0, 16.0, 268.0, 136.0)
right->hold:member_contract_name/1: label Rect { x: 140.0, y: 155.0, w: 155.9, h: 18.0 } not inside hold (16.0, 16.0, 268.0, 136.0)
hold->a:a_contract_with_a_name_far_wider_than_its_holder/1: label Rect { x: 2.0, y: 67.0, w: 308.0, h: 18.0 } not inside hold (16.0, 16.0, 132.0, 136.0)
```
In the first run, the badges case was red only because my own helper measured the head without the badges. I fixed the helper and the case went green, so it is not a finding.

**3. Suite run**, after the cases existed.
- Command: `cargo nextest run -p metaspec-layout -p metaspec --no-fail-fast`. Exit 100, `291 tests run: 287 passed, 4 failed`. The 4 failures are the red cases above.
- Without my cases (`-E 'not test(member_links_adversary)'`): exit 0, `283 tests run: 283 passed, 8 skipped`.
- Longest test about 0.9 s; step about 32 s.

**4. Findings.** All cover the uncommitted tree on base 33af574.

- **F1 (NEEDS-CHANGE, warning, introduced). The gap reserved in the dry run is taken by a label placed earlier, so the member label ends up off its stub.**
  - Where: `crates/metaspec-layout/src/nested.rs:497`. The dry run (`:298-318`) sizes the gap from member labels only. The final `free` (`:475`) also counts labels already placed.
  - Measured: a sibling link listed earlier (or a link from outside the container) puts its label in the gap first. The member label then falls back to the old candidates. It either sits centred across its own stub, which `spot` itself rejects, or lands below the container at y=155 (bottom 152).
  - What reaches it: on cloudspec f0b606e, 2 of the 4 acceptance pages. In `architecture/model-gateway` and `architecture/model-gateway-host`, `gateway->pool:credential_pool/1` takes llm's gap at y=136 / y=121. `llm->gateway` is then drawn at x 44.9–156 across its stub at x=100.5 (host: x 46.4–157.5, stub x=102). The cause is that refs are read after the links. D315 ("first candidate is beside the stub") does not hold there, and the rows stay green.
  - Fix: place member-link labels before all other labels, or treat the gap rows as an obstacle for labels that are not member labels.
- **F2 (CONFIRMED, warning, pre-existing). A member label wider than its container is never inside it.**
  - Where: `nested.rs:104` (`hi < lo` gives `None`).
  - Measured: the container still grows by 28 px. The label is centred on the stub at x 2–310, crossing both side borders of `hold` (x 16–148).
  - Origin: the label already lay outside at base. The 28 px of unused growth is new.
  - What reaches it: any container narrower than its contract label. The cloudspec acceptance pages are not affected.
- **F3 (CONFIRMED, note, introduced). The `member-links:labels` row cannot see a label over its container's head text, or across a stub.**
  - Where: `scripts/acceptance.d/cloudspec-member-links.sh`, `ml_measure`, the `bad:` expression. For a box in the holder chain it checks only `within`.
  - Measured: the model-gateway page data with the label's y moved to 70 (inside llm's head) gives `{"long":34,"h":18.0,"inside":true,"bad":false}`, so the row stays green. The same row is green today while F1 holds on 2 of its 4 links.
- **F4 (CONFIRMED, note, pre-existing). The schema-test flake is a race with the bless run, not this story.**
  - Where: `crates/metaspec/tests/main.rs:838`.
  - Measured: under `METASPEC_BLESS=1`, `docs_build_of_both_trusted_fixture_packs_writes_the_committed_site` (`:724`) runs `remove_dir_all` on the committed site and rewrites it. Running at the same time, the schema test failed with `orchard index.mdx` (bless.log: test 27 failed while test 28, the bless test, ran).
  - What reaches it: only bless runs.

**5. Attacked and not broken**
- Byte stability: cloudspec base against new renders differ in exactly the 4 acceptance pages. The goldens' only changes are the harbor files.
- Rows: the wants come from yq over cloudspec's files, and the rows go red when a page is missing. My own run is green 4/4, 4/4, "0 4".
- Nested containers with member links at both levels: no fault.
- Four members with long labels: no overlap and no label over box text.
- Hub badges on the container: they stay in the head, with no overlap.
- Grandparent link (D316): its label no longer covers the middle container's text, so it is better than base.
- Width never grows. Height grows only by the rows used, except F2.
- `per` containment is drawn inside its holder, so counting it as direct is consistent.
- `node_named` returns the same index as the old `node_of`.

**6. Paths written outside the worktree**
- <scratch>/cml/adversary/ (holds `base/`, which is a `git archive 33af574` copy with my cases and its own `target` through the cargo shim, plus `work-cur/` and `cases-red*.log`, `base-cases*.log`, `suite*.log`, `head-mutant-page.json`, `ml_measure.jq`, `want.jsonl`)

**7. Findings block**

```findings
[
{"file":"crates/metaspec-layout/src/nested.rs","line":497,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the dry run sizes the gap from member labels alone, so a sibling or outside label placed earlier takes the gap and the member label falls back across its own stub (cloudspec model-gateway and model-gateway-host) or below the container"},
{"file":"crates/metaspec-layout/src/nested.rs","line":104,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"pre-existing","message":"a member label wider than its container is never placed inside it; the container still grows by one 28 px gap row that the label does not use"},
{"file":"scripts/acceptance.d/cloudspec-member-links.sh","line":null,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the labels row checks only `within` for the holder chain, so a label over the container's own head text or across a stub keeps the row green"},
{"file":"crates/metaspec/tests/main.rs","line":838,"category":"concurrency","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the schema test reads the committed site while the bless run of the docs-build test deletes and rewrites it, which is the cause of the observed orchard index.mdx flake"}
]
```
