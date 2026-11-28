---
format: aep.planning-md/3
id: story:region-overview
kind: story
status: draft
title: 'Region overview: region cards in derived bands and a region-level link-count matrix'
summary: 'Draft, a consumer''s view need: cards per region without edges, bands derived from reach, and a matrix of link counts between regions and other groups.'
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:matrix-view
- depends_on: story:block-groups
- depends_on: story:band-wrap
- depends_on: story:collapsed-regions
- depends_on: story:focus-sections
- depends_on: story:journey-lanes
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: inferred
  path: crates/metaspec-layout/src/overview.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/overview.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: inferred
  path: crates/metaspec/tests/main.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected/wharf
- confidence: inferred
  path: fixtures/manifests/wharf.yaml
- confidence: inferred
  path: fixtures/packs/wharf
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: spec/domains/documents.yaml
revision: 3
---
# Region overview: region cards in derived bands, and a region-level link-count matrix

The consumer has not had the operator pick these views yet (2026-11-28); this draft records a need
and chooses nothing. The order D61 (the consumer's gaps first) is unchanged: nothing here is moved,
reordered or promoted, and no active story is edited.

## Context

A consumer that extends cloudspec judged the full-graph pages unreadable and mocked up three views
with few edges by construction (`.engineering/drafts/view-needs-brief.md`, "Overview"). This story
is the first of them: a page of region cards without edges, and a matrix of link counts between
regions, other part groups and outside parts. Its architectures have 73 parts and 100+ links, so a
part-level callers by targets matrix would be 73 by 100+; the need is aggregation.

What exists today, read in the tree at main 1a68fe9:

- A region is a shown part that another shown part sits `in`; `collapse` draws it as one box
  (`crates/metaspec-layout/src/lib.rs:344-385`, `regions`; story:collapsed-regions, implemented).
  The box says `<n> parts inside` and `<m> findings inside` (`lib.rs:558-571`, `region_lines`), its
  `collapsed` holds `parts`, `view` and `findings` (`crates/metaspec-layout/src/scene.rs:127-136`).
  Links that cross its border roll up by far end and name into one edge with `count` and `links`
  (`lib.rs:503-545`, `fold`; label `<name> ×<n>` at `lib.rs:769-775`).
  So a member count and a findings count exist; a region summary, a red badge, the journeys through
  the region and the absence of edges do not.
- Bands: `rows` puts every box in the row of its block's layer or family (`RowsBy`,
  `crates/metaspec-core/src/manifest.rs:250`; `crates/metaspec-layout/src/rows.rs:203-223`, as
  story:band-wrap reads it). A band is a property of the block, never of how a part is reached.
- Parts outside regions: story:block-groups (active) makes one box per block and optional field with
  a count and the member ids in the hover title; nothing draws the member names as text. A hub gets
  badges on its callers (story:hub-badges, implemented), not a count of who links to it.
- A part-level matrix: story:matrix-view (active), `layout: matrix`, rows the parts that link to the
  targets, columns the targets (`targets: {in_degree: <N>}` or named parts), a cell the link names.
  It does not aggregate and shows no counts.
- No journey is read: the word `journey` is in no file under `crates/`; see story:journey-lanes.

## Domain relations

- Card: new noun of a view with `layout: cards`, one per region and per outside group. Region to
  card: one to one, the card is derived from the region and exists only in the view.
- Reach band: new derived noun, a region belongs to exactly one of two bands in one view.
  UNMAPPED: whether a part that is both an entry and inside a region is possible; the rule below
  reads entries only from parts outside regions.
- Declared in `spec/domains/documents.yaml` beside `metaspec.documents.Collapse` (`:75-94`) and
  `metaspec.documents.View` (`:189`) before the code; `ess specify validate` on that file is the
  first step.

## Scope

Proposed syntax; it is settled when the story is refined, the behaviour below is what is asked.

