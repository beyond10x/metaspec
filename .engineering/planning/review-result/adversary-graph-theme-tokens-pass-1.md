---
format: aep.planning-md/3
id: review-result:adversary-graph-theme-tokens-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:graph-theme-tokens
relations:
- reviews: story:graph-theme-tokens
revision: 1
---
# aep:adversary, pass 1, story:graph-theme-tokens


adversary graph-theme-tokens pass 1

```
unit: story:graph-theme-tokens, uncommitted working tree <worktree> on 048847f
verdict: NEEDS-CHANGE
cases: executed 249→261, red 3
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory tree (scratch, listed in part 6)
needs-coordinator: none
```

**Two defects found, both in what the unit's own documents promise:**
- **F1.** A page that sets `--sa-inactive-opacity` on `body` or `:root` changes how the element dims parts. The README and D507 say no ancestor variable is read.
- **F2.** `theme="light"` takes on the page's `color-scheme`, so on a dark page it gets dark scrollbars. That contradicts D501.

The other attacks did not break anything (part 5). The existing suite missed four mutants. I added cases that kill all four, except one tone mutant that nothing catches.

## 1. `git --no-pager diff --stat`

```
 CHANGELOG.md                                  | 12 +++++++
 crates/metaspec-docs/src/site.rs              | 21 ++++++++---
 crates/metaspec-layout/src/palette.rs         | 21 +++++++++--
 crates/metaspec-layout/tests/cases/mod.rs     |  1 +
 crates/metaspec-layout/tests/cases/palette.rs | 39 ++++++++++++++++++++
 design/metaspec.md                            | 52 +++++++++++++++++++++++++++
 fixtures/expected/site/palette.css            |  4 +--
 web/ui/README.md                              | 38 +++++++++++++++++++-
 web/ui/src/element.tsx                        | 35 +++++++++++++++---
 web/ui/src/palette.css                        |  4 +--
 web/ui/src/styles.css                         | 27 +++++++-------
 11 files changed, 225 insertions(+), 29 deletions(-)
```

My only change to a tracked file is `crates/metaspec-layout/tests/cases/mod.rs` (+1 line, `mod palette_adversary;`). The other ten lines are the implementor's uncommitted work. My new untracked files are all test files:
- `<worktree>/web/ui/test/theme-adversary.test.tsx`
- `<worktree>/web/site/e2e/element-theme-adversary.spec.ts`
- `<worktree>/crates/metaspec-layout/tests/cases/palette_adversary.rs`

No implementation file was touched. All mutants ran on copies in scratch.

## 2. Cases added (each run alone, before any suite run)

**`web/ui/test/theme-adversary.test.tsx`** (vitest alone: 1 red, 3 green)
- `adv:host-sets-every-variable`: **RED**. Every variable the README lists for the element must be declared on a `:host` rule.
  ```
  AssertionError: listed, set on no :host rule, so inherited from an ancestor: expected [ '--sa-inactive-opacity' ] to deeply equal []
  + [
  +   "--sa-inactive-opacity",
  + ]
   ❯ test/theme-adversary.test.tsx:74:111
  ```
- `adv:no-colour-word`: green, a guard. `styles.css`, `HOST_RESET` and `THEME_HOST` name no colour keyword, system colour or colour function other than `color-mix`. It checks itself on a sample string.
- `adv:sheet-order`: green. The shadow sheet runs: reset, components, light set, dark set, dark colour classes, `THEME_HOST`. There is exactly one dark page set.
- `adv:values`: green. For `Dark`, `DARK`, empty, `auto`, padded values and `zz_dark`, the getter reads `light`. Setting the property and then the attribute, removing the attribute, and setting `undefined` all behave. `theme` is not in `observedAttributes`.

**`web/site/e2e/element-theme-adversary.spec.ts`** (Playwright alone: 2 red, 5 green)
- `adv:ancestor-opacity`: **RED**. Sets `body{--sa-inactive-opacity:0.2}` and expects the dimmed part at 0.7.
  ```
  Error: light
  Expected: "0.7"
  Received: "0.2"
    > 160 |     expect(opacity, theme).toBe('0.7');
  ```
