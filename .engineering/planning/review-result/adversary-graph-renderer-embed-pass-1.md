---
format: aep.planning-md/3
id: review-result:adversary-graph-renderer-embed-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-renderer-embed
relations:
- reviews: story:graph-renderer-embed
revision: 1
---
# aep:adversary, pass 1, story:graph-renderer-embed


unit: story:graph-renderer-embed, uncommitted tree of <worktree> (base 10343a8, the unit's diff, its untracked files and my 4 test files)
verdict: NEEDS-CHANGE
cases: executed 104→110 vitest (2 todo) + 23→29 script cases + 1→4 element e2e, red 8 (3 vitest, 1 tsc, 3 e2e, 1 existing gate step)
origin: introduced 8 / pre-existing 1 / undecided 0
wrote-outside-worktree: 10 paths (part 6)
needs-coordinator: the GitHub environment `npm` and its token are repository settings, which are the owner's (finding 2)

**1. `git --no-pager diff --stat`**

The tracked diff is the unit's own and did not change: `12 files changed, 599 insertions(+), 14 deletions(-)`. I touched no tracked file. My files are untracked, and all of them are tests:
- `<worktree>/web/ui/test/element-adversary.test.tsx`
- `<worktree>/web/ui/test/element-jsx.test.tsx`
- `<worktree>/web/site/e2e/element-adversary.spec.ts`
- `<worktree>/scripts/publish-ui-adversary.test.sh`

Running the gate step `check-ui-package.sh` created `target/ui-pack.json` and `target/ui-pack.extra` in the unit tree. It also rebuilt `web/ui/dist`, with the same bytes as before.

**2. Cases added, each run alone first**

`element-adversary.test.tsx`, through `slot --here` (the build node had no free upload slot, exit 3, twice):
- **No link drawn: red.** `expected [ '/zz/focus/zz_alpha', …(2) ] to deeply equal []`. The element draws `["/zz/focus/zz_alpha","/zz/focus/zz_bravo","#finding-1"]`.
- **A click on a part box sends `metaspec-select`: red.** `expected [] to deep equally contain ObjectContaining{kind: part, id: zz_alpha}`. The hash half of this case passed in jsdom, so only the event half is evidence.
- **A move in one task keeps the root and the switch's chosen view: green now.** It kills mutants M1 and M2.
- **A presentation set before the upgrade is taken, and the page's icon wins: green now.** It kills mutants M3 and M4.
- **A scene given as its JSON text raises no error: red.** `TypeError: Cannot read properties of undefined (reading 'title') ❯ Drawing src/GraphView.tsx:60:55`, thrown out of the element's setter.

`element-jsx.test.tsx` (the README's React form, `<metaspec-graph scene={scene} />`):
- vitest: green.
- tsc: red. `test/element-jsx.test.tsx(31,24): error TS2339: Property 'metaspec-graph' does not exist on type 'JSX.IntrinsicElements'.`

`element-adversary.spec.ts`, run in Chromium next to the unit's `element.spec.ts`, which passed:
- **Right-to-left page: red.** `{"id":"zz_alpha","inside":false,"label":[-33.40625,20],"body":[10,130]}`. The label is drawn left of its box and starts left of the SVG's edge.
- **The README's plain HTML page: red.** `Failed to resolve module specifier "@beyond10x/metaspec-ui/element".`
- **A styled parent element plus a hostile `*` rule: red.** The label computes as `{"fontStyle":"italic","letterSpacing":"6px","textTransform":"uppercase"}`; I expected normal, normal, none. The box fill held under the `*` rule.

`publish-ui-adversary.test.sh` is green on the tree (`6 cases pass`). On a scratch copy of the workflow I added `workflow_dispatch:` and changed the publish job's `if:` to `... || github.event_name == 'workflow_dispatch'`:
- the existing `publish-ui.test.sh`: `17 cases pass`, exit 0, so the mutant survives;
- mine: `FAIL: the triggers are 'push: workflow_dispatch: pull_request: '`, exit 1.

Mutants of `element.tsx`, as copies in a managed tree:
- M1: drop the `isConnected` check in `disconnectedCallback`.
- M2: unmount synchronously.
- M3: take only `scene` on upgrade.
- M4: swap the icon merge so metaspec's icons win.

The unit's `element.test.tsx` passed all four (`15 tests | 2 todo` each). My file failed M1 (`expected +0 to be 1`), M2 (`'zz V of zz/doc.yaml'` instead of the `/edges` view), and M3 and M4 (`'M2 2.5v9M5 7h7M9 4l3 3-3 3'` instead of `'M0 0h14v14z'`).

The same tree with graph-select-out's 42c9a0b files laid over it: both acceptance cases pass, so `selectProps` matches the sibling's props. The JSON-text case stays red.

**3. Suite, run after the cases existed**

- `slot --here --timeout 30m sh -c 'task check:scripts; task check:web'`:
  - check:scripts exit 0 (13 script tests).
  - check:web exit 201, red at `tsc` on `element-jsx.test.tsx(31,24)`. That stops it before vitest and before `check-ui-package.sh`.
- `slot --here npx vitest run --maxWorkers=4`: `Test Files 1 failed | 15 passed (16)`, `Tests 3 failed | 105 passed | 2 todo (110)`, 4.91 s, exit 1.
- The same with `--exclude test/element-adversary.test.tsx --exclude test/element-jsx.test.tsx`: `Tests 102 passed | 2 todo (104)`, exit 0.
- `slot --here sh scripts/check-ui-package.sh` on the unmodified unit: `TypeError: Cannot read properties of undefined (reading 'files')`, then `check-ui-package: FAIL: the tarball holds more than dist/**, LICENSE, README.md and package.json:`, exit 1. This host has npm 12.2.0, whose `npm pack --json` is an object keyed by package name. The build node reports npm 10.9.9, and CI's Node 22 also uses npm 10, where the output is an array. So this gate step passes or fails depending on which machine runs it.
- UX lane on the base (managed tree at 10343a8, `scripts/ux.sh`): `34 failed`, `38 passed`, and all 34 are `nested-interactive (serious)`. That matches the implementor's 34, so it is not from this unit. The cause is `<svg role="img">` around box links (`GraphView.tsx:87`); graph-select-out changes it to `group` in select mode.

**4. Findings**

| # | file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|---|
| 1 | web/ui/src/element.tsx:163 | On this base the element draws the docs-site links: part boxes link to their focus routes, marks to `#finding-N`. On an outside page a click leaves the page or changes its hash, and no `metaspec-select` is sent. The two acceptance rows are `it.todo`. | NEEDS-CHANGE | introduced | 72 of the 82 committed fixture scenes have boxes with `focus`. It goes away once graph-select-out is merged (shown on the merged tree). Do not merge or publish before it, and turn the two `it.todo` into cases at that merge. |
| 2 | .github/workflows/publish-ui.yml:71 | The protected environment `npm` does not exist. The GitHub API shows `{"total_count":0,"environments":[]}`, and no repository or organisation secret is named `NPM_TOKEN`. When a job names an environment that does not exist, GitHub creates it without protection rules. AGENTS.md says "each one waits for the owner's word", and nothing makes that true today. | NEEDS-CHANGE | introduced | Any push of a version tag, i.e. the next release (`release.yml` uses the same tag pattern). The tag ruleset lets only one integration create tags, so a pull request branch cannot push one. The owner's settings: required reviewers, a tag rule, and `NPM_TOKEN` as a secret of that environment (or npm trusted publishing). |
| 3 | scripts/publish-ui.test.sh:140 | `has` checks substrings, so a publish `if:` with `\|\| ...` and an added `workflow_dispatch` pass all 17 cases. | CONFIRMED | introduced | A later edit of the workflow. `publish-ui-adversary.test.sh` catches it. |
| 4 | scripts/check-ui-package.sh:36 | `JSON.parse(...)[0].files` assumes the npm 10 output shape. On npm 12 it throws, and the error message lists an empty extra file. | NEEDS-CHANGE | introduced | Any run of `check:web` on this host (`slot --here`, or a local fallback when the build node is unavailable). Fix: `Array.isArray(j) ? j[0] : Object.values(j)[0]`. |
| 5 | web/ui/src/element.tsx:46 | The shadow style sheet does not reset inherited properties. On a right-to-left page labels are drawn outside their boxes. `letter-spacing`, `text-transform` and `font-style` from a parent element reach the labels. This contradicts the README ("the page's styles do not reach the drawing"). | NEEDS-CHANGE | introduced | Any right-to-left page, and any styled container around the element. Fix: `:host { direction: ltr; letter-spacing: normal; word-spacing: normal; text-transform: none; font-style: normal; }` or `all: initial` plus `direction`. |
| 6 | web/ui/README.md:27 | The plain HTML example imports a bare package name, which a browser cannot resolve without an import map or a bundler. | NEEDS-CHANGE | introduced | Consumer gap 1 (a plain HTML page), following the README. |
| 7 | web/ui/src/element.tsx:169 | The types declare only `HTMLElementTagNameMap`, not `JSX.IntrinsicElements`, so the README's React form does not typecheck. | CONFIRMED | introduced | A React TypeScript page. |
| 8 | web/ui/src/element.tsx:113 | `scene` is not validated. A JSON string, or a scene of another format, throws `TypeError` out of the setter and draws nothing. | CONFIRMED | introduced | Vue sets a static `scene="..."` attribute as the string property when the element is defined. A plain HTML attribute is ignored silently (no `observedAttributes`). |
| 9 | web/ui/src/element.tsx:148 | D475 (a move keeps the root, properties set before the upgrade are taken) and D473 (the page's icons win) are not observed by any unit case. Mutants M1 to M4 all survive `element.test.tsx`. | CONFIRMED | introduced | A later edit. The adversary cases cover them. |
| 10 | web/ui/package.json:42 | `react ^19` is a required peer, but `dist/element.js` bundles its own React. npm 7+ installs React 19 into a Vue page, and a React 18 page gets ERESOLVE. | CONFIRMED | introduced | Reasoned, not run (it needs the registry). Fix: `peerDependenciesMeta.react.optional`. |
| 11 | web/ui/src/GraphView.tsx:87 | The UX lane's axe `nested-interactive` failure on 34 pages. | CONFIRMED | pre-existing | Base run: 34 of 72 failed with this rule. |

**5. Attacked and could not break**
- Two elements on one page: ids are disjoint, `aria-labelledby` resolves inside each root, a hostile `svg`/`rect` rule does not reach in, and the element's CSS does not leak out.
- Bundle bytes are the same across two builds and two tree paths (`64022775…`, same as the unit's dist).
- The tarball holds no private paths or user names, `LICENSE` matches the repository's, the palette is byte-equal, and the icons digest matches `icons.rs`.
- `ui-version.sh` drift cases fail both ways.
- The workflow has no `pull_request_target`, no `workflow_dispatch`, no token in the pack job, and `id-token` only in the publish job.
- No file the brief named as not to edit was edited.

**6. Paths written outside the worktree**
- Scratch `<scratch>/gre/adversary/`: `base-npm-ci.log`, `base-ux.log`, `cases-vitest.log`, `mut-npm-ci.log`, `remote-npm.log`, `suite.log`, `vitest-all.log`, `vitest-before.log`. No `target/` or `node_modules` is left there.
- Managed trees `<worktree>` (at 10343a8) and `<worktree>` (the unit's state plus mutant copies). I ran `discard-cache` on both and released their leases; removing them is yours.

**7. Findings block**

```findings
[
{"file":"web/ui/src/element.tsx","line":163,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"on this base the element draws focus-route and"},
{"file":".github/workflows/publish-ui.yml","line":71,"category":"judgement","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the environment npm and the secret NPM_TOKEN do not exist on the repository, so the next version tag creates an unprotected environment and the promised wait for the owner's word does not exist"},
{"file":"scripts/publish-ui.test.sh","line":140,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"substring checks let a workflow_dispatch trigger plus an `|| workflow_dispatch` publish condition pass all 17 cases"},
{"file":"scripts/check-ui-package.sh","line":36,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the script reads npm pack --json as an array, which throws on npm 12 (this host) and passes only on npm 10 (build node, CI)"},
{"file":"web/ui/src/element.tsx","line":46,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"inherited direction, letter-spacing, text-transform and font-style from the host page reach the labels, and on a right-to-left page labels are drawn outside their boxes"},
{"file":"web/ui/README.md","line":27,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the plain HTML example imports a bare package name, which a browser cannot resolve without an import map or a bundler"},
{"file":"web/ui/src/element.tsx","line":169,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no JSX.IntrinsicElements entry, so the README's React form fails tsc with TS2339"},
{"file":"web/ui/src/element.tsx","line":113,"category":"boundary","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a scene given as its JSON text throws TypeError out of the setter and draws nothing"},
{"file":"web/ui/src/element.tsx","line":148,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"mutants of the move check, the synchronous unmount, the upgrade of presentation and the icon merge order all survive element.test.tsx"},
{"file":"web/ui/package.json","line":42,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"react ^19 is a required peer although the element bundles its own React, so a Vue page installs React 19 and a React 18 page gets ERESOLVE"},
{"file":"web/ui/src/GraphView.tsx","line":87,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the 34 nested-interactive axe failures of the UX lane reproduce on base 10343a8"}
]
```
