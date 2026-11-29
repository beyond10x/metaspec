---
format: aep.planning-md/3
id: review-result:adversary-region-matrix-counts-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:region-matrix-counts
relations:
- reviews: story:region-matrix-counts
revision: 1
---
# aep:adversary, pass 1, story:region-matrix-counts


unit: story:region-matrix-counts, uncommitted working tree of its unit on base 543fd63
verdict: NEEDS-CHANGE (warning): the `overview:matrix-*` rows stay green on a matrix that leaves out cells
cases: executed 615→621, red 1 (new acceptance row, red against mutated copies of the rendered pages, green on the real ones)
origin: introduced 2 / pre-existing 0 / undecided 0

Cases added:
- `overview:matrix-drawn` (`scripts/acceptance.d/cloudspec-overview-adversary.sh`): per cloudspec document, the links the `regions` matrix draws (each cell's `links` plus the listed links) equal its `total`. Red on page copies with one off-diagonal cell removed per matrix (108 against 114) while `overview:matrix-total`, `-diagonal` and `-shade` stay green; green on the real pages (114 = 114).
- 5 layout cases `matrix_counts_adv_*`: nested regions, a cycle of `in`, self links, a link without `from`, links to a missing part, a duplicate link, a group whose id is taken by a part, under several collapse and target settings. Every selected link appears once, `total` equals that number, counts and shades follow D236, diagonals hold their region's links. All green.
- `matrix_counts_adv_focus_pages_of_a_counted_first_view_count`: green.

Suite: 621 run, 621 passed.

Findings:
1. `scripts/acceptance.d/cloudspec-overview.sh:104`: the three rows never check that the cells and the list add up to the total; with 6 cells dropped or a listed link dropped all three stay green.
2. `scripts/acceptance.d/cloudspec-overview.sh:46`: no row compares an off-diagonal cell's caller and target with cloudspec's files.

Attacked and could not break: double counting, same-region links without collapse, nested regions and cycles, self links, links added by refs, `targets` and `carries`, a group id with `#2`, shade edge cases and mutants, `view_cells_not_matrix` with `extends` (not applicable), byte stability without `cells`, accessibility of the count.

```findings
[
{"file":"scripts/acceptance.d/cloudspec-overview.sh","line":104,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"overview:matrix-total reads only matrix.total, so a regions matrix that drops cells or listed links keeps all three overview rows green (probe: 6 cells dropped, rows 114/114, 120/120, 129/129); overview:matrix-drawn in cloudspec-overview-adversary.sh goes red on it (108/114)"},
{"file":"scripts/acceptance.d/cloudspec-overview.sh","line":46,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no row checks the caller and target of an off-diagonal cell against cloudspec's files, so a link drawn in the wrong cross-region cell passes every overview row"}
]
```
