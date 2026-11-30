---
format: aep.planning-md/3
id: story:graph-theme-tokens
kind: story
status: implemented
title: The host sets light or dark from the shared design tokens
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:graph-renderer-embed
- depends_on: story:graph-live-state
- depends_on: story:graph-select-out
- depends_on: story:graph-inactive-parts
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: crates/metaspec-docs/src/site.rs
- confidence: inferred
  path: crates/metaspec-layout/src/palette.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/palette.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/palette_adversary.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected/site/palette.css
- confidence: cited
  path: web/site/e2e/element-theme-adversary.spec.ts
- confidence: inferred
  path: web/site/e2e/element-theme.spec.ts
- confidence: inferred
  path: web/ui/README.md
- confidence: cited
  path: web/ui/src/element.tsx
- confidence: cited
  path: web/ui/src/palette.css
- confidence: cited
  path: web/ui/src/styles.css
- confidence: cited
  path: web/ui/test/theme-adversary.test.tsx
- confidence: inferred
  path: web/ui/test/theme.test.tsx
revision: 19
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:31:39Z", actor: "human:operator", revision: 15}
- {from: "proposed", to: "active", at: "2026-11-30T00:31:39Z", actor: "human:operator", revision: 16}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:41Z", actor: "human:operator", revision: 19, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The host sets light or dark from the shared design tokens

## Context

An operator console page outside metaspec shows a running system's architecture with live state through the embedded renderer of story:graph-renderer-embed (consumer gap list of 2026-11-30, ranked ahead of other feature work). Gap 9 of 10.

## Need

Light and dark come from the shared design tokens, settable by the host.

