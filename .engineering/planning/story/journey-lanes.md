---
format: aep.planning-md/3
id: story:journey-lanes
kind: story
status: implemented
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
- confidence: cited
  path: crates/metaspec-core/tests/cases/check_companions.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/sequences.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/sequences_adversary.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/trust.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-docs/src/documents.rs
- confidence: inferred
  path: crates/metaspec-layout/src/lanes.rs
- confidence: cited
  path: crates/metaspec-layout/src/lib.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/contain_edges.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/groups.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/groups_adversary.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/hubs.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/lanes.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/matrix.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/matrix_adversary.rs
- confidence: inferred
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/regions.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/regions_hubs.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/wrap_adversary.rs
- confidence: cited
  path: crates/metaspec/src/page.rs
- confidence: cited
  path: crates/metaspec/tests/lanes
- confidence: cited
  path: crates/metaspec/tests/main.rs
- confidence: inferred
  path: design/metaspec.md
- confidence: inferred
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-findings-1.schema.json
- confidence: cited
  path: schema/metaspec-graph-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: cited
  path: schema/metaspec-pack-check-1.schema.json
- confidence: cited
  path: schema/metaspec-scene-1.schema.json
- confidence: cited
  path: scripts/acceptance.d/cloudspec-lanes.sh
- confidence: cited
  path: scripts/acceptance.d/dropped-keys-findings.sh
- confidence: cited
  path: spec/domains/checks.yaml
- confidence: cited
  path: spec/domains/documents.yaml
