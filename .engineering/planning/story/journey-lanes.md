---
format: aep.planning-md/3
id: story:journey-lanes
kind: story
status: draft
title: 'Journey lanes: one lane per sequence read from the document, generically'
summary: 'Draft, a consumer''s view need: lanes of a document''s sequences (journeys), with finding fields, sequences in the graph and a lanes layout; no cloudspec word in code.'
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:focus-pages
- depends_on: story:band-wrap
- depends_on: story:cloudspec-warnings
scope:
- confidence: inferred
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/adapter.rs
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: cited
  path: crates/metaspec-core/src/tool.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: inferred
  path: crates/metaspec-layout/src/lanes.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/src/scene.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/lanes.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: inferred
  path: crates/metaspec/tests/main.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected/canal
- confidence: inferred
  path: fixtures/manifests/canal.yaml
- confidence: inferred
  path: fixtures/packs/canal
- confidence: inferred
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-findings-1.schema.json
- confidence: cited
  path: schema/metaspec-graph-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: spec/domains/documents.yaml
revision: 3
---
# Journey lanes: one lane per journey, read from the document without a word of cloudspec in code

The consumer has not had the operator pick these views yet (2026-11-28); this draft records a need
and chooses nothing. The order D61 (the consumer's gaps first) is unchanged: nothing here is moved,
reordered or promoted, and no active story is edited.

## Context

A consumer that extends cloudspec asked for lanes (`.engineering/drafts/view-needs-brief.md`,
"Journey lanes (no story yet)"): one horizontal lane per journey, actor, entry, then each part of the
path in order, boxes in one row; straight arrows with the protocol or carried label; a part with a
warning outlined red with the reason; a header with the journey's name, actor, link count and
warning count; a box opens the focus page; a lane wraps when wider than the page; a part missing
from the path is shown, not dropped; its 5 dev lanes fit 1600 px with at most 8 boxes each.

No active story covers it. Checked: story:matrix-view, story:focus-pages, story:view-selectors,
story:block-groups and story:band-wrap mention no journey, path or lane (grep of the five bodies),
and no file under `crates/` contains the word `journey` (grep of the tree at main 1a68fe9).

Journeys are cloudspec data. Where metaspec meets them today:

- The check's finding. `cloudspec check --json` writes `warnings`, entries
  `{rule, gate, message, subject, journey, part, reason}` (story:cloudspec-warnings, Context, line
  33; the public example is cloudspec's `architectures/journeys.yaml`, rule
  `single_point_of_failure`). `packs/cloudspec.yaml:48-58` maps both lists, `/violations` and
  `/warnings`, with four keys each: `rule`, `gate`, `message`, `subject`. The manifest type
  `FindingList` has exactly those (`crates/metaspec-core/src/manifest.rs:365-372`), the adapter
  builds a finding from them (`crates/metaspec-core/src/adapter.rs:141-158`), and a finding has
  four fields (`crates/metaspec-core/src/tool.rs:197-203`; the schema forbids more:
  `schema/metaspec-findings-1.schema.json:12-23`, `additionalProperties: false`). So `journey`,
  `part` and `reason` are read from the answer by nobody and dropped.
- The document. The reader takes `parts`, `border` and `links` of a `parts-links/1` document
  (`crates/metaspec-core/src/graph.rs:197-203`, `:204`, `:240`); every other top-level key is read
  only for marked places (`graph.rs:295-302`). A list of journeys in a document is therefore not in
  the graph, the scene or the page.
- A simulation per journey is planned elsewhere (`per_journey`,
  `.engineering/planning/story/cloudspec-simulate.md:35`); it is not read here.

What metaspec would need to read a journey's path generically:

1. A finding keeps named text fields the manifest maps: `FindingList` gains
   `fields: {<name>: "<template>"}` as `rule` and `message` are templates (`{/pointer}`); `Finding`
   gains `fields: <map of text>`; `metaspec-findings/1` gains the optional property. The pack
   writes `journey: "{/journey}"`; code reads a name of a pack.
2. A document class declares where its sequences are:
   `sequences: {at: <pointer to the list>, name: <pointer in an entry>, start: <pointer, optional>,
   steps: <pointer to a list of part ids in an entry>}`. The pack's title for them (`Journeys`) is
   the manifest's text. The reader adds `sequences: [{name, start, steps}]` to the graph
   (`metaspec-graph/1`, `schema/metaspec-graph-1.schema.json`, optional property); a step that
   names no part is kept as written and is drawn as a ghost, the way a link's missing end is
   (`crates/metaspec-layout/src/lib.rs:428` and `:451-452`, ghosts).
3. A binding from findings to sequences: `sequences: {findings: {by: <finding field>, part: <finding
   field>, reason: <finding field>}}`; a finding belongs to the sequence whose name equals its field
   `by`, outlines the box named by its field `part`, and carries the text of `reason`.
4. A layout `lanes`, a view of the class, and the scene's `lanes`.

## Domain relations

- Sequence: new noun, an ordered list of part ids with a name and an optional start.
  Document to sequence: one to many, owned. Sequence to part: many to many by reference, a part is in
  any number of sequences and exists without one; the order is the sequence's.
- Finding to sequence: UNMAPPED. Whether a finding names one sequence or several is not in the
  public example read; the draft binds by one field with one name and refuses a list.
- Declared in `spec/domains/documents.yaml` beside `metaspec.documents.View` before the code, with the
  finding's `fields` on the finding noun if one is declared there; `ess specify validate` on that
  file is the first step.

## Scope

- Finding fields (item 1), so the page's list of findings and the scene's marks can name the
  mapped fields; `Row` gains them (`crates/metaspec-docs/src/document.rs:19-30`). A manifest without
  `fields` writes the same findings and pages as today, byte for byte.
- Sequences in the graph (item 2), `pack check` warnings for a pointer that matches nothing in any
  document (`sequence_empty`) and a step that names no part of any document (`sequence_unknown_part`).
- Lanes (item 4), a view `layout: lanes`: per sequence one lane, a header with the name, the start
  (the actor), the number of links along the path (consecutive steps joined by a link of the
  document) and the number of findings bound to the lane; boxes in one row, start first, then the
  steps in order, a part twice in a path drawn twice; between two boxes a straight arrow labelled
  as a link label is (`lib.rs:1221-1226`, or the `label` fields of story:focus-sections once it
  lands), a dashed arrow with no label where the document has no link between them; a box of a
  part with a bound finding outlined red, the reason as a text line and in the hover title; a ghost
  box for a step that names no part, so nothing of the path is dropped. A box links to the part's
  focus page (story:focus-pages).
- A lane wider than the page wraps after `n` boxes, `lanes: {wrap: <n>}`, the same rule as
  story:band-wrap states for rows, one lane header and `(k/m)` on each row after the first.
- `metaspec-scene/1` gains `lanes` and `layout` the value `lanes`; the static page and the docs site
  draw them.

## Surfaces

Files: `crates/metaspec-core/src/manifest.rs` (`FindingList`, `DocumentClass`, `Layout`),
`crates/metaspec-core/src/adapter.rs`, `crates/metaspec-core/src/tool.rs`,
`crates/metaspec-core/src/graph.rs`, `crates/metaspec-core/src/pack.rs`,
`crates/metaspec-layout/src/lib.rs`, `crates/metaspec-layout/src/lanes.rs` (new),
`crates/metaspec-layout/src/scene.rs`, `crates/metaspec-docs/src/document.rs`,
`crates/metaspec-docs/src/documents.rs`, `crates/metaspec/src/page.rs`,
`schema/metaspec-pack-1.schema.json`, `schema/metaspec-findings-1.schema.json`,
`schema/metaspec-graph-1.schema.json`, `schema/metaspec-scene-1.schema.json`,
`spec/domains/documents.yaml`, `design/metaspec.md`, `CHANGELOG.md`,
`crates/metaspec-layout/tests/cases/lanes.rs` (new, listed in `cases/mod.rs`),
`crates/metaspec-core/tests/cases/manifest.rs`, `crates/metaspec/tests/main.rs`,
`fixtures/packs/canal`, `fixtures/manifests/canal.yaml`, `fixtures/expected/canal` (new, invented).
`packs/cloudspec.yaml` gains the `fields` mapping and the `sequences` declaration only once the
shape of cloudspec's journeys list is confirmed: that list is not in this repository.

Shared with other stories, to read before a wave is picked: story:focus-pages (`manifest.rs`, the
page writer), story:band-wrap (the wrap rule, `lib.rs`), story:cloudspec-warnings (the finding lists
of `packs/cloudspec.yaml`, implemented), story:focus-sections (the card prints the finding fields),
story:region-overview (the cards list sequences), story:matrix-view and story:block-groups
(`lib.rs`, the scene and pack schemas).

## Not in this story

- Simulating a journey or reading its KPIs (`per_journey`, story:cloudspec-simulate).
- Computing a journey from the links of the graph: a sequence is read from the document, never
  derived.
- A change in cloudspec: its journeys document and its check's output stay as they are; whether its
  list can be addressed by the pointers above is the open question, to be confirmed against
  `architectures/journeys.yaml` in the refinement.
- The focus page's sections and card (story:focus-sections), region cards (story:region-overview).
- A word of cloudspec in code: `journey`, `lane` and `actor` are the manifest's text (a title, a
  field name), code says sequence, start and step.
