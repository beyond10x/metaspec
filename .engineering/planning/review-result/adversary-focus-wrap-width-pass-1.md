---
format: aep.planning-md/3
id: review-result:adversary-focus-wrap-width-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:focus-wrap-width
relations:
- reviews: story:focus-wrap-width
revision: 1
---
# aep:adversary, pass 1, story:focus-wrap-width


unit: story:focus-wrap-width, uncommitted tree at <worktree> (branch focus-wrap-width, base 33af574), with one adversary case added
verdict: NEEDS-CHANGE
cases: executed 756→757, red 1
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory, <scratch>/fw/adversary/ (part 6)
needs-coordinator: whether the consumer's 18 drawings over 1190 px have parts with 4 or more findings, or wide field lines. Nothing here measures that pack.

**1. Diff stat** (the tree also holds the implementor's uncommitted work; my only change is the +47 lines in `sides_adversary.rs`, a test file. I changed no implementation file.)
```
 crates/metaspec-layout/tests/cases/sides_adversary.rs | 117 +++++++++-   (implementor 70, mine 47)
 ... implementor's 13 other files unchanged by me ...
 14 files changed, 1007 insertions(+), 35 deletions(-)
```

**2. Case added**
`crates/metaspec-layout/tests/cases/sides_adversary.rs:234` `sides_adv_width_cut_card_keeps_its_finding_marks_on_it`. Part `b` has 5 findings (numbered 100 to 104), no callers and one callee.
- Without a bound, every mark of `b` lies on its card.
- With `wrap_width` 400, it asserts that no mark starts left of the card or left of x 0.

It is red now. Output of the case run alone:
```
FAIL [   0.057s] (1/1) metaspec-layout::main cases::sides_adversary::sides_adv_width_cut_card_keeps_its_finding_marks_on_it
thread '...' panicked at crates/metaspec-layout/tests/cases/sides_adversary.rs:266:9:
wrap_width 400: mark 103 starts -19.85 px from the card's left edge, at x -3.8499999999999996 in a drawing 0..398 px wide
exit 100
```

**3. Suite**, run after the case existed: `cargo nextest run --workspace --locked`
```
FAIL [   0.036s] (737/757) metaspec-layout::main cases::sides_adversary::sides_adv_width_cut_card_keeps_its_finding_marks_on_it
Summary [  21.340s] 757 tests run: 756 passed, 1 failed, 0 skipped
exit 100
```
The before count comes from a second run that excluded this one case: `-E 'not test(sides_adv_width_cut_card_keeps_its_finding_marks_on_it)'` gave 756 tests run, 756 passed, exit 0.

**4. Findings** (they cover the tree above)

| # | file:line | finding | verdict | origin | what reaches it |
|---|---|---|---|---|---|
| F1 | crates/metaspec-layout/src/sides.rs:642 | The floor is "the card without findings", and that card has no marks. A cut card can end up narrower than its own finding marks (D255: one mark per finding, placed from the top right corner). The marks then slide off the card: over the left edges' ends, or with no callers, out of the drawing (x < 0, clipped). Before this change the card was always as wide as its finding lines. Fix to name: the floor should also cover the marks' width. | NEEDS-CHANGE | introduced | Any pack with `focus.sides` and `wrap_width` on the first view that draws focus, where a part with 4 or more findings (numbers ≥ 10) is on a scene cut near the floor. With 5 or more such findings and no callers, marks leave the drawing. Not reached on cloudspec f0b606e at 750: the most findings on a card is 3, and every mark stays at least 184 px inside its card. Not measured on the consumer. |
| F2 | design/metaspec.md:2812 | D318 says the docs-site frame of a drawing is `.sa-map__frame` with 10 px padding on each side. That class belongs to the block layer map (`web/ui/src/LayerMap.tsx:32`). Scenes, focus pages included, are drawn in `GraphView` (`web/ui/src/GraphView.tsx:80`, `crates/metaspec/tests/focus/mod.rs:592`) inside `.sa-graph__frame`, which has no padding or border (`web/ui/src/styles.css:184`). Read as written, D318 implies 1190 still scrolls on the docs site. | NEEDS-CHANGE | introduced | Anyone choosing `wrap_width` for the docs site from this text. |
| F3 | scripts/acceptance.d/cloudspec-focus-width.sh:20 | The row excuses a scene when width − card + 112 (MIN_W) is over the bound. D323 excuses it against the card's width without findings, which is never below 112. So the row is stricter than D323: a correct render with a field line wider than 112 px goes red. It cannot hide a scene that could fit. | INFEASIBLE | introduced | No such scene in cloudspec f0b606e. The rows run on cloudspec only. |

**5. Attacked and could not break**
- **Byte stability without the key:** I rendered cloudspec f0b606e with `fw-scope/metaspec-base` and with this tree's build. 698 files each, 0 differ.
- **D318 on the static page:** headless chromium, 1400 px window, figure measured as visible width / scroll width. A 1190 px drawing gives 1198/1198 (no scroll); 1191 gives 1198/1199; 1198 gives 1198/1206, so the stated 8 px holds.
- **Properties:** a seeded probe of 400 random scenes (0–3 callers and callees, 0–3 findings, text with combining marks, CJK, emoji and `…`, random bounds) held every property tested:
  - line count, card height, scene height and hover text unchanged;
  - the card never goes below the floor;
  - the scene stays within the bound unless the card is at the floor;
  - a cut line is a prefix of the whole line plus `…`;
  - a bound the scene doesn't reach changes no byte.

  The probe was removed; a copy is in scratch.
- **Excuse rule hiding scenes:** cannot happen. The card is always at least 112 px, so "columns + 112 over the bound" means the scene can't fit at the floor either.
- **The `over` sum:** it matches the scene width exactly, and every term is a whole number, so rounding up adds no overshoot.
- **Warning:** cloudspec's first view that draws focus is `nested`, so the base code would warn twice on the `wide` copy; the row really does test D324. `ptr::eq` compares views from the same storage, so it holds.
- **Rows staying green when metaspec fails:** a failed render, a missing page or a failed `pack check` turns a row red; an empty render turns `fit-reach` red. The wants come from literals, from `packs/cloudspec.yaml`, or from the render without the key, which equals the base render.
- **Multibyte:** `fit` can split a combining sequence, as the existing 72-character `cut` already does. The CJK width estimate is also unchanged from before. The SVG width stays within the bound.

**6. Paths written outside the worktree**, all under <scratch>/fw/adversary/:
- scripts: `base-vs-new.sh`, `d318.sh`, `marks.sh`, `run-case.sh`, `suite.sh`
- logs: `build.log`, `case-marks.log`, `probe-props.log`, `render-base.log`, `render-new.log`, `suite-after.log`, `suite-before.log`
- renders and state: `out-base/`, `out-new/`, `state-base/`, `state-new/`
- page probes: `d318-1189.html`, `d318-1190.html`, `d318-1191.html`, `d318-1198.html`
- mark probes: `marks-narrow.txt`, `marks-plain.txt`
- probe copy: `sides_adversary.with-probe.rs`

The `cargo build` and nextest runs also wrote into the worktree's existing `target/`.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-layout/src/sides.rs","line":642,"category":"boundary","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the cut card's floor ignores its finding marks, so with 4 or more findings the marks slide left off the card and, without callers, out of the drawing"},
{"file":"design/metaspec.md","line":2812,"category":"contract-drift","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"D318 names .sa-map__frame (the layer map, 10 px padding) as the docs-site drawing frame, but scenes are drawn in .sa-graph__frame, which has no padding"},
{"file":"scripts/acceptance.d/cloudspec-focus-width.sh","line":20,"category":"judgement","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"the row's excuse uses MIN_W 112 instead of D323's card width without findings, so a correct render with a field line wider than 112 px would go red"}
]
```