## Scope


Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui/src/styles.css` and `web/ui/src/element.tsx` (the shadow-root sheet) — cited
- **Files (colour source, one place):** `crates/metaspec-layout/src/palette.rs:129-162` (`Page`, `LIGHT`, `DARK`), `:35-127` (`COLOURS`) — cited. Gains the live tones as `Page` fields — inferred.
- **Files (the CSS the site and the element share):** `crates/metaspec-docs/src/site.rs:442-475` (`palette_css`), `:750` (where `palette.css` is written) — cited. Edited only if the live tones join the page variables — inferred.
- **Files (generated and committed):** `fixtures/expected/site/palette.css` (29 lines today) — cited. Regenerates only if `palette_css` changes. `web/ui/src/palette.css` is its byte copy (graph-renderer-embed tree; test `embed-assets.test.tsx:52-57`) — cited.
- **Files (the element):** `web/ui/src/element.tsx` (graph-renderer-embed tree, uncommitted) — cited: `shadowCss` swaps `:root` for `:host` only, so `html[data-theme='dark']` never reaches the shadow root. A `theme` attribute and property go here (`observedAttributes`, no re-render) — inferred.
- **Files (CSS):** `web/ui/src/styles.css:8-14` (derived tokens, font tokens), `:96` (`opacity: .42`), `:73` (`opacity: .12`) — cited. The unit-owned colour fallbacks sit at `:281-299` in graph-live-state and `:213-222` in graph-select-out — cited. The fallbacks move into the palette and the `:host([theme='dark'])` rule is added — inferred.
- **Files (tests, new):** `web/ui/test/theme.test.tsx` (vitest/jsdom) — inferred. `web/site/e2e/element-theme.spec.ts` (Playwright UX lane; a new file, not `element.spec.ts`, to avoid a collision) — inferred.
- **Files (tests, extended):** `crates/metaspec-layout/tests/cases/palette.rs:8-44` (contrast rules gain the live tones and `link` on every fill) — cited rules, inferred extension.
- **Documents:** `web/ui/README.md` (the token contract; graph-renderer-embed tree), `design/metaspec.md` (new "Decided" section; D472 says theming is this story), `CHANGELOG.md` — cited (D472), inferred (the entries)
- **Symbols:** `shadowCss`, `MetaspecGraph`, `palette_css`, `palette::LIGHT`, `palette::DARK`, `palette::contrast`, `--sa-bg`, `--sa-fg`, `--sa-muted`, `--sa-line`, `--sa-band`, `--sa-finding`, `--sa-finding-fg`, `--sa-link`, `--sa-fill`, `--sa-stroke`, `--sa-live-<tone>` (graph-live-state tree), `--sa-inactive-opacity` (named in the graph-inactive-parts story, P12) — cited
- **Not touched:** `web/ui/src/GraphView.tsx` and `GraphSwitch.tsx` (no colour literal in TS or SVG attributes: `rg` for hex, `rgb(`, `fill=`, `stroke=` and `style={` in `web/ui/src` finds nothing), `types.ts`, `crates/metaspec-layout` outside `palette.rs`, the scene schema, `crates/metaspec/src/page.rs:101` (the static page's own `palette::css()`) — cited
- **Confidence:** medium. The CSS, palette, element and tests are read in full and contrast is computed. The element, live-state and select-out files are uncommitted in parallel trees. The inactive-parts CSS is not written yet.
- **Would collide with:** any unit touching `web/ui/src/styles.css`, `web/ui/src/element.tsx`, `crates/metaspec-layout/src/palette.rs`, `fixtures/expected/site/palette.css`, `design/metaspec.md` or `CHANGELOG.md`. In flight today: graph-renderer-embed (`element.tsx`, `palette.css`, `design/metaspec.md`), graph-live-state (`styles.css:281-299`, `design/metaspec.md`), graph-select-out (`styles.css:213-222`), graph-inactive-parts (`styles.css`).
- **Safety fact:** tokens are colours and one opacity only. The layout is computed in Rust from the scene and the SVG carries `width`, `height` and `viewBox` from the scene (`GraphView.tsx:84-86`), so a colour change moves no box. Text widths come from `text.ts:1-5` (estimates in em), not from the font. Step 2 (file:line), unproven.

## Decisions

Accepted 2026-11-30 by the coordinator as the scoper proposed them (1 to 10, each default):
a `theme="light|dark"` attribute picks the set, the page and live variables set on the
element override it, and `palette.rs` stays the one source of colours. This story lands
after story:graph-live-state, story:graph-select-out and story:graph-inactive-parts.
Design decisions of this story are numbered D500 to D509.

1. **Contract form.** Default: the `theme` attribute, with the page and live variables as element-level overrides. Alternative: custom properties only.
2. **No `theme` attribute.** Default: light, which is today's drawing. The element does not read `prefers-color-scheme` or the page's `data-theme`. Alternative: follow the system scheme.
3. **Ancestor-set tokens.** Default: not read, documented and tested. Alternative: emit the light defaults as `var(--sa-bg, #fff)` fallbacks, a larger change.
4. **Live tones and dim opacity.** Default: they live in `palette.rs` (`Page` gains five live tones, with a dark set and a light idle of `--sa-line`'s value) so they are contrast-tested once. This regenerates the fixture and the copy together. Alternative: keep them in `styles.css` with hex literals and a TS contrast test.
5. **Dim opacity.** Default: 0.4 for both themes (inactive-parts P12). AA is not asserted for dimmed text, because WCAG exempts inactive components. Alternative: 0.5 (3:1) or 0.65 (4.5:1).
6. **Backdrop.** Default: `:host([theme]){background:var(--sa-bg)}`, so the contrast claim holds on any host page. Without `theme` nothing is painted. Alternative: never paint.
7. **Scrollbars.** Default: `:host([theme='dark']){color-scheme:dark}`.
8. **Sizes and fonts.** Default: no size tokens. The font family stays the existing `--b10x-font-*` hook, documented as "may overflow a box if wider".
9. **Order.** Default: add `depends_on` to graph-live-state, graph-select-out and graph-inactive-parts. This unit lists every class and tone, so it lands last. Otherwise it collides on `styles.css` and `design/metaspec.md`.
10. **JSON token file.** Default: no.


## Acceptance

- [ ] `theme:attr` — `theme="dark"` and `el.theme='dark'` are the same state. Unknown or missing means light. The property reflects the attribute.
- [ ] `theme:no-rerender` — the stub scene has a counting getter on `boxes`, which a render reads. After setting `theme` and then a variable on the element the count is unchanged. A MutationObserver on the shadow root sees no record. The `rect.sa-scene__body` node is the same object (an expando survives).
- [ ] `theme:shadow-css` — the shadow sheet has `:host([theme='dark'])` and `:host([theme='dark']) .sa-c-blue`. It has no `html[data-theme` and no `:root`.
- [ ] `theme:byte-equal` — `src/palette.css` equals `fixtures/expected/site/palette.css` byte for byte (the test at `embed-assets.test.tsx:52-57` stays green).
- [ ] `theme:contract-list` — the variables the README lists equal the `--sa-*` variables read by `styles.css` and set by `palette.css`, with none missing and none extra.
- [ ] `theme:no-literal` — `styles.css` has no hex, `rgb(` or `hsl(` outside the allowlisted fallback lines.
- [ ] `theme:palette-contrast` (`cargo` test in `palette.rs`) — every live dot tone against `background` is at least 3:1 in both themes. `link` and `finding` on every fill are at least 3:1 in both themes. The existing rules still pass.
- [ ] `theme:dark-colours` (Playwright) — with `theme="dark"`, `getComputedStyle` of the blue box body is fill `rgb(23, 37, 84)` and stroke `rgb(96, 165, 250)`. Light is `rgb(219, 234, 254)` and `rgb(29, 78, 216)`.
- [ ] `theme:no-layout-change` — the `getBoundingClientRect` of every `[data-id]` body rect, the svg `width` and `height`, and the host box width and height are equal (exact) in light, dark and with one page variable overridden. Light-to-dark and back restores the first values.
- [ ] `theme:override` — `metaspec-graph{--sa-bg:rgb(1, 2, 3)}` changes the resolved `--sa-bg` and the `--sa-card` derived from it, in both themes. This is the check that the override beats `:host`.
- [ ] `theme:ancestor-is-not-read` — `--sa-bg` set on `body` does not change the element's resolved value. This pins the documented limit.
- [ ] `theme:page-theme-ignored` — `html[data-theme='dark']` on the page, with the element on light, leaves the element light.
- [ ] `theme:live-selected-dimmed` — with a live status, a selected part, a finding and an inactive part present, each of those marks takes its colour from the set of the current theme (dark-set values under `theme="dark"`).
- [ ] `theme:axe` — axe with `wcag2aa` on a page with the element finds no `color-contrast` violation in light or dark, with a stub scene holding all four states.
- [ ] `theme:two-elements` — one `theme="dark"` and one `theme="light"` on one page keep their own colours.
- [ ] `check:web` and the Rust palette test pass inside the step budget. No test over 5 s.


## Decisions in delivery (2026-11-30)

- D508: the inactive opacity stays 0.7 (D540), not decision 5's 0.4.
- D504: the backdrop also paints the mount box; an inline host paints nothing.
- D555: `--sa-inactive-opacity` is declared on `:host`.
- D556: `:host([theme])` sets `color-scheme: light` before the dark rule.
- D557: each dark live tone differs from its light tone.
- D558: `palette.css` must be regenerated with this `styles.css`.
- The adversary's cases stay.
- gtt: the theme-adversary.test.tsx parser fix (lookbehind) applied by coordinator; web/ui 240/240.
