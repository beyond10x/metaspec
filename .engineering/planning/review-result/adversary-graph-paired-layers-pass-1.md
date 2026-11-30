---
format: aep.planning-md/3
id: review-result:adversary-graph-paired-layers-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-paired-layers
relations:
- reviews: story:graph-paired-layers
revision: 1
---
# aep:adversary, pass 1, story:graph-paired-layers


adversary graph-paired-layers pass 1

```
unit: story:graph-paired-layers, uncommitted working tree of <worktree> on bb6f20d
verdict: NEEDS-CHANGE
cases: executed 224→231, red 3
origin: introduced 5 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory, <scratch>/gpl/adv/ (contents in part 6)
needs-coordinator: the fix for finding 1 changes D480 or its stated reason in P1, so it is a decision, not an implementation detail
```

1. `git --no-pager diff --stat`
```
 CHANGELOG.md        |  8 ++++++++
 design/metaspec.md  | 52 ++++++++++++++++++++++++++++++++++++++++++++++++++--
 web/ui/src/index.ts |  1 +
```
These three are the implementor's tracked changes. They were already there when the tree was handed to me and I did not edit them. `git status` shows three untracked files: `web/ui/src/pair.ts` and `web/ui/test/pair.test.tsx` (the implementor's) and `web/ui/test/pair-adversary.test.tsx` (mine, the only file I wrote). No non-test path is mine.

2. **Cases added** in `<worktree>/web/ui/test/pair-adversary.test.tsx`. I wrote them first and ran the file alone (`slot npx vitest run --maxWorkers=4 test/pair-adversary.test.tsx`, exit 1, 7 tests, 3 failed, 2.39 s):

| case | asserts | now |
|---|---|---|
| id named only on the other side | `[['zz_x','zz_y']]`, side `a`, select `zz_y` returns `[zz_y]` (D482) | green; kills mutant m01 |
| `Object.prototype` names | `constructor`, `toString`, `__proto__` pair as ids | green; kills m14 |
| empty id | `''` pairs, and is paired to | green; kills m17 |
| unknown side | `pairSelection(pairs, 'left', …)` throws | **red** |
| null selection | `pairSelection(pairs, 'a', null)` returns `[]` | **red** |
| `selected` as an attribute (JSON text) | two elements wired through `setAttribute('selected', JSON.stringify(...))`: the pairs are marked and only one event comes back | green |
| recipe import | the design recipe's `import {pairSelection} from '…'` resolves to an entry a page with only `dist/element.js` can load (no bare package reached) | **red** |

Red output, verbatim:
```
 FAIL  test/pair-adversary.test.tsx > pairSelection, attacked > a side that is neither a nor b is refused, not read as b
AssertionError: expected [Function] to throw an error
 ❯ test/pair-adversary.test.tsx:47:74

 FAIL  test/pair-adversary.test.tsx > pairSelection, attacked > no selection (null, as the element's `selected` holds after a deselect) pairs with no refs
TypeError: Cannot read properties of null (reading 'kind')
 ❯ Module.pairSelection src/pair.ts:52:11
 ❯ test/pair-adversary.test.tsx:51:15

 FAIL  test/pair-adversary.test.tsx > the host recipe for two <metaspec-graph> elements (design, "Decided: paired views") > imports pairSelection from an entry that a page loading only dist/element.js can load (README: "the page needs nothing else")
AssertionError: bare packages reached from . (./dist/index.js): expected [ 'react' ] to deeply equal []
 ❯ test/pair-adversary.test.tsx:170:85
```

3. **Suite run, after the cases existed.** I first ran `slot --here task web:install`: the tree had no `node_modules`.
- `slot npx vitest run --maxWorkers=4`: exit 1. `Test Files 1 failed | 24 passed (25)`, `Tests 3 failed | 228 passed (231)`, 15.85 s. The 3 red cases are the ones above.
- Before-count, with my file left out (`--exclude test/pair-adversary.test.tsx`): exit 0, `Tests 224 passed (224)`.
- No test came near 5 s. The slowest of mine took 119 ms.

4. **Findings**

**F1. The two-element recipe cannot run in the page the element is made for. NEEDS-CHANGE, blocker, introduced.**
- `design/metaspec.md:3718`: the recipe imports `pairSelection` from `@beyond10x/metaspec-ui`. That is `dist/index.js`, which reaches `react`.
- The README says of the element that "`dist/element.js` holds React and the styles; the page needs nothing else", and React is an optional peer. React ships as CommonJS only, so a page with no bundler cannot import that entry.
- A bundler fails too. P1's reason ("a plain-HTML or Vue host can tree-shake the helper out of the main entry") does not hold. Scratch probe `probe-bundle.mjs`: esbuild with tree-shaking, entry `import {pairSelection} from 'src/index.ts'`, `react` not resolvable. Result: `failed: page has no React: react/jsx-runtime imported by …/src/BlockHeader.tsx` plus 23 more such errors.
- What reaches it: any plain-HTML or Vue host without React that follows the README and then the design recipe.
- Fix (named, not applied): export `pairSelection` from `src/element.tsx` too, or add a dependency-free subpath such as `./pair` to `exports`, and point the recipe at it.

**F2. A side other than `a`/`b` is silently read as `b`. NEEDS-CHANGE, warning, introduced.**
- `web/ui/src/pair.ts:35`: `side === 'a' ? 0 : 1`.
- With `'left'`, a click on `zz_d1` marks nothing on the other side, and nothing reports why.
- What reaches it: a plain-JS host (no types). The recipe itself names the elements `left` and `right`.
- Fix: throw on an unknown side.

