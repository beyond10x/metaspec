# Changelog

## Unreleased

- The metadata acceptance reads inherited KPI catalogues and blocks (`story:metadata-kpis-root`,
  D625 to D632). `scripts/acceptance.d/spec-quality-metadata.sh` reads `blocks` and `kpis` from
  the base manifest and directory when a manifest that `extends` leaves them out, as
  `metaspec quality spec` does through `kpis_root` and `blocks_root`, and runs its rows on the
  extending pack of `fixtures/extends` (its own `pack check --json` with `--extends` and
  `--base-pack`). A new case in `crates/metaspec-core/tests/cases/quality/metadata.rs` pins
  `metadata.kpis` of that pair to the base catalogue's rows. The script reads every list of
  paths one per line, so a path with a space stays one path (D630), reads each catalogue once by
  the file it resolves to and lists each document once under the name metaspec shows (D631). The
  script test `scripts/spec-quality-metadata-extends.adversary.test.sh` runs in
  `task check:scripts` (D632). The rows of the five current packs do not change.

- The four tunability measures leave out the documents of a class of broken examples
  (`expect: invalid`), as the metadata measures do (`story:tunability-broken-examples`, D620 to
  D624, D633 to D636). `tunability.documents` reads 1/6 on harbor again (was 1/7) and 3/8 on
  orgspec (was 3/38); the other three keep their values. A manifest whose `parts-links/1` classes
  are all broken examples gives the L2 gap, whose text now says "apart from classes of broken
  examples". A search still takes such a document; P1 of the design says so. The acceptance
  (`scripts/acceptance.d/spec-quality-tunability.sh`) counts with the same filter and wants the
  gap for all four measures when no `parts-links/1` class is left. The catalogue rows say so, the
  harbor golden `fixtures/expected/harbor/quality/tunability.documents.json` was blessed, the
  recorded report `fixtures/quality-reports/harbor/spec.json` was written again and the golden
  page `fixtures/expected/harbor/pages/quality.html` blessed from it, and the ratchet took the two
  better baselines. New cases in `crates/metaspec-core/tests/cases/quality/tunability.rs` and
  `tunability_broken_adversary.rs`.

- Inactive dimming reaches nested drawings and the embedded graph (`story:inactive-nested`, D600 to
  D609). The one list `inactive` names parts at any depth: an expanded nested drawing dims its own
  boxes, edges and badges by it, and a dimmed part does not dim its open drawing. The expand button
  of a dimmed part takes `sa-scene__expand--inactive`, `data-inactive` and the title line
  `inactive`, and still opens and closes its drawing. `<metaspec-graph>` takes `inactive` as a
  property (a list of part ids) and an attribute (its JSON text); a malformed value is
  `metaspec-error` and dims nothing, and `observedAttributes` now includes `inactive`. With
  `inactive` absent or empty every drawing is byte for byte as before. `inactiveParts` takes any
  `{boxes, edges, badges}`, so a `SceneNested` too. New rows `inactive:nested-*` and
  `inactive:element*`, and row 15 of `determinism.test.tsx`. The element reads an attribute only
  when its text changes, for every input (D607). An input set before the upgrade both as a property
  and as an attribute in the markup is now taken from the property, for every input; before, the
  markup's attribute won (D608).

- A drawing that holds a link is `role="group"`, not `role="img"`, so assistive technology reaches
  its links and axe's `nested-interactive` no longer fails it (`story:scene-nested-interactive`,
  D593 to D599). `GraphView` takes `group` when a box has a `focus` page or is `collapsed`, besides
  select mode, marks and nested parts; the static svg of `metaspec render` and the HTML pages takes
  `group` when it draws an `<a>`. A drawing with no link stays `img`. The committed pages are
  regenerated (48 files, 77 drawings, the role only). The `ux:axe` test checks the whole page with
  no rule filtered out.

- A finding carries an outcome beyond pass and fail (`story:finding-outcome`, D610 to D619,
  D637 to D641). A finding of `metaspec-findings/1` takes `outcome`, optional, `unknown` (the
  tool could not decide the rule) or `excepted` (the tool accepts the break); the schema refuses
  it with `gate: true`. The check adapter of `metaspec-pack/1` reads it with `outcome` on a
  finding list (the outcome itself, or `{ at, map }` with `at` in the entry) and on `not_run`
  (the same, `at` in the result, whose member then counts as read). An entry mapped to an
  outcome that its gate gates fails the check, and the pack schema refuses a finding list with
  `gate: true` and an outcome written as itself. A row of `metaspec-document/1` carries it;
  the rendered page's gate cell and the docs site's findings list read `unknown` or `excepted`;
  the mark of such a finding on a graph or a matrix carries it (`metaspec-scene/1`, optional)
  and its title reads "(unknown)" or "(excepted)" in place of "(not gated)", in the SVG and in
  `GraphView` and `MatrixTable` alike; the rules page counts such a finding in "not run on"
  with the outcome after the count ("1 document (unknown)"), never among the documents that
  break the rule, names a rule of the list below the table with its outcome ("TS017 (unknown
  on 1 document)") and says "or answered unknown or excepted" only when that list holds one;
  the pack page's count of rules broken leaves it out. `valid`, the check sentence and the
  score do not change. **The formats keep their versions; a metaspec built before this change
  refuses a findings answer, a document page's data, a manifest or a `metaspec-result/1` (read
  by `docs build --result`, whose scores' findings it checks against `metaspec-findings/1`)
  that carries `outcome`.** Without it nothing is written, so every committed page, scene,
  report and recorded answer is as before. `scripts/acceptance.d/dropped-keys-findings.sh`
  counts `not_run.outcome.at` as read. `packs/topospec.yaml` reads topospec's verdict UNKNOWN
  as `outcome: unknown` on the rules not run and on each warning of incomplete evidence, and
  no longer ignores `verdict`; its `not_run.message` is gone. The ESS specification models
  `not_run` and `outcome` on `checks.Finding` and `outcome` on `packs.FindingList` and
  `packs.NotRun`. New tests `crates/metaspec-core/tests/cases/finding_outcome.rs`,
  `crates/metaspec/tests/finding_outcome/mod.rs`,
  `crates/metaspec-layout/tests/cases/finding_outcome.rs`, `web/ui/test/finding-outcome.test.tsx`
  and a case in `web/ui/test/pages.test.tsx`.

- Three fixes of the embedded graph, across the stories of this batch. The live strips (D445) keep
  clear of the curves of a `route: direct` drawing too: an arc through its `bend` and a line as wide
  as its weight draws it, and the arrowhead of a direct scene at its size in px
  (`web/ui/src/live.ts`). An expanded nested drawing of a direct view draws its edges as the
  top-level drawing does (`story:rows-route-direct`, D363 to D367): one curve per edge, an arc
  through its `bend`, the line by its weight, no pill, the edges behind the boxes and the arrowhead
  in px. The focus ring of the expand button (`sa-scene__expand`) keeps its own colour in navigate
  and select mode; the drawing's rule for its buttons, `--sa-link`, no longer outranks it. The
  stroke rule of a direct edge moved to `web/ui/src/direct.ts`, shared by the three. New cases in
  `web/ui/test/live-state-adversary.test.tsx` and `web/ui/test/nested-expand-adversary.test.tsx`,
  on stub scenes; the line and arrowhead model of `live:covers-nothing` follows a direct arc as
  drawn.

- The host sets light or dark on the embedded graph (`story:graph-theme-tokens`, D500 to D509,
  D555 to D558). `<metaspec-graph>` takes `theme` (`light`, the default, or `dark`) as an attribute
  and a property; the page and live variables set on the element override the theme's set, and a
  change redraws nothing. With `theme` set the element paints a backdrop of `--sa-bg` and sets
  `color-scheme` to the theme, so its scrollbars follow the theme and not the page. The page's
  `data-theme`, its `prefers-color-scheme` and variables of an ancestor are not read, but the two
  font variables; `--sa-inactive-opacity: 0.7` is now declared in `styles.css`, so an ancestor's
  value no longer reaches the element. The five live tones moved into metaspec's palette:
  `palette.css` now sets `--sa-live-<tone>` per theme (the light idle tone is the line colour,
  `#6b7280`, at 4.83:1; each dark tone differs from its light one), and `styles.css` holds no
  colour literal but its three derived tokens. **A site regenerates its `palette.css` with this
  `styles.css`**: the fallbacks of the live tones are gone from `styles.css`, so with an older
  `palette.css` the live dots and pill borders lose their tones. `web/ui/README.md` lists the
  variables. New vitest `web/ui/test/theme.test.tsx` and `web/ui/test/theme-adversary.test.tsx`,
  new UX specs `web/site/e2e/element-theme.spec.ts` and
  `web/site/e2e/element-theme-adversary.spec.ts`; the palette test holds the live tones and the
  link and finding colours on every fill, and `palette_adversary.rs` the form of every colour. The
  inactive opacity stays 0.7 (D540).

- A pure crate of graph predicates over `metaspec-graph/1` (`story:graph-predicates`, D580 to
  D592), for an adopter that keeps such checks of its own. New crate `crates/metaspec-graph`,
  its one dependency `serde`; it reads no file, no clock and no random source, and is not
  published: an adopter depends on it by the git tag of this release, 0.3.0 (`tag = "0.3.0"`,
  `crates/metaspec-graph/README.md`). A `Graph` of parts and links reads a whole
  `metaspec-graph/1` document; a node is a distinct part id, an edge the triple (from, to,
  carries), parallel links one edge, a link with a missing field or an end that names no part
  none. `Graph`, `Part` and `Link` are `#[non_exhaustive]` (D592): public fields to read,
  values built by `Graph::new`, `Part::new`, `Link::new` and `Link::partial`, so a field added
  after 0.3.0 breaks no adopter. `EdgeTypes` (`All` or `Only` a set) chooses the types each
  predicate follows: `cycles` (strongly connected components by an iterative Tarjan, a self-loop a cycle of one),
  `reachable`, `reaching` and `path` (the shortest path least by node ids, then by types),
  `project`, `layers` (the edges whose layer pair is not listed, and the ends without a layer),
  `tree` (cycles, nodes with more than one parent and roots of a containment type, either end
  the parent) and `diff` (added and removed nodes and edge triples, never by link id). Ids sort
  by bytes, edges by (from, to, carries), paths in path order; the crate's `clippy.toml`
  disallows `HashMap` and `HashSet`. New tests `crates/metaspec-graph/tests/` (one binary):
  each predicate against a naive oracle on graphs of an inlined seeded generator and on every
  committed `fixtures/expected/<pack>/graphs/*.json`, two runs and a shuffled copy equal, and
  each predicate on 1,000 nodes and 20,000 edges under 5 s. The workspace version stays 0.2.0
  until the release step.

- `wrap_width` counts the rows of labels and the gaps of a layered `rows` view
  (`story:rows-wrap-width-labels`, D560 to D569). A row of labels still past the bound after the
  pull-in stacks its pills on lines, each on the first line where it fits, 10 px clear of every
  gap that crosses the row; the row grows by 22 px per line after the first. A row of two boxes or
  more still past the bound with its gaps has its band cut once more on a second pass, the gaps
  counted at the most room each can take, and keeps that cut only when its widest row so counted
  is narrower than the band was on the first pass; at most two passes, the same scene for the
  same input. A row of labels holding the gaps of links from bands above and below it may still
  pass the bound; no cut narrows it. cloudspec `groups.yaml`: collapsed at 400 px, 487 to 400;
  plain rows at 600 px, 700 to 600; the same boxes as without the key. Views without
  `wrap_width`, scenes within the bound and direct views are byte for byte as before; the
  committed fixture scenes, pages and site do not change.
  D290's sentence on the uncounted labels and gaps is replaced. New row `width:labels` of
  `scripts/acceptance.d/cloudspec-width.sh` and tests
  `crates/metaspec-layout/tests/cases/wrap_width_labels.rs` and
  `crates/metaspec-layout/tests/cases/wrap_width_labels_adversary.rs`.

- `metaspec quality spec` reports whether a pack carries meaningful metadata
  (`story:spec-quality-metadata`, D570 to D578): seven shares, status `measured`,
  `metadata.blocks`, `metadata.declarations` (entities, commands, events and authored types) and
  `metadata.fields` (entity fields) by `naming.summary` of the compiled model pack loading holds,
  `metadata.documents` by a document's top-level `summary`, `metadata.parts` and
  `metadata.links` by the first field of the class's new `describe` a part or link holds as a
  text (without it `summary`, then `description`), and `metadata.kpis` by `summary` and `how`.
  A text that is blank or repeats the item's own name describes nothing; a name without an ASCII
  letter or digit matches no text. A KPI's id is read as the graph reads a name (a number as its
  text), and a mapping of `value` and `vary` that is no marker is no text. Behind each share,
  every item without a description. Classes of `expect: invalid` take no part. Without `kpis`,
  `metadata.kpis` is a gap that needs L1; without a document class the three document rows are
  gaps that need L2. `metaspec-pack/1` takes the optional `describe: [<field>, ...]` on a document
  class (`packs/orgspec.yaml` names `describe: [purpose]`); `metaspec-quality/1` takes
  `declaration`, `field`, `part` and `link` as kinds of `behind`. New acceptance rows
  `quality:metadata.*` (`scripts/acceptance.d/spec-quality-metadata.sh`).

- The embedded graph dims inactive parts with their links (`story:graph-inactive-parts`, D530 to
  D542). `GraphView` and `GraphSwitch` of `web/ui` take `inactive`, a list of part ids (new type
  `InactiveProps`; new function `inactiveParts`). A named part's boxes, a group box whose parts are
  all named, and each edge and hub badge at such a box get `sa-scene__box--inactive`,
  `sa-scene__edge--inactive` or `sa-scene__badge--inactive`, `data-inactive="true"` and a last
  title line `inactive`, drawn at `opacity: var(--sa-inactive-opacity, 0.7)`, a default at which
  text keeps 4.5:1 and the selected stroke 3:1 in both themes; focused, a dimmed group is drawn at
  full strength. The pill of a marked direct edge, drawn over the boxes, is dimmed with its edge.
  Nothing moves; ghosts, unknown ids and the links a rolled-up edge stands for are ignored; live
  marks and finding marks stay at full strength; a dimmed part stays selectable; a matrix ignores
  it. Without `inactive` every page draws as before, byte for byte. New vitest
  `web/ui/test/inactive.test.tsx`.

- The embedded graph draws the same bytes for the same input (`story:graph-deterministic-embed`,
  D510 to D519). A drawing's ids come from its view id, `v-` and the view's key with `/` as `.`,
  as on the static page, in place of React's `useId`; `<metaspec-graph>` drops its per-element
  `identifierPrefix` and instance counter, so two elements of one scene, a second page load, a
  removal and re-add, a move, a switch there and back, a selection in another order and an
  element made before the first mount all give the same `svg.sa-scene` bytes, and two embeds
  carry the same ids, each in its own shadow root. A nested drawing's marker is
  `<prefix>-n0arrow` (was `<prefix>-n0-arrow`), so no two views' ids meet. New: the element's
  `updateComplete`, a promise that settles once what was set is drawn, the frame's scroll region
  included (`useScrollRegion` measures in a layout effect). New: an optional `idPrefix` of
  `GraphView` and `GraphSwitch`, for a page that draws one view twice; without it the ids are the
  view's. The docs site's React markup changes in its ids only; the committed site is unchanged.
  New tests `web/ui/test/determinism.test.tsx`, `web/ui/test/determinism-adversary.test.tsx` and
  `web/site/e2e/determinism.spec.ts`; `norm()` is gone from `web/ui/test/select-out.test.tsx`
  and `web/ui/test/inactive.test.tsx`.

- Two variants of a document, only what differs marked (`story:graph-variant-diff`, D490 to D499,
  D543 to D547). New verb `metaspec diff [NAME | --manifest FILE] --pack DIR BASE OTHER [--out FILE]`: both
  documents are checked by the pack's tool and laid out as `metaspec render` lays them out, and the
  verb writes `metaspec-diff/1` (new schema `schema/metaspec-diff-1.schema.json`): both documents
  and digests, a summary, the changes (`kind`, `path`, `change`, `fields`) and the scenes of both
  with what differs marked. A part that nests a document is compared by the graphs of the two
  documents: the inner part is `changed`, the nesting parts above it `inside`; equal inner graphs
  are no change, and an unknown digest, a closing chain and the depth cap compare the digest's
  text; only the field the class's `nests.field` names is left out as the nesting field. Repeats
  of one link text (`#<n>`) pair by equal fields first, then by their `#<n>`: swapping two is no
  change. `metaspec-scene/1`, the version unchanged: a box, an edge and a badge may carry `change`
  (`added`, `removed`, `changed`, `inside`), set after layout, so nothing moves and every scene
  without a diff keeps its bytes. `GraphView` draws it as a class, `data-change`, a line of the
  title and an outline (colours `--sa-change-*`), and its `<desc>` counts the marked elements of
  nested drawings too; a `change` word outside the four draws as none. Exit 0 written, 1 a check
  that did not answer (its state printed) or an `--out` that cannot be written, 2 bad usage or a
  document outside the pack. New tests `crates/metaspec-core/tests/cases/diff.rs`,
  `crates/metaspec-layout/tests/cases/diff.rs`, `crates/metaspec/tests/diff/`,
  `web/ui/test/variant-diff.test.tsx` (rows `vdiff:*` and `vdiff-web:*`) and the adversary's
  `diff_adversary.rs` in both crates and `web/ui/test/variant-diff-adversary.test.tsx`.

- A wide graph fits, zooms, pans and follows one part (`story:graph-viewport`, D520 to D529,
  D548 to D554). Once its frame has a width, a drawing of `GraphView` opens fitted to it, but
  never so small that 11 px text is under 12 px on screen (`minLabelPx`, attribute
  `min-label-px` of `<metaspec-graph>`; 0 turns the floor off; an empty or blank value is
  `metaspec-error`); the frame clips and no longer scrolls sideways, and is at most 70 vh high
  (`--sa-graph-height`). ctrl or meta and the wheel, a pinch, the keys `+`, `-` and `0` and a
  toolbar (Zoom in, Zoom out, Fit) zoom up to 4; at an end of the scale its button is
  `aria-disabled` and keeps the keyboard focus. A drag pans, and the pointer's click after it
  does nothing; a click of a key (Enter on a link) always works, also after a touch pan. One
  transform of the world group moves the drawing, with no render; in a frame lower than 64 px
  every part can still be shown. Above 12 parts, edges, badges, finding marks and expand buttons
  a drawing is one stop of the Tab key and the arrows move between them, panning each into
  view; a stop a pointer or a touch tap focuses is not moved. `follow` (element attribute, React
  prop) dims all but the neighbourhood of the selected parts, and nothing when no drawn box
  stands for them; the docs site has a Follow toggle with a caption link to the part's page. A
  server render, a frame of width 0 and `fixtures/expected/site` stay as they were. New:
  `ViewportProps`; vitest `web/ui/test/viewport.test.tsx`, `roving.test.tsx`,
  `follow.test.tsx`, `viewport-adversary.test.tsx`; UX lane `web/site/e2e/viewport.spec.ts`,
  `viewport-adversary.spec.ts`.

