---
format: aep.planning-md/3
id: review-result:adversary-scene-nested-interactive-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:scene-nested-interactive
relations:
- reviews: story:scene-nested-interactive
revision: 1
---
# aep:adversary, pass 1, story:scene-nested-interactive


adversary scene-nested-interactive pass 1
unit: story:scene-nested-interactive, uncommitted working tree of <worktree> on base 52d135a
verdict: nothing found
cases: executed 358→362 vitest, 241→242 nextest (metaspec-layout), 112→114 UX lane; red 0
origin: introduced 0 / pre-existing 0 / undecided 0
wrote-outside-worktree: 8 paths (part 6)
needs-coordinator: none

**1. Diff stat (only the paths I touched; everything else in the tree is the unit's)**
```
 crates/metaspec-layout/tests/cases/mod.rs | 2 ++   (the unit's "+mod svg_role;" and my "+mod svg_role_adversary;")
?? crates/metaspec-layout/tests/cases/svg_role_adversary.rs
?? web/ui/test/scene-role-adversary.test.tsx
?? web/site/e2e/static-pages-adversary.spec.ts
```
All of them are test paths. No implementation file was changed, and no file was changed in place.

**2. Cases added**
- `web/ui/test/scene-role-adversary.test.tsx`, 4 cases, green now:
  - **All combinations:** 256 combinations of focus, collapsed, nested, mark, badge, direct pill, select and live, each drawn collapsed and then expanded two levels deep. No `a[href]`, `[tabindex]`, `[role=button]` or `button` has an ancestor with `role=img`. When one is present the role is `group`. Outside select mode with none present the role is `img`. Both `aria-labelledby` ids resolve to the `<title>` and `<desc>`.
  - **Re-render:** one `GraphView` re-rendered through plain, focus, collapsed, mark, nested and select. No stale role is left behind.
  - **GraphSwitch:** a plain hubs view and an edges view with links give `img`, then `group`, then `img` as the switch moves.
  - **`<metaspec-graph>`:** the scene was replaced five times. The first run was red, and the error was in my case, not in the code: `expected 'group' to be 'img'` at `scene-role-adversary.test.tsx:130`. The element always draws in select mode (`selectProps`, `element.tsx:456`), so its parts are buttons and `group` is correct. I fixed the expectation in my own case to expect `group` throughout.
- `crates/metaspec-layout/tests/cases/svg_role_adversary.rs`, green. Five views link only through a collapsed box, and each gives `group` in the static svg. With every link removed, every view draws no `<a>` and gives `img`. The packs have no view with a nested part.
- `web/site/e2e/static-pages-adversary.spec.ts`, green. Axe ran on every committed static page of harbor and orchard over `file://`, with only `svg.scene` included and the lane's tags. No serious or critical violation turned up. This covers acceptance 5 for the 48 regenerated pages, which the UX lane never loads. The harbor test takes **13.2 s**.

**3. Suite runs, after the cases existed**
- `slot sh -c 'task web:install && cd web/ui && npx vitest run --maxWorkers=4'`: 39 files, 362 passed, 20.6 s, exit 0.
- `cargo nextest run -p metaspec-layout`: 242 passed, 6.0 s, exit 0.
- `cargo nextest run -p metaspec -E 'test(/focus::/)'`: 7 passed, exit 0.
- `slot --timeout 20m sh -c 'task web:install && task ux'`:
  - Without my e2e spec: Playwright reported `112 passed (1.7m)`, gates passed in 103 s, exit 0.
  - With it: `114 passed (1.5m)`, gates passed in 92 s, exit 0.
  - Neither run had a `nested-interactive` failure, and `ux:axe` and `ux:keys-focus` passed.
- My first lane and vitest jobs ran `npm ci` at the same time and both failed (ENOTEMPTY/ENOENT). That was my error. I re-ran them one after the other.

**4. Judgement findings**
None.

**5. Attacked and not broken**
- Focus and collapsed boxes, marks, select mode, nested expand buttons (two levels), live strips, direct-edge pills and hub badges, in every combination: the role is correct.
- A stale role after a re-render: none.
- The GraphSwitch edges view and the `<metaspec-graph>` element: correct.
- Accessible names: `aria-labelledby` resolves after the role change.
- Static and live drawings of the same scene: they differ only for a nested part. That matches D594, because the static svg draws no nested part and so no button.
- Goldens: only the role changed (77 `img`→`group` across 48 files, no other byte). No committed `role="img"` svg holds an `<a>` or a `tabindex`, and no static `group` lacks an `<a>`.
- Mutants of `svg.rs` that drop the collapsed or mark condition are caught by `svg_role` (5 views link only through collapsed boxes).
- No `nested-interactive` filter is left in `web/site` or `scripts`.

**6. Paths written outside the worktree**
In <scratch>/sni/adv/: `vitest-adv.log`, `rust-adv.log`, `vitest-suite.log`, `rust-layout.log`, `rust-focus.log`, `ux.log`, `ux2.log`, `static-adv.log`.

**7. Findings**

```findings
[]
```
