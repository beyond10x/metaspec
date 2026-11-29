---
format: aep.planning-md/3
id: review-result:adversary-cloudspec-views-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:cloudspec-views
relations:
- reviews: story:cloudspec-views
revision: 1
---
# aep:adversary, pass 1, story:cloudspec-views

unit: story:cloudspec-views, the uncommitted working tree on 6a0a112 (worktree `.../metaspec/cloudspec-views`)
verdict: NEEDS-CHANGE
cases: executed 543→543, red 3 (probe rows under `target/adversary`, outside the gate)
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: whether the three proposed rows go into `scripts/acceptance.d/cloudspec-views.sh` (I was told not to edit `scripts/`)

The change does what the story's Acceptance asks. Three of the nine mutant manifests still pass every row: no wrap, `per` dropped from `contain`, and the broken class's views swapped.

**1. Diff stat**
```
 CHANGELOG.md         | 8 ++++++++
 design/metaspec.md   | 5 ++++-
 packs/cloudspec.yaml | 8 ++++++++
```
These are the implementor's changes plus the untracked `scripts/acceptance.d/cloudspec-views.sh`. Everything I wrote is under `target/adversary/` (git ignores `target/`). No charter violation.

**2. Mutants and probe rows** (all against the cloudspec checkout at 74a1185, read only)

Your four mutants all turn rows red:

| Mutant manifest | Harness exit | What happened |
|---|---|---|
| unchanged base (rows only) | 1, killed | within-bound 101/105, widest-px 4705/1600, nested 2/104, groups-nested 0/34 |
| first view `layout: rows` | 1, killed | the same four rows red |
| views swapped | 1, killed | widest 2646 (node-pools), nested 2/104, groups-nested 0/34 |
| `wrap` removed from `layers` | 0, **survived** | every row green; the groups `layers` scene is 4705 px wide on the page |
| unknown layout (`tree`) | 1, killed | `manifest_invalid ... "tree" is not one of "rows", "nested" or "matrix"` |

Extra mutants:

| Mutant manifest | Harness exit | What happened |
|---|---|---|
| `contain` removed | 1, killed | nested 0 against "1 or more" |
| `contain: {in: in}` (no `per`) | 0, **survived** | nested 102/102: the denominator shrinks along with the count |
| broken class only: views swapped | 0, **survived** | no row reads the default view of broken architectures |
| `layers` changed to nested | 0, survived | not a requirement, no finding |

I wrote three proposed rows in `target/adversary/proposed-rows.sh`, appended to a copy of the row file (`cloudspec-views.proposed.sh`). They run through `harness-rows.sh`, which is your harness with the row file passed in as `$ROWS`:
- **`view:layers-wrap`**: the most boxes in one row of any `layers` scene, at most 8.
- **`view:nested-source`**: the parts drawn inside their container, counted against the parts of the cloudspec architecture files that name `in` or `per` (read with yq). Today the count comes from metaspec's own graph.
- **`view:default-nested`**: the pages of both classes whose first scene is laid out `nested`, counted against all pages.

Red, captured before the suite ran (`target/adversary/proposed-red.out`):
```
no-wrap          exit 1
    cloudspec    view:layers-wrap               27        8  NO
in-only          exit 1
    cloudspec    view:nested-source            102      104  NO
broken-swapped   exit 1
    cloudspec    view:default-nested            23      105  NO
```
Green on the current manifest (`proposed-green.out`): `current exit 0`, with default-nested 105/105, nested-source 104/104 and layers-wrap 8/8. The rows-first and swapped mutants turn both new nesting rows red as well.

**3. Suite**
`slot --timeout 30m sh -c 'task web:install && task check'` gave `543 tests run: 543 passed, 0 skipped` and vitest `67 passed`, `gate exit 0`. The count stays at 543 because the probes live under `target/` and the acceptance step is not part of `check`.

**4. Findings** (they cover the working tree on 6a0a112)
- **`packs/cloudspec.yaml:43`**, NEEDS-CHANGE, introduced. No row pins `wrap: 8`, which the story's Scope asks for ("rows wrap at a set number of boxes"). Removing it leaves every row green while the page draws a 4705 px scene. This is reached by any edit to the manifest.
- **`scripts/acceptance.d/cloudspec-views.sh:52`**, NEEDS-CHANGE, introduced. `view:nested` takes its denominator from metaspec's graph, so the row cannot catch a dropped `per` mapping. That mapping leaves 2 parts un-nested and the row still reads 102/102. The fix is to count the containers from the cloudspec source (`view:nested-source`).
- **`packs/cloudspec.yaml:54`**, CONFIRMED, note, introduced. The CHANGELOG says the broken class is nested too, but no row protects that. The story's acceptance is not affected: in rows layout every broken page stays at 1600 px or less.

**5. Attacked and not broken**
- **Width source**: the `<svg>` `width`/`viewBox` equals `.scenes[0].width` (1070 for groups). The default scene is the first view, drawn first on the page and first in its nav.
- **Overflow**: `geometry.sh` checked boxes, edge points, label boxes, badges and marks on all 620 pages and every scene. Nothing is drawn outside `[0,width]×[0,height]`.
- **Members outside their container**: no box with a `parent` lies outside its parent's rectangle on any page.
- **Focus pages**: the widest is 1046 px (`groups/focus/api`). They are not measured by the rows, but they are within the bound.
- **`per` and missing containers**: the 4 `per` parts are nested and counted. A missing container appears only in broken architectures, which the nesting check skips.
- **Pages with no data**: an empty page set fails through the `view:nested` and `view:groups-nested` rows ("1 or more"). The two width rows read 0=0, but the file as a whole goes red. A page without a data element gives a width of 999999, which is red.
- **The row file itself**: it parses under `bash --posix -n`. It uses no while-read loop, so nothing reads stdin, and no other row file uses its `cv_*` names.
- **Rounding**: `floor` cannot hide a width over the bound, because the layout rounds widths up to whole pixels (`nested.rs:409`).
- **Docs goldens**: nothing under `fixtures/` changed.
- **Correction on `extends`**: a pack that extends cloudspec does not inherit the views. `documents` are never inherited (`design/metaspec.md:1539`). The acceptance script's `extending.yaml` copies the views itself with yq, so this is no defect of the change.
- **Not a regression**: the node-pools page still carries a 2646 px `layers` scene, but that scene was the default before this change.

**6. Paths outside the worktree**: none. My scratch is `target/adversary/` (176K, render output removed).

```findings
[
{"file":"packs/cloudspec.yaml","line":43,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"no acceptance row pins wrap 8 on the layers view; removing it keeps every row green while the page draws a 4705 px scene (proposed row view:layers-wrap)"},
{"file":"scripts/acceptance.d/cloudspec-views.sh","line":52,"category":"mutant","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"view:nested counts contained parts from metaspec's own graph, so dropping per from contain un-nests 2 parts and the row reads 102/102; the denominator should come from the cloudspec source (proposed row view:nested-source)"},
{"file":"packs/cloudspec.yaml","line":54,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the broken-architecture class's nested default view is pinned by no row; swapping its views passes all four rows (proposed row view:default-nested)"}
]
```