- A view `layout: cards` draws no edge and no badge. Its boxes, one per card:
  - a region card (regions as `collapse` finds them, so `blocks` or part ids name them): the
    region's id, `<n> parts`, the text of one named part field as its summary
    (`cards: {summary: <field>}`), a red badge with the count of findings on its members and on links
    between them (the number is text, so it reads without colour), and the names of the sequences through it (empty when the pack declares none).
  - one box per group of parts outside regions, as story:block-groups makes them, with the member
    names as text lines (the first 6, then `+<k> more`), for example a block grouped by one field.
  - outside parts the view names (`outside: {blocks: [...]}`): one box each, with the line
    `<- <n> links`, n the number of links that end at it from any part.
- Bands are derived, in this order from the top:
  1. entries: parts of the blocks `cards: {entries: {blocks: [...]}}` names (actors and entry
     points);
  2. regions reached from an entry: a link from an entry part to the region or to a part inside it;
  3. regions reached only from other regions, including a region nothing links to;
  4. groups of parts outside regions, in the order of their block's layer;
  5. outside parts.
  A band that wraps after `n` boxes follows story:band-wrap; one box has one band.
- A card with a region opens the focus selector page of that region (story:focus-sections); a
  card of a group opens its group view (story:block-groups).
- A view `layout: matrix` with `cells: count` draws the same boxes as rows and columns:
  - rows are the boxes with at least one link that starts in them, columns the boxes with at least
    one link that ends in them; a box with both is a row and a column;
  - a cell is the number of links from the members of the row box to the members of the column box,
    after the one roll-up of `fold` (`lib.rs:503-545`); links between two members of one box are the
    diagonal cell;
  - every link of the document counts once: the sum of the cells is the number of links the view
    shows, and the page states that total; links with an end that names no part count under that
    name's ghost box, so no link is dropped;
  - cells are shaded in 4 steps by count against the largest cell, the count is also text (readable
    without colour); a cell is a link to the view of its two boxes' links.
- Relation to story:matrix-view, recommended: stay separate. This story depends on it and reuses
  its `metaspec-scene/1` matrix form and its table drawing, adding `count` to a cell and a `total`
  to the matrix. Reasons: matrix-view is active as accepted and its rows, columns and cells are
  parts and link names (selected by `targets`); this story's rows and columns are boxes after
  aggregation and its cell is a number, so the selection rule, the cell and the invariant differ;
  extending matrix-view would change an accepted story's scope, which waits on the operator. The
  cost, said plainly: if the operator picks only this view, story:matrix-view's scene form lands
  with it, as the dependency says.

## Surfaces

Files: `crates/metaspec-core/src/manifest.rs` (`View`, `Layout`), `crates/metaspec-core/src/pack.rs`
(the view warnings, for example `view_unknown_block` at `:631`), `crates/metaspec-layout/src/lib.rs` (`ViewSpec`, `views_of`,
`fold`), `crates/metaspec-layout/src/overview.rs` (new), `crates/metaspec-layout/src/scene.rs`,
`crates/metaspec/src/page.rs`, `crates/metaspec-docs/src/documents.rs`,
`schema/metaspec-pack-1.schema.json`, `schema/metaspec-scene-1.schema.json`,
`spec/domains/documents.yaml`, `design/metaspec.md`, `CHANGELOG.md`,
`crates/metaspec-layout/tests/cases/overview.rs` (new, listed in `cases/mod.rs`),
`crates/metaspec-core/tests/cases/manifest.rs`, `crates/metaspec/tests/main.rs`,
`fixtures/packs/wharf`, `fixtures/manifests/wharf.yaml`, `fixtures/expected/wharf` (new, invented).

Shared with other stories, to read before a wave is picked:

- story:matrix-view, story:block-groups, story:band-wrap, story:focus-pages: `manifest.rs`,
  `lib.rs`, the pack and scene schemas, `spec/domains/documents.yaml`, `scene.rs`, `page.rs`.
- story:focus-sections: the region selector page this story's cards link to, and `fold`.
- story:journey-lanes: the sequences a card lists.

## Not in this story