revision: 11
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:01:27Z", actor: "human:operator", revision: 7}
- {from: "proposed", to: "active", at: "2026-11-29T15:01:27Z", actor: "human:operator", revision: 8}
- {from: "active", to: "implemented", at: "2026-11-29T18:05:18Z", actor: "human:operator", revision: 11, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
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

## Amendments (2026-11-29, accepted; re-scoped on main 4be6c12 and cloudspec main 7a52ba1)

Where these lines and the text above differ, these lines hold. The consumer brief named in the
Context is not part of this story; cloudspec's own journeys are its acceptance.

Facts at cloudspec 7a52ba1 (format `cloudspec-architecture/2`): `journeys` entries are
`{name, from, path}`, and `path` is a list of link references (`from->to` or `from->to:carries`),
not part ids (`architectures/journeys.yaml:81-94`). 5 of 24 architectures hold the key, 8 journeys
and 20 steps in total; 2 broken documents hold 1 each. `check --json` writes 7 warnings with
`{journey, part, reason}` on those 5 documents (all `single_point_of_failure`), one per journey,
part and reason. Since story:dropped-keys-findings the key `journeys` is an `unread_key` finding.

- D217: a step is a link reference in metaspec's link id grammar. `Graph::steps_of` resolves it to
  the link with that id, else the first link with that `from->to`, among links without `added_by`.
  A step that resolves to no link is a `?` edge to a ghost box; a path whose steps do not chain
  starts a new box without a connector.
- D218: a `parts-links/1` class gains `sequences: { at, name, start?, steps, findings: { by, part,
  reason } }`, each a key (not a pointer). `at` joins the keys the reader knows, so it is no
  `unread_key`; a class `ignore` that lists it, `sequences` on a `records/1` class and a
  `findings.by`, `part` or `reason` that no finding list maps are refused (`manifest_invalid`).
  `Graph.sequences` holds them, skipped when empty.
- D219: a finding list gains `fields: { <name>: <pointer> }`; a pointer an entry lacks leaves the
  field out. `Finding.fields` is skipped when empty, so a manifest without `fields` writes the
  findings of today.
- D220: a view `layout: lanes` draws one band per sequence, titled
  `<name> · <start> · <n> links · <m> findings`, boxes in one row in path order (start, then each
  step's `to`), straight edges labelled as `link_label` labels them; a finding whose `by` field names
  the lane marks the box of its `part` in that lane only, with the reason on the box and in its
  title. `wrap` is the view's `wrap` (story:band-wrap), `(k/m)` on every row of a wrapped lane. A
  lanes view is dropped for a graph without sequences, stays out of part coverage, and focus pages
  draw in the first view that is not lanes. The scene is an ordinary `metaspec-scene/1` scene; the
  static page, the docs site and the UI draw it unchanged.
- D221: `pack check` warns `sequence_empty` (no document of the class holds `at`),
  `sequence_unknown_step` (a step that resolves to no link) and `view_lanes_no_sequences`.
- D222: no new fixture pack. Tests use invented words in code and a manifest derived in scratch
  from the harbor fixture; the committed fixture pages and site stay byte for byte.
- `packs/cloudspec.yaml` declares `sequences: { at: journeys, name: name, start: from, steps: path,
  findings: { by: journey, part: part, reason: reason } }`, `fields` on its `/warnings` list, and a
  lanes view after `layers` on both drawn classes.

### Scope (re-scoped)

`crates/metaspec-core/src/{manifest,adapter,tool,graph,pack}.rs`,
`crates/metaspec-layout/src/lib.rs` and a new `lanes.rs`, `crates/metaspec-docs/src/document.rs`
(`neighbourhood`, `focus_view`), the schemas `metaspec-pack-1`, `-findings-1`, `-graph-1`,
`-scene-1`, `-pack-check-1`, `spec/domains/documents.yaml`, `spec/domains/checks.yaml`,
`packs/cloudspec.yaml`, `scripts/acceptance.d/dropped-keys-findings.sh`, a new
`scripts/acceptance.d/cloudspec-lanes.sh`, new tests in the three crates, `design/metaspec.md`,
`CHANGELOG.md`. Not `documents.rs`, `page.rs`, `scene.rs` or a fixture pack `canal`.
story:focus-sections and story:region-overview follow and reuse `Finding.fields` and
`Graph::steps_of`.

### Acceptance (replaces the list above)

Unit tests with invented words (blocks `lock`, `rider`; key `trips` with entries `{label, rider,
route}`; link names `flow`, `drain`; finding fields `trip`, `stop`, `why`), each under 5 s:

1. `lane_manifest_*`: the declarations parse; the refusals of D218.
2. `lane_adapter_*`: mapped fields kept, a missing pointer leaves the field out, no `fields` gives
   today's findings; the findings schema accepts both.
3. `lane_graph_*`: sequences in order; `steps_of` resolution of D217 (an `added_by` link ignored);
   no key gives an unchanged graph; `trips` leaves `unread`, other unread keys stay.
4. `lane_pack_check_*`: the three warnings of D221.
5. `lane_scene_*`: one band per sequence with its title, path order, a part twice drawn twice,
   straight labelled edges, `?` edge to a ghost box, header counts; a finding marks its box in its
   lane only; `wrap: 4` over 9 stops gives rows of 4, 4, 1 titled `(1/3)` to `(3/3)`.
6. `lane_page_*`: a lanes scene whose boxes link to focus pages; focus pages ignore lanes views;
   committed fixture pages and site byte for byte.

Rows on cloudspec main 7a52ba1 or later, wants read at run time from cloudspec's files and answers:

- `lanes:scenes`: architecture pages with a lanes scene equal the documents with `journeys` (5),
  none without.
- `lanes:sequences`: graph sequences equal the journeys (8), steps 20.
- `lanes:one-band-per-journey`: 8 of 8, titled with the journey's name.
- `lanes:links`: each lane edge's label equals the `carries` of the link its step names (20).
- `lanes:findings`: warnings with a `journey` (7) equal the boxes marked in the lane of that
  journey for that part; marked boxes with no such warning 0.
- `lanes:fields`: findings with `fields.journey` equal the warnings with `journey` (7).
- `lanes:within-bound`: every lanes scene at most 1600 px wide and at most 8 boxes in a row.
- `lanes:broken`: the 2 broken documents with `journeys` have a lanes scene; edges equal steps.
- `unread:keys` and `unread:ignore` count `sequences.at` as read (9 unread keys at 7a52ba1:
  `contracts` 4, `parity` 4, `tiers` 1); `unread:sequences`: without `sequences` `journeys` is
  unread again, and with `ignore: [journeys]` beside `sequences` the manifest is refused.
- The `journeys:*` rows of `scripts/acceptance.sh` and the rows of `cloudspec-views.sh` are
  unchanged.

## Decisions in delivery (2026-11-29, adversary pass 1)

- D243: a binding to a field no finding list maps refuses the manifest also when the tool is
  inherited through `extends`; the check runs on the merged manifest at load.
- D244: a step names exactly one link: the link with its id, else the one link with its
  `from->to` (and `carries` when the step names it); none or several give no link, a `?` edge and
  `sequence_unknown_step`.
- D245: the `lanes:*` and `unread:*` rows read cloudspec's own key `journeys` and its members from
  its files, not `sequences.at` of the manifest under test; a misnamed `sequences.at` turns them
  red.
- A lane of a sequence without a start is titled without the start segment; the row expects the
  same.