- A page that draws lanes with a graph layout, zoom or pan (story:graph-viewport).

## Acceptance

Words are invented: the pack `canal` has blocks `lock`, `basin`, `rider`; the document key `trips`
(entries `{name, rider, stops}`); finding fields `trip`, `stop`, `why`. No word of a real pack is in
a test. Each test runs under 5 s, the step under 120 s, each job under the pool's 10 minutes.

1. `lane_manifest_takes_fields_and_sequences`:
   `cargo nextest run -p metaspec-core -E 'test(/::lane_manifest/)'`. A finding list with `fields:
   {trip: "{/trip}", stop: "{/stop}", why: "{/why}"}` and a class with `sequences: {at: /trips, name:
   /name, start: /rider, steps: /stops, findings: {by: trip, part: stop, reason: why}}` parse; a
   `findings.by` naming a field the finding lists do not map is refused (`sequence_unknown_field`).
2. `lane_adapter_keeps_mapped_fields`:
   `cargo nextest run -p metaspec-core -E 'test(/::lane_adapter/)'`. An answer entry with `trip:
   "t1"` becomes a finding whose `fields` hold `trip: t1`; a manifest without `fields` gives the
   findings of today (equal values), and the findings schema accepts both.
3. `lane_graph_reads_sequences_in_order`:
   `cargo nextest run -p metaspec-core -E 'test(/::lane_graph/)'`. A document with `trips: [{name:
   t1, rider: r1, stops: [l1, b1, l2]}]` has a graph sequence `t1` with start `r1` and steps in that
   order; a step `x9` that names no part is kept; a document without the key has no sequences and
   an unchanged graph.