- The embedded graph tells the host what was selected (`story:graph-select-out`, D450 to D456).
  `GraphView` and `GraphSwitch` of `web/ui` take `interaction` (`navigate`, the default, or
  `select`), `onSelect` and `selected`; new types `Interaction`, `Selection`, `SelectionRef` and
  `SelectProps`. In select mode the drawing and the matrix hold no link: a click, Enter or Space
  on a part, an edge or a badge calls `onSelect` with `{kind, id}`, plus `members` for a group
  box and `links` for a rolled-up link; ghosts, section containers and matrix cells are inert.
  `selected` marks parts and links with `aria-pressed` and a selected class, and an edge gets a
  wide transparent hit path. In the default mode every page draws as before, byte for byte. New
  vitest `web/ui/test/select-out.test.tsx`.
  The hit paths lie in one layer beneath the boxes, so a click on a box or a pill reaches it; a
  held Enter or Space emits once; `selected` also marks a rolled-up link by a link it stands for
  and a group by a member; a finding mark takes no click in select mode (D457 to D459).

- The embedded graph shows live state per part (`story:graph-live-state`, D440 to D446). New in
  `web/ui`: `createLiveStore({legend, scenes})`, a store without a framework that a host feeds with
  events `{part_id, kind, value, at}` (`apply`, `subscribe(partId, fn)`, `get`, and the counts
  `dropped`, `stale` and `unplaced`), and `LiveMarks`, the layer that draws it; `GraphView` draws it
  over a drawing when given the store (`live`). A box shows its status in one of five tones the
  host's legend maps (class `sa-live--<tone>`, colour `--sa-live-<tone>`) and its counters (absolute
  values, the newest `at` wins, above the cap `<cap>+`) in a strip that covers nothing drawn: no
  finding mark, badge, edge label pill, arrowhead, edge line, box text, section or band title. The
  strip takes the top border from the left, then further right, then the bottom border; with no free
  place it is not drawn, the box's live group carries `sa-scene__live--unplaced` and its `<title>`,
  and the store counts it in `unplaced`. `at` is a finite number or an RFC 3339 date-time, checked
  by a strict pattern and ordered to the nanosecond across time zones; anything else is dropped. An
  event for an unknown part or kind, a ghost, a collapsed region or group, or a part inside one is
  dropped and counted; a part in several boxes updates each. An event re-renders the marks of its
  part only. Without a store every scene and page is as before, byte for byte; the scene and the
  static page do not change. `task check:web` prints its ten slowest tests. New tests
  `web/ui/test/live-state.test.tsx` (rows `live:*`; `live:covers-nothing` over every committed
  drawing) and `web/ui/test/live-state-adversary.test.tsx` (rows `live-adv:*`).

- A rows view can draw its links as direct curves, weighted by count (`story:rows-route-direct`,
  D360 to D369). `metaspec-pack/1`, the version unchanged: a view may say `route: layered |
  direct`, layout rows only; `layered`, the default, is the drawing before. With `direct` each
  link is one curve of two points, from the lower side of the upper box to the upper side of the
  lower box, with no row of labels and no gap, so a row is as wide as its boxes and `wrap_width`
  cuts by the boxes alone. A link inside one row is an arc over the row or under it, whichever
  crosses fewer edges, and never through a band's title; it pulls on the order of the boxes like
  any other link. The order is judged on the curves as drawn, arcs included. No pill unless the
  edge has a finding: the label stays in the edge's title and in the page tables; a marked edge's
  pill sits at the first place along its curve clear of the boxes and the band titles and is
  drawn over the boxes with its marks. The line is `1.4 + 0.8 * log2(weight)` px wide, at most 6,
  and at least 2.4 with a finding; the arrowhead is in px; the edges are drawn behind the boxes.
  `metaspec-scene/1`, the version unchanged: an edge of a direct view writes `weight`, the links
  it stands for (its `count` or 1), and an arc writes `bend`, the height of its control points;
  the docs site draws such a scene the same way. The views made of a view share `route`; the
  focus view is layered. `metaspec pack check` warns `view_route_ignored` on a view of layout
  nested, matrix, lanes or cards (`metaspec-pack-check/1` names it). Without `route` the scenes,
  pages and sites are as before, byte for byte. Acceptance rows `route:*`
  (`scripts/acceptance.d/cloudspec-route.sh`, `scripts/acceptance.d/cloudspec-routex-drawn.sh`).

- `metaspec quality spec` reports how much a pack offers to optimize
  (`story:spec-quality-tunability`, D430 to D434): `tunability.dimensions` (the places a search
  may vary), `tunability.documents` (the share of `parts-links/1` documents with a place),
  `tunability.space` (the points of their spaces, summed) and `tunability.ignored` (the marks a
  search passes over, with the reason, a mark nested in a mark and the places of a space too
  large to search among them), read with the search's own `Space::read`; status
  `measured`. Without `tool.verbs.check` the four rows are gaps that need L3, without a class of
  shape `parts-links/1` gaps that need L2. `metaspec-quality/1` takes `place` as a kind of
  `behind`. New acceptance rows `quality:tunability.*`, `quality:tunability-listed`, `-marks`,
  `-per-document`, `-page` and `-report` (`scripts/acceptance.d/spec-quality-tunability.sh`).


- `metaspec quality spec` measures `layering` (`story:spec-quality-layering`, D420 to D426): the
  dependency edges between blocks, read from the compiled model the pack was loaded with, that
  point to a higher layer, plus those on a cycle inside one layer; behind: each edge,
  `<from>-><to>`. A block in no numbered layer directory makes the measure a gap naming it, and
  so does a compiled model with a table or list of its members missing or of another shape
  (`layering::unreadable`). New `layering::dependencies` (one edge per pair of blocks with its
  references counted), the example `layering_pairs` of metaspec-core that prints those pairs,
  the recorded compile answer `fixtures/ess/layering/compile.json` (layering 3) with its source
  `fixtures/ess/layering/source.patch`, the digests `fixtures/ess/layering/sources.sha256` and
  the script that writes both (`scripts/record-layering.sh`, `task record:layering`; slow lane
  `task check:layering:slow`), goldens `fixtures/expected/{harbor,orchard}/quality/layering.json`
  and baselines `quality/baselines/<pack>/layering.json`. New acceptance rows
  `quality:layering`, `quality:layering-edges`, `quality:layering-own` and
  `quality:layering-pairs` (`scripts/acceptance.d/spec-quality-layering.sh`).

- A part that nests a document expands in place (`story:graph-nested-expand`, D460 to D469). A
  `parts-links/1` class names `nests: { field }`, the part field whose text is the digest
  (`sha256:` and the SHA-256 of the bytes) of another document of the pack; the loader keeps each
  document's digest and the graph carries it as the part's `nests`. The layouts `nested` and
  `rows` reserve the room of the nested document's first `nested` or `rows` view inside the
  part's box at build time, and the scene box carries that drawing as `nested`, so expanding it
  moves no other box or edge. `GraphView` draws a button with `aria-expanded` outside any link
  of the box and shows or hides the drawing in place; the static SVG shows the collapsed box. A
  digest no document has draws a plain box and one finding `nest_unknown` that does not gate; a
  chain that closes is cut, and the depth is capped at 3. An empty `nests` text is no nesting; a
  part `rows` would draw as one line inside its host is drawn as a box of its own with the room;
  a drawing of layout `rows` keeps its bands (`rows` of `nested`); no edge enters a room; the
  svg of `GraphView` has role `group` when a box nests, so the button is exposed (D469). New
  optional keys inside version 1: `nests` in `metaspec-pack/1` and `metaspec-graph/1`, `nested`
  in `metaspec-scene/1`. New `metaspec_layout::nests` (`Nests`, `layout_nesting`, `MAX_DEPTH`).
  Without `nests` every page, scene and site is as before, byte for byte. Invented fixture packs
  `fixtures/nests/`, each extending one fixture pack, and their committed scenes
  `fixtures/expected/nests/`.

- An outside page draws a metaspec architecture graph (`story:graph-renderer-embed`, D470 to
  D479). `@beyond10x/metaspec-ui` is published and carries the web component `<metaspec-graph>`
  (`./element`, `dist/element.js`, bundled with React by esbuild): properties and attributes
  `scene` (a `metaspec-scene/1` or a `GraphSwitchData`, or its JSON text), `presentation` and
  `selected` (one ref or an array), the events `metaspec-select` and `metaspec-error`
  (`{reason}`: input that is no scene or presentation draws nothing and throws nothing), drawn in
  select mode in an open shadow root whose style sheet resets the inherited text properties on
  `:host` and is `styles.css` with `:root` as `:host` and the palette. A React page's TypeScript
  knows the tag (`React.JSX.IntrinsicElements`); `react` and `react-dom` are optional peers. The
  package ships `palette.css` (a copy of the docs site's, byte-checked) and `ICONS` (the table of
  `metaspec-layout`'s `icons.rs`, digest-checked). Its version is the workspace version, 0.2.0
  (`scripts/ui-version.sh`, checked by the `version` job of `release.yml`). New workflow
  `publish-ui.yml`: a pull request runs `npm publish --dry-run` with no token; the publish runs on
  a version tag in the protected environment `npm`, and only once the owner set the repository
  variable `METASPEC_UI_PUBLISH` to `yes` (`web/ui/README.md`, "Publishing"). `check:web` runs
  `scripts/check-ui-package.sh` (the tarball's files, read from `npm pack --json` of npm 10 and
  later, a scratch consumer that bundles the tarball with React, and the README's React form
  typechecked against the tarball's types). The docs site is unchanged, byte for byte.

- `metaspec quality kpis` measures `grounding` and `coverage.lifecycles`
  (`story:kpi-quality-grounding`, D400 to D406) from the compiled blocks pack loading already
  has. grounding: the KPIs whose `reads` name only events the blocks declare, over the KPIs with
  a non-empty `reads`; behind, the KPIs that read an undeclared event and each such event.
  coverage.lifecycles: the entity lifecycles with an event some KPI reads (an event emitted by
  an outcome that creates, updates or moves the entity, or affects it), over the lifecycles;
  behind, the others. A lifecycle of one state and no transition is none (D405). A catalogue
  where no row has a `reads` that names an event (null, empty and blank count as none) is a gap
  of both (D404). The fixture catalogues gain `reads` (one harbor row reads an event no block
  declares); goldens
  `fixtures/expected/{harbor,orchard}/quality/{grounding,coverage.lifecycles}.json`, baselines
  `quality/baselines/<pack>/{grounding,coverage.lifecycles}.json`, acceptance rows
  `quality:grounding*` and `quality:coverage.lifecycles*`
  (`scripts/acceptance.d/kpi-quality-grounding.sh`); `quality:grounding-own` compares the events
  behind grounding with those the messages of orgspec's and agenticspec's own
  `scripts/check-kpis.sh` refuse (D406).

- Two views side by side, their parts paired by id (`story:graph-paired-layers`, D480 to D489).
  `@beyond10x/metaspec-ui` and its `./element` entry (`dist/element.js`, the file a plain page
  loads) export `pairSelection(pairs, side, selection)` with the types `Pairs` and `Side`: a pure
  function that turns what view `a` or `b` selected into the refs the other view's `selected`
  takes. The host builds the pairs, many to many; an id no pair names pairs with itself, a link
  pairs only by its own id, and a group's members are paired with it. No selection (`null`) pairs
  with no refs; a side other than `a` or `b` throws a `TypeError` that names it. The README shows
  the two listeners that pair two `<metaspec-graph>` elements, and the package check fails when
  the tarball's element entry does not export `pairSelection`. metaspec reads no translation file
  of a pack. No component calls it; every page is as before, byte for byte.

- A badge never widens its box with its label (`story:badge-width`, D313, D314, D325, D326). The
  badges of a view with hubs wrap in the width their caller's box has without them; a badge
  wider than that is cut to it, its label drawn with `…` and its `<title>` beginning with the
  whole label. A cut badge is never narrower than the marks of its findings, its padding and `…`
  (D325); a box too narrow for that grows to hold it, and only to that. The scene keeps the whole
  label in `label`; `metaspec-scene/1` is unchanged. The docs site (`GraphView` of `web/ui`)
  draws a badge as the static page does (D326), with `web/ui/src/text.ts`, a port of
  `text::width` and `text::fit`; `fixtures/text/fit.json` holds the cases a Rust test and a
  vitest both check. `Elision::widths` returns `BadgeW` (`w`, `min`); new `text::fit`,
  `badge_w`, `badge_min` and `badges_least_w`. Without hubs every scene and page is as before,
  byte for byte. New acceptance rows `badge:boxes`, `badge:host-pool` and `badge:inside`
  (`scripts/acceptance.d/cloudspec-badge-width.sh`).


- A release carries prebuilt binaries for Linux, macOS and Windows (`story:release-binaries`,
  D319 to D322). `.github/workflows/release.yml` builds `metaspec` on a native runner per target
  with the pinned rustc and packs `metaspec-<version>-<target>.tar.gz` for
  `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin` and
  `aarch64-apple-darwin`, `metaspec-<version>-x86_64-pc-windows-msvc.zip`, and `SHA256SUMS`
  over them (`scripts/release.sh archive`, `sums`). A version tag attaches them to its release;
  `workflow_dispatch` and a pull request that changes the workflow or its scripts upload them as
  artifacts only. Each runner smokes its binary (`scripts/release.sh smoke`: `--version` and
  `pack check` of the fixture pack `harbor`, with `scripts/ess-replay.rs` answering the one ess
  call from the answer of the pinned ess, since ess has no Windows binary). `metaspec-core`
  builds for Windows: a run of a tool or of ess is stopped through a job object there, in place
  of the process group (`group`); a pack's tool is a program there only as `.exe`, `.com`,
  `.bat` or `.cmd`; the home directory falls back to `USERPROFILE`. `libc` is a dependency on
  Unix only, `windows-sys` on Windows only. The binary needs no file beside it (D322). Attaching
  replaces nothing: an asset already on the release is compared by sha256, the same is skipped,
  another fails naming it (`scripts/release.sh attach`, D372). The Windows binary links the C
  runtime statically (`.cargo/config.toml`), and its runner fails on an import of
  `VCRUNTIME*.dll` (`scripts/release.sh imports`, D373). `rust-toolchain.toml` names the
  target `x86_64-pc-windows-msvc`, `gate.yml` installs it, and `task check:rust` lints the
  workspace for it (D374). On Windows a tool file name without `.exe`, `.com`, `.bat` or `.cmd`
  is checked with `.exe` appended (`paths::windows_program`, D375). New script tests
  `scripts/release.test.sh` and `scripts/release-adversary.test.sh` (D371).

- A link from a container to a part inside it is drawn readably (`story:container-member-links`,
  D315, D316, D331 to D333, D339, D370). In `nested`, a container with a shown link to a part
  directly inside it keeps a gap under its head, one or more rows of 28 px: its parts start
  below it, the link's stub spans it (at the middle of the part's top edge, else near one end,
  D339), and the label sits beside the stub inside the gap, in a row of its own when the row is
  taken. These labels are placed first and no other label goes into a gap (D331); a label wider
  than its container takes no row and is placed as before (D332). A label of another link that
  loses its place to a gap takes the first free place that crosses no box border, if one exists
  (D370). Before, the stub was 6 px long and the label lay outside the container. A container
  without such a link keeps its size, so every other scene is byte-identical; of the committed
  fixtures the harbor chart `bay` (scene, page, site page) and
  the focus pages of `berth_d`, `east_quay`, `ferry` and `ferry_berth` change. A link to a deeper
  part is drawn as before (D316). New acceptance rows `member-links:count`, `member-links:stub`,
  `member-links:labels`, the last also counting a label over its head text or across a stub
  (D333), and `member-links:others`, the labels of other links across a box border against a
  render by metaspec at 33af574 (D370) (`scripts/acceptance.d/cloudspec-member-links.sh`).

- A pack links its pages to pages outside it (`story:document-links`, D327 to D330, D376,
  D377). `metaspec-pack/1`, the version unchanged, gains `links: [{ title, href }]` at the root
  (drawn on the pack's index) and on a document class (drawn on each document page of the class
  and beside the document in the index), on the static page and the docs site alike, each with
  `rel="noopener"` and its title escaped. In a class's `href`, `{document}` is the document's id
  as its page path names it (`index.yaml` gives `index-2`, `v1.2.yaml` gives `v1-2`) and
  `{path}` its path inside the pack without `.yaml`, every path segment URL-encoded and `/` kept.
  A relative `href` that starts with none of `/`, `#` and `?` is relative to the pack's output
  root: the static index draws it as written, a static document page puts `../` before it once
  per directory level, the docs site puts the pack's route base `/<pack>/` before it, so the
  index row and the document page lead to the same place. An `href` is an absolute `http://` or
  `https://` URL or a relative reference; another scheme, a leading `//`, a space, a control
  character, a backslash or an unknown placeholder refuses the pack (`link_href_refused`, naming the key). New component
  `PageLinks` of `@beyond10x/metaspec-ui`; `metaspec-page/1` names it, `metaspec-document/1`
  gains the optional `links` of a document page. A pack without `links` draws every page as
  before, byte for byte. The fixture pack orchard names links; its index, document, class and
  record pages change.

- A rows view orders its bands (`story:rows-band-order`, D340 to D344). `metaspec-pack/1`, the
  version unchanged: a view may say `order: [<word>, ...]`, one word or more, each once; a band's
  word is its title without the number (a layer name, a family name, or one of `hubs`, `names no
  part has`, `no layer`, `no block` and `block the pack does not have`). The bands it names come
  first, in its order, the others after them in layer order; a band that wrapped stays together.
  It moves whole bands and changes nothing else: the boxes, their widths and the edges stay. Under
  `wrap_width` each band is cut against the band drawn above it, so a band's split into `(k/m)`
  rows may differ from the split without `order` (D344). The views made of a view share it; the
  focus view does not take it. `metaspec pack check` warns `view_unknown_band` for a word of a
  rows view that is no layer name, family name or fixed word of the pack, and
  `view_order_ignored` on a view of layout nested, matrix, lanes or cards
  (`metaspec-pack-check/1` names both). Without `order` the scenes are as before, byte for byte.
  `manifest::BAND_WORDS` holds the fixed words. Acceptance rows `band-order:*`
  (`scripts/acceptance.d/cloudspec-band-order.sh`).

- Focus drawings keep to the view's width (`story:focus-wrap-width`, D317, D318, D323, D324,
  D378, D379). The layout `sides` reads the `wrap_width` of the class's first view that is
  neither lanes nor cards: a focus scene wider than it has the finding lines of its card cut,
  with `…`, to the room the bound leaves, never below the card's floor: the larger of its width
  without findings and the width its finding marks need, so no mark leaves the card (D378). The
  hover text and the findings table hold each finding whole, and the card's height and line
  count, the sections, boxes and edges stay. Without `wrap_width`, or with one no focus scene
  reaches, every scene is as before, byte for byte. `metaspec pack check` no longer warns
  `view_wrap_width_ignored` on that view of a class with `focus.sides`, whatever its layout.
  The design states 1190 px as the width a drawing gets on the static page and the value for
  `wrap_width`, and 823 px as the width of a drawing's frame on the docs site at a 1400 px
  window (D379). `DocumentClass::sides_bound_view` names the view; `sides::layout` takes the
  bound; `marks_width` gives the width of a box's finding marks. Acceptance
  rows `focus-width:default`, `fit`, `fit-reach`, `no-box-lost`, `marks` and `warning`
  (`scripts/acceptance.d/cloudspec-focus-width.sh`).