- `adv:light-scheme`: **RED**. Uses `emulateMedia({colorScheme:'dark'})` and a page `:root{color-scheme:light dark}`, then a second page with `html[data-theme='dark']{color-scheme:dark}`. Expects `theme="light"` to have no dark scheme on the host or on `.sa-graph__frame`.
  ```
  Error: page color-scheme light dark, system dark
  -   "frame": StringNotMatching /dark/,
  -   "host": StringNotMatching /dark/,
  +   "frame": "light dark",
  +   "host": "light dark",
    > 176 |     expect(scheme, what).toEqual(...)
  ```
- Five green cases:
  - `adv:every-colour`: scans every colour the shadow root paints, with all four states. A dark element on a light page with the light palette shows no colour of the light set only, and the reverse also holds.
  - `adv:switch-after-draw`: switching light to dark in place flips every mark, and switching back restores the first values.
  - `adv:values`: the paint and `color-scheme` agree with the getter for odd values, property-then-attribute and attribute removal.
  - `adv:prefers-dark`: with the system in dark, an element with no `theme` and one with `theme="light"` both stay light.
  - `adv:partial-override`: a dark element with only `--sa-line` and `--sa-live-ok` overridden changes those colours and nothing else.

**`crates/metaspec-layout/tests/cases/palette_adversary.rs`** (nextest alone: green)
- `adv_palette_hex_every_colour_of_both_themes_is_a_lower_case_rrggbb`: a guard. `contrast()` reads a digit that is not hex as 0, so a malformed tone can pass the contrast tests.

## 3. Suite runs (after the cases existed)

- **vitest**, `slot --here npx vitest run --maxWorkers=4` in web/ui: `Test Files 1 failed | 26 passed (27)`, `Tests 1 failed | 238 passed (239)`, 37.4 s, exit 1. The only failure is `adv:host-sets-every-variable`.
  - Before count: the same command with `--exclude test/theme-adversary.test.tsx` gave `Tests 235 passed (235)`, exit 0.
- **Playwright**, `slot --here npx playwright test --workers=2 e2e/element-theme.spec.ts e2e/element-theme-adversary.spec.ts`: `2 failed`, `14 passed (19.7s)`, exit 1. The failures are `adv:ancestor-opacity` and `adv:light-scheme`. Slowest test 1.4 s.
  - Before count: `element-theme.spec.ts` alone has 9 tests, all green (also seen on mutant m0 below).
- **Rust**, `slot --here --timeout 10m sh -c "SLOT_SHIM_OFF=1 cargo nextest run -p metaspec-layout -E 'test(/palette/)'"`: `6 tests run: 6 passed, 209 skipped`, exit 0. Before: 5.

No test runs over 5 s.

**Mutants, run on copies:**

| Mutant | Where | Existing suite | My cases |
|---|---|---|---|
| m1 `:host([theme='dark']){color-scheme:dark}` changed to `:host([theme]){…}` | bundle copy | survives | killed by `adv:values` |
| m2 backdrop no longer painted on the mount box | bundle copy | killed by `theme:backdrop` | – |
| m3 dark selector matches without case (`[theme='dark' i]`) | bundle copy | survives (getter only checked) | killed by `adv:values` |
| m4 backdrop painted without `theme` | bundle copy | killed by `theme:backdrop` | – |
| r1 `LIGHT.live_ok` changed to `"#16a34g"` | palette.rs copy | survives all 5 palette tests | killed: `left: ["light live_ok #16a34g"]` |
| r2 `DARK.live_warn` changed to the light value `#d97706` | palette.rs copy | survives | survives |
| r3 `LIGHT.live_idle` changed to `#9ca3af` | palette.rs copy | killed (`light live idle on page: 2.54`) | – |
| r4 `DARK.live_bad` changed to `#7f1d1d` | palette.rs copy | killed (`dark live bad on page: 1.89`) | – |
| named, `oklch()` or system colour put in `styles.css` | styles.css copy | survives `theme:no-literal` | killed by `adv:no-colour-word` |
| hex fallback put back in `styles.css` | styles.css copy | killed by `theme:no-literal` | – |

Mutant m0 is the unmutated bundle; it ran 14 pass, 2 fail (my two red cases), so the scratch harness behaves like the tree. The scratch copies were restored after each mutant.

## 4. Findings

