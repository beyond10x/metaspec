---
format: aep.planning-md/3
id: story:focus-sections
kind: story
status: implemented
title: 'Focus sections: sides, sections by kind, protocol labels, grouping by region, card and selector'
summary: 'Draft, a consumer''s view need: what story:focus-pages lacks for the focus page of one part.'
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:focus-pages
- depends_on: story:block-groups
- depends_on: story:journey-lanes
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: cited
  path: crates/metaspec-layout/src/sides.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/sides.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/sides_adversary.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/src/render.rs
- confidence: inferred
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: crates/metaspec/tests/sides/mod.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected/strait
- confidence: inferred
  path: fixtures/manifests/strait.yaml
- confidence: inferred
  path: fixtures/packs/strait
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-document-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-sides.sh
- confidence: cited
  path: spec/domains/documents.yaml
- confidence: cited
  path: web/ui/src/types.ts
- confidence: cited
  path: web/ui/test/pages.test.tsx
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:01:31Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-29T15:01:31Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-29T18:05:18Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# Focus sections: callers left, callees right, sections by kind, grouped by region, with a card

The consumer has not had the operator pick these views yet (2026-11-28); this draft records a need
and chooses nothing. The order D61 (the consumer's gaps first) is unchanged: nothing here is moved,
reordered or promoted, and no active story is edited.

## Context

A consumer that extends cloudspec asked for a focus page of one part
(`.engineering/drafts/view-needs-brief.md`, "Focus page of one part"): direct callers left, the part
in the middle, direct callees right, each side in sections by kind, straight arrows labelled with
the protocol, a side of more than 8 parts grouped by region, a card for the part, and a selector.
Its busiest part has 24 callers.

What story:focus-pages (active) already promises (its Scope and Acceptance):

- one page per part, `<document>/focus/<part id>`, holding the part, every part one link away in
  either direction, and the links among them, drawn with the document's first view's layout;
- each part on the document page links to its focus page;
- `focus: false` per class writes none, `focus: {min_links: N}` limits them;
- the page is static, no script, so a selection is a link.

What it does not promise: the sides (it says "either direction" and draws with `rows`), sections by
kind, grouping, a card, a selector.

What the code gives today:

- Edge labels are the link's name in the pack's words, `?` when it names none
  (`crates/metaspec-layout/src/lib.rs:1221-1226`, `link_label`, `Edge.label` at
  `crates/metaspec-layout/src/scene.rs:104`). A link field such as a protocol is not read for the
  label, and there is no fallback text or grey form.
- A part's box text is its id, block and `kind`, marked places and the border line
  (`lib.rs:1070-1100`, `Card`; `kind` is read into `Part.kind` at
  `crates/metaspec-core/src/graph.rs:217-220`); every other field is only in the hover title
  (`lib.rs:1110-1112`). No caller or callee count, no findings text on the box: a finding is a
  numbered mark (`scene.rs:178-190`, `Mark`) and a row of the page's list
  (`crates/metaspec-docs/src/document.rs:19-30`, `Row`: rule, gate, subject, message).
- Grouping: a collapsed region is one box with rolled-up edges, one edge per far end and name
  (`lib.rs:503-545`, `fold`; the key is (from, to, name) at `:530`); story:block-groups (active)
  adds the same for parts outside regions, by block and field, with member ids in the hover title.
  Both are chosen by the view's `collapse`, not by how many parts a side holds, and a group of
  several names is several edges.
- Selection: story:view-selectors (active) selects the parts of a view by `where: {<field>:
  [<values>]}` and links by a name pattern; it filters a view and makes no sections on a page.
- A finding's journey is dropped by the adapter (story:journey-lanes, Context).

## Domain relations

- Section: new noun of a focus page, one per value of the part field the manifest names, plus
  `other`. Section to part: one to many, a part is in one section of one side.
- Side: callers or callees. UNMAPPED: whether a part that is both caller and callee (a two-way
  pair) appears on both sides or on one; the draft shows it on both, each with its own arrow.
- Declared in `spec/domains/documents.yaml` beside `metaspec.documents.View` before the code.

## Scope

Proposed syntax, an extension of the object form of `focus` that story:focus-pages adds
(`focus: {min_links: N}`); the behaviour is what is asked.

- Sides: a focus page of a class with `focus.sections` draws three columns, callers left, the part
  in the middle, callees right, with straight arrows. It is a layout of its own, `sides`, of focus
  pages only; a declared view cannot name it. A link between two neighbours is not drawn on this
  page (it is in the document's view).
- Sections: `focus: {sections: {by: <part field>, order: [<value>, ...]}}`; each side is split into
  titled sections, one per value of the field in `order` first, other values after in the
  document's order, a part without the field in `other`; each section lists its parts as boxes.
- Labels: `focus: {label: {fields: [<link field>, ...], none: <text>}}`; an arrow is labelled with
  the first of the link's fields that holds a scalar, else the link's name, else the text `none`,
  drawn grey. A label of a link read from a field is a verbatim value, not a word of the pack's
  vocabulary.
- Grouping: `focus: {group_over: <n>, group_by: in}`; a side with more than `n` parts (default 8)
  is drawn with the parts that sit `in` one region as one box that lists its members, and one arrow
  from or to it that carries the sorted union of its links' labels, `×<k>` for the links. This is
  the one roll-up of `fold`; it gains a mode that merges names into one edge, it does not add a
  second roll-up (story:block-groups refuses one). Parts in no region stay boxes of their own. A
  grouped box links to the region's selector page.
- The middle card: kind, the fields `focus: {card: [<field>, ...]}` names as `name: value` lines,
  the number of callers and callees (direct, counted before grouping), and each finding of the part
  with its rule, message and the mapped finding fields of story:journey-lanes (one line each,
  `journey: <name>` in the consumer's pack). A finding on the part's links is listed too.
- The selector, static: every focus page ends with two lists of links, the regions of the document
  (to `<document>/focus/region/<id>`), then the parts of the region of this part (to their focus
  pages). The region page `<document>/focus/region/<id>` lists the region's parts, each with its
  kind and its focus page. A part in no region is in a list `no region`. This page is also what a
  region card of story:region-overview opens.
- The docs site shows the same pages; the page of a part reads the scene as the static page does.

## Surfaces

Files: `crates/metaspec-core/src/manifest.rs` (the `focus` field story:focus-pages adds),
`crates/metaspec-layout/src/lib.rs` (`fold`), `crates/metaspec-layout/src/sides.rs` (new),
`crates/metaspec-layout/src/scene.rs`, `crates/metaspec-docs/src/document.rs`,
`crates/metaspec-docs/src/documents.rs`, `crates/metaspec/src/page.rs`,
`crates/metaspec/src/render.rs`, `schema/metaspec-pack-1.schema.json`,
`schema/metaspec-scene-1.schema.json` (the `layout` enum gains `sides`, boxes gain `members`,
sections), `spec/domains/documents.yaml`, `design/metaspec.md`, `CHANGELOG.md`,
`crates/metaspec-layout/tests/cases/sides.rs` (new, listed in `cases/mod.rs`),
`crates/metaspec-core/tests/cases/manifest.rs`, `crates/metaspec/tests/main.rs`,
`fixtures/packs/strait`, `fixtures/manifests/strait.yaml`, `fixtures/expected/strait` (new,
invented).

Shared with other stories, to read before a wave is picked:

- story:focus-pages: the `focus` field, the focus page writer in `render.rs` and `site.rs`, its
  goldens. This story extends them, hence the edge.
- story:block-groups: `fold`, `Region`, `ViewSpec`. story:journey-lanes: `Finding.fields` and the
  card's journey line. story:region-overview: the region selector page and `fold`.

## Not in this story

- Pages for parts, the one-hop rule, `focus: false`, `min_links` (story:focus-pages).
- Selecting parts of a view by field (story:view-selectors), grouping by block outside regions
  (story:block-groups).
- Reading a journey, lanes, the finding fields themselves (story:journey-lanes); this story only
  prints them on the card.
- Region cards and matrices (story:region-overview).
- A script, a live selector or hover highlighting (the studio, `dependency-blocker:metaspec-studio`).
- A word of cloudspec in code: sections, labels and the card name pack fields in the manifest.

## Acceptance

Words are invented: the pack `strait` has blocks `isle` (a region), `beacon`, `harbour`; the part
field `kind` with values `lamp`, `horn`, `buoy`; link names `flash` and `warn`, the link field
`signal`; part fields `depth` and `crew`. No word of a real pack is in a test. Each test runs under
5 s, the step under 120 s, each job under the pool's 10 minutes.

1. `focus_manifest_takes_sections_labels_and_groups`:
   `cargo nextest run -p metaspec-core -E 'test(/::focus_manifest/)'`. `focus: {sections: {by:
   kind, order: [lamp, horn]}, label: {fields: [signal], none: "unlabelled"}, group_over: 8,
   group_by: in, card: [depth, crew]}` parses with `min_links` beside it; `group_over: 0`, an empty
   `fields`, and `sections` without `by` are refused.
2. `focus_sides_put_callers_left_and_callees_right`:
   `cargo nextest run -p metaspec-layout -E 'test(/::focus_sides/)'`. Part `b` with callers `a1`,
   `a2` and callees `c1`: the scene has `a1` and `a2` left of `b` and `c1` right of it, every edge
   is a two-point path, and a link between `a1` and `a2` is not drawn.
3. `focus_sections_split_a_side_by_kind`: same filter. Callers of kinds `lamp`, `horn`, `lamp`,
   `buoy` with `order: [lamp, horn]`: sections `lamp` (2), `horn` (1), `buoy` (1, after the ordered
   ones); a caller without `kind` is in `other`; a section with no part is not drawn.
4. `focus_label_reads_field_then_name_then_none`:
   `cargo nextest run -p metaspec-layout -E 'test(/::focus_label/)'`. A link with `signal: radio`
   is labelled `radio`; a link with no `signal` and the name `flash` is labelled `flash`; a link
   with neither is labelled `unlabelled` with the grey class.
5. `focus_group_over_n_makes_one_box_per_region`:
   `cargo nextest run -p metaspec-layout -E 'test(/::focus_group/)'`. A part with 9 callers, 6 in
   region `i1`, 2 in `i2`, 1 in none, `group_over: 8`: three boxes on the callers side besides the
   single, `i1` listing its 6 members, `i2` its 2; with 8 callers there are 8 boxes and no group.
6. `focus_group_arrow_carries_the_union_of_labels`: same filter. Callers of `i1` with `signal` radio,
   radio, cable: one arrow `i1`->part labelled `cable, radio ×3`, with the three link ids in its
   `links`; the counts of callers and callees on the card stay 9 and not 3.
7. `focus_card_lists_kind_fields_counts_and_findings`:
   `cargo nextest run -p metaspec-layout -E 'test(/::focus_card/)'`. A part of kind `lamp`,
   `depth: 4`, 3 callers, 2 callees and one finding: the card's lines are the kind, `depth: 4`,
   `crew: 2`, `3 callers`, `2 callees` and the finding's rule and message; the mapped fields of the
   finding are listed after story:journey-lanes, none before.
8. `focus_selector_links_regions_then_parts`:
   `cargo nextest run -p metaspec -E 'test(focus_selector)'`. The focus page of a part of `i1`
   lists every region with a link to `focus/region/<id>`, then the parts of `i1`; the region page
   lists the parts of the region with their focus pages and has a list `no region` for the others;
   every link target is a written file.
9. `focus_sections_keep_old_pages`: same crate, `test(focus_sections_golden)`. A class without
   `focus.sections` writes the same focus pages as story:focus-pages; the pages of the existing
   fixture packs stay byte for byte.

## Amendments (2026-11-29, accepted; re-scoped on main 543fd63 and cloudspec main 7a52ba1)

Where these lines and the text above differ, these lines hold. The consumer brief named above is
not part of this story; cloudspec's own documents are its acceptance. story:focus-pages,
story:block-groups and view selectors are implemented. A render of cloudspec 7a52ba1 with metaspec
0.2.0 draws 114 documents (24 architectures, 90 broken), 562 parts and 562 focus pages.

- D223: `sides` is a layout of focus pages only, called from `focus_pages`; no declared view,
  `ViewSpec`, `Layout` variant or `fold` changes. `scene.view.layout` is `sides`.
- D224: `focus` takes `{ min_links?, sides: { by?, order?, label?: [<link field>], card?: [<part
  field>], group_over? } }`; `min_links` becomes optional and the object needs one key; `focus: {}`
  and `min_links: 0` stay refused; `order` needs `by`; `group_over` defaults to 8.
- D225: three columns, callers left, the part in the middle, callees right; sections per value of
  `by` (a part without it in `other`), ids `side:<side>:<value>`; one straight edge per link,
  labelled by the first listed link field holding a scalar, else as `link_label` labels it.
- D226: when a side holds more than `group_over` parts, parts sharing their nearest `in` holder (2
  or more) become one box `group:<holder>` listing its members, with one edge carrying the sorted
  labels and `×k`.
- D227: callers and callees are counted as distinct parts before grouping; a part both caller and
  callee is on both sides; links among neighbours and self links are not drawn on the scene and
  stay in the page's links table.
- D228: the middle box is a card: one line per `card` field, `N callers`, `M callees`, one line per
  finding of the part (with its `fields`, story:journey-lanes D219).
- D229: a selector of two lists of links to existing focus pages: the regions of the document, and
  the members of this part's region (the part itself if it holds parts, else its `in` holder).
- D230: no new fixture pack; layout tests on hand-built graphs, command tests on a manifest derived
  in scratch from the harbor fixture; tests named `sides_*`; rows `sides:*` in
  `scripts/acceptance.d/cloudspec-sides.sh`. `DocumentPage.graph` stays the neighbourhood graph.

### Acceptance (replaces the list above)

Unit tests `sides_*`, each under 5 s: section order, a part on both sides, self link, `group_over`,
label fallback, `sides: {}` refused, `focus: {}` and `min_links: 0` still refused. Rows on cloudspec
main 7a52ba1 or later, wants read at run time from cloudspec's files (`links`, `provides[].via`,
`in`, `kind`), with `focus: { sides: { by: kind, label: [protocol, carries], card: [...] } }`; the
numbers are those of the measurement above:

- `sides:layout`: every focus scene is `sides` (562 of 562).
- `sides:callers`, `sides:edges`: caller and callee boxes equal the distinct neighbours of the
  file's links and `via` refs (179 each); edges equal the links drawn (374).
- `sides:label`: each label is `protocol` where the file link has it, else `carries`.
- `sides:sections`: sections equal the distinct `kind` per side.
- `sides:group-default`, `sides:group-scratch`: 0 group boxes at the default; a scratch manifest
  with `group_over: 2` groups as D226 says (5 group boxes on 6 pages at 7a52ba1).
- `sides:card`, `sides:selector`: the card lines equal the declared fields and the counts; no
  selector link dangles.
- `focus:pages` and `fields:focus-neighbour` stay unchanged.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D253: a group never crosses a section: parts group when they share their nearest `in` holder and
  their `by` value; every `by` value of a side keeps its section. `sides:sections` also reads the
  scratch render with `group_over: 2`.
- D254: a `label` entry `carries` reads the link's `carries`; the listed order decides.
- D255: a group box carries and marks its members' part findings.
- D256: the edges of one box are spaced so that their labels do not overlap.
- D257: box ids of a scene stay unique: a holder whose parts group in two or more sections gets
  `group:<holder>:<value>` per section (`group:<holder>:<side>:<value>` when one value groups on
  both sides), else `group:<holder>`. A part both caller and callee keeps its id on both sides.
- With D253, `sides:group-scratch` at 7a52ba1 counts 2 group boxes on 2 pages (before: 5 on 5).
