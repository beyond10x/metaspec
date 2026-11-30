---
format: aep.planning-md/3
id: story:graph-renderer-embed
kind: story
status: implemented
title: An outside page draws a metaspec architecture graph
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:graph-select-out
scope:
- confidence: cited
  path: .github/workflows/publish-ui.yml
- confidence: cited
  path: .github/workflows/release.yml
- confidence: cited
  path: AGENTS.md
- confidence: inferred
  path: CHANGELOG.md
- confidence: inferred
  path: README.md
- confidence: cited
  path: Taskfile.yml
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: scripts/check-ui-package.sh
- confidence: cited
  path: scripts/check-ui-package.test.sh
- confidence: cited
  path: scripts/publish-ui-adversary.test.sh
- confidence: cited
  path: scripts/publish-ui.test.sh
- confidence: cited
  path: scripts/ui-pack-files.mjs
- confidence: cited
  path: scripts/ui-version.sh
- confidence: cited
  path: scripts/ui-version.test.sh
- confidence: cited
  path: web/docusaurus/package.json
- confidence: cited
  path: web/package-lock.json
- confidence: cited
  path: web/site/e2e/element-adversary.spec.ts
- confidence: cited
  path: web/site/e2e/element.spec.ts
- confidence: cited
  path: web/site/package.json
- confidence: cited
  path: web/ui/LICENSE
- confidence: cited
  path: web/ui/README.md
- confidence: cited
  path: web/ui/esbuild.mjs
- confidence: cited
  path: web/ui/package.json
- confidence: cited
  path: web/ui/src/GraphSwitch.tsx
- confidence: cited
  path: web/ui/src/GraphView.tsx
- confidence: cited
  path: web/ui/src/MatrixTable.tsx
- confidence: cited
  path: web/ui/src/config.tsx
- confidence: inferred
  path: web/ui/src/element.tsx
- confidence: cited
  path: web/ui/src/icons.ts
- confidence: cited
  path: web/ui/src/index.ts
- confidence: cited
  path: web/ui/src/palette.css
- confidence: cited
  path: web/ui/src/raw.d.ts
- confidence: cited
  path: web/ui/src/styles.css
- confidence: inferred
  path: web/ui/test
- confidence: cited
  path: web/ui/vitest.config.ts
revision: 26
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:40:37Z", actor: "human:operator", revision: 22}
- {from: "proposed", to: "active", at: "2026-11-29T23:40:37Z", actor: "human:operator", revision: 23}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:38Z", actor: "human:operator", revision: 26, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# An outside page draws a metaspec architecture graph

## Context

The owner asked on 2026-11-30 for metaspec's generic architecture renderer to be usable on a page
outside metaspec's own docs site: an operations platform draws its control plane with it, and that
consumer is ranked ahead of other feature work. The design names the renderer as generic (the
layout and the SVG of the renderer and the React components move into metaspec and become generic
on the way in). Today the Rust layout turns `metaspec-graph/1` into `metaspec-scene/1`, and
`GraphView` in `web/ui` (`@beyond10x/metaspec-ui` 0.1.0, private, unpublished) draws a scene on the
docs site only.

## Consumer gap

Gap 1 of 10: the graph mounts in a plain HTML page and in a Vue 3 page from one build; the
same scene renders in all host pages with the same SVG. Form A (React only) cannot mount in a
plain HTML page, so the consumer's gap needs C (one web component) or B (C and a Vue wrapper).

## Open