4. `lane_pack_check_names_empty_and_unknown`:
   `cargo nextest run -p metaspec-core -E 'test(/::lane_pack_check/)'`. A pointer that matches
   nothing in any document is `sequence_empty`; a step that names no part of its document is
   `sequence_unknown_part`; both are warnings.
5. `lane_scene_has_one_lane_per_sequence`:
   `cargo nextest run -p metaspec-layout -E 'test(/::lane_scene/)'`. Two sequences give two lanes;
   each header holds the name, the start, the link count and the finding count; the boxes of a lane
   are in one row in path order, start first; a part twice in a path is two boxes.
6. `lane_arrows_are_straight_and_labelled_or_dashed`: same filter. Consecutive steps joined by a
   link name `flow` have a straight two-point arrow labelled `flow`; two steps with no link have a
   dashed arrow and no label; the header's link count counts only the first kind.
7. `lane_warning_outlines_its_part_with_the_reason`: same filter. A finding with `trip: t1, stop:
   b1, why: low water` outlines the box `b1` of lane `t1` only, not `b1` in another lane, shows the
   text `low water` on the box and in its title, and counts 1 in the header of `t1`.
8. `lane_missing_part_is_shown`: same filter. A step `x9` that names no part is a dashed ghost box in
   its place in the path and is counted in the lane's boxes.
9. `lane_wraps_after_n_boxes`: same filter. A path of 9 stops with `wrap: 4` is rows of 4, 4 and 1,
   one header, `(2/3)` and `(3/3)` on the later rows, and the scene of a lane that fits has no
   suffix.
10. `lane_page_writes_lanes_and_keeps_old_pages`:
    `cargo nextest run -p metaspec -E 'test(lane_page)'`. `render` of the `canal` fixture writes a
    lanes page whose boxes link to focus pages (after story:focus-pages); the pages and the site of
    the existing fixture packs stay byte for byte.
