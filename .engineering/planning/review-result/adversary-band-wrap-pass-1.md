---
format: aep.planning-md/3
id: review-result:adversary-band-wrap-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:band-wrap
relations:
- reviews: story:band-wrap
revision: 1
---
# aep:adversary, pass 1, story:band-wrap

unit: story:band-wrap, commit 349394e (diff against 72be4d4), working tree <worktree>
verdict: CONFIRMED, 2 notes only; no defect found in how wrapped views are drawn
cases: executed 259→260 (before = the gate run after minus my one case; not a separate run), red 0 on the tree, 1 red against a mutated copy
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 2 paths (part 6); one of them overwrote a file that was already there
needs-coordinator: whether `gate.log` in the shared scratch directory was the implementor's log (I overwrote it)

1. `git --no-pager diff --stat` (plus one untracked file):
```
 crates/metaspec-layout/tests/cases/mod.rs | 1 +
 1 file changed, 1 insertion(+)
?? crates/metaspec-layout/tests/cases/wrap_adversary.rs
```
Both are test files. No implementation file was changed.

2. Case added: `crates/metaspec-layout/tests/cases/wrap_adversary.rs::wrap_adversary_zero_draws_as_no_wrap`
- What it checks: a `ViewSpec` built in Rust with `wrap: Some(0)` gives the same scene as `None`, with one band. The story claims this, and no existing case tests it.
- Green on the tree: `PASS [0.024s] cases::wrap_adversary::wrap_adversary_zero_draws_as_no_wrap`.
- Red against a copy of the code in scratch with the guard at `crates/metaspec-layout/src/rows.rs:236` removed (`view.wrap.filter(|&n| n > 0).unwrap_or(usize::MAX)` changed to `view.wrap.unwrap_or(usize::MAX)`). All 9 wrap cases of the change stayed green:
```
FAIL [0.021s] ( 8/10) metaspec-layout::main cases::wrap_adversary::wrap_adversary_zero_draws_as_no_wrap
thread 'cases::wrap_adversary::wrap_adversary_zero_draws_as_no_wrap' panicked at crates/metaspec-layout/src/rows.rs:241:31:
attempt to divide by zero
Summary [0.148s] 10 tests run: 9 passed, 1 failed, 49 skipped
```
- To reproduce on the tree: `cargo nextest run -p metaspec-layout -E 'test(/wrap_adversary_zero/)'`.

3. Suite run: `slot --here --timeout 30m task check`, exit 0. `Summary [6.038s] 260 tests run: 260 passed, 0 skipped`. The fmt, clippy, spec-conform (135/135), docs, web and vocabulary checks all passed. The slowest wrap test is 0.217 s.

4. Judgement findings (cover 349394e plus my test file):
- **`rows.rs:236`, mutant, note, CONFIRMED, introduced.** Nothing in the suite tests the `n > 0` guard. What reaches it: `ViewSpec::wrap` is a public field, and the schema minimum of 2 only applies to manifests. No caller in the repository builds `Some(0)`. The case above pins the guard.
- **`crates/metaspec-layout/tests/cases/wrap.rs:432-433`, judgement, note, CONFIRMED, introduced.** The doc comment says `wrap_view_without_wrap_keeps_its_bytes` holds the bytes "even when `METASPEC_BLESS=1` rewrites the files". That is not true:
  - It reads the same files that `scenes.rs::every_scene_follows_the_schema_and_equals_the_committed_scene` writes under BLESS (`common.rs:156-161`).
  - nextest runs the two in separate processes, so in a blessed run it fails or passes depending on which runs first.
  - In a normal run it repeats a subset of the golden test.
  - What actually shows unchanged bytes is the commit itself: no committed scene, page or site file of a view without `wrap` changed, apart from new `*.wrapped.json` files, view counts and nav entries.

5. Attacked and could not break:
- **Layout invariants, generated graphs:** a fixed-seed property probe over 300 graphs, with 3 layers, `per` hosts, ghosts, `wrap` from 2 to 4, run with and without `wrap`. Checked: each box in exactly one band, at most n boxes per band, no two boxes overlap, no two labels overlap, no label on a box or inside a band, everything inside width and height. Nothing new broke with `wrap`.
- **Same probe on views from `views_of`:** 200 seeds of `views_of` output with hubs (`in_degree`), collapsed regions and groups, so the `/edges`, `/<region>` and `/<group>` views are covered. Same invariants, and two layouts of each view are equal. Nothing broke.
- I removed both probes after they passed, because they took 4.8 s and 7.5 s.
- **Edges and rows:** edges between rows of one band, edges within one row, back edges, long edges across several cut rows, ports, and hub badges on boxes in cut rows all go through the existing routing unchanged (`rows.rs:270-350`, `:504-538`).
- **Inheritance and nesting:** `/edges`, `/<region>` and `/<group>` get `wrap` through `..spec.clone()`. The implicit view gets `None`. `nested::layout` never reads the view, so it ignores `wrap`.
- **Parser vs schema:** `parse` checks the schema before decoding (`manifest.rs:471`), so `wrap: 0` and `wrap: 1` are refused. `layout` is required, so `wrap` cannot appear without one; `rows` defaults to `layer`.
- **Band titles:** title collisions are reachable only through layer or family names containing `(x/y)`, and are display-only. The site's React key is `title-y` (`GraphView.tsx:85`), and the SVG uses the title only as text. Page ids come from view ids, not band titles.
- **Rendering:** the SVG `viewBox` and site heights come from the scene's width and height. The fixture page has one `band-title` per row. The scene schema did not change.
- **Bytes and tooling:** the real packs have no `wrap`, so they take the old code path. With `None`, `div_ceil(usize::MAX)` is 1 and does not overflow. The vocabulary check found no pack words.

6. Paths written outside the worktree:
- `<scratch>/band-wrap/mutant/`: a copy of the repository without `target`, `web` and `.git`, with `rows.rs` mutated.
- `<scratch>/band-wrap/gate.log`: I overwrote this. The directory already held the implementor's logs (`gate2.log` and others), so the earlier `gate.log` was probably theirs and its content is gone.

7.

```findings
[
{"file":"crates/metaspec-layout/src/rows.rs","line":236,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"dropping the guard filter(|&n| n > 0) leaves every wrap case green while wrap Some(0) then panics dividing by zero; wrap_adversary_zero_draws_as_no_wrap now pins the claimed no-wrap behaviour"},
{"file":"crates/metaspec-layout/tests/cases/wrap.rs","line":432,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"wrap_view_without_wrap_keeps_its_bytes claims to hold bytes under METASPEC_BLESS=1 but reads the files the scenes test rewrites in a parallel process, so it guards nothing deterministically and otherwise duplicates the golden test"}
]
```
