---
format: aep.planning-md/3
id: review-result:adversary-inactive-nested-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:inactive-nested
relations:
- reviews: story:inactive-nested
revision: 1
---
# aep:adversary, pass 1, story:inactive-nested


adversary inactive-nested pass 1

```
unit: story:inactive-nested, the uncommitted working tree of <worktree> on base 52d135a
verdict: INFEASIBLE
cases: executed 366→377, red 2
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 5 paths
needs-coordinator: none
```

Both red cases are about how the element orders its attribute and property writes. I found no reachable defect in the nested dimming, the expand buttons, the CSS or the byte-equality. Both findings are notes: I built each scenario and found no consumer that reaches it.

**1. `git --no-pager diff --stat`**
```
 CHANGELOG.md                       |  11 ++
 design/metaspec.md                 |  41 +++++++
 web/site/e2e/element-theme.spec.ts |   3 +-
 web/ui/README.md                   |  14 ++-
 web/ui/src/GraphView.tsx           |  61 ++++++----
 web/ui/src/element.tsx             |  38 ++++++-
 web/ui/src/inactive.ts             |  12 +-
 web/ui/src/styles.css              |   4 +-
 web/ui/test/determinism.test.tsx   |  27 +++++
 web/ui/test/element.test.tsx       | 107 ++++++++++++++++-
 web/ui/test/inactive.test.tsx      | 228 ++++++++++++++++++++++++++++++++++++-
 11 files changed, 508 insertions(+), 38 deletions(-)
?? web/ui/test/inactive-nested-adversary.test.tsx
```
Every modified file above is the implementor's change and is unchanged by me. My only addition is the untracked test file `<worktree>/web/ui/test/inactive-nested-adversary.test.tsx`. No implementation file was touched. `scripts/check-vocabulary.sh` exits 0, and `tsc -p web/ui/tsconfig.json --noEmit` exits 0 with the file included.

**2. Cases added** (one file, 11 cases; the file alone ran in about 2 s)

Red now:

- **`adv:attr-after-prop`** sets the attribute `'["A"]'`, then the property `['P']`, then the attribute `'["A"]'` again. It asserts that the last write wins. Red output:
  ```
  × adv:attr-after-prop: ...
  AssertionError: expected [ 'P' ] to deeply equal [ 'A' ]
   ❯ test/inactive-nested-adversary.test.tsx:173:25
      173|     expect(el.inactive).toEqual(['A']);
  ```
- **`adv:upgrade-both`** puts the attribute `'["A"]'` in the markup and then sets the property `['P']`, both before the element is upgraded. It asserts that the property, the later write, is taken (D605). Red output, first run that included it:
  ```
  × adv:upgrade-both: ...
  AssertionError: expected [ 'A' ] to deeply equal [ 'P' ]
   ❯ test/inactive-nested-adversary.test.tsx:254:24
      254|     expect(dimmed(el)).toEqual(['P']);
  ```

Green now. These are guards; none of them is a finding:

- **`adv:reopen`**: collapse, change `inactive`, reopen at depth 1 and 2; the drawing dims by the new list only. Setting `undefined` leaves no `inactive` text in the drawing.
- **`adv:own-id`**: the nested document holds a box with the nesting part's own id. Both are dimmed, and the open drawing is dimmed nowhere else.
- **`adv:toggle-writes`** (D539 inside a nested drawing): a toggle writes only the groups of `zz_n2` and `zz_n1->zz_n2`; a new list with the same ids writes nothing.
- **`adv:contrast`**: the lowest contrast D602 states is reproduced, 6.57:1 light and 7.82:1 dark.
- **`adv:malformed`**: 11 attribute texts (`''`, `' '`, `'["A",]'`, `'"A"'`, `'[["A"]]'`, an array-like object, `'true'`, `'[null]'`, trailing garbage, `'null'`, `'[1, "A"]'`). Each sends one `metaspec-error` starting `inactive `, dims nothing and keeps the scene drawn. Removing the attribute afterwards sends no error.
- **`adv:before-scene`**: `inactive` set before any scene, kept through a refused scene, dims once a scene is drawn.
- **`adv:switch-nested`**: `inactive` reaches the edges view after the switch, and Enter on the dimmed button opens a nested drawing that is dimmed by the list.
- **`adv:roving`** (more than 12 stops, select mode): the dimmed button keeps every attribute of its stop. The arrow keys reach it, and Enter opens it.
- **`adv:follow`**: with `follow` and `inactive` together, the classes stay apart, and the nested drawing follows `inactive` alone.