| # | file:line | verdict | origin | severity | what was measured | what reaches it |
|---|---|---|---|---|---|---|
| F1 | web/ui/README.md:69 (also design/metaspec.md:3823, D507; web/ui/src/styles.css:221) | NEEDS-CHANGE | introduced | warning | No `:host` rule declares `--sa-inactive-opacity`, so it is inherited. `adv:ancestor-opacity` reads 0.2 from `body`. | A host page that sets the variable site-wide on `:root` or `body`, which is the usual place. The docs site shares `styles.css`. |
| F2 | web/ui/src/element.tsx:81 (`THEME_HOST`) | CONFIRMED | introduced | warning | `theme="light"` sets no `color-scheme`. The host and frame inherit `light dark`, so they use dark scrollbars on the light backdrop. | metaspec's own static page sets `:root{color-scheme:light dark}` (crates/metaspec-layout/src/palette.rs:219). Any dark-mode page that embeds a light graph wider than its frame. |
| F3 | crates/metaspec-layout/tests/cases/palette.rs:76 | CONFIRMED | introduced | note | `assert_ne!(tones(&LIGHT), tones(&DARK))` passes when four of the five dark tones equal the light ones (mutant r2). Nothing holds the dark set that D503 names. | Only an edit to palette.rs that keeps 3:1. |
| F4 | web/ui/src/styles.css:302 | CONFIRMED | introduced | note | The base said "a theme sets `--sa-live-<tone>`, else these defaults hold". The fallbacks are gone, so a page using `GraphView` with a `palette.css` that has no live tones gets dots with no tone colour. | A `palette.css` from an older `metaspec docs build`, or a host's own palette, paired with this `styles.css`. The CHANGELOG does not say this. Not shown to happen. |

Fixes:
- **F1:** declare `--sa-inactive-opacity: 0.7` in the `:root` block of `styles.css` (it becomes `:host`). Or narrow the README and D507.
- **F2:** add `:host([theme]){color-scheme:light}` ahead of the dark rule.
- **F4:** add a CHANGELOG line saying `palette.css` must be regenerated with this `styles.css`.

## 5. Attacked and not broken

- Theme values `Dark`, `DARK`, empty, `auto` and padded: getter and paint agree on light.
- Property then attribute, attribute removed, `null` or `undefined` set: all correct.
- A theme switch after the first draw flips every painted colour and switching back restores it. The no-redraw test is already in theme.test.
- The system in dark with no page styles leaves the element light.
- A `data-theme` ancestor with the docs palette leaves the element light, every painted colour included.
- Partial overrides change only what they name.
- No colour literal, named or system colour, or colour function in `styles.css`, `HOST_RESET` or `THEME_HOST`.
- Shadow sheet order is right.
- `src/palette.css` hunks equal the fixture hunks, and the fixture values equal palette.rs.
- `palette::css()` of the static page is unchanged.
- The CHANGELOG figures 4.83:1 and 2.54:1 check out.
- Live tones against band and page are ≥ 3:1 by hand computation; light warn is the lowest at 3.05 on band.
- Inactive opacity is 0.7 in both themes, measured in `adv:ancestor-opacity` with no override.

## 6. Paths written outside the worktree

- `<scratch>/gtt/adv/`, all of it:
  - `mut-rs/`: a 13 MB source copy for the Rust mutants
  - `mut-site/`: the Playwright mutant harness, bundle copies `el/m0-4.js`, a `node_modules` symlink, `test-results/`
  - `nolit-mutant.mjs`, `mut-rs-run.sh`, and the `*.log` and `*summary.txt` files

Inside the worktree:
- The Rust mutant builds added path-hashed `metaspec-core` and `metaspec-layout` artifacts to `target/`.
- Playwright wrote to `target/site-ux/test-results/`.

## 7. Findings block

```findings
[
{"file":"web/ui/README.md","line":69,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"--sa-inactive-opacity is set on no :host rule, so an ancestor's value reaches the drawing although the README and D507 say no ancestor variable is read"},
{"file":"web/ui/src/element.tsx","line":81,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"theme=\"light\" sets no color-scheme and inherits a page's \"light dark\" or \"dark\", giving dark scrollbars on the light backdrop despite D501"},
{"file":"crates/metaspec-layout/tests/cases/palette.rs","line":76,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"a dark live tone set to its light value survives every test, since assert_ne on the whole tone array passes while any one tone differs"},
{"file":"web/ui/src/styles.css","line":302,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the live-tone fallbacks the base promised are removed, so a palette.css without --sa-live-* now leaves live dots without their tone colour, and the CHANGELOG does not say so"}
]
```