- A group's `by` reads a path and a list of scalars (`story:group-by-path`, D350 to D356).
  `collapse.groups[].by` is a path, keys joined with `.` and a number a list position; a part
  field whose key is the whole `by` wins. A list of scalars at the path names the box by its
  items (`by: engines.required` gives `key_value_store=valkey`); a mapping, null, an empty text
  or an empty list gives no value, and such a part is in `<block>=` as before (D65 amended).
  `metaspec pack check` reads `by` with the same function, `manifest::group_by_items`:
  `view_unknown_group_field` fires when no part of the block resolves the path. A plain key of
  a scalar gives the boxes it gave before, byte for byte; `cards.summary` and `where` stay
  scalar-only. `metaspec-pack/1`, the version unchanged, says so in the text of `by`. New
  acceptance rows `group-path:*` (`scripts/acceptance.d/cloudspec-group-path.sh`).
- A group's list is a set with an id of its own (D357 to D359a). A list position is plain
  digits as `Marker.path` writes it (`01`, `+0` and ` 0` read nothing on a list). A list of
  scalars is deduplicated and sorted by text, so `[valkey, memcached]` and `[memcached, valkey,
  valkey]` are the one box `key_value_store=memcached,valkey`, titled
  `key_value_store=memcached, valkey`. The id escapes `\` and `,` in each item of two or more,
  so two lists whose joined text is equal (`["valkey, memcached"]`, `[valkey, memcached]`) are
  two boxes. A scalar's id, title and value keep their bytes. The row `group-path:scalar` checks membership both ways.

- `metaspec quality ratchet <report.json>... [--baselines <dir>]` (`story:quality-ratchet`):
  one baseline per pack and measure, format `metaspec-quality-baseline/1`
  (`schema/metaspec-quality-baseline-1.schema.json`). The first value sets it with the direction
  of the measure's row in `kpis/catalogue.yaml`, a better or equal value is taken into it, a
  worse one exits 1 naming the measure, the value and the baseline and leaves the file as it
  is, and a gap reading keeps it. The baselines of a public or fixture pack are committed under
  `quality/baselines/<pack>/` (harbor, orchard, orgspec, agenticspec); those of a private pack
  are kept in `$XDG_STATE_HOME/metaspec/quality/baselines/<pack>/`, never in the checkout.
  Recorded reports `fixtures/ratchet/harbor-{kpis,spec}.json`; acceptance rows
  `quality:ratchet*` (`scripts/acceptance.d/zz-quality-ratchet.sh`).
- `metaspec-quality/1` reports carry `visibility` (`public` or `private`, of the manifest), an
  additive field; the ratchet places baselines by it, not by the pack's name: a private report,
  or one without the field, in the state directory, a public one in the checkout, and a fixture
  pack in the checkout only when its pack and source digest are those of the fixture metaspec
  carries (D390). A public report outside a checkout exits 2 (D391). Two integers are compared
  exactly (D393); an equal value leaves the baseline file untouched (D394); `quality:ratchet-files`
  lets a measure read as a gap keep an older file (D395). Recorded reports
  `fixtures/quality-reports/{harbor,orchard}/kpis.json` and `fixtures/ratchet/harbor-*.json` and
  the goldens `fixtures/expected/{harbor,orchard}/pages/quality.html` regenerated.
- A search with a reference ranks by distance (`story:reference-ranking`, D282, D283, D307,
  D308). With `--reference`, the `front`, `best` and the moves of `hill_climb` and `beam` compare
  two feasible candidates by dominance over their `distance`: over the figures both compared
  (the comparable entries, keyed by group, subject and id), one is nowhere farther and somewhere
  nearer; a figure not compared takes no part, and the KPIs and figures stay in each score
  without ranking. A candidate whose check, simulation or compare failed, or that has no
  `distance`, is never in the front and never `best`. `metaspec-result/1`, the version unchanged,
  gains the optional `order` (`distance`) and `reference` (`{path, digest}`, the reference's path
  inside the pack and `sha256:` of its bytes as read), each requiring the other; reading a result
  back recomputes `front` and `best` in its `order`, and a result without `order` is ordered by
  the KPIs as before. Without `--reference` a search is as before, byte for byte. Dominance on
  distance is not transitive, so `hill_climb` moves only to a neighbour not on its path and stops
  `no_better_neighbour` when every better one is (D310); beam search never revisits a point.
  `search::order` gains `Order`, `dominates_on_distance` and `feasible_by`, `better_by`,
  `front_by` and `rank_by`. New stub `fixtures/search/stub-simulate-grid.sh` and acceptance rows
  `compare:front`, `compare:front-without` and `compare:read-back`
  (`scripts/acceptance.d/cloudspec-compare.sh`).
- A score measures its distance from a measured reference (`story:reference-distance`, D277 to
  D281). `metaspec-pack/1`, the version unchanged: a tool may declare the verb `compare`
  (`$defs/compare_adapter`; a manifest with it has `simulate`): complete `args` with the
  placeholders `{reference}` and `{simulated}` and no document appended, both replaced in one
  pass (a placeholder inside the reference's path stays), `exit`, `groups: { <group>: { at,
  per_subject?, verdict? } }` and the pointers `verdict`, `difference`, `measured`, `simulated`,
  `unit?` and `reason?` inside an entry; a group's `verdict` is the word for its entries with no
  verdict of their own (figures a tool lists apart), without it such an entry fails the run.
  `metaspec score --simulate` and `metaspec search --simulate` take `--reference <FILE>`, a file
  inside the pack (refused without `--simulate`, exit 2; without a compare adapter, exit 1;
  outside the pack, exit 2 in `score` and exit 1 in `search`): after the simulation of a document
  answered, metaspec writes the value at the simulate adapter's `at`, as JSON and the same alone
  or in a batch, into a file of a scratch directory of its own (the candidate's directory, else
  `<state>/compare/<pid>-<n>/`) and runs the compare. `metaspec-score/1`, the version unchanged,
  gains the optional `distance`, one `{group, subject?, id, measured, simulated, difference,
  distance, unit?, verdict}` per figure the compare answered, `subject` only in a group with
  subjects, `distance` the absolute value of `difference`, lower is better; a figure the tool did
  not compare has its `verdict` and `reason` and no numbers. The verdict and the tolerance are the
  tool's. A compare that ends
  outside `exit` leaves that document `failed`, the others keep their scores. Without
  `--reference` no compare runs and the output is as before, byte for byte. `metaspec score`
  prints one line `distance <group> [<subject>] <id> <distance | not comparable> <verdict>` per
  figure. `spec/domains/packs.yaml` lists the verb. `packs/cloudspec.yaml` declares `compare` as
  `cloudspec compare --measured {reference} --simulated {simulated} --tolerance
  fixtures/measured/journeys.tolerance.yaml --json` with the groups `overall`, `journey`, `part`
  and `route`, and the figures cloudspec lists under `/no_kpi` as `overall_no_kpi`,
  `journey_no_kpi`, `part_no_kpi` and `route_no_kpi` with the verdict `no_kpi` (its tool section
  changes, so trust it again). New stub
  `fixtures/search/stub-compare-distance.sh` with its adapter `fixtures/search/compare-distance.yaml`
  and acceptance rows `compare:*` (`scripts/acceptance.d/cloudspec-compare.sh`).
- A score carries the figures of a simulation per subject (`story:keyed-figures`, D272 to
  D276). `metaspec-pack/1`, the version unchanged: the simulate adapter may name
  `subjects: { <axis>: { at, value? } }`, one pointer per axis, the axis a key word of the manifest
  (`$defs/key`); an axis the answer does not hold (or holds null) gives nothing, one that is no mapping, a
  subject that is no mapping or a value that is no number fails the run. `metaspec-score/1`,
  the version unchanged, gains the optional `figures`, one `{id, axis, subject, value,
  direction, gate, source}` per axis, subject and KPI id (direction and gate of the KPI's
  catalogue row, source `simulate`), left out when the simulation answered none; `kpis` is
  unchanged. The order is dominance over the KPI values and the figures, a KPI by its id and a
  figure by its id, axis and subject, never one for the other (D286); in `verdicts` and
  `gate_failed` a figure is written `<id> of <axis> <subject>` and a KPI by its id, each part
  with `~` as `~0` and a space as `~s`, so no two share a name (a KPI id with neither is written
  as before). A figure one score lacks counts as a missing KPI does, and a figure gates through
  its row's `gate`. `metaspec score --simulate` prints one line `figure <name> <value>
  <direction>[ gate]` per figure, and the result view of the docs site shows the baseline's
  figures and one column per figure with its recorded verdict (D288). `spec/domains/packs.yaml`
  lists `subjects` (D289). `packs/cloudspec.yaml`
  reads `route` at `/per_route` and `session` at `/per_session` (its tool section changes, so
  trust it again); its shipped `--load` answers neither, so the scores of journeys.yaml are as
  before. New stub `fixtures/search/stub-simulate-figures.sh` and acceptance rows
  `simulate:figures-*` (`scripts/acceptance.d/cloudspec-figures.sh`).
- Sequences of a document are read and drawn as lanes (`story:journey-lanes`, D217 to D222,
  D243 to D245).
  `metaspec-pack/1`, the version unchanged: a `parts-links/1` class may name
  `sequences: { at, name, start?, steps, findings?: { by, part, reason } }`, each a key (a
  `records/1` class takes none); a finding list may name `fields: { <name>: <pointer> }`; a view
  may say `layout: lanes`. Refused (`manifest_invalid`): a class `ignore` that lists `at`, and a
  `findings` name that no finding list maps in its `fields` (for a manifest that inherits its tool
  through `extends`, the inherited one, D243). `metaspec-graph/1` gains the optional `sequences`
  (`{name, start?, steps}`, steps as written); the key `at` is read, so it is no `unread_key`.
  `metaspec-findings/1` gains the optional `fields` of a finding (a pointer the entry lacks
  leaves its field out); a manifest without `fields` writes the findings of before. A step is a
  link reference resolved by `Graph::steps_of`: the written link of that id, else the one
  written link of that `from->to` (and `carries`, when the step names one); none or several are
  no link (D217, D244). A lanes scene (`metaspec-scene/1`, layout `lanes`) has one band per
  sequence titled `<name> · <start> · <n> links · <m> findings` (no start part for a sequence
  without a start), its boxes in path order (a part as often as the path names it), a straight
  edge per step labelled
  as its link, a `?` edge to a dashed box for a step that names no link, and a finding bound by
  `findings.by` marking its `part` in that lane only with its `reason`; `wrap` cuts a lane into
  rows titled `(k/m)`. A lanes view is drawn only for a document with sequences, counts for no
  part or link the views must show, and a focus page draws in the first view that is not lanes.
  The sentence above a drawn view counts distinct parts and dashed boxes (the same numbers for
  every other layout). `metaspec pack check` warns `sequence_empty`, `sequence_unknown_step` and
  `view_lanes_no_sequences`. `packs/cloudspec.yaml` declares `sequences` over `journeys`,
  `fields: { journey, part, reason }` on `/warnings` (its tool section changes, so trust it
  again) and a view `lanes` (`wrap: 8`) after `layers` on both drawn classes. New acceptance rows
  `lanes:*` (`scripts/acceptance.d/cloudspec-lanes.sh`); `unread:*` read `journeys` as known and
  gain `unread:sequences`. Their wants are in cloudspec's own words, never read from the manifest
  under test (D245). No committed fixture page, scene or site file changes.

- A matrix view counts the links between regions and groups (`story:region-matrix-counts`, D236
  to D238). A view of layout `matrix` in `metaspec-pack/1` (the version unchanged) may say
  `cells: count`: every cell carries `count` and `shade` (1 to 4, `ceil(4 * count / max)`), a
  collapsed region or group with links inside it is a row and a column whose diagonal cell counts
  them, and the matrix carries `total`, the cell counts plus the links listed below it.
  `metaspec-scene/1` gains the optional `Cell.shade` and `Matrix.total`. The static page, the docs
  site's sentence and `MatrixTable` draw the count, the shade and the total; a view without
  `cells` draws as before, byte for byte. `cells` on another layout is the `pack check` warning
  `view_cells_not_matrix`. `packs/cloudspec.yaml` gains the view `regions` on both drawn classes,
  with the acceptance rows `overview:matrix-*` (`scripts/acceptance.d/cloudspec-overview.sh`).
  No committed fixture page, scene or site changes.

- A view may draw region cards (`story:region-overview`, D231 to D235, D248 to D251). `metaspec-pack/1`, the
  version unchanged: a view may say `layout: cards` and `cards: { summary?, entries? }`
  (`summary` a part field, `entries` one block or more; any other key refused). A cards scene
  (`metaspec-scene/1`, layout `cards`) has one card per region the view's `collapse` collapses
  (the outermost `in` holders), per group and per other shown part, no edge and no badge (a
  cards view drops `hubs`). A region's card holds the lines of a collapsed region (`<n> parts
  inside`, `<m> findings inside`, the marked border), the text of its part's `summary` field
  and `sequences: <names>`, the sequences with a step from or to the region or a part inside
  it; its `collapsed` gains the optional `summary` and `sequences`. A group's card lists its
  members, the first 6, then `+<k> more`. Bands from the top: `entries` (the parts outside
  regions of the `entries` blocks, and their groups), `reached from an entry` (a region a link
  from an entry part reaches), `other regions`, `groups` (by their block's layer) and `other
  parts`, each wrapped by `wrap` (`(k/m)`). A card of a region or group opens its view
  `<id>/<box id>`, drawn in layout rows; a cards view counts for no link the declared views
  must show, and a focus page draws in the first view that is neither lanes nor cards (D248).
  The drawing's description reads `<n> cards in <m> bands, no edges` (static page
  and UI). `metaspec pack check` warns `view_cards_not_cards` (`cards` on another layout) and
  `view_hubs_cards` (`hubs` on a cards view, which makes the groups they name; no
  `view_group_hub`, D249), and
  names an `entries` block the blocks do not have (`view_unknown_block`) or an alias word there
  (`view_alias_block`). `packs/cloudspec.yaml` gains a view `overview` (`collapse: all`, `wrap:
  8`, `cards: { summary: summary, entries: [actors, edge] }`) on both drawn classes. New
  acceptance rows `overview:*` (`scripts/acceptance.d/cloudspec-cards.sh`, `findings-extra`
  and `every-card` included, D250), their wants read from cloudspec's files and check answers. No
  committed fixture page, scene or site file changes.

- Focus pages draw in sides (`story:focus-sections`, D223 to D230, D253 to D256).
  `metaspec-pack/1`, the version unchanged: `focus` takes `{ min_links?, sides?: { by?, order?, label?, card?,
  group_over? } }`, one key or more (`min_links` optional; `focus: {}`, `min_links: 0`,
  `sides: {}`, `order` without `by`, an empty `label` or `card` and `group_over: 0` are refused).
  With `sides` each focus page of the class draws in the layout `sides` (`metaspec-scene/1`
  gains `sides` in its layout enum, no declared view can name it): the part's callers left, the
  part as a card in the middle, its callees right; each side in container boxes
  `side:<callers|callees>:<value>`, one per value of the part field `by` (`order` first, then
  the document's order, `other` for a part without a scalar in it, one section `all` without
  `by`); one straight edge per link, labelled by the first entry of `label` the link holds a
  scalar in (`carries` reads the link's name), else as before; the edges of one box spaced so
  their labels do not overlap; a part both caller and callee on both sides; a self link and a
  link between two neighbours not drawn (the page's graph and table of links keep them). A side
  of more than `group_over` parts (8) draws the parts that share their `in` holder and their `by`
  value, two or more, as one box in that value's section, `group:<holder>` (`group:<holder>:<value>`
  when the holder has groups in two or more sections, with `<side>:` before the value when it
  has one of that value on both sides, so box ids stay unique), with the new optional
  `members` of a box, the marks of its members' findings, and one edge labelled with the sorted
  labels and `×<k>` (`count`, `links`). The card: one line `<field>: <value>` per
  `card` field the part holds, `<n> callers`, `<m> callees` (distinct parts, before grouping), one
  line per finding about the part with its fields. Such a page lists every finding about its
  parts and links (`drawn_in` empty when the scene draws no mark of it) and ends with a selector:
  links to the focus pages of the document's regions (parts other parts are `in`), then of the
  parts of this part's region; `metaspec-document/1` gains the optional `selector` (`regions`,
  `region`, `members`), the docs site writes the same lists. A class without `sides` writes the
  focus pages of before. `packs/cloudspec.yaml` declares `focus: { sides: { by: kind, label:
  [protocol, carries], card: [kind, in, replicas] } }` on both drawn classes. New acceptance rows
  `sides:*` (`scripts/acceptance.d/cloudspec-sides.sh`), wants in cloudspec's own words. No
  committed fixture page, scene or site file changes.
- Views wrap to a width (`story:view-wrap-width`, D265 to D267, D271, D290 to D292).
  `metaspec-pack/1`, the version unchanged: a view may say `wrap_width: <px>` (an integer of 1
  or more) beside `wrap`.
  A band of `rows` or `cards`, or a lane of `lanes`, is cut into rows by the accumulated width
  of its boxes with the layout's margins and gaps, in today's order, each row titled `(k/m)`; with
  both keys the earlier cut wins; a box wider than the bound stands alone. In `rows` the cut also
  counts the labels of a row's label row (the links inside the row and from the row above, D290),
  and a row or row of labels that the sweeps spread past the bound is pulled in from the right;
  a band title wider than the bound stays as wide. The heads' `code` of a matrix in `MatrixTable`
  no longer keeps `white-space: nowrap` either. Without the key
  every scene keeps its bytes. On a view of layout `nested` or `matrix` `metaspec pack check`
  warns `view_wrap_width_ignored` (`metaspec-pack-check/1` names it). The heads of the parts of a
  matrix table wrap on the static page and in `MatrixTable`; the cells and block heads keep one
  line. The committed static pages of the fixture packs that hold a matrix table change in that
  CSS only; no scene and no site file changes. New acceptance rows `width:*`
  (`scripts/acceptance.d/cloudspec-width.sh`) on scratch copies of `packs/cloudspec.yaml` with
  `wrap_width: 1198` on its `rows`, `cards` and `lanes` views, and 400 on its `cards` and `lanes`.

- Focus pages fold their tables (`story:focus-fold`, D262 to D264, D293 to D295).
  `metaspec-pack/1`, the version unchanged: `focus` takes `fold: [parts, links]` (one or both,
  each once) beside `min_links` and `sides`; any other name, an empty list and a name twice
  are refused by the schema (`manifest_invalid`). A folded table is written inside a closed
  `<details>` whose `<summary>` is `<Parts|Links> · <n> row(s)`, below its heading, on the
  static focus page and on the docs site's focus page; its rows are those written without
  `fold`; a listed table without rows is written as without `fold` (D293). The class key
  `tables` keeps its meaning. Without `fold` every page and the committed site are as before,
  byte for byte. `packs/cloudspec.yaml` is not changed. New acceptance rows `focus:fold*`
  (`scripts/acceptance.d/cloudspec-focus-fold.sh`) on a scratch copy of it. No committed
  fixture page, scene or site file changes.

- `collapse: all` passes through a root, and a warning when one collapsed region holds almost
  every part (`story:collapse-one-region`, D268, D270, D284). A shown part that holds every other
  shown part of a document (at any depth through `in`) is a root: `collapse: all` does not
  collapse it but the outermost regions inside it, again through a root inside it
  (`metaspec_core::graph::collapse_roots`, one rule for the layout and `pack check`). The root is
  drawn as without collapse (a container in nested, a part in a matrix, a plain card in cards);
  a document without a root is drawn as before. On cloudspec 7a52ba1 the 10 architectures one
  part held whole are no longer one box. `metaspec pack check` warns `view_collapse_one_region`,
  once per view, naming the documents in which one region the view collapses (the region and
  the parts inside it) holds more than 90 % of the shown parts of a document with two shown
  parts or more (not on a view of layout lanes, which ignores `collapse`), and
  `view_region_edges` also names a region `edges` inside a root.
  `packs/cloudspec.yaml` is unchanged. The rows `overview:*` and `overview:matrix-*` read the
  outermost holder through a root from cloudspec's files; new acceptance rows `collapse:root`,
  `collapse:warned` and `collapse:none` (`scripts/acceptance.d/cloudspec-collapse.sh`). No
  committed fixture page, scene or site file changes.

- A document class reads the files of its formats only (`story:cloudspec-architecture-files`,
  D285). `metaspec-pack/1`, the version unchanged: a class may name `formats: [<value>, …]` (at
  least one, each a non-empty text, no value twice). A file its `paths` match belongs to the class
  when its top-level `format` is one of the values or it has no `format` (the retired form; a
  `format` that is no text counts as none, D301); any other file is left out as `exclude` leaves
  it out (no page, not counted, no finding). A class
  whose `formats` leave out every file is named (`class_empty`, "the formats of the class leave
  out every file its paths match"). The page of the class adds `, those whose `format` is one of
  <values> or absent`. A class without `formats` reads every file, as before.
  `packs/cloudspec.yaml` names `formats: [cloudspec-architecture/2, cloudspec-architecture/1]` on
  `architecture` and `broken-architecture`, so the KPI bindings and measured values among the
  broken architectures are no documents of the class. No committed fixture page, scene or site
  file changes.
- The cloudspec rows of the acceptance count architecture files only
  (`story:cloudspec-architecture-files`, D258, D300). `scripts/acceptance.sh`
  (`cloud_architectures`) keeps an entry of `cloudspec check --json` whose `format` is
  `cloudspec-architecture/2` or `cloudspec-architecture/1`; in an answer without the key `format`
  (cloudspec before it named each file's format), an entry whose `parts` is not null, no longer
  one with the key `architecture`: cloudspec sets `parts` exactly when the file is an
  architecture, and leaves `architecture` out for an architecture without a name. Such an
  architecture now counts in the wants of `documents:architecture`,
  `documents:broken-architecture`, `pages:architecture` and `pages:broken`; a file of another
  format still does not. New rows (`scripts/acceptance.d/cloudspec-architecture-files.sh`):
  `files:architecture` and `files:broken` (the page stems of each class against the files
  cloudspec reads as architectures, file by file), `files:unnamed` and `files:format`
  (`cloud_architectures` on a stand-in answer without and with `format`). No format, page or
  fixture changes.

## 0.2.0 (2026-11-29)

- Structured part fields are drawn (`story:part-structured-fields`, D200 to D202, D213 to
  D216). A `parts-links/1` class of `metaspec-pack/1` (the version unchanged) may name
  `refs: [{ field, carries?, split? }]`, `field` `<name>` or `<name>[].<key>` (any other form
  refuses the manifest; a `records/1` class takes none): each text of that part field is one more link of
  the graph, from the part that holds it to the part named by the text before the first `split`
  (a ghost end when no part has the name), its name the record's `carries` key, its fields the
  record's other keys, and its `added_by` the `field`, so every scene draws it as an added link
  and it brings its far end onto the holder's focus page. Such a class may also name `tables`,
  `at` a part field: the focus page of a part whose field holds a non-empty list of records
  holds one table of them (`metaspec-document/1` gains the optional `tables`; the static page a
  section per table, the docs site a `RecordTable`; a mapping in a cell is written `key value,
  ...`); no other page changes. A link rolled up for a collapsed region or group keeps the
  `added_by` all its links share. The links column of a drawn class's index on the docs site
  counts the links the document writes. `packs/cloudspec.yaml` declares
  `refs: [{ field: "provides[].via", carries: contract, split: "." }]` and the tables Provides,
  Routes and Devices on both drawn classes: on cloudspec main 7cc0c24 the group `llm`
  of `architectures/model-gateway.yaml` links `gateway` and its focus page holds 3 parts and 2
  links (2 and 1 before); 4 links added over the two classes, and 15 table rows on the focus
  pages of the examples. The acceptance rows `examples:parts-links` and `broken:parts-links`
  count only the links without `added_by` (D202); new rows `fields:*`
  (`scripts/acceptance.d/cloudspec-part-fields.sh`). The fixture pack harbor gains the class
  `chart` with one document (new committed pages, scenes, graph and site files; its index,
  block, rules and site pages list it); no page of a class without `refs` or `tables` changes.

- Contract files beside the documents are contract blocks (`story:contract-files-beside`).
  `blocks.contracts` of `metaspec-pack/1`, the version unchanged, gains the optional
  `also: [<glob>, ...]` and `strip: <suffix>` (D207): every `.yaml` or `.yml` file a glob
  matches is a contract block named after its stem without `strip`, under the rules of `path`; a
  match outside the pack refuses it (`path_leaves_pack`). `packs/cloudspec.yaml` declares
  `also: [architectures/*.contract.yaml]`, `strip: .contract`. A KPI row whose block is a
  contract block is no planned block, in `pack check` and in the site (D208): on cloudspec
  7cc0c24 `planned_blocks` goes from 2 to 0, and the site draws `credential_pool` and
  `model_endpoint` in the contract layer's group and colour (`contracts:unknown_colour` 1 to 0).
  The quality measure `planned` reads contract blocks the same way (D212; on 7cc0c24 25 to 0), and
  a quality report's `source_digest` reads them when the pack has any. New acceptance rows
  `contracts:also`, `contracts:planned`, `contracts:kpi-contract-rows` and
  `contracts:quality-planned`.

- What metaspec does not read surfaces as a finding that does not gate
  (`story:dropped-keys-findings`, D203 to D206). `metaspec-graph/1` gains the optional `unread`:
  the JSON pointer of each top-level key of a `parts-links/1` document that is not `format`,
  `summary`, `parts`, `links`, `border` or the key the class names, not in the class's new
  `ignore: [<key>]` and holding no marked place; a check that ran lists each as `{ rule:
  unread_key, gate: false, subject: document }`, its message starting with the pointer. The
  check adapter gains `ignore: [<member>]`: a top-level member of the result outside the first
  segment of its pointers (`valid`, `error`, `counts`, `kpis`, `findings[].at`, `not_run.at`)
  and outside `ignore` is `{ rule: unread_member, gate: false, subject: document }`. Both come
  after the tool's findings; no validity, gated count or KPI value changes, and
  `metaspec-findings/1` is unchanged. `metaspec-pack/1`, the version unchanged, takes both
  `ignore` lists (a `records/1` class takes none). An answer read through an entry of the
  adapter's `classes` (another document's answer, such as cloudspec's broken load profiles
  checked through `architectures/journeys.yaml`) gives no `unread_member` (D211). The two
  rules are metaspec's, not the tool's: the docs site's rules page and the pack page's count of
  rules broken leave them out, and that count no longer counts a rule only not run either
  (D209); a document's page lists them. `packs/cloudspec.yaml` ignores the echoes
  `file`, `architecture`, `contract`, `parts`, `links`, `binding` and `load`. The adapter's
  `ignore` lies in `tool`, so the trust digest of cloudspec's tool changes: trust cloudspec
  again after upgrading (`metaspec trust cloudspec --pack <dir>`, D210). The fixture
  manifests ignore their tools' echo of the document's name, so no committed page or site file
  changes. On cloudspec main 7cc0c24 the 23 architectures carry 13 unread keys (`journeys` 5,
  `parity` 4, `contracts` 4) and 28 unread members (`ports` 23, `resilience` 5). The recorded
  cases of agenticspec and orgspec (`fixtures/answers/`, findings and scores rewritten), whose
  manifests name no `ignore`, gain these findings: agenticspec's answers the members
  `architecture`, `format`, `links`, `parts` (and `ingresses`, `nested`, `single_points` in the
  valid case), orgspec's documents the keys `type` and `origin`. `scripts/acceptance.sh` leaves the two rules out of
  `rules()` and `journeys:warnings`; new rows `scripts/acceptance.d/dropped-keys-findings.sh`
  (`unread:keys`, `unread:named`, `unread:not-gated`, `unread:ignore`, `unread:part-keys`,
  `unread:members`). Tests `cases::unread` (metaspec-core) and `unread` (metaspec).

- `metaspec search` runs over cloudspec's architectures (`story:cloudspec-runs`). The `check` verb
  of `packs/cloudspec.yaml` declares `batch: { args: [check, --json, --batch, --binding-beside],
  limit: 256, at: /results }`. On `architectures/journeys.yaml` of cloudspec main e48329b (2
  marked places, 12 points) a search scores the baseline and 11 variants in 2 tool runs instead
  of 12, with `--simulate` in 4 instead of 24, each result equal apart from `runs`. At e48329b
  the checked KPIs of `journeys.yaml` are equal for every candidate (cloudspec's check answers
  the same for all 12; its marked places are replicas the check does not count), so a check
  result on the wrong candidate changes no row of it; a second search runs over a copy the rows
  write, with `parts.orders.spread.required: { value: false, vary: [false, true] }` marked too
  (24 points, 2 runs instead of 24), on which the check answers two different ways. New
  acceptance rows `scripts/acceptance.d/cloudspec-runs.sh` (`runs:search`, `runs:schema`,
  `runs:variants` against the space read from the document with yq, `runs:variants-original`,
  `runs:kpis-check`, `runs:kpis-simulate` and `runs:kpis-checked` against cloudspec's own
  `check --json` and `simulate --load architectures/journeys.load.yaml --seed 1` of each
  candidate, `runs:own-answered` (one answer with KPIs per candidate and command; a missing one
  counts as expected and not equal), `runs:batch-declared`, `runs:batch-same`,
  `runs:batch-fewer`, `runs:simulate-same`, and on the copy `runs:apart-search`,
  `runs:apart-variants`, `runs:apart-kpis-check`, `runs:check-tells-apart` and
  `runs:apart-batch-same`). No code changed.
- A part whose kind is a contract of its pack is drawn in a block for it
  (`story:contract-blocks`). `metaspec-pack/1`, the version unchanged, gains the optional
  `blocks.contracts: { path, layer? }`: every `.yaml` or `.yml` file at any depth under the
  directory is a contract block named after its stem (only the file names are read), drawn in
  `layer: { number, name }` or in no layer. A stem that names a block of `blocks.path` adds
  nothing; a stem that is the domain of a block under another name refuses the manifest
  (`manifest_invalid`, subject `contract:<stem>`, named in `metaspec-pack-check/1`'s schema). An
  alias may name a contract block and may map a contract word to another block (the alias
  wins); a view, a family and an alias's value may name a contract block. The directory is read
  where the blocks are, the base pack's when `blocks` is inherited; a path that is missing or
  leaves the pack refuses the pack (`path_missing`, `path_leaves_pack`), a file
  `contracts_missing`. `Pack::contracts` holds them: the style, the site's presentation table (a
  row without route) and `metaspec pack words` (block words, and the contract layer's name as a
  layer word) read them; `pack check`, the block pages, the KPI rows and the quality measures do
  not. `packs/cloudspec.yaml` declares `contracts: { path: contracts, layer: { number: 1, name:
  contracts } }`. At cloudspec main 74a1185 the parts of `architectures/` drawn in a block the
  pack does not have go from 3 to 2, those of its fixtures from 20 to 10; the parts left are
  external parts of a kind cloudspec does not know (`payment_api`, `mail_relay`; `model` 7,
  `store` 2, `tool`), which cloudspec draws outside its layers.
- Layer colours: no layer takes slate, the colour of a block the pack does not have
  (`palette::layer_colour`, `palette::UNKNOWN`); the palette gains a thirteenth name, `fuchsia`,
  before `slate` (`metaspec-pack/1`'s colour enum and `manifest::PALETTE` too), so 12 layers take
  12 colours; and a layer is its number and its name, so a contract layer on a used number under
  another name has a colour of its own. cloudspec's 12 layers are pairwise apart, `actors` fuchsia.
  The fixture packs have fewer than 12 layers: no colour of theirs changes, and their 42
  committed pages and site files gain only the two CSS rules of the new class (`.c-fuchsia`,
  `.sa-c-fuchsia`, light and dark), rewritten with `METASPEC_BLESS=1`.
- The design's sentence that contract blocks such as `queue` need no alias is corrected, and its
  cloudspec paragraph names the `kpis` section. New acceptance rows
  `scripts/acceptance.d/cloudspec-contract-blocks.sh` (`contracts:unknown_block`,
  `contracts:outside_layers`, `contracts:drawn`, the same three for cloudspec's fixtures,
  `contracts:unknown_colour` with the colour read from a probe of the run, and
  `contracts:group_colours`). Tests `contract_blocks_*` in the binaries of `metaspec-core`,
  `metaspec-layout` and `metaspec`. No fixture pack and no quality digest changes.
- `packs/cloudspec.yaml` declares `simulate` and its KPI catalogue (`story:cloudspec-simulate`), so
  the manifest is L4. `tool.verbs.simulate` runs `cloudspec simulate --load
  architectures/journeys.load.yaml --seed 1 <architecture>` (cloudspec main 74a1185 or later), exit
  0 an answer and 1 a refusal at `/error`, KPI values at `/kpis` and per part at `/per_part`;
  `per_journey` is not read. Its `batch` adds `--batch`, `limit` 144, entries at `/results`. The
  `kpis` section names `kpis/catalogue.yaml` (93 rows: 6 `simulated`, 87 `checked`), `fields: {
  measure: measures }` and `directions: { higher: [higher], lower: [lower] }`; `check` reads the
  rule counts at `/kpis` as KPIs too (`kpis: /kpis`, as in `packs/orgspec.yaml`), each with its
  row's direction. No `counts`: every rule id `cloudspec check --json` answers is a row of the
  catalogue. The cloudspec level row of `scripts/acceptance.sh` reads L4, and the rows of
  `scripts/acceptance.d/cloudspec-simulate.sh` (`simulate:level`, `simulate:kpis`,
  `simulate:score`, `simulate:per_part`, `simulate:schema`, `simulate:directions`,
  `simulate:checked`, `simulate:batch`) run on `architectures/journeys.yaml`, the architecture the
  profile names, against `cloudspec simulate --load architectures/journeys.load.yaml --seed 1`
  written in the rows, not read from the manifest; the batch's entries are read at `batch.at`.
  `simulate:refused` scores `architectures/minimal.yaml` (state refused, `load_unknown_journey`),
  and `simulate:usage-failed` a copy of the manifest without `--seed` (state failed). No code
  changed.
- cloudspec's check runs with the documents beside an architecture
  (`story:cloudspec-check-companions`). `metaspec-pack/1`, the version unchanged, gains two
  optional members of the check adapter. `not_run: { at, message }` points at the rules the tool
  did not run on a document, a list of rule ids; each becomes a finding that does not gate,
  about the document, after the findings of `findings` (`adapter::check`, message
  `manifest::NOT_RUN_MESSAGE` without one), so the page, the rules page and the score list it
  and `valid` stays the tool's; an entry that is no non-empty text fails the check.
  `classes: { <class>: { args, at } }` checks the documents of one class of the same manifest
  with arguments and a result pointer of their own (`CheckAdapter::for_class`, a key that is no
  class refuses the manifest); `tool::check` finds a document's class by its path
  (`Pack::class_of`), `tool::check_as` names it, and a search checks its candidates as
  documents of its document's class, in single runs when that class has an entry.
  `packs/cloudspec.yaml` runs `check --json --batch --binding-beside` (each architecture with
  its binding when one lies beside it, `at: /results/0`), reads `not_run`, and declares the class
  `broken-load-profile` (`architectures/broken/*.load.yaml`, `records/1`) checked as `check
  --json architectures/journeys.yaml --load <profile>` with `at: /0`. At cloudspec 74a1185 one
  broken architecture is drawn valid (`single_point_of_failure`, a warning rule) instead of 9,
  and `metaspec score` refuses each of the 5 broken load profiles. The cloudspec rows of
  `scripts/acceptance.sh` compare with `check --json --batch --binding-beside` (`cloud_check`)
  and count the rules not run; the new row file
  `scripts/acceptance.d/cloudspec-check-companions.sh` counts the valid broken architectures by
  name, the 8 with a binding beside them, the profiles' architecture, their refusal and rules,
  and the rules not run in the score of every valid architecture. A finding of a rule not run
  carries `not_run: true`, an optional member of `metaspec-findings/1` and of a row of
  `metaspec-document/1` (left out when false, so no committed page changes); the findings list
  reads "not run" in its gate cell, and the rules page counts such findings in a column of its
  own, "not run on" (written only when one exists), never among the documents that break the
  rule, with the rule's gate ORed over its breaks alone; a rule only ever not run is named below
  the table (D177). A search copies beside each candidate the companions of the document it
  varies, every regular file beside it whose name is the document's stem and a dot
  (`search::space::Candidate::write_beside`), so a tool that reads a file beside a document reads
  it for every candidate too (D178). `AGENTS.md` describes the cloudspec acceptance as run (D179).
  Tests `tests/cases/check_companions.rs` on the stub `fixtures/check/stub-check-companion.sh`,
  `crates/metaspec/tests/check_companions/mod.rs` (the rules page) and a vitest of the findings
  list.

- `packs/cloudspec.yaml` draws each architecture nested (`story:cloudspec-views`): the first
  view `architecture` of both classes is `layout: nested`, so a part is drawn inside the part it
  sits `in` (or exists `per`), and a second view `layers` keeps the rows by layer with `wrap: 8`.
  No code change. On cloudspec 74a1185 the widest default scene went from 4705 px (`groups`, its
  groups drawn apart from their members) to 1070 px. The acceptance row file
  `scripts/acceptance.d/cloudspec-views.sh` adds `view:within-bound` and `view:widest-px` (every
  default scene 1600 px wide at most), `view:default-nested` (every page's default scene is
  nested), `view:nested-source` and `view:groups-nested` (every part whose architecture file names
  `in` or `per`, read with yq, is drawn inside that container in the default scene), and
  `view:layers-wrap` (every page has a `layers` scene in rows with 8 boxes a row at most).
- `metaspec-result/1` ties `beam_width` to `strategy` `beam` (`story:result-beam-width-strategy`):
  `schema/metaspec-result-1.schema.json` requires `beam_width` beside `strategy` `beam` and
  refuses it beside any other strategy or none (`if`/`then`/`else`), so
  `search::result::validate`, `read` and `write` refuse either pairing with a `result_invalid`
  issue at `/beam_width`; the format stays `metaspec-result/1`, and every recorded result still
  reads. Recorded refusals `fixtures/result/refused-beam-width-{missing,climb,enumerate}.json`;
  tests `search_result_beam_width_goes_with_strategy_beam_and_no_other` and
  `search_result_every_recorded_result_of_a_search_is_valid` (every `metaspec-result/1` file
  under `fixtures/expected/search/`).
- A manifest names more than one KPI catalogue, and the ids its tools answer that are no KPI
  (`story:pack-kpi-catalogues`). `metaspec-pack/1`, the version unchanged: `kpis.path` is one
  path or a non-empty list of paths without repeats (`manifest::Kpis::path` is a list, read like
  `blocks.field`; one path is written back as the one string, so the digests of the recorded
  quality reports do not change). The loader reads the rows of every path into `pack.kpis`, in
  order; every path must stay inside the pack, `kpi_duplicate` runs over all rows and
  `counts.kpis` is their sum. The new top-level `counts` lists ids the check or the simulation
  answers that are no KPI: `search::score::of_check` and `search::simulate::join` leave such an
  id out with its values per part (`search::score::is_count`). An id that is also a catalogue row
  gives the `pack check` warning `count_is_kpi`. A manifest that extends a pack and declares
  neither `kpis` nor `counts` inherits both. The catalogue page and the page of planned blocks name
  the first path as their source and list the rows of all. `packs/agenticspec.yaml` names
  `kpis/catalogue.yaml` and `fields/coding/kpis.yaml` and lists the 14 ids of the pack's
  `kpis/counts.yaml`. The acceptance reads every path and `counts`: `simulate:unlisted` counts ids
  in neither, `simulate:numbers` and `score:kpis` leave the count ids out, and the new rows
  `simulate:counts` and `simulate:directions` check that the score holds no count id, that
  `counts` equals the pack's `kpis/counts.yaml`, and that the two directed KPIs of the second
  catalogue read `lower`. Tests `tests/cases/pack_kpi_catalogues.rs` on scratch copies of both
  fixture packs.
- The result page draws the front and the best variant (`story:search-result-best`):
  `ResultSections` lists the `front` of a `metaspec-result/1` as its own block above the table of
  variants, its member `baseline` as the baseline row (the document as written) and each variant
  with a link to its row and its edits; a click on such a link clears the search and the state
  filter of the table, so the row it names is drawn and reached (D148); the table gains the column "front and best", where each
  variant of the front carries the mark "front" and the variant `best` names the mark "best"
  (a word with an accessible name, `role="img"`, not a colour alone). A variant whose score
  records `feasible` false reads "not feasible" there and is never marked, also when the result
  names it. The facts name `strategy` and `beam_width` when the result has them. The component
  reads `front`, `best` and `feasible` and computes no order. `ResultData` of `web/ui` gains
  `strategy`, `beam_width`, `best` and `front`, and `ScoreData` `gate_failed` and `feasible`, as
  the schemas define them; no schema changes. Hand-written results
  `fixtures/expected/search/best/beam-best.json` and `baseline-front.json`, each read by
  `search::result::read` in the gate (`search_order_the_hand_written_results_of_the_result_page_are_read`,
  D150); tests `web/ui/test/result-front.test.tsx` and `result-front-adversary.test.tsx`.
- Beam search (`story:search-beam`): `metaspec search ... --strategy beam [--beam-width N]`
  (at least 1, default 4; `metaspec_core::search::beam::beam_search`). Each round scores the
  neighbours of every member of the beam not scored yet, in ascending point order and each once,
  through `search::run::score_points`; the next beam is `search::order::front` of the round's
  candidates, cut to the width in the order of `search::rng::shuffle` on the run's stream, or,
  when no candidate of the round is feasible, the candidates `search::order::better` ranks first,
  ties in the seeded order. `search::run::stop_reason` decides after each round. The result
  writes `strategy` `beam` and `beam_width`. Tests on the 16-point grid of both fixture packs;
  recorded results `fixtures/expected/search/beam/<pack>-{seed2,invalid}.json`.
- `metaspec search` refuses `--beam-width` with any strategy other than `beam`, the default
  `enumerate` included: exit 2 and one line naming the flag and the strategy (D146).
- Hill climbing (`story:search-hill-climb`): `metaspec search ... --strategy hill_climb`
  (`metaspec_core::search::climb::hill_climb`). A neighbour of a point is one marked place one
  value up or down its range (`search::neighbours::of`, in ascending point order). Each step scores
  the neighbours of the current candidate not scored yet through `search::run::score_points`,
  orders the neighbours by `search::rng::shuffle` (a Fisher-Yates from the back) on the run's
  stream, and moves to the first that `search::order::better` ranks above the current candidate;
  `search::run::stop_reason` decides after each step. The result writes `strategy` `hill_climb`.
  Tests on a 16-point grid of both fixture packs with the stubs
  `fixtures/search/stub-check-grid.sh` and `stub-check-grid-invalid.sh`; recorded results
  `fixtures/expected/search/climb/<pack>-{seed1,seed2,invalid}.json`.
- The order of candidates (`story:search-dominance`, option A of `decision-blocker:kpi-order`):
  dominance. `metaspec_core::search::order::{dominates, better, front, rank}`: a candidate
  dominates another when every KPI with a direction is at least as good and one is better:
  its verdicts against it have no `worse` and at least one `better`, and it answers every
  KPI the other answers with a direction (a missing value cannot show it is no worse, as
  in the gate test; any other `not_ordered` KPI is left out); a feasible candidate beats an
  infeasible one, and infeasible ones rank by state `ran`, then fewer gated findings, then
  fewer failed gates; the front is the feasible candidates no other is better than, in list
  order. `schema/metaspec-result-1.schema.json` gains the optional `best` (a variant id),
  `front` (variant ids or `baseline`, unique), `strategy` (`enumerate`, `hill_climb`, `beam`;
  absent means `enumerate`) and `beam_width` (an integer of at least 1); the format stays
  `metaspec-result/1`. `search::run` writes `front` and `best` once at the end of a search, and
  `search::result::validate` (so `read` and `write`) refuses a `front` or `best` that differs from
  `order::rank` in a result that records either, with the gate test of each variant computed
  afresh rather than read from it. `spec/domains/runs.yaml` types the run members `best` and
  `front` as references to variants. The recorded results `fixtures/expected/search/<pack>.json`,
  `fixtures/expected/search/gate/<pack>-search.json` and the docs site `fixtures/expected/site`
  are re-recorded with `front` (and `best` where there is one).
- The gate test of a KPI value (`story:search-gate`): the original document is the floor. A
  variant whose check ran fails the gate of a KPI with `gate` true when its verdict against the
  baseline is `worse`, or when the baseline answered the KPI with a direction and the variant does
  not; a KPI with direction `none` never fails. `metaspec_core::search::score::{gate_failed,
  feasible, gate}`; `search::run` writes the result of `gate` into the score of each variant
  beside its verdicts. `schema/metaspec-score-1.schema.json` gains the optional `gate_failed` (the
  failed KPI ids, at least one, only when the state is `ran`) and `feasible` (true only when the
  state is `ran`, the document is valid and there is no `gate_failed`); the format stays
  `metaspec-score/1`, and the baseline's score has neither (`schema/metaspec-result-1.schema.json`
  refuses both in `baseline.score`). A baseline with no KPI values leaves the gate to validity
  alone: no KPI of a variant can then be worse than the original or missing, so `feasible` is
  whether its state is `ran` and it is valid. `search::result::validate` (and so `read` and
  `write`) recomputes `gate_failed` and `feasible` of each variant that records either with
  `score::gate` and refuses each difference by its JSON pointer; a variant that records neither
  was written before the gate test and is read as it is. The recorded results
  `fixtures/expected/search/<pack>.json` and the docs site `fixtures/expected/site` are
  re-recorded with them. Test data: the hand-written scores of `fixtures/expected/search/gate/`,
  the stub `fixtures/search/stub-check-gate.sh <pack>` and its recorded searches
  `fixtures/expected/search/gate/<pack>-search.json`.
- orgspec through score and search (`story:search-orgspec`): `packs/orgspec.yaml` gains
  `kpis.directions` (`higher`, `lower`, the words of its catalogue) and `kpis: /kpis` in the
  adapter of `check`, so `metaspec score orgspec` lists the KPI values `orgspec check --json`
  answers, each catalogue KPI with its direction and gate. The digest `metaspec trust` records
  changes with it, so orgspec asks for trust again. `scripts/record-answers.sh` takes an
  optional `--filter <jq program>`, applied to the tool's stdout before it is written and the
  only change to it (`scripts/record-answers.test.sh`). Recorded answers of two invented designs
  under `fixtures/answers/orgspec/organization/`, written with `scripts/record-answers.sh
  --filter '[.[0] | {kpis, refusals, valid, violations}]' orgspec <orgspec-dir>` (the answer of
  orgspec holds the path of the case in `file`; the filter keeps what the adapter reads), with
  their findings and score goldens. The acceptance row `scripts/acceptance.d/search-orgspec.sh` scores
  every example and searches a marked copy of one; its gaps are in the orgspec row of "Gaps per
  pack".
- The batch adapter: `schema/metaspec-pack-1.schema.json` gains the optional `batch` in
  `$defs/check_adapter` and `$defs/simulate_adapter` (`$defs/batch`: `args`, `limit`, an integer
  from 2 to 1000 and required, also bounded by `manifest::parse`, since past the length of a
  command line a whole batch fails, `at`); the format stays `metaspec-pack/1`. The digest `metaspec
  trust` records covers it, so a pack that adds it asks for trust again; a tool without it keeps
  its digest. A pack tool for a batch accepts `<tool.run> <batch.args> <path-1> ... <path-n>`
  with 1 to `limit` document paths as the last arguments, stdin closed, the pack directory as
  working directory, no network, and prints one JSON answer whose list at `at` (default: the
  whole answer) has exactly one entry per path, in the order of the paths, each in the shape the
  answer of one document has at the adapter's own `at`. Every other pointer of the adapter
  (`valid`, `findings`, `counts`, `kpis`, `per_part`, `error`) is then relative to one entry; the
  adapter's own `args` and `at` are not used. An entry with a text at `error` refuses that
  document alone. For `simulate`, whose exit code decides first, that equals one run of the
  document only when the exit code with which the tool refuses one document is listed in `exit`
  (for `check` a text at `error` refuses one run whatever its exit code). An exit code outside
  the adapter's `exit`, no list at `at` or a list of another length fails the whole run. The tool
  answers each document as it answers it alone, whatever the order or the number of documents. Only `metaspec search` uses a batch, and only when the
  manifest declares it: the baseline is one single run; the candidates are grouped up to the
  largest `limit` of the batches the search uses, never beyond the budget left, and each verb
  with a batch scores a group in one run per `limit` of it (with `--simulate`, the candidates
  whose check answered); a verb without one runs once per candidate. `--deadline` is the deadline
  of one run, a batch included: a batch over it is killed with everything it started and every
  candidate of it is listed `timed_out`, with the message `the check was killed at the time limit
  of <N> s` (or `the simulation ...`) when the time limit cut it, and no candidate after it is
  listed, nor one whose check or simulation the time limit left no run for; a failed batch lists
  every candidate of it `failed`, and the search goes on. `runs` counts each batch run once, per verb
  its batch runs, its single runs and its baseline run. The result is the same, byte for byte,
  with a batch and without one on the same document and seed, apart from `runs`.
  `metaspec_core::manifest::Batch`, `metaspec_core::adapter::{check_batch, simulate_batch}`,
  `metaspec_core::tool::{check_batch, simulate_batch}`, `metaspec_core::search::batch`. The ESS
  model `spec/domains/packs.yaml` gains `metaspec.packs.Batch`, zero or one per adapter. Stubs:
  `fixtures/search/stub-check-<pack>.sh` and `stub-simulate-<pack>.sh` gain a batch mode and
  `--starts <file>`, which counts their starts; the batches
  `fixtures/search/batch-<verb>-<pack>.yaml`; `fixtures/search/simulate-<pack>.yaml` lists the
  exit code with which its stub refuses a document in `exit`.
- `design/metaspec.md` says the decision of `architecture-decision-record:shared-search`: metaspec
  runs the search and a pack's tool scores a candidate. `search` is no verb of the manifest (the
  sentence that made it one, with a budget and a deadline passed to the tool, is gone); `simulate`
  is described as the adapter built (fields, what the tool must accept and answer, the exit code
  deciding before the error text) and `batch` as the built optional part of the `check` and
  `simulate` adapters (`story:search-batch-scoring`: `{ args, limit, at }`, `limit` 2 to 1000 as
  the schema and `manifest::parse` both hold; the group is the largest `limit` in use, never more
  than the budget left, split by each verb's own `limit`; an exit outside `exit` fails the whole
  batch; an entry's error text is a refusal; the same result as one run per candidate apart from
  `runs`, for `simulate` when the tool's refusal exit is listed in `exit`, for `check` always). L4 is
  "The tool `simulate` gives KPI values of a document from a run; the search of metaspec needs
  only L3", and agenticspec is L4. New: the section "Score and search" (`metaspec score`,
  `metaspec search` with bounded enumeration, `--strategy` as `enumerate` only), entries of
  "Neutral formats" for `metaspec-score/1`, `metaspec-result/1` (with `seed` null when nothing is
  drawn and the optional `time_limit_seconds`) and `metaspec-patch/1`, the revisions of
  `metaspec-pack/1` (`kpis.directions`, `tool.verbs.simulate`, `batch`) and `metaspec-graph/1`
  (`vary`), `--result` under "Docs", the rule that a search emits `set_field` on marked places
  only, the bullet "It scores nothing and simulates nothing" under "What metaspec does not do",
  the gaps of agenticspec (no batch verb, its own search stays, one KPI catalogue named per
  manifest: draft `story:pack-kpi-catalogues`) and of cloudspec (its own search stays, its runs
  are `story:cloudspec-runs`), build-order wave 7 and the statements of wave 3 about
  `ResultSections` brought to what was built, and the section "Decided: shared search": the two
  forms of `vary`, a marked `block`, candidates in a scratch directory, the seeded draw (a partial
  forward Fisher-Yates), the stop reasons by precedence, the batch contract and the words of a
  direction per pack. The row of orgspec and the paragraphs of the strategy stories are written by
  their own stories. Prose only: no code, schema, manifest or script changed.
- The simulate adapter: `schema/metaspec-pack-1.schema.json` gains the optional verb
  `tool.verbs.simulate` (`$defs/simulate_adapter`, with `$defs/kpi_map`); the format stays
  `metaspec-pack/1`, and a manifest with `simulate` has `check`. metaspec runs `<tool.run> <args>
  <document>` in the pack directory, stdin closed, under the deadline of a run, and reads stdout
  as JSON: `args`, `exit`, `at`, `error` and `valid` as in the check adapter, except that the exit
  code decides first: an exit outside `exit` is a failed run, with the text at `error` as its
  message when the answer has one, and only with an exit in `exit` does that text refuse the
  document (`valid` false refuses it too). `kpis: { at, value }` is a mapping from a KPI id to a
  number, read as it is, or to an object with the number at `value` (required in the answer),
  `per_part: { at, value }` a mapping from a part name to such a mapping. A value that is no
  number fails the run. A value per part of a KPI id the simulation answered no value of the
  document for is dropped.
  A pack tool for this verb takes one document path as its last argument, fixed arguments in
  `args` (a profile inside the pack, a fixed seed), answers JSON on stdout by the KPI ids of the
  pack catalogue (an id the catalogue does not list is reported with direction none, not
  refused) and is deterministic for one document. A manifest with `simulate` is level L4; the
  digest `metaspec trust` records covers the verb, so a pack that adds it asks for trust again.
  `metaspec score ... --simulate` takes the KPI values from the simulation as well: it runs after
  the check answered, a KPI id both answered takes the simulated value, validity and findings
  still come from the check. `metaspec search ... --simulate` scores the baseline and every
  candidate so, one `check` run and one `simulate` run each in `runs`; without the flag a search
  never runs `simulate`. A simulation that did not answer leaves the score in its state
  (`timed_out`, `refused`, `failed`) with the check's validity, gated count and findings and no
  KPI values; a candidate so is never ordered against the baseline. A manifest without
  `simulate` refuses the flag with exit 1. `schema/metaspec-score-1.schema.json` gains the
  optional `source` (`check` or `simulate`) and `per_part` (part name to number) of each KPI, and
  takes the check's validity, gated count and findings, all three or none, beside the states
  `timed_out`, `refused` and `failed`; the format stays `metaspec-score/1`.
  `metaspec_core::search::simulate` (`score`, `join`), `metaspec_core::tool::simulate`,
  `metaspec_core::adapter::simulate`, `Options::simulate`. `packs/agenticspec.yaml` declares
  `simulate` as `agenticspec sim score` (agenticspec main d34ea91 or later; exit 0 answered, 3
  refused, 1 and 2 failed), and `scripts/acceptance.d/search-simulate.sh` checks its KPI values.
  Stubs: `fixtures/search/stub-simulate-<pack>.sh`, `stub-simulate-slow-harbor.sh` and the
  adapters `fixtures/search/simulate-<pack>.yaml`.
- `metaspec docs build ... --result <FILE>` (repeatable, one per document) gives the build a
  search result, `metaspec-result/1`, validated as `metaspec search` writes it. It must name a
  pack of the site, a `parts-links/1` document of that pack, and the digest of the document as
  read, and each of its scores (the baseline's and every variant's) must name that pack and
  document; a result for another pack or document, an invalid result, a score of another pack or
  document, a digest that differs or a second result of one document refuses the build with
  exit 1, naming the file. The page of that
  document draws the section "Run" also when the manifest declares neither `simulate` nor
  `search`; its `ResultSections` data is `{result, units, written}`: the result as given, the
  unit of the catalogue row of each KPI it names, and the value as written of each marked place.
  `ResultSections` draws the baseline (state, validity, gated findings, KPI values with unit and
  direction), the seed, the budget, the number of tool runs, why the search stopped in one
  sentence per `stop.reason`, and one row per variant: id, its edits as lines
  (`<subject> <path>: <as written> -> <value>`), state, validity, gated findings and KPI values
  with the verdict the result records (better, worse, same, not ordered); it computes no
  comparison. A variant whose check did not run shows its state and its message, no values.
  A KPI value is an integer as is, else 4 significant digits with trailing zeros cut; the empty
  KPI id is named `(empty id)`; a KPI id that names a member of a JavaScript object's prototype
  (`constructor`, `__proto__`) is a plain id. Rows sort by each column, a variant without a value
  last in both directions, and the search, the state filter and the order are kept in the
  address; a state of the address that no variant has is dropped. `ResultData` of `web/ui` follows `metaspec-result/1`. `task check:docs` gives each
  fixture pack's recorded result `fixtures/expected/search/<pack>.json`, and the committed site
  holds them; the hand-written results of `fixtures/expected/search/page/` are one result with
  a better, a worse and a failed variant and one result per stop reason.
  `metaspec_core::search::result::digest` is the digest a result names, used by the search and
  the docs build. The tests of the committed site and `scripts/acceptance.sh` give the build the
  same recorded results. The two tests of the pack words with a field alias each use a scratch
  directory of their own; they shared one, and nextest runs them at once. The two bad-usage tests
  of `docs build` and `score` take scratch names of their own test.
- `metaspec search <NAME | --manifest FILE> --pack <DIR> <DOCUMENT> [--strategy enumerate]
  [--budget N] [--time-limit SECONDS] [--deadline SECONDS] [--seed N] [--out FILE]` searches the
  marked values of one `parts-links/1` document and writes `metaspec-result/1` to `--out` or
  stdout, validated first. It scores the original document (the baseline), then the candidates of
  its space, each by one `check` run of the pack's tool on the candidate written under
  `<state>/search/`; the original is not changed. Bounded enumeration takes the points from 1 up
  and draws nothing when they fit `--budget` (default 50, at least 1); when there are more, it
  scores `--budget` of them drawn without repeat by a partial Fisher-Yates from the front over the
  point numbers, `metaspec_core::search::rng::Sample` (for k from 0, draw r, j = k + r mod (n - k),
  swap the items k and j of the virtual list whose item i is point i + 1, score item k), in the
  memory and the draws of the points it scores, so a space too wide to list is searched within
  its budget. The stream is SplitMix64 with the state set to `--seed` (default 0); one stream
  serves a whole run, so one seed on one document gives one result byte for byte. A space of more
  points than a 64-bit number holds is refused. A run's deadline is the smaller of `--deadline`
  (default 30 seconds) and the time left of `--time-limit` (default 300 seconds, the whole
  search); a run over it is killed with everything it started and its candidate listed as
  `timed_out`, with the message `the check was killed at the time limit of <N> s` when the time
  limit cut it, so a search stopped by its time limit writes the same bytes each time; a refused
  or failed check is listed in its state; neither stops the search. Every scored candidate is a
  variant (`v1` up in the order scored, its `set_field` edits and its score with verdicts against
  the baseline); no `best` and no `front`. The result records `seed` (null when nothing is drawn),
  `budget`, `deadline_seconds`, `time_limit_seconds`, `runs` (one per candidate and one for the
  baseline) and `stop`. Exit 0 when a result is written, 1 when the pack is refused, its tool is
  not trusted, its manifest has no `check` adapter, the document is no `parts-links/1` document
  of the pack or has no marked place, or its space is too large to number, 2 on bad usage.
  `metaspec-result/1` gains the optional member `time_limit_seconds` (an integer of at least 1),
  the wall clock of the whole search; the format stays `metaspec-result/1` and a result without
  it stays valid.
  `metaspec_core::search::run`: `score_points(run, points)` scores a list of points in order
  under the budget and the time limit, every strategy's one scoring path;
  `stop_reason(deadline_hit, scored, budget, moved, unscored)` gives the stop reason by its
  precedence, `deadline`, then `budget`, then `no_better_neighbour` (no move, points left), then
  `exhausted` (no point left), else none; `StopReason` writes the four words of the schema's
  `stop.reason`. Bounded enumeration scores one point per step and asks `stop_reason` after each;
  it never writes `no_better_neighbour`.
  A run of a pack's tool (`score`, `render`, `docs build`, `search`) that exits by itself has
  what it started and left in its process group killed, and its output is read no longer than up
  to its deadline (at least 50 ms after the exit): a process that left the group and holds the
  output open no longer holds the run.
  The tests run on both fixture packs with the stubs `fixtures/search/stub-check-harbor.sh`,
  `stub-check-orchard.sh` and `stub-check-slow-harbor.sh` (it sleeps 10 seconds when a marked
  value is at the top of its range, then answers as the pack's stub) as `tool.run` of a copy of
  the fixture manifest; the results with seed 7 are committed as
  `fixtures/expected/search/<pack>.json`, and the built binary writes the same bytes with
  `--out`. Stubs and results are invented.
- `metaspec score <NAME | --manifest FILE> --pack <DIR> <DOCUMENT> [--json] [--deadline
  SECONDS]` scores one document, a path inside the pack (refused, exit 2, when it leaves it,
  links followed): the check of the pack's tool, run only for a trusted pack, as `render` runs
  it. New format `metaspec-score/1` (`schema/metaspec-score-1.schema.json`): `state` (the check
  states `ran`, `no_tool`, `no_check`, `not_trusted`, `timed_out`, `refused`, `failed`), and for
  `ran` `valid`, `gated` (the number of gated findings), `findings` (`metaspec-findings/1`) and
  `kpis`, one entry per KPI value the check answered, in id order, with `id` (any key the
  findings take, the empty one included), `value`,
  `direction` (`higher`, `lower` or `none`) and `gate` (the catalogue row's; shown, not tested);
  any other state has `message`. Exit 0 when scored, 1 when the pack is refused or the check did
  not answer (its state printed), 2 on bad usage. The direction is the catalogue row's
  `direction` word in the new optional manifest property `kpis.directions`, `{ higher: [words],
  lower: [words] }`, of `schema/metaspec-pack-1.schema.json` (the format stays
  `metaspec-pack/1`); without it the words are `higher_is_better` and `lower_is_better`, those of
  metaspec's catalogue. A word in neither list, and a KPI id the catalogue has no row of, is
  `none`; a word in both lists, and a blank word (whitespace only), refuses the manifest
  (`manifest_invalid`).
  `packs/agenticspec.yaml` and both fixture manifests read `directions: { higher: [higher],
  lower: [lower] }`. `metaspec_core::search::score::compare(reference, candidate)` gives one
  verdict per KPI id of either score: `better`, `worse` or `same` in the KPI's direction, and
  `not_ordered` for direction `none`, a KPI in one score only or two different directions; two
  integers are compared exactly, any other values as f64.
  `scripts/replay-answers.sh` prints a recorded answer of `fixtures/answers/` and exits with its
  code, so the tests score the recorded agenticspec cases (committed
  `fixtures/answers/agenticspec/architecture/<case>.score.json`) without its tool; the
  acceptance row file `scripts/acceptance.d/search-score.sh` scores every architecture of an
  agenticspec checkout against `agenticspec sim check --json` and its catalogue's directions; an
  answer that is no JSON object, or a catalogue that cannot be read, fails its rows with a message
  and does not stop the acceptance.
- New format `metaspec-result/1` (`schema/metaspec-result-1.schema.json`), the result of a
  search: `format`, `pack`, `document` (the path inside the pack), `digest` (`sha256:` of the
  document as read), `verb` (`search`), `baseline` (`{ score }`, a `metaspec-score/1` without
  verdicts), `seed` (an integer or null), `budget`, `deadline_seconds`, `runs` (the tool runs the
  search used), `variants` (`{ id, edits, score }`, ids `v1`, `v2`, ... in evaluation order;
  `edits` a `metaspec-patch/1` from the original document, `score` a `metaspec-score/1` with its
  `verdicts` when its check ran; a candidate whose check did not run, an unscored one, has a
  complete `metaspec-score/1` in that state: `state`, `message`, `pack` and `document`, no values
  and no verdicts), `trace` (`{ eval, variant }` in evaluation order) and `stop`
  (`{ reason, evaluated }`, reason `deadline`, `budget`, `no_better_neighbour` or `exhausted`).
  New format `metaspec-patch/1` (`schema/metaspec-patch-1.schema.json`): `{ format, edits }`, an
  edit tagged by `op`, one of `add_part`, `remove_part`, `set_field`, `add_link`, `remove_link`,
  `move`, `mark`, `unmark`, `set_border` and `pack_verb`, with the members of
  `metaspec.drafts.Edit`; a subject is `part:<name>`, `link:<id>` or `document`, a path joins keys
  with `.` and writes list positions as numbers; a `set_field` on a marked place sets its `value`
  and keeps its `vary`. `metaspec-score/1` gains the optional property `verdicts`, a mapping from
  a KPI id to `better`, `worse`, `same` or `not_ordered` (`search::score::compare` against the
  baseline), only for a score whose state is `ran`; the format stays `metaspec-score/1`.
  `metaspec_core::search::result` reads and writes a result and validates it, each patch, each
  score and its findings against their schemas first; then it refuses an integer member written
  with a fraction or an exponent (`3.0`, `1e20`, `-0.0`, which a JSON Schema `integer` admits), a
  variant whose id is not `v<n>` at place n (the first such), and a verdict of a variant whose
  check ran that `compare` against the baseline does not give (missing, extra or different); an
  issue names the member it refuses by its JSON pointer. No
  command writes a result yet. The recorded files `fixtures/result/valid-search.json` and
  `fixtures/result/refused-*.json` (one per refusal) are invented.
- The two forms of `vary` are pinned: `$defs/marker.vary` of `schema/metaspec-graph-1.schema.json`
  is `oneOf` a non-empty list of values of any JSON type, or a mapping of `min`, `max` and
  optionally `step`, each a number, or each a text of a number and the same unit suffix (`2`,
  `0.5`, `3s`); the format stays `metaspec-graph/1`. The range of a mapping is `min`,
  `min + step`, ... up to `max` (`step` above 0, a text `step` of zero refused by the schema too,
  `min` not above `max`, a compound unit not read), counted exactly in decimal: integers beyond
  2^53 stay exact, a large `min` reaches `max`, `1e-6` has 6 decimals, and no text is written
  `-0`. A value equal to `min` or `max` is written as that bound is (`1s`, not `1.0s`). Without
  `step` the step is 1 in the unit of `min` (`1` for a number, `1s` for `2s`): decision D96, since
  the story said `{min, max, step}` and real documents write `{ min: 2, max: 8 }`. The original
  `value` is always in the range: inserted before the first greater entry when it and every
  entry are numbers, else appended. Two values are the same when they are equal numbers, or texts
  with an equal number and the same unit (`1s` and `1.0s`); a list keeps each value once. A
  mapping gives at most 100000 values, the original value included; a mapping of exactly `value`
  and `vary` whose `vary` is in neither form, or over that bound, is no marker: the reader leaves
  it as the field it is. A marked place
  in a field `blocks.field` lists (`block: { value, vary }` by default) is a marker with that
  field as its path, and its value is that field's word in listed order: a marked first field
  wins over a plain second; a marker whose value is an empty text, and a malformed one, is passed
  over to the next listed field. `metaspec_core::search::space::Space` reads the candidate space
  of a document: its places in document order (parts, then links, then the document), each
  `{ subject, path, value, range }` with `subject` `part:<name>`, `link:<id>` or `document`; the
  `ignored` places with the reason (a malformed `vary`; a `{ value, vary }` in a link's `from`,
  `to` or `carries`, which make its id; a second place whose path is taken, as a key with `.`
  writes the path of a nested key: `path already taken`); `size()`, the product of the range
  lengths, saturating;
  `point(n)`, point 0 every place at its original value and points 1 upward the other
  combinations in odometer order, the last place fastest; and `candidate(n)`, the document with
  each place set, `vary` kept, and its `set_field` edits from the original as a
  `metaspec-patch/1`. `Candidate::write` writes a candidate as YAML under the file name of the
  original into a new directory under `<state>/search/` (`$XDG_STATE_HOME/metaspec/search/`),
  removed when it is dropped; comments of the original are not kept. No command reads a space
  yet; `fixtures/expected/space/<pack>.json` holds the space of each fixture pack's marked
  document, for the tests.
- `--deadline` of `score`, `render`, `docs build`, `quality kpis` and `quality spec`: a number of
  seconds too large for a duration (above 18446744073709551615) is bad usage, exit 2, where
  `render`, `docs build` and the quality commands panicked before.
- Focus pages: per document of a `parts-links/1` class, one page per part with the part, every
  part one link away in either direction and the links among them, drawn in the layout of the
  document's first view (no selection, hubs or collapse), with the findings that drawing marks,
  numbered as on the document's page. A focus page's file name is the part's id made safe for a
  file (a leading `_` replaced, cut to 100 bytes, `-<n>` on a repeat ignoring case and on `index`,
  `readme` and `focus`). `metaspec render` writes
  `<class>/<stem>/focus/<name>.html` (data `metaspec-document/1` of the neighbourhood) and prints
  the number of focus pages; the docs site writes pages of the new kind `focus`
  (`metaspec-page/1`), outside the sidebar. Each part in the table of parts of a document page
  links its focus page, and so does the box of a part in a drawing: `metaspec-scene/1` gains the
  optional `focus` of a box, set by the page writer (a path on the static page, a route on the
  docs site, where `GraphView` links it); the layout writes none, so committed scenes keep their
  bytes. A document page changes by these links only. A class may say `focus:
  false` (none) or `focus: { min_links: <n> }` (only a part with n links or more)
  (`metaspec-pack/1`; a `records/1` class takes none). `site::rel` no longer treats the last part
  of the target as a directory. The acceptance counts document pages at `<class>/<stem>.html` and
  adds a row `focus:pages` per pack. In `spec/`, `DocumentClass` has `focus`.
- The manifest names which part field carries the block word: `blocks.field`, one field name or
  an ordered list without repeats (`metaspec-pack/1` stays the format; without it the list is
  `[block]`, so every pack that does not write it keeps its graphs, pages and words). A part's
  word is that of the first listed field it has as a text, a number or a boolean; a field with a
  mapping, a list or an empty text is passed over (also `block: ""` under the default list, which
  read as the block `""` before), a part with none has no block, and `blocks.aliases` maps the
  word as before. A view's `where` reads a listed field's raw word, not its block, and still
  refuses the key `block`. The graph schema and `spec/` say which key `Part.fields` leaves out. `field: []` and a repeated name are refused (`manifest_invalid` at
  `/blocks/field`). The key `block` stays out of a part's fields when it is listed; every other
  listed field stays in them, `kind` also in `Part.kind`. `graph::read_with_aliases` takes the
  field list (`Blocks::fields()`) before the alias map; `graph::read` is unchanged. `field` is
  inherited with `blocks`. `packs/cloudspec.yaml` reads `[block, kind]` and maps each kind of
  cloudspec's `format.json` to its block (`service`, `process`, `agent`, `frontend`, `snippet`,
  `ess_system` to `workloads`, `volume` to `resources`, and for cloudspec format 2 `human` and
  `remote_agent` to `actors`, `endpoint` to `edge`, the block of its parent `endpoints`); six
  acceptance rows (`field:*`) check the declaration, the manifest, the mapping against
  `format.json` (its `blocks.<block>.kinds` and, in format 2, its map `kinds`), and parts read
  through `kind` on a page built from a copy without `block`. The `aliases:*` and `field:*` rows
  read a part's word through `blocks.field`, so they hold on cloudspec checkouts of format 1 and 2. In `spec/`, `Pack` has `block_field`. New
  baselines: `fixtures/expected/<pack>/words.txt` and `fixtures/expected/<pack>/graphs/`.
- A view may say `layout: matrix` with `targets: { in_degree: <n>, parts: [<id>] }`
  (`metaspec-pack/1`; without `targets` it takes `in_degree: 3`): the targets are the columns,
  the shown parts that link to one of them the rows, grouped by block, and a cell holds the
  sorted names of the links from its row to its column. Every other shown part and link is
  listed below it. It reads what the view shows after selection and the roll-up: a collapsed
  region's or a group's box is a row, a column or a listed part whose head links the view of
  its parts, a rolled-up link counts once toward `in_degree`, is named `<name> ×<n>` and gives
  its cell a `count`. `metaspec-scene/1` gains `matrix` (`targets`, `callers`, `cells`, `parts`,
  `links`, `marks`), written only for a matrix, whose scene has no coordinates; a finding is
  marked on its head, in its cell or on its listed row (a finding on a name no part has: on the
  listed rows of the links naming it), and the list of findings counts the
  matrix among the views that draw it (`Scene::marked`). The static page draws a table with
  sticky heads, its CSS only on a page with a matrix, and the docs site's `GraphView` the same
  table (`MatrixTable`). A matrix ignores `hubs` and `wrap` (no view `<id>/edges`); `metaspec
  pack check` warns `view_hubs_matrix`, `view_wrap_matrix`, and `view_targets_not_matrix` for
  `targets` on another layout; for a matrix it warns no `view_group_hub`, and hub parts count
  toward `view_region_edges`. In `spec/`, `Layout` has `matrix` and `View` the field
  `targets`. The harbor fixture has the view `berths`, the orchard fixture the view `reach`.
  Scenes, pages and sites without a matrix keep their bytes.
- A view selects parts by a field and links by a name prefix (`metaspec-pack/1`): `where: {
  <field>: [<values>] }` shows a part when each field holds a scalar whose text is one of its
  values (a part without the field is not selected; the key `block` is refused, `blocks` selects
  by block, and with `blocks` both hold), and a `carries` entry that ends in `*` selects every
  link whose name starts with the text before it (`store.*`). A `carries` entry may now be any
  text, so a name with a dot is listed exactly. A link is shown when its name is selected and
  both its ends are shown, as before. Selection happens before collapse, groups, the roll-up,
  hubs and wrap, and the views made of a view (`<id>/edges`, `<id>/<region>`, `<id>/<box id>`)
  keep its selectors (`ViewSpec::where`), so a region's view draws its selected parts only.
  `metaspec_core::manifest::carries_selects` and `where_selects` decide it for the layout and for
  the region warnings of `metaspec pack check`; `view_unknown_collapse` says when a listed
  region is left out by the view's `where`. `metaspec pack words` lists no pattern as a link
  word. The harbor fixture's `marina` has a part field `basin` and the view `north`. Scenes,
  pages and sites of views without selectors keep their bytes.
- A view of layout `rows` may say `wrap: <n>` (`metaspec-pack/1`, an integer of 2 or more): a
  band of more than `n` boxes is drawn in rows of at most `n` boxes, the boxes in the order the
  links first name them, then the document's, cut into consecutive rows before the barycentre
  sweeps. Every band wraps, hubs and names no part has included. Each row is a row of the layout
  with a label row between it and the next, so edges and labels take the routing that exists;
  each row of a band that wrapped is a `Band` titled `<title> (<k>/<m>)` (`metaspec-scene/1` does
  not change). `ViewSpec::wrap` is shared by the views made of a view (`<id>/edges`,
  `<id>/<region>`, `<id>/<box id>`); the implicit view has none. `metaspec pack check` warns
  `view_wrap_nested` for `wrap` on a view of layout `nested`, which ignores it. The harbor
  fixture has the view `wrapped`. Scenes, pages and sites of views without `wrap` keep their
  bytes.
- A view may draw the parts of a block that sit in no region as one box: `collapse: { groups:
  [{ block: <block>, by: <field> }, { block: <block> }] }`, alone or beside `blocks`
  (`metaspec-pack/1`: `blocks` is optional in the object form, one of the two keys is required;
  the same block twice in `groups` is refused). A group is the shown parts of its block that sit
  `in` no shown part, that no shown part sits `in`, that have no shown `per` host and that
  `hubs.parts` and `hubs.blocks` do not name; one box per value of the part field `by` (a scalar;
  none, a list, a mapping or an empty text is the box `<block>=`, titled `<block> (no <by>)`), or
  one box per block. A group of one part stays a plain part. The box id is `<block>` or
  `<block>=<value>` (`#2` after it when a part, a name no part has or another box has the id); a
  group whose id is `edges` is never made. Its links roll up as for a collapsed region (one
  roll-up: `metaspec_layout::Region` has the box id, the group's block and an optional `part`, and
  the fold draws a group box as a part), an `in_degree` hub is judged after the roll-up, and the
  view `<id>/<box id>` (`ViewSpec::group`, the member ids) draws the members. The view `<id>/edges`
  keeps its view's groups (`ViewSpec::apart`). `metaspec-scene/1`: a group box's `collapsed` has
  `members` and `by` (`{ field, value }`). `metaspec pack check` names a `by` no part of the block
  has (`view_unknown_group_field`), a block in `hubs.blocks` and `groups` (`view_group_hub`), an
  unknown or alias block (`view_unknown_block`, `view_alias_block`) and a group named `edges`
  (`view_region_edges`). Pages and the docs site say groups in a sentence of their own. The harbor
  fixture has the document `marina` and the view `fleets`. Scenes, pages and sites without groups
  keep their bytes.
- A view id stands in an HTML id, a fragment, an `aria-labelledby` token and an SVG prefix as its
  key: each byte outside `[A-Za-z0-9_/-]` is `~` and two lowercase hex digits (`~7e` for `~`), in
  the static page (`metaspec_layout::svg::view_key`, `view_prefix`) and in the docs site's
  components (`viewKey` of `@beyond10x/metaspec-ui`). Ids of those characters keep their bytes; a
  group view whose value holds `=`, `.`, a space or `#` gets an escaped anchor, so two such views
  never share an id and every SVG reference is one token. A group box takes `#2` when its id is a
  part id a finding names that no part has (`metaspec_layout::views_of_checked` gives the views of
  a document with its findings). The docs site pairs a view with its `<id>/edges` switch only when
  the layout made that view as its edges view (`SceneView::edges_of`, not serialized), so a group
  value `x/edges` is no switch. `metaspec pack check` looks up a group's `by` on an alias's
  target block: an alias word whose block has the field is `view_alias_block` only.
- A manifest that `extends` a pack may leave out `blocks`, `kpis` and `tool`: each is the base
  pack's, whole (`blocks.aliases` included, the alias target check against the base's blocks), its
  paths read in the base pack's directory, which the new flag `--base-pack <DIR>` of `pack check`,
  `pack words`, `trust`, `render` and `docs build` of one pack gives. A section the manifest writes
  is its own, whole; `documents` and `presentation` are never inherited. `schema/
  metaspec-pack-1.schema.json` no longer requires `blocks`; the loader refuses a manifest without
  `extends` and without `blocks` (`manifest_invalid`) as before, and `Manifest::blocks` is now an
  `Option` (`Manifest::blocks()` reads it). A manifest that leaves out `blocks` and has no
  `--base-pack` is refused (`base_pack_missing`); one that writes its own `blocks` loads as before
  without `--base-pack` and inherits its omitted `kpis` and `tool` only with it. A base that itself
  extends a pack refuses a manifest that inherits a section (`extends_chain`); `--base-pack` given
  to a manifest without `extends` is a warning (`base_pack_unused`). A base that cannot be read refuses a manifest that leaves out `blocks` (for one with its own blocks it
  stays a warning). Every path stays inside its own pack, and with a base in play a refused path
  names its pack. An inherited tool runs in the base pack's directory and gets the extending
  pack's document by its whole path. Its digest is that of the base's tool section with the
  canonical base directory (`Tool::base_dir`, set by `inherit`, never read from a manifest), recorded
  for the extending pack's directory: a changed base tool or another `--base-pack` is untrusted
  until trusted again, and `metaspec trust` prints the base directory and needs `--base-pack` only
  for an inherited tool. A tool program that resolves, links followed, outside its tool root (the
  pack's own directory or the base's) is not run: the check is `failed`, naming the pack, also for
  a pack without `extends`. A
  docs page of an inherited section names no source file. `metaspec_core::pack` has `inherit`,
  `load_extending`, `base_manifest`, `BaseArgs`, `Base`, `Inherited`, and `Pack` the field `base` and
  `blocks_root()`, `kpis_root()` and `tool_root()`; `extends_issues` is gone (its warnings come
  from `load_extending`). Fixtures: an invented base pack and a pack that extends it under
  `fixtures/extends/`, the base's tool a POSIX sh stub; tests `inherit_<case>`. The acceptance has
  two cloudspec rows through a manifest of its run that extends cloudspec: the graph of
  `groups.yaml` and the findings of `journeys.yaml` equal those of `packs/cloudspec.yaml`. Pages of
  packs without `extends` are unchanged.
- A view may draw regions collapsed: `collapse: [<part id>]`, `collapse: all` (every region that
  sits in no shown region) or `collapse: { blocks: [<block>] }` (every region whose block, after
  `blocks.aliases`, is listed), optional (`metaspec-pack/1`). A region is a shown part that a
  shown part sits `in`; a region inside a collapsed region is inside its box. A collapsed region
  is one box, not a container, whose text adds `<n> parts inside` and, when it has, `<m>
  findings inside`. A link from or to a part inside it (or the region) is drawn from or to the
  box; the links with the same two ends drawn and one name are one edge, id
  `<from>-><to>:<name>` of the ends drawn, with `count` and `links` (the ids it stands for) and
  the label `<name> ×<n>` from two links on. A link between two parts of one region is drawn
  only in the region's view. Each collapsed region of a document adds, after its view (and its
  `<id>/edges`), the view `<id>/<region>` (title `<title>: region <region>`), the same view
  without `collapse` and `hubs` that shows the region and the parts inside it; the box links it
  (`<a href="#view-<id>/<region>">` on the static page, in `GraphView` on the docs site). A
  finding on a part inside, or on a link between two of the region's parts, is counted on the
  box (`collapsed.findings`) and marked in the region's view; a finding on a link the box rolls
  up is a mark on the rolled-up edge. `metaspec-scene/1` takes a box's `collapsed` (`parts`,
  `view`, `findings`) and an edge's `count` and `links`, written only when the view collapses a
  region, so a scene, a page and a site of a pack without `collapse` are the same bytes as before
  (held for the three real packs). A block of `collapse.blocks` the blocks do not have is a
  `view_unknown_block` warning. In `spec/`, `View` has the field `collapse`
  (`metaspec.documents.Collapse`). The fixture pack harbor has the view `quays` with `collapse:
  { blocks: [quay] }`, and its plan `cove` a second link from the skiff to the other berth of its
  quay, so a fixture scene rolls two links into one (`moors at ×2`). A rolled-up link to a hub is
  a badge with the same `count`, `links` and `×<n>` label, and the marks of the findings of its
  links (`metaspec-scene/1`: a badge's `count` and `links`); whether a view has its `<id>/edges`
  is decided on the links after the roll-up, as the drawing decides it. A part whose id is
  `edges` is never collapsed, with or without hubs (its view would take the id `<id>/edges`);
  `metaspec pack check` names it, `view_region_edges`. An id of `collapse: [...]` that is a region
  of no document of the class (no part has it, or parts are only `per` it) is a
  `view_unknown_collapse` warning.
- A manifest may say which block a part's block word stands for: `blocks.aliases: { <word>:
  <block> }`, optional; the format stays `metaspec-pack/1`. The graph of a document's page
  (`graph::read_with_aliases`, called where the docs read a document) carries the block of an
  aliased word; `graph::read` applies no alias. A value that is no block of the pack, or a key
  that is a block of the pack or a block's domain before `strip_prefix`, refuses the manifest
  with `manifest_invalid` (subject `alias:<word>`, now named in the subject description of
  `metaspec-pack-check/1`, beside `extends:<pack>`, which it lacked). A key named in a view's
  `blocks` or `hubs.blocks` is the warning `view_alias_block`, in a family's `blocks`
  `family_alias_block`, each "<word> is an alias of <block>; name <block>", in place of
  `view_unknown_block` and `family_unknown_block`. `metaspec pack words` lists the keys as
  block words, so the vocabulary check sees them. A word with no alias and no block stays in
  the group of a block the pack does not have. In `spec/`, `Pack` has the field `block_aliases`. `packs/cloudspec.yaml`
  declares `aliases: { group: architecture, node_pool: infrastructure, endpoints: edge }`, and
  `scripts/acceptance.sh` has the rows `aliases:aliased` (every part of
  `architectures/groups.yaml`, `node-pools.yaml` and `l4-media.yaml` whose word is an alias has
  the aliased block on its page) and `aliases:kept` (every part of an architecture whose word is
  neither an alias nor a block of `metaspec pack check --json` keeps its word).
- `packs/cloudspec.yaml`: the verb `check` reads `warnings` of `cloudspec check --json` as a
  second finding list, mapped as `violations` and with `gate: false`, so the page of a document
  shows its warnings and stays valid. `scripts/acceptance.sh` compares the rule ids of each
  cloudspec page and the findings drawn on its parts and links with `violations` and `warnings`
  together, and has the rows `journeys:warnings`, `journeys:gated` and `journeys:valid` for the
  page of `architectures/journeys.yaml`, read from `cloudspec check --json` at run time
  (cloudspec 6259dce or later).
- `scripts/check-spec-conform.sh` looks for a warning of `ess specify validate` without the
  dispatcher's note, which names the path of the checkout: a checkout whose path holds the word
  "warning" no longer fails `check:spec`. `scripts/check-spec-conform.test.sh` holds that case
  and a warning of ess still reported, with a stub `ess`.

- A view may draw hubs apart: `hubs: { in_degree: <N> }` (each shown part with at least N incoming
  links the view shows), `hubs: { parts: [<id>] }` and `hubs: { blocks: [<block>] }`, one key or
  more, a list with one entry or more (`metaspec-pack/1`). A hub is drawn once: `rows` puts it in a
  band of its own, `hubs`, at the bottom; `nested` starts a row of the hubs no part contains after
  the other parts and leaves a contained hub in its container. Each link to a hub from a part that
  is no hub (or a name no part has) is a badge `→ <hub> · <link>` inside its caller's box, below
  its text, and not an edge; a caller drawn inside its `per` host carries its badges in its own
  box. Links between hubs and links out of a hub stay edges. A finding on such a link is a mark on
  the badge and drawn in that view. A view with hubs that elides a link of a document is followed,
  for that document, by the view `<id>/edges` (SVG ids `v-<id>.edges-…`, apart from any declared
  view), the same view with every link an edge: two views on the static page (no script), one view
  with a switch on the docs site (`GraphSwitch` of `@beyond10x/metaspec-ui`, data `{views:
  [<scene>, <scene>]}`, `metaspec-page/1`). `metaspec-scene/1` takes `badges` (`id`, `from`, `to`,
  `carries`, `label`, `at`, `added_by`, `findings`, `title`) and a box's `hub`, both written only
  when there is one, so a scene, a page and a site of a pack without hubs are the same bytes as
  before (held for the three real packs). A block of `hubs.blocks` the blocks do not have is a
  `view_unknown_block` warning. In `spec/`, `View` has the field `hubs`
  (`metaspec.documents.Hubs`). The fixture view of orchard says `hubs: { in_degree: 3 }`; its
  document has a part with three incoming links, two of them from one caller, and a finding on one
  of them.
- `packs/cloudspec.yaml`: metaspec knows cloudspec, at levels L0, L2 and L3. Blocks from
  `blocks` (prefix `cloud.`), two classes of `parts-links/1` documents contained by `in` and
  `per`, `architecture` (`architectures/*.yaml`) and `broken-architecture`
  (`architectures/broken/*.yaml`), and the verb `check` (`cloudspec check --json`: `valid`,
  `kpis` as the counts per rule, `violations` as findings, a subject with `->` a link, one that
  names no part or link the document). No `kpis:` until cloudspec has a KPI catalogue.
- A document class takes `exclude: [<glob>]` (`metaspec-pack/1`): a file its `paths` match and
  an `exclude` glob matches is not read. A glob is matched against the whole path in the pack,
  and `*` does not cross a slash; like `paths` it stays inside the pack (`path_leaves_pack`). The
  page of the class says `read from <paths> except <exclude>`; a class without `exclude` reads
  and says what it did before. In `spec/`, `DocumentClass` has the field `exclude`. An exclude
  written with `./` names what it names without it. An exclude that matches no file the paths
  match is a warning, `exclude_matches_nothing`; a class whose exclude leaves out every file
  says so in its `class_empty` warning.
- The adapter maps a link subject without `carries`, `<from>-><to>:` (how a tool writes the
  empty text), to the graph's link without `carries`, `<from>-><to>:?`, so the finding is on that
  link and no longer on the document. A subject that names a link with `carries` maps as before.
- `scripts/acceptance.sh <orgspec-dir> <agenticspec-dir> <cloudspec-dir>` takes cloudspec as the
  third real pack: its level, blocks (the domains of `blocks/system.yaml` and of `ess specify
  compile`), layers and documents (the files `cloudspec check --json` reads as an architecture)
  against metaspec's counts, one page per architecture and per broken architecture, the rule ids
  of each page against `cloudspec check --json`, every finding on a part or link of the
  document drawn with its rule and subject, the parts and links of each graph equal to those
  `cloudspec check --json` counts, its docs site (a pack without a KPI catalogue has
  no KPI rows) and the site of the three real packs, and its words in the vocabulary check.
- `scripts/check-vocabulary.sh` leaves out the words of ESS's compiled model as it leaves out
  those of metaspec's schemas: a field name of a declaration of `ess specify compile --format
  json` of the fixture packs' blocks (a key without a dot below a qualified name, such as a
  domain or an entity) is a word of the format metaspec reads, not a pack's word (cloudspec's
  blocks `actors` and `identity` are such fields). The model's top-level keys (`workloads`,
  a block and layer of cloudspec, is one), the qualified names and the values are not left out.
  Blocks that ess refuses exit 2. `scripts/check-vocabulary.test.sh` holds a field left out, a
  word under a dotted key and a top-level key still reported, and the refusal.

- One document class may hold parts contained by `in` and by `per` at once: the manifest's
  `contain` takes `{ in: <field> }`, `{ per: <field> }` or both (`metaspec-pack/1` drops
  `maxProperties: 1`; `manifest::Contain` is a struct of two optional fields, serialized as
  before). The graph keeps a part's `inside` and `per` both; `groups` stays one group per
  containing part and word (`in` before `per`), so `metaspec-graph/1` is unchanged. `nested`
  draws such a part inside its `in` container with a line `per <part>`; `rows` draws it inside
  its `per` host with `· in <part>` on its line (left out when that part is the host); the table
  of parts says `in <part>, per <part>`.
  A part with one of the two is drawn as before. The fixture pack harbor gains `per: one_per`
  and the plan `harbors/lagoon.yaml` (5 documents); its site and pages are re-blessed, and no
  page or scene of another document changes. In `spec/`, `Contain` has the two optional fields
  `inside` and `per`, and the draft edit `move` names the kind (`in` or `per`) whose field it
  writes.
- metaspec carries its own KPI catalogue, `kpis/catalogue.yaml` (format `metaspec-kpis/1`): one
  row per quality measure of the two questions, 10 of the KPI catalogue (`coverage.blocks` to
  `planned`) and 30 of the specification (`validity.refusals` to `drift`, with one
  `mutation.<class>` row for each of the 14 mutation classes of ess). Every row names the block
  `quality`, its question as measure kind (`kpi_catalogue`, `specification`), its unit and its
  direction in metaspec's words (`higher_is_better`, `lower_is_better`); no row sets `gate`, and
  every row is `planned`. `metaspec_core::quality::catalogue` embeds it and loads it: it refuses
  a row whose id is empty or blank, an id on two rows, a row without unit or direction, and a
  direction outside the two words, every refusal named. The format has its schema at last,
  `schema/metaspec-kpis-1.schema.json`; it takes metaspec's catalogue and the KpiCatalogue data
  of the generated KPI pages, and a test holds both fixture sites' pages to it.
- `metaspec quality kpis <NAME | --manifest FILE> --pack <DIR> [--json] [--deadline SECONDS]`
  measures a pack's KPI catalogue: one measurement per measure of the question `kpi_catalogue`
  of metaspec's catalogue, in its order, a value with the names behind it or a gap. It executes
  nothing of the pack but `ess specify compile`. New format `metaspec-quality/1`
  (`schema/metaspec-quality-1.schema.json`), shared by both questions: pack, question, source
  digest, `measurements[{measure, unit, direction, reading, behind}]` where a reading is
  `{kind: value, value}` or `{kind: gap, gap}`, and `gaps[{kind, feature, needs, summary}]`;
  each gap reading is also a gap of kind `measure`, with no name behind it. The command
  validates its report against the schema before it prints it. Three measures are built:
  `coverage.blocks` (blocks with a KPI over blocks), `completeness.fields` (KPIs with unit,
  direction, a direction for every mode the catalogue writes, and a threshold where `gate` sets
  a gate; `gate: true` counts as incomplete) and `planned` (KPIs whose block the pack does not
  have). A KPI row with no id or a blank one is named `#<index>`. A pack without a `kpis`
  section has a gap naming it for each, with `needs: L1`. The seven other measures of the
  question answer the gap reading "not built yet" (`needs: null`). Goldens:
  `fixtures/expected/{harbor,orchard}/quality/{coverage.blocks,completeness.fields,planned}.json`.
- The layout every later story of the quality initiative fills: `metaspec quality spec` and
  `metaspec quality ratchet`, and `metaspec render --quality <report.json>` (repeatable), are
  wired and exit 2 with "not built yet". `metaspec_core::quality::registry` maps each of the 40
  measures of metaspec's catalogue to a function in the module file of its story (`kpis/` and
  `spec/`, stubs where not built) and refuses a catalogue whose `measured` row has a stub or no
  entry, and a registry measure without a row. `scripts/acceptance.sh` sources every
  `scripts/acceptance.d/*.sh` in name order after its wave rows; `Taskfile.yml` includes
  `taskfiles/slow.yml` and `taskfiles/quality.yml` when they exist.
- `metaspec render ... --quality <REPORT>` (repeatable) writes `quality.html` beside
  `index.html` from reports `metaspec quality kpis --json` or `metaspec quality spec --json`
  wrote; render measures nothing itself. One section per report, in the order of the questions
  (`kpi_catalogue`, then `specification`) whatever the order of the flags: one row per
  measurement the report holds (`id="measure-<id>"`), with its value or gap (and the level a gap
  needs), unit, direction and the names behind it grouped by kind, then the report's gaps. A
  measure the page has not seen before is shown like every other. The page follows the rules of
  render's pages (one file, CSS inline, no script that runs, no request) and carries each report
  in `<script type="application/json" id="metaspec-quality-<question>">`. With the page written,
  `index.html` gets one line more that links it; without `--quality` the index is unchanged. A
  report that cannot be read, is not JSON, does not follow `metaspec-quality/1`, is the report of
  another pack, or repeats the question of another report given is refused with exit 1 after the
  other pages are written; no quality page is written and the index links none. Recorded reports
  `fixtures/quality-reports/{harbor,orchard}/kpis.json` (what `quality kpis --json` printed for
  the fixture packs; the test names the command that writes them again) and the goldens
  `fixtures/expected/{harbor,orchard}/pages/quality.html` rendered from them, so a later measure
  changes neither. Acceptance rows `quality:page`, `quality:page-measures` and
  `quality:page-link` for the four packs (`scripts/acceptance.d/kpi-quality-page.sh`). Every
  render removes a `quality.html` an earlier render left in `--out` before it writes its pages,
  so a refused report or a render without `--quality` leaves no page with old numbers.
- The quality page shows the specification report beside the KPI report
  (`story:spec-quality-page`): recorded reports `fixtures/quality-reports/{harbor,orchard}/spec.json`
  (what `quality spec --json` printed for the fixture packs with the stub `fixtures/ess/ess`; the
  test names the command that writes them again), and the goldens
  `fixtures/expected/{harbor,orchard}/pages/quality.html` rendered from both recorded reports, so
  a measure story of the specification question changes neither. A test checks that each
  recorded report names the `source_digest` of its fixture pack as loaded now and names the
  command that writes it again when not; the recorded `kpis.json` of both packs, whose digest an
  earlier fixture change had left behind, is written again (only the digest changed). Acceptance rows
  `quality:spec-page`, `quality:spec-page-sections`, `quality:spec-page-kpis`,
  `quality:spec-page-spec`, `quality:spec-page-catalogue` and `quality:spec-page-readings` for the
  four packs (`scripts/acceptance.d/spec-quality-page.sh`).
- `metaspec quality spec <NAME | --manifest FILE> --pack <DIR> [--json] [--deadline SECONDS]`
  measures a pack's specification on the shared format `metaspec-quality/1` (question
  `specification`). Seven measures are built (`story:spec-quality-static`): `validity.refusals`
  (the `problems` of a refusal and the `scenario_refusals` of a report of `ess specify validate
  --format json`, named `<code> <subject>`), `validity.warnings` (its `warnings`, named `<code>
  <span.path>`), `ess_completeness.unscenarioed`, `.unanswered` and `.outside` (its
  `completeness.counts`, 0 when ess leaves `completeness` out, the constructs, questions and
  scenarios named behind), `honesty` (lines with an `UNMAPPED:` marker in the files under
  `blocks.path`, named `<file>:<line>`) and `adoption_level` (the level `metaspec pack check`
  derives, 0 to 5). Each verb metaspec offers that the manifest does not declare is a gap of kind
  `verb` of the report with the level that needs it (today `check`, L3). Blocks that ess refuses,
  and a model synthesis does not admit (`unsynthesizable`), make the three completeness rows gaps
  naming the refusal; an `ess` that gives no answer makes its five measures gaps naming why. The
  answer of `ess` runs synthesis, so it is cached by the digest of `ess --version`, the command
  and every file under `blocks.path`, in the user's cache directory
  (`$XDG_CACHE_HOME/metaspec/ess`, else `~/.cache/metaspec/ess`), never in the checkout; ess runs
  in the pack's blocks directory with `--path .`, so a dispatching ess hands the run to the
  release the blocks pin, and is stopped after 600 s (`METASPEC_ESS_DEADLINE` names other seconds,
  at least 1 ms): SIGTERM to its process group, SIGKILL 2 s later, and the run ends without
  waiting for a process that left the group and holds a pipe; a run that gives no answer is a gap
  naming what ess said on stderr. `METASPEC_ESS` names another `ess` program; the tests name the
  stub `fixtures/ess/ess`, which prints `fixtures/ess/<pack>/<verb>.json` for the pack above its
  working directory and refuses a `--path` other than `.`. Goldens:
  `fixtures/expected/{harbor,orchard}/quality/<measure>.json` for the seven measures. The
  acceptance rows are `scripts/acceptance.d/spec-quality-static.sh`.
- metaspec now runs ess in the blocks directory with `--path .` everywhere: the compile when a
  pack is loaded, the version probe that keys the cached compile in the tests, `task
  check:fixtures` and the acceptance's own count of domains. A dispatching ess (0.99.11) therefore
  follows the release a pack's `ess-inputs.yaml` pins, where it refused the pack before.

## 0.1.0 (2026-11-28)

- `spec/` pins ess 0.99.11 (was 0.99.9). Its synthesis expects the patch of the Variant row
  that `AcceptVariant` names, so `metaspec.drafts.AcceptVariant/outcome/accepted` passes and
  leaves `spec/known-failing.txt`; the list is empty and stays as the mechanism of
  `scripts/check-spec-conform.sh`. `check:spec` runs 135 scenarios: 135 passed, 0 known failing
  (before: 134 passed, 1 known failing). CI installs the release the pin names. A second
  mutation audit (`spec/hardening/mutation-audit-2.md`, score 138/139) runs the authored
  scenario with `--scenarios`, now that no `--known-failing` declaration is needed: it kills the
  guard-boundary survivor of audit 1 (`domains/quality.yaml:534`); the TrustPack `tool_digest`
  mutant that audit 1 counted as unwitnessed is now scored as the one survivor.

- `scripts/acceptance.sh` reads the KPI count of a real pack with one helper: when
  `scripts/check-kpis.sh` prints the count per catalogue (agenticspec main:
  `check-kpis: N KPIs ok in M catalogue(s): <path> <n>, ...`), the count of the catalogue at
  the manifest's `kpis.path`, else the total of `check-kpis: N KPIs ok` (orgspec). The row
  `agenticspec kpis` was empty since agenticspec added its packs' and fields' catalogues.
  "Gaps per pack" names those catalogues as not read by metaspec.

- KPI values per document: the `check` adapter has a new pointer `kpis`, a mapping from a KPI id
  to a number in the tool's answer, read into `metaspec-findings/1` as `kpis` (both schemas
  extended). A document's page gets a section "KPIs" with each value, in the order of the KPI
  catalogue, with its unit and summary and a link to its block's KPIs; an id the catalogue does
  not hold is listed after them. `packs/agenticspec.yaml` reads `/kpis` of
  `agenticspec sim check --json`, the KPIs of an architecture as a whole (agenticspec main,
  `agents_total` to `capacity_ratio`), so every accepted architecture shows them. The
  recorded answers of agenticspec are re-recorded against its main. The fixture pack harbor
  answers values for `cove` (`kpis: /gauges`), held in the committed site. `scripts/parity.sh`
  counts agenticspec's section "The architecture as a whole" as the section "KPIs".

- `task ux` keeps its test budget: axe-core runs once per page and theme, at 1440x900, and in the
  page itself (`setLegacyMode`, no blank page per call); 1280x800 checks the layout (no sideways
  scroll, the navbar and every component of the page visible). On a host at load 26 to 51 the
  gates step went from 100 s (and two runs of three cut off at 120 s) to 30 to 53 s, the slowest
  test from 12.2 s to under 4.5 s.

- One docs site for every pack, on the owner's word about the orgspec site ("the header says
  orgspec all the time, but this is now about metaspec"). The title and header are `metaspec`
  on every page; the navbar has one item per pack with its title, each pack has its own sidebar
  (one docs plugin instance per pack), and its pages are under `/<pack>`. The page `/` lists the
  packs: title, summary, block, document and KPI counts and the check of its documents (valid,
  refused or not checked).
- `metaspec docs build --pack <NAME|FILE>=<dir> [--pack ...] --out <dir>` writes the site of
  every pack given; `[NAME | --manifest <file>] --pack <dir>` still writes a site of one pack.
  The output: per pack `<pack>/docs`, `<pack>/pages` and `<pack>/site.json` (`metaspec-site/1`,
  the `slug` of a page and every `route` in the components' data now carry `/<pack>`; the MDX is
  unchanged), and for the site `index.json` (new format `metaspec-index/1`,
  `schema/metaspec-index-1.schema.json`), `_index/index.mdx` (the page `/`) and one
  `palette.css`. Two packs of one name are bad usage.
- `@beyond10x/metaspec-docusaurus`: `withMetaspecSite(config, {out, siteDir})` reads
  `index.json` and adds a docs plugin instance per pack and a pages plugin instance for `/`;
  new `packNavbarItems`, `readIndex`, and `readSite(out, pack)`. The `routeBasePath` and `id`
  options are gone. `web/site` drops `METASPEC_SITE_PACK`.
- The fixture sites `fixtures/expected/<pack>/site` are replaced by one committed site of both
  fixture packs, `fixtures/expected/site`, held by `task check:docs` and the tests. `task ux`
  builds and serves it once and also checks that the navbar title is metaspec, every pack is a
  navbar item, and `/` lists every pack; a page loads once per theme and is resized for the
  second viewport. `scripts/acceptance.sh` builds the one site of both real packs and compares
  its HTML pages per pack; `scripts/parity.sh` reads the pack's part of its site.

- agenticspec reaches L3: `packs/agenticspec.yaml` declares the `check` adapter of
  `agenticspec sim check --json <architecture>` (`agenticspec-check/1`: `valid`, `counts`, and
  per violation its rule, its gate, its message and a subject that is a link when it contains
  `->`, else a part, else the document). The docs and the rendered pages of agenticspec show its
  findings once its tool is built and trusted. No code changed: the adapter already runs the
  tool once per document.
- `fixtures/answers/<pack>/<class>/`: invented documents with what a known pack's tool answered
  to them (stdout and exit code, `scripts/record-answers.sh <pack> <pack-dir>`) and the
  `metaspec-findings/1` the manifest's adapter reads from that answer, compared byte for byte by
  a test that runs no pack's tool (`METASPEC_BLESS=1` rewrites it). agenticspec has one
  accepted and one refused architecture.
- `scripts/acceptance.sh` builds agenticspec's tool and adds its rows: the rule ids of every
  architecture's page and of the recorded cases equal `agenticspec sim check --json`, and every
  finding about a part or link is marked in a scene.

- Renamed from specapp to metaspec on 2026-11-28, on the owner's order: the repository
  (`github.com/beyond10x/metaspec`), the crates `metaspec-core`, `metaspec-layout`,
  `metaspec-docs` and `metaspec` (binary `metaspec`), the formats and their schemas
  (`metaspec-*/1`, `schema/metaspec-*-1.schema.json`), the node packages
  `@beyond10x/metaspec-ui` and `@beyond10x/metaspec-docusaurus`, the environment variables
  (`METASPEC_DENYLIST`, `METASPEC_BLESS`, `METASPEC_SITE_OUT`, `METASPEC_SITE_PACK`) and the
  state directory (`$XDG_STATE_HOME/metaspec`). Nothing was published, so every format version
  restarts at /1: the manifest format of the reversal below is `metaspec-pack/1`. Behaviour is
  unchanged.
- Wave 4, "Model": the ESS system `metaspec` in `spec/` (the meta model of a pack, the studio's
  nouns and pack quality; ess pinned to 0.99.9 in `spec/ess-inputs.yaml`), held by `task check`'s
  new `check:spec` (`scripts/check-spec-conform.sh`: validate, then the conformance suite on the
  interpreted target, synthesized once per digest under `target/spec-conform/`); CI installs the
  pinned release.
- The 22 open questions of `spec/` are settled (D1 to D22 in `design/metaspec.md`, "Decided for
  the meta model"): the check adapter of metaspec-pack/1, gaps per feature, dependency rows,
  typed KPI columns, the check of a draft's revision (`CheckRevision`), a finding's rule, the
  `pack_verb` edit, revision findings, the pack carried by the draft, evidence rows behind a
  measured value and a required KPI row per measure. `spec/` holds no `UNMAPPED:` marker.
- Hardening of `spec/`: a design review (`spec/hardening/design-review-1.md`, 25 findings, fixed
  as D23 to D34), a mutation audit (`spec/hardening/mutation-audit-1.md`, score 137/138) and an
  authored scenario that pins its survivor (`spec/scenarios/ratchet-equal-lower-is-better.yaml`,
  the provided rows arranged with `arrange:`).

- Wave 3, "Docs".
- `crates/metaspec-docs` and `metaspec docs build [NAME | --manifest <file>] --pack <dir> --out
  <dir> [--check] [--deadline <s>]`: the docs site of a pack as MDX pages with their data
  (`metaspec-page/1`, `schema/metaspec-page-1.schema.json`), `site.json` (`metaspec-site/1`,
  `schema/metaspec-site-1.schema.json`: counts, pages, sidebar, presentation table) and
  `palette.css`. Pages: the pack, the layer map, one per block, planned blocks, the KPI
  catalogue (`metaspec-kpis/1` rows), per document class an index and one page per document
  (views, findings, parts, links, border, marked places) or per record document its tables, and
  the rules page. The same bytes for the same pack; `--check` lists changed, missing and
  not-owned files and exits 1; a write refuses a directory it did not write.
- `metaspec-pack/1` takes `source_file_url` (`https://...{path}`), the link of each page's
  source; `packs/orgspec.yaml` and `packs/agenticspec.yaml` set it.
- `web/ui`, `@beyond10x/metaspec-ui` (private): `LayerMap`, `BlockHeader`, `Lifecycle`,
  `KpiCatalogue` (filters in the URL query), `GraphView` (a `metaspec-scene/1` as inline SVG),
  `FindingsList`, `RecordTable`, `ResultSections` (says that no result is committed), with
  their CSS. Each takes data and a presentation table and knows no pack.
- `web/docusaurus`, `@beyond10x/metaspec-docusaurus` (private): `withMetaspecSite(config, {out,
  siteDir, routeBasePath})` on `@beyond10x/docs-system` (pinned at the commit agenticspec
  uses).
- `web/site`: the site shell over the committed pages of a fixture pack, or over any docs build
  (`METASPEC_SITE_OUT`).
- The fixture packs' sites are committed under `fixtures/expected/<pack>/site`.
- `task check` adds `check:docs` (`docs build --check` of both fixture packs, with their
  manifests from `fixtures/manifests/`) and `check:web` (typecheck of `web/ui` and
  `web/docusaurus`, vitest of `web/ui` on both fixture packs' pages); the vocabulary check
  covers `web/src` and `web/*/src`. CI installs `web/` with `npm ci`.
- `task ux` (`scripts/ux.sh`): the Playwright and axe-core gates on both fixture sites, every
  page at 1440x900 and 1280x800 in both themes. `task parity` (`scripts/parity.sh
  <agenticspec-dir> [<manifest>]`, by default the known manifest `packs/agenticspec.yaml`): the
  generated agenticspec site against agenticspec's own pages.
- `scripts/acceptance.sh` builds the docs of all four packs (page counts equal pack counts), the
  orgspec site, and prints the agenticspec parity.
- `metaspec render` takes its document pages from `metaspec-docs`; its output is unchanged.

- Decided: reversed the dependency (2026-11-28, ordered by the owner). metaspec knows the packs;
  a pack knows nothing of metaspec.
- The manifests of the public packs are metaspec's: `packs/orgspec.yaml` and
  `packs/agenticspec.yaml`, embedded when metaspec is built. `metaspec pack check <name> --pack
  <dir>` reads a known pack by its name; `--manifest <file> --pack <dir>` reads any other (a
  private pack's manifest stays outside this repository). `metaspec pack known` lists the names.
  The same arguments for `pack words`, `trust` and `render`. metaspec no longer reads
  a manifest from a pack directory.
- The manifest format is `metaspec-pack/1` (`schema/metaspec-pack-1.schema.json`): `tool.verbs`
  maps a verb to its adapter, which runs the pack's own command and maps its own JSON answer
  (`at`, `exit`, `error`, `valid`, `counts`, and lists of findings with templates for rule and
  message, a gate test and a subject rule: `link_when_contains`, or `kind` with `kinds`, and
  `unknown: document`). A manifest in another format or version is refused with both named.
- Removed the tool protocol: no `describe`, no `metaspec-tool/1`; `metaspec-findings/1` is now
  produced by metaspec's adapter (`metaspec-core::adapter`). Trust stays the digest of the `tool`
  section, adapters included.
- `extends` resolves to a known pack or to a manifest given with `--extends <file>`; `pack check`
  warns `extends_not_found` or `extends_other_pack`.
- Fixtures: the manifests moved to `fixtures/manifests/<name>.yaml`; the pack directories hold
  nothing of metaspec; the two fixture tools answer in shapes of their own (a list with exit 1
  for an invalid plan; an object with a verdict word and a kind per finding). The committed
  pages are unchanged.
- `scripts/check-pack-dirs.sh` with its test: fails when a pack directory holds a file named like
  a manifest of metaspec (fixture packs: anything of metaspec). Part of `check:fixtures` and of
  the acceptance.
- `scripts/acceptance.sh <orgspec-dir> <agenticspec-dir>`: manifests from `packs/`; every wave 1
  and wave 2 row is equal as before. `scripts/check-vocabulary.sh` takes `--pack DIR` with
  `--manifest FILE` or `--name NAME` and searches `crates/` and `web/*/src`.
- Rules: no feature for one pack only (owner, 2026-11-28); the gaps of each known pack are
  listed in `design/metaspec.md`; cloudspec is the third known pack, its manifest comes with its
  blocks.

- Wave 2, "Graph".
- The reader of `parts-links/1` documents (`metaspec-core::graph`): a document to
  `metaspec-graph/1` (`schema/metaspec-graph-1.schema.json`) with parts, links (id
  `<from>-><to>:<carries>`), groups from containment, the border and marked places.
- `crates/metaspec-layout`: a graph and a view to `metaspec-scene/1`
  (`schema/metaspec-scene-1.schema.json`), the same bytes for the same input. Layouts `rows`
  (a row per layer or per family; barycentre sweeps and isotonic regression, lifted from
  agenticspec's renderer and made generic) and `nested` (a part inside its container). A
  scene as SVG, the palette's values per theme with a contrast test, 17 icons.
- The manifest's view takes `rows: layer | family`.
- `metaspec trust <dir> [--manifest <file>]`: records the digest of the manifest's `tool`
  section in `$XDG_STATE_HOME/metaspec/trust.json` (`schema/metaspec-trust-1.schema.json`).
- The tool runner (`metaspec-core::tool`): runs a verb of a trusted pack's tool in the pack
  directory, kills it with what it started at the deadline, validates `metaspec-findings/1`.
- `metaspec render --pack <dir> [--manifest <file>] --out <dir> [--deadline <s>]`: one
  self-contained HTML page per `parts-links/1` document (each view of its class drawn, the
  findings as numbered marks and as a list, the parts, links and marked places as tables,
  both themes) and an index page. The page's data is `metaspec-document/1`
  (`schema/metaspec-document-1.schema.json`).
- Fixtures: `harbor/harbors/reef.yaml` (a link to a name no part has, a link finding, a
  finding about the document); a link finding in `orchard`; golden scenes and pages under
  `fixtures/expected/<pack>/` (`METASPEC_BLESS=1` rewrites them).
- `scripts/acceptance.sh` draws every document of all four packs and compares the rules of
  every orgspec broken design and example with `orgspec check --json`.

- Wave 1, "Contract".
- The first manifest format and its JSON Schema (replaced by the format of the reversal above).
  A manifest is validated against the schema when it is read; a path that leaves the pack is
  refused, symbolic links included.
- `metaspec pack check <dir> [--manifest <file>] [--json]` (`crates/metaspec`, on
  `crates/metaspec-core`): loads a pack, compiles its blocks with `ess specify compile`, and
  prints the counts of blocks, layers, KPIs, planned blocks, document classes and documents per
  class, the state of the pack's tool (found or not; nothing is run), and warnings. Its JSON is
  `metaspec-pack-check/1` (`schema/metaspec-pack-check-1.schema.json`).
- `metaspec pack words <dir> [--manifest <file>]`: the block, layer, link, KPI and rule names of
  a pack.
- Schemas of the tool's answers `metaspec-tool/1` and `metaspec-findings/1`.
- Two invented fixture packs, `fixtures/packs/harbor` (a part sits `in` another, families and
  colours) and `fixtures/packs/orchard` (a part exists `per` another, no presentation, private),
  each with an ESS system in numbered layers, a KPI catalogue with its own field names, two
  document classes and a tool in POSIX sh that answers `describe` and `check` from files.
- `scripts/check-vocabulary.sh`: fails when a word of a pack is in metaspec's code.
- `scripts/check-public.sh` with its test, the first step of `task check`: fails on a home path,
  an e-mail address, an IP address, or a term of the deny list `METASPEC_DENYLIST` names (a file
  outside the repository) in a file or a file name.
- `scripts/acceptance.sh`: the acceptance of a wave on both fixture packs and both real packs.
- The gate: `Taskfile.yml` (`task check`), `.config/nextest.toml`, `rust-toolchain.toml`
  (1.99.1), `.github/workflows/gate.yml`, and `scripts/planning-only.sh` with its test.