**3. Suite run** (after the cases existed)

Command: `slot sh -c 'task web:install >/dev/null 2>&1 && cd web/ui && npx vitest run --maxWorkers=4 | tail -40; npx vitest run --maxWorkers=4 --exclude test/inactive-nested-adversary.test.tsx | tail -8'`
```
=== full
 FAIL  test/inactive-nested-adversary.test.tsx > ... > adv:attr-after-prop ...
AssertionError: expected [ 'P' ] to deeply equal [ 'A' ]
 FAIL  test/inactive-nested-adversary.test.tsx > ... > adv:upgrade-both ...
AssertionError: expected [ 'A' ] to deeply equal [ 'P' ]
 Test Files  1 failed | 37 passed (38)
      Tests  2 failed | 375 passed (377)
   Duration  28.46s
=== without adversary file
      Tests  366 passed (366)
   Duration  24.46s
```
The full vitest run failed with 2 red. The script printed `exit 0`, but that was the exit status of `tail`, not of vitest. The before-count of 366 comes from the second run, with my file excluded. No test came near 60 s, and each step ran well under 120 s.

**4. Findings** (cover the working tree above)

| file:line | verdict | origin | what was measured | what reaches it |
|---|---|---|---|---|
| `web/ui/src/element.tsx:406` | INFEASIBLE | introduced | `adv:attr-after-prop`, test line 173. Writing the attribute again with its previous text after a property write is dropped by `if (old === value) return`, so the property value stays drawn. | Nothing found: no documented workflow re-writes an unchanged attribute after a property write. `selected` and `scene` share this code path unchanged since the base. It is new for `inactive` only because `inactive` is new. |
| `design/metaspec.md:3980` (D605) against `web/ui/src/element.tsx:416` and `:419` | INFEASIBLE | introduced | `adv:upgrade-both`, test line 254. During the upgrade, `attributeChangedCallback` assigns the attribute text to the own property that shadows the setter. `connectedCallback` then takes that text, so the property set before the upgrade is lost. D605 says without qualification that a value set before the upgrade "is taken". | Nothing found: no page in the tree puts `inactive` in markup and also sets the property before the element is defined. The fix is either a qualifier on D605 ("unless the attribute is also present"), or having `connectedCallback` read the own property before the attribute callbacks overwrite it. |

**5. Attacked and could not break**
- Ids shared between the outer and a nested document, including the nesting part's own id: both dim.
- Deep nesting: depth 2 dims only where the part is drawn, through reopen cycles.
- Nested drawings reopened after `inactive` changed.
- D539 minimal writes inside a nested drawing.
- Select mode, roving stops and Enter/Space on a dimmed expand button.
- `follow` together with `inactive`.
- 11 malformed JSON variants, removal and reset to `null`/`undefined`.
- `inactive` set before the scene, through a refused scene, and through the edges-view switch.
- D602 contrast numbers.
- Byte-equality with `inactive` absent, `[]` or an unknown id. The implementor's rows cover this; by reading, `dimTitle`, the classes and the `flatMap` index order add no bytes when the list is empty.
- Live strips on dimmed nested parts: `LiveMarks` draws top-level boxes only (`LiveMarks.tsx:17`), so a nested part has no strip that dimming could reach.

**6. Paths written outside the worktree**
- `<scratch>/inn/adv/` (directory)
- `<scratch>/inn/adv/run1.log`
- `<scratch>/inn/adv/run2.log`
- `<scratch>/inn/adv/suite.log`
- `<scratch>/inn/adv/v1.test.tsx.bak`

The worktree lease `adv-inn-7692c92a` was acquired and has been released.

**7. Findings block**

```findings
[
{"file":"web/ui/src/element.tsx","line":406,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"re-writing the inactive attribute with its previous text after a property write is dropped by the old===value guard, so the property value stays drawn; no consumer found that does this, and selected and scene share the path"},
{"file":"design/metaspec.md","line":3980,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"D605 says an inactive set before the upgrade is taken, but with the attribute also in the markup the upgrade's attributeChangedCallback overwrites the own property (element.tsx:416) and connectedCallback takes the attribute text instead"}
]
```