- Edges between cards, a force or graph layout of regions, zoom or pan (story:graph-viewport).
- A matrix at part level (story:matrix-view), and a change of its scope.
- The focus page and its selector (story:focus-sections), the journey lanes and how a journey is
  read (story:journey-lanes).
- Anything of cloudspec: a block, a field or a link name of cloudspec in code. The pack's manifest
  names `entries`, `summary` and `outside`; code reads text.
- Choosing between this mockup and another: the operator has not picked.

## Acceptance

Words are invented: the pack `wharf` has blocks `plot` (a region), `stall`, `gatehouse` (an entry),
`visitor`, `ledger` (field `make`), `mainland` (an outside part); links `haul`, `ring`, `post`; the
region field `note`. No word of a real pack is in a test. Each test runs under 5 s, the step under
120 s, each job under the pool's 10 minutes.

1. `overview_manifest_takes_cards_and_count_cells`:
   `cargo nextest run -p metaspec-core -E 'test(/::overview_manifest/)'`. `layout: cards` with
   `cards: {summary: note, entries: {blocks: [gatehouse, visitor]}}` and `outside: {blocks:
   [mainland]}` parses; `layout: matrix` with `cells: count` parses; an unknown block is
   `view_unknown_block`; `cells: count` on a view that is neither `matrix` nor `cards` is refused;
   a block in both `entries` and `outside` is refused.
2. `overview_card_holds_members_summary_and_findings`:
   `cargo nextest run -p metaspec-layout -E 'test(/::overview_card/)'`. Region `p1` of 3 `stall`
   parts, `note: "north row"`, 2 findings inside: one box `p1` with `3 parts`, the text `north row`,
   a badge 2, and the scene has no edge and no badge of links.
3. `overview_bands_derive_from_reach`:
   `cargo nextest run -p metaspec-layout -E 'test(/::overview_bands/)'`. Entry `g` links to a part
   of region `p1`; a part of `p1` links to a part of `p2`; region `p3` has no incoming link: `p1` is
   in band 2, `p2` and `p3` in band 3, `g` in band 1; with no `entries` declared every region is in
   band 3.
4. `overview_outside_parts_sit_in_their_own_bands`:
   `cargo nextest run -p metaspec-layout -E 'test(/::overview_outside/)'`. Three `ledger` parts
   grouped by `make` give two boxes below the regions with their member names as lines, a `mainland`
   part with 4 incoming links reads `<- 4 links` and sits in the last band.
5. `overview_matrix_counts_every_link_once`:
   `cargo nextest run -p metaspec-layout -E 'test(/::overview_matrix/)'`. A graph of 7 links over
   two regions, a group and one outside part: the cells sum to 7, a link between two stalls of `p1`
   is in cell `p1`/`p1`, a link to a name no part has is in a ghost column, and the scene's `total`
   is 7.
6. `overview_matrix_rows_and_columns_are_callers_and_callees`: same filter. A box that only
   receives links is a column and no row; a box that only sends is a row and no column.
7. `overview_matrix_cell_shade_follows_count`: same filter. Cells of 1, 3 and 12 links get shade
   steps 1, 1 and 4 against the largest cell, each cell prints its number, and the cell of 0 is
   empty and unshaded.
8. `overview_page_writes_cards_and_matrix_and_keeps_old_pages`:
   `cargo nextest run -p metaspec -E 'test(overview_page)'`. `render` of the `wharf` fixture writes
   the cards page and the matrix page and states the total; the pages and the site of the existing
   fixture packs stay byte for byte.
9. `overview_card_lists_sequences_through_the_region`:
   `cargo nextest run -p metaspec-layout -E 'test(/::overview_sequences/)'`, after
   story:journey-lanes. A sequence whose steps include a member of `p1` is named on `p1`'s card;
   a document without sequences shows none.
10. `overview_card_links_to_the_region_selector`:
    `cargo nextest run -p metaspec -E 'test(overview_links)'`, after story:focus-sections. A region
    card links to `focus/region/<id>`, a group card to its group view.