**F3. A `null` selection throws `TypeError`. CONFIRMED, note, introduced.**
- `web/ui/src/pair.ts:52`.
- The element's `selected` type includes `null`, but the signature of `pairSelection` does not, so TypeScript refuses it.
- What reaches it: only a JS host that mirrors `left.selected` after a deselect. Nothing in the docs does this.

**F4. The original suite misses a whole side-blind map. CONFIRMED, note, introduced.**
- `web/ui/test/pair.test.tsx`, about `web/ui/src/pair.ts:37`.
- Mutant m01 builds the map from both sides of every pair, ignoring `side`. It passes all 16 cases of `pair.test.tsx`.
- My first case kills it (D482, "no pair names on that side").

**F5. The original suite also misses m14 and m17. CONFIRMED, note, introduced.**
- `web/ui/src/pair.ts:36`.
- m14 uses a plain object instead of `Map`; m17 skips the empty id. Both pass `pair.test.tsx`.
- My `Object.prototype` case kills m14 and my empty-id case kills m17.

**F6. The package README does not mention `pairSelection`. CONFIRMED, note, introduced.**
- `web/ui/README.md:65` (the components section).
- `design/metaspec.md` is not in the published `files`, so an npm consumer gets no recipe, only the doc comment in the `.d.ts`.

5. **Attacked, could not break**
- Self pair, an id on both sides, a chained pair (one pair's target is another's source), duplicate pairs, many to many: all map from the selecting side only and are deduplicated in order.
- Frozen inputs are not mutated, and the result objects are new.
- The link-vs-part key cannot collide.
- Setting `selected` as a property or as a JSON attribute emits no `metaspec-select`, so there is no loop between two hosts.
- Row 6's loosened grep still proves no runtime import: the single `import type` line is erased, and `/react/i` and `\bdocument\b` cover the rest. It does not check `globalThis`, `HTMLElement` or `customElements`, which I judge acceptable.

**Mutants.** Each ran on a copy in scratch, wired in through a vitest alias; `src/pair.ts` was never touched. Columns: red in the 16 cases of `pair.test.tsx` / red in my file, against a baseline of 3.

| mutant | pair.test | mine | result |
|---|---|---|---|
| m01 symmetric map | 0 | 4 | missed by the suite; killed by mine |
| m02 `side === 'b' ? 1 : 0` | 0 | 3 | survives everything; same output for valid sides |
| m03 no dedup | 2 | 3 | killed by the suite |
| m04 no identity | 5 | 5 | killed by the suite |
| m05 identity beside the pair | 7 | 6 | killed by the suite |
| m06 links dropped | 1 | 3 | killed by the suite |
| m07 members dropped | 2 | 3 | killed by the suite |
| m08 link mapped through pairs | 1 | 3 | killed by the suite |
| m09 last pair wins | 5 | 4 | killed by the suite |
| m10 first pair wins | 5 | 4 | killed by the suite |
| m11 group's own id dropped | 3 | 3 | killed by the suite |
| m12 order reversed | 5 | 4 | killed by the suite |
| m13 key without kind | 1 | 3 | killed by the suite |
| m14 object map | 0 | 4 | missed by the suite; killed by mine |
| m15 list reversed | 3 | 4 | killed by the suite |
| m16 part reads `links` | 0 | 3 | survives everything; no emitter sends a part with `links` |
| m17 empty id skipped | 0 | 4 | missed by the suite; killed by mine |

6. **Paths written outside the worktree**
- `<scratch>/gpl/adv/`:
  - logs: `npm.log`, `alone.log`, `suite.log`, `suite-before.log`
  - probe: `probe-bundle.mjs`
  - `mut/`: `gen.mjs`, `run.sh`, `names.txt`, `summary.txt`, and for each of the 17 mutants a `.ts`, a `.config.mjs` and a `.log`
- Inside the worktree, gitignored, created by `web:install`: `web/node_modules`, `web/ui/node_modules`, `web/docusaurus/node_modules`.
- slot also synced the tree to build node build-1d for the two vitest runs that were not `--here`.
- My session lease `adv-gpl-p1` is acquired and released.

```findings
[
{"file":"design/metaspec.md","line":3718,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the two-element recipe imports pairSelection from the main entry, which reaches React, so it fails in the no-bundler page the element targets and also in a tree-shaking bundle without React, which contradicts P1's tree-shake reason"},
{"file":"web/ui/src/pair.ts","line":35,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a side other than 'a' or 'b' (such as 'left' from a plain-JS host) is silently read as 'b' and marks the wrong refs instead of being refused"},
{"file":"web/ui/src/pair.ts","line":52,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a null selection, which the element's selected holds after a deselect, throws TypeError instead of returning no refs"},
{"file":"web/ui/src/pair.ts","line":37,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a map built from both sides of every pair, ignoring side, passes all 16 cases of pair.test.tsx; only the added case for an id named only on the other side kills it"},
{"file":"web/ui/src/pair.ts","line":36,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"replacing the Map with a plain object, or skipping the empty id, passes pair.test.tsx; the added Object.prototype-name and empty-id cases kill them"},
{"file":"web/ui/README.md","line":65,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the package README does not mention pairSelection, and design/metaspec.md is not published, so an npm consumer gets no host recipe"}
]
```