- The component form: C, one framework-neutral web component `<metaspec-graph>`, mountable in Vue
  and React hosts (the owner's default, taken 2026-11-30 through the operator; reversible: another
  pick changes only this story's form).
- The package is published (npm), which is a publication and waits for the owner's word.

## Scope

Derived 2026-11-30 by `story-scoper`. Every line is **cited** (read from the story or the tree) or
**inferred** (a reading that could be wrong).

- **Primary surface:** `web/ui` (package, `GraphView` closure, CSS) — cited
- **Shared files, all three forms:**
  - `web/ui/package.json:2-4,18-25,29-30` — cited, private, version, files, build, peer
  - `web/ui/src/config.tsx:334-350` — cited, module-level link and base state that `GraphView` reads through `route`
  - `web/ui/src/GraphView.tsx:80,160,165,217` — cited, page anchors, focus route, duplicate view id
  - `web/ui/src/GraphSwitch.tsx:260` and `web/ui/src/MatrixTable.tsx:23,39` — cited, same anchors
  - `web/ui/src/styles.css:8-14` — cited, `:root` variables, global `.sa-*` rules
  - `web/ui/src/index.ts` — cited, the one export list; an embed entry or subpath would sit beside it
  - `AGENTS.md:91-92` — cited, "private and never published" must change
  - `web/docusaurus/package.json:24`, `web/site/package.json:12-13`, `web/package-lock.json` — cited, exact pin of ui 0.1.0, changes only if the version moves
  - `.github/workflows/release.yml:33-50` — cited, the version rule to extend; a separate publish workflow is added beside it
  - `Taskfile.yml:121-133` — cited, `web:build` and `check:web`, where an embed check hooks in
- **New, shared:** a publish workflow under `.github/workflows/` — inferred
- **New, shared:** a script and `.test.sh` that tie the ui version to `Cargo.toml:6` and run `npm pack --dry-run` — inferred
- **New, shared:** `web/ui/test/embed*.test.tsx` and a scratch-consumer bundle check — inferred
- **New, shared:** a generated `palette.css` copied from `fixtures/expected/site/palette.css` (committed, byte-checked by `check:docs`) — inferred
- **New, shared:** a generated icon table from `crates/metaspec-layout/src/icons.rs:5`, with a digest check — inferred
- **Form A (React):** the shared files only. A subpath export such as `./graph`, per-instance navigation props that replace the `configure` singleton for embeds, and a CSS import contract — inferred
- **Form C (custom element), additional:** `web/ui/src/element.tsx` (shadow root, `:host` CSS, `metaspec-select`), a bundler config and `devDependency`, an `./element` export, and a `web/ui/test/element*.test.tsx` — inferred
- **Form B (React and Vue), additional:** everything of C, plus a new workspace member `web/vue` and an edit of `web/package.json:5-9` — inferred; the member's name and whether it wraps C or is a port are open
- **Symbols:** `GraphView`, `GraphSwitch`, `configure`, `route`, `Scene`, `GraphSwitchData`, `Presentation`, `viewKey` — cited (`web/ui/src/index.ts`)
- **Documents:** `README.md` (consumer section), `CHANGELOG.md` (Unreleased), `AGENTS.md` — inferred
- **Rust crates:** none unless the owner picks graph input; `GraphView` takes a scene (`web/ui/src/types.ts:283`) — cited
- **Confidence:** medium — the package, closure and workflow are read; the form is open, the consumer's first gap is unread, and nothing was built
- **Would collide with:** any unit touching `web/ui/src/GraphView.tsx`, `web/ui/src/styles.css`, `web/ui/src/index.ts` or `web/ui/package.json` (zoom or pan, theme tokens, selection events, live state, nested expand, deterministic output); anything bumping the workspace version or editing `release.yml`; anything editing the web rule in `AGENTS.md`; `web/package-lock.json`
- **Safety fact:** the `GraphView` closure uses no `window`, `document`, `location` or router (git grep of `web/ui/src`, hits only in `KpiCatalogue.tsx` and `ResultSections.tsx`), so mounting in another page needs no shim; the docs site is unchanged only if `pages.test.tsx` and `check:docs` stay green, unproven

## Decisions

Proposed by the scoper; accepted 2026-11-30 by the coordinator except P1 (the form, the
owner's) and P9 (the first real publish, the owner's word). P1 default here is C, not A, for
the consumer's gap 1. This story is built after story:graph-select-out, which owns the click
and anchor changes in GraphView; the element's `metaspec-select` event is this story's.


- **P1, form.** Default A, built with a seam that C wraps (per-instance navigation, self-contained CSS, palette and icons shipped). Choose C if the consumer's page is not React; the story says its first gap is unread. B is C plus the Vue wrapper, so B costs at least C.
- **P2, package.** Keep `@beyond10x/metaspec-ui` and add a `./graph` subpath that exports only the graph pieces and types. Whether the npm scope `@beyond10x` is owned on the registry is not established.
- **P3, input.** Scene only, produced at build time. WASM layout is a separate later story.
- **P4, scene production.** Document `docs build` as the consumer's build step. No new verb in this story. Revisit after the consumer's gap is read; a verb that writes bare scenes is the alternative.
- **P5, CSS.** Ship `styles.css` and `palette.css`, with the dark selector as it is. Theming is `graph-theme-tokens`. Ship the full icon table as a named export.
- **P6, links.** Per-instance `hrefFor` and `onNavigate` props replace the `configure` singleton. With neither, boxes and marks are not links, so there are no dangling `#finding-N` anchors. Docs-site behaviour stays as it is.
- **P7, React peer.** Keep `^19` until the consumer's React is known. Widening later is reversible.
- **P8, version.** Tie the ui version to the workspace version. The `version` job and a script check it, and the same script rewrites the two exact pins.
- **P9, publish.** Commit the workflow with the publish job behind a protected environment and a tag. A pull request runs `npm publish --dry-run` only. The first real publish waits for the owner's word, as the story says.
- **P10, bundler for C.** esbuild. Inferred.
- **P11, element contract.** Tag `metaspec-graph`, properties `scene` and `presentation`, event `metaspec-select`. The selection event is also the subject of the sibling story `graph-select-out`, so keep this story to the minimum and coordinate.
- **P12, B packaging.** `web/vue` as a thin wrapper over C.

## Acceptance


Every row uses a hand-written scene in invented `zz_` words. No consumer data is needed. Each new test takes under 5 s, or is named with its time. The test step stays within the 60 s per test and 120 s per step budget.

Shared:
1. `npm pack --dry-run` in `web/ui` lists only `dist/**`, `LICENSE` and `README.md`. The manifest has no `private`, has `publishConfig.access: public` and has `repository.directory`.
2. The ui version equals the `Cargo.toml` workspace version. The `version` job fails when they differ, and a script test covers both sides.
3. A scratch consumer holds only the unpacked tarball and React. It bundles an entry that imports the package name with its own esbuild config, no Docusaurus and no alias. The bundle contains no `@docusaurus`, `docs-system` or repository path.
4. The stub scene (3 boxes, 2 edges, 1 mark, 1 legend entry) renders one `g.sa-scene__box` per box and one `g.sa-scene__edge` per edge. `svg.sa-scene` has the scene's width and height, and the `<title>` texts match.
5. A stub matrix scene renders one `th[scope=col]` per target and one `th[scope=row]` per caller.
6. A stub `GraphSwitchData` renders the switch, and pressing the second choice shows the `/edges` view.
7. Two embeds on one page have unique element ids with `aria-labelledby` resolving, and different `hrefFor` values give different hrefs. No `configure` call is needed.
8. With no `hrefFor`, no `a[href^="#finding-"]` or `a[href^="#view-"]` is drawn.
9. `dist/palette.css` equals `fixtures/expected/site/palette.css` byte for byte, and the test fails when it is stale. It defines `.sa-c-<name>` for every name in `palette::COLOURS`.
10. The icon table equals `icons.rs` (digest check). A box with `icon: 'gate'` draws a `<path>`, not a letter.
11. `task check:web`, `task check:docs` and the existing `pages.test.tsx` pass with `fixtures/expected/site` unchanged.
12. `AGENTS.md` no longer says every web package is private, and names which one is published.
13. A pull request runs `npm publish --dry-run` with no token. The publish job needs a protected environment and a tag.
14. The README shows the build-time command `metaspec docs build --manifest <file> --pack <dir> --out <dir>` and the read path `pages/<id>.json`, `data["scene-N"]`.

Form A only:
- A consumer stub file importing `GraphView`, `GraphSwitch`, `Scene` and `Presentation` from the package passes `tsc --noEmit`.
- The peer range is declared, and the consumer bundle contains one React.

Form C only (also required for B):
- After `import '@beyond10x/metaspec-ui/element'`, `customElements.get('metaspec-graph')` is defined. An instance with `.scene = stub` has `svg.sa-scene` in its `shadowRoot` and none in its light DOM.
- The shadow root's `<style>` has `:host` and `.sa-c-` rules and no `:root` selector.
- Clicking a part box dispatches a composed, bubbling `metaspec-select` with `{kind: 'part', id}` and leaves `location.hash` unchanged.
- Removing the element unmounts the React root and re-attaching renders again. Setting `.scene` twice re-renders without a second root.
- One real-browser check, in the UX lane rather than the test step, shows a box's computed `fill` equals the palette colour while the host page holds a hostile global `svg` rule.

Form B only:
- With the default wrapper, a Vue component mounted by `@vue/test-utils` renders the stub scene's `svg.sa-scene`, passes `scene` and `presentation`, and emits `select`. `vue` is a peer and `npm pack` lists `dist` only.
- If the owner picks a native Vue port instead, add a row that the Vue and React outputs match as normalized HTML for every scene in `fixtures/expected/site`.


## Decisions in delivery (2026-11-30)

- Form C, one `<metaspec-graph>` web component, taken on its default; the publish waits for the
  owner's word.
- The unit is built on story:graph-select-out: the element mounts the graph in select mode, so it
  draws no link and a click sends `metaspec-select`.
- D477: the element resets inherited text properties on `:host`, so a right-to-left or styled host
  page does not reach the drawing.
- D478: `scene` takes an object or its JSON text, as a property or an attribute; anything else
  draws nothing and sends `metaspec-error`.
- D479: the publish job runs only when the repository variable `METASPEC_UI_PUBLISH` is `yes`,
  which the owner sets together with the protected `npm` environment and its token.
- The adversary's cases stay: they catch four mutants and a widened publish trigger.
