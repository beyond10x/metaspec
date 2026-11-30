# metaspec: one docs site and one studio for every specification pack (draft 1, 2026-11-27)

Status: waves 1 ("Contract"), 2 ("Graph") and 3 ("Docs") are built: the manifest, the schemas,
two fixture packs, `metaspec pack check`, the `parts-links/1` reader, the layout, `metaspec trust`,
`metaspec render` (a static page per document with the findings of the pack's tool) and
`metaspec docs build` with the components and the Docusaurus preset of `web/`. The build order is
at the end; "Decided in wave 1" to "Decided in wave 3" list what the builds decided that this
design had left open. On 2026-11-28 the owner reversed the dependency between metaspec and the
packs: metaspec knows the packs, a pack knows nothing of metaspec ("Decided: reversed the
dependency"). Where an older section below says otherwise, that section wins. The search is
metaspec's, not a verb of a pack's tool: `metaspec score`, `metaspec search` (bounded
enumeration), the `simulate` adapter, the batch adapter and `docs build --result` are built
("Score and search", "Decided: shared search").

## What it is

Several Beyond10x repositories have the same build: an ESS system of building blocks in numbered
layers, a KPI catalogue, documents that compose the blocks into a graph of parts and links, and a
tool that checks such a document and, in some of them, simulates it. agenticspec describes
agentic development this way. orgspec describes an organization this way.

metaspec is the user interface of such a repository, written once:

- **Docs**: a static site. Every block by layer, every lifecycle, the KPI catalogue, every
  document drawn as a graph with its check result.
- **Studio**: a local application. The same pages live, plus work on a document: edit it, check
  it at every change, run it, compare variants, keep drafts, and do all of that together with an
  agent.

A repository that metaspec can load is a **pack**. metaspec describes a pack in one manifest of
its own; the pack knows nothing of metaspec. metaspec's code contains no word of any pack: no
block name, no layer name, no colour of a block, no rule id. The words are in the manifests.

metaspec is the top-level application over all spec packs. The packs it knows today are
agenticspec, orgspec and cloudspec (`packs/cloudspec.yaml`, since cloudspec has blocks).

## What exists today

Read on 2026-11-27 in agenticspec's working tree (uncommitted work included) and in orgspec's.

agenticspec has:

- A generator, `crates/agenticspec-docs` (2,836 lines of Rust). It compiles `blocks/` with
  `ess specify compile --format json`, reads `kpis/catalogue.yaml`, `architectures/*.yaml` and
  one experiment per architecture, re-runs each experiment, and writes Markdown pages and three
  JSON files. `--check` compares bytes with a fresh generation.
- A renderer, `crates/agenticspec-render` (4,314 lines of Rust). `page(architecture, result)`
  returns one self-contained HTML page: the graph with a deterministic layout (rows, barycentre
  sweeps, isotonic regression), and the sections of a simulation result.
- A Docusaurus site on `@beyond10x/docs-system` with five React components: `BlockMap`,
  `BlockHeader`, `Lifecycle`, `KpiCatalogue`, `ArchitectureFrame`.
- A Vue application over recorded agent sessions. It shares no code with the docs site and is
  not a UI of the building blocks.
- No studio. `epic:agenticstudio` is a draft: an agent channel, the graph as an editor, live
  checks, experiments from the editor, KPIs per part, drafts with revisions, and one operation
  set (select, then transform) for the user, the agent and the optimizer.

orgspec has blocks, types, example designs, a checker with `--json`, a KPI catalogue, and no user
interface.

What ties agenticspec's code to agenticspec:

- The table block → family → colour → icon exists three times (generator, renderer, site), and
  one block is in none of them.
- The renderer places a part in one of seven rows by a table of block names in the source, not
  by the layer of its block.
- Copy in the generator: the name of the field, a count of blocks that is stale, the prefix it
  strips from domain names, the name of a CLI command.
- The KPI vocabulary: its kinds, its statuses, its word for a mode.
- The source URL, the title, the navigation.

What is already data: the block list, the layers, the dependency edges, lifecycles, KPI rows,
document pages, the parts, links and markers of a document.

Evidence that the common part is small: on 2026-11-27 a scratch viewer for orgspec, 85 lines of
jq and sh around Graphviz, drew two views of any design (structure; who answers for what) with
the checker's violations in red. It reads only `parts`, `links`, `border` and the checker's JSON.

## What the packs share

Same in both repositories, apart from names:

- `blocks/system.yaml`, `blocks/ess-inputs.yaml`, `blocks/<N>-<layer>/<block>.yaml`: one ESS
  system, one domain per block, the layer in the directory name, dependencies downward only.
- `kpis/catalogue.yaml`: rows with `id`, `block`, a measure kind, `unit`, `summary`, `how`,
  `direction`, a direction per mode, `gate`, `reads` (events of the blocks), `status`.
- Composed documents: `parts` (a map from a name to `{block, ...fields}`), `links` (a list of
  `{from, to, carries, ...fields}`), `border` (names of parts), and a marked place written
  `{value, vary}` where a search may change a value.
- A tool that reads one document and answers: valid or not, and a list of findings that name a
  rule and a part or link.

Different, and therefore declared by the pack:

- Names: of the system, the blocks, the document classes, the link names, the rules.
- Containment. In orgspec a part sits in another part (`in`). In agenticspec a part exists once
  per instance of another part (`per`).
- What a good picture shows. orgspec needs two views of one design. agenticspec needs one.
- Extra document classes: types in orgspec; profiles and experiments in agenticspec.
- What the tool can do beyond the check: simulate, lower to ESS commands. The search is not in
  this list: metaspec runs it for every pack that has a check ("Score and search").

metaspec's own KPI catalogue is `kpis/catalogue.yaml`, format `metaspec-kpis/1`, embedded in the
binary. One row per quality measure: `id`, `block` (`quality`, the domain `metaspec.quality` of
metaspec's specification), `measure` (the question: `kpi_catalogue` or `specification`), `unit`,
`summary`, `how`, `direction` (`higher_is_better` or `lower_is_better`, ESS type
`metaspec.quality.Direction`), `modes` (empty), `reads` (empty), `status`. No row sets `gate`: no
threshold is invented; the ratchet holds the first value. The quality runner reads unit and
direction from it; `metaspec_core::quality::catalogue` refuses a row whose id is empty or blank,
an id on two rows, a row without unit or direction, and a direction outside the two words.

## The principle: metaspec knows the packs; a pack knows nothing of metaspec

1. metaspec reads a pack through a manifest of its own and a small set of neutral formats. The
   manifest and its adapters are metaspec's: the manifests of public packs are in metaspec's
   `packs/`, a private pack's manifest stays outside this repository and is given by its path
   at run time. A pack holds no file of metaspec, names no format of metaspec and has no command
   for metaspec; it never adapts to metaspec. metaspec adapts to the pack: the manifest states
   where the pack's things are, what they are called and how its own tool answers.
2. Reading costs nothing to adopt and executes nothing. Behaviour (check, run, apply) comes from
   the pack's own tool, run as the pack ships it and read by an adapter in the manifest (see
   "The tool adapter"), generic in metaspec's code.
3. One model, one component library, two shells. The docs site is the static export of the
   read-only part of the studio. A page looks the same in both.
4. What metaspec shows is what the pack's tool says. metaspec implements no rule of any pack. A
   finding, a KPI value and a refusal are the tool's.
5. A private pack stays on the machine. See "Private packs".
6. One application for every pack. No feature of metaspec is built for one pack only. A feature
   that one pack's tool supports is offered for every pack through the manifest's adapter, and
   what a pack lacks for it is listed as that pack's gap ("Gaps per pack").

## A pack

metaspec holds the manifest of every public pack it knows, `packs/<name>.yaml`, format
`metaspec-pack/1`; `metaspec pack check <name> --pack <dir>` reads it by the pack's name. A pack
metaspec does not know, such as a private pack, is read with a manifest given by its path:
`metaspec pack check --manifest <file> --pack <dir>`. The pack directory is always given
separately; nothing in it is read as a manifest.

```yaml
format: metaspec-pack/1
pack: orgspec
title: orgspec
summary: Building blocks of an organization.
visibility: public                 # public | private
source_url: https://example.org/orgspec

blocks:
  path: blocks                     # an ESS system; a layer is a numbered directory
  strip_prefix: org.

kpis:
  path: kpis/catalogue.yaml
  fields: { measure: measures, modes: postures }

documents:
  - class: organization
    title: Organizations
    paths: [organizations/*.yaml]
    shape: parts-links/1
    name: organization              # the key that holds the document's name
    contain: { in: in }             # a part sits inside the part its field `in` names
    views:
      - id: structure
        title: Structure
        layout: nested
        blocks: [organization, unit, position]
        carries: [reports_to, answers_to, escalates, delegates, hands_off]
      - id: subjects
        title: Who answers for what
        layout: rows
        carries: [accountable, decides, approves, proposes, responsible, serves, demand, settles]
  - class: type
    title: Types
    paths: [types/*.yaml]
    shape: records/1
    name: type
    tables:
      - { title: Kinds, at: kinds, key: name, columns: [block, is, summary] }
      - { title: Rules, at: rules, columns: [id, rule, summary, gate] }
      - { title: KPIs,  at: kpis,  columns: [id, block, measures, unit, summary] }

tool:
  run: [target/debug/orgspec]       # the pack's own tool, as the pack ships it
  verbs:
    check:                          # the adapter; see "The tool adapter"
      args: [check, --json]
      exit: [0, 1]
      at: /0
      error: /error
      valid: { at: /valid }
      findings:
        - at: /violations
          rule: "{/rule}"
          gate: { at: /gate }
          message: "{/message}"
          subject: { id: "{/subject}", link_when_contains: "->", unknown: document }

presentation:
  families:
    structure: { blocks: [organization, unit, role, position], colour: blue,  icon: boxes }
    authority: { blocks: [decision, delegation, policy],  colour: violet, icon: gavel }
```

The same manifest for agenticspec differs in names and in five places: `strip_prefix: agentic.`,
`kpis` with two catalogues, `path: [kpis/catalogue.yaml, fields/coding/kpis.yaml]`, and
`fields: { measure: kind, modes: modes }`, a top-level `counts` with the 14 ids of the pack's
`kpis/counts.yaml` (the loads and flow counts its tools answer beside the KPIs), one document
class `architecture` with `contain: { per: per }` and one view, and a `tool` whose `check` runs
`target/debug/agenticspec sim check --json <architecture>` and reads `valid`, `counts` and the
list `violations` (rule, gate at `/gate`, message, subject as for orgspec).

`kpis.path` is one path or a non-empty list of paths without repeats; the rows of every
catalogue, in the order of the list, are the pack's KPIs, and `kpis.fields` and
`kpis.directions` apply to each. Every path stays inside the pack, an id in two catalogues is a
`kpi_duplicate` as in one, and `counts.kpis` of `pack check` is the sum. A page that names the
catalogue as its source names the first path. One path is written back as the one string.

`counts` (top level, not `tool.verbs.check.counts`, which points at the findings per rule of a
check's answer) lists the ids a pack's tools answer among their KPI values that are no KPI: a
load or a flow count without a direction. Such an id enters no score, from the check or the
simulation, and its values per part go with it. An id that is also a catalogue row gives the
`pack check` warning `count_is_kpi`. A manifest that extends a pack and declares neither `kpis`
nor `counts` inherits both from the base.

cloudspec's (`packs/cloudspec.yaml`) has `strip_prefix: cloud.`, `kpis` (`kpis/catalogue.yaml`, 93
rows, with directions), two document classes
of `parts-links/1` with `contain: { in: in, per: per }`, `architecture` (`architectures/*.yaml`)
and `broken-architecture` (`architectures/broken/*.yaml`), each with an `exclude` for the
bindings, contracts and load profiles beside the architectures and `formats:
[cloudspec-architecture/2, cloudspec-architecture/1]` for the files of other formats among them
(KPI bindings, measured values), two views (`architecture`,
`layout: nested`, first, so each part is drawn inside its `in` or `per` container and the default
scene stays 1600 px wide at most, `story:cloudspec-views`; and `layers`, `layout: rows` with
`wrap: 8`), a third class
`broken-load-profile` of `records/1` (`architectures/broken/*.load.yaml`, a table of its
journeys and one of its parts), and a `tool` whose `check` runs
`target/debug/cloudspec check --json --batch --binding-beside <architecture>` (each architecture
with the binding beside it, `<name>.binding.yaml`, when there is one) and reads the answer's one
entry (`at: /results/0`) as orgspec's (`error`, `valid`, `violations`) with `counts: /kpis`, a
second finding list, `warnings`, with the same mapping and `gate: false`, and `not_run` at
`/not_run`, the binding rules not run without a binding. `classes` checks a broken load profile
as `check --json architectures/journeys.yaml --load <profile>` with `at: /0`, against the
architecture every broken profile names in its summary (see "Decided: the documents beside a
check"). Its parts name three words that are no domain of its
blocks, and `blocks.aliases: { group: architecture, node_pool: infrastructure, endpoints: edge }`
says which block each stands for. It reads the block word from `block`, else from `kind`
(`blocks.field: [block, kind]`), and maps each kind of cloudspec's `format.json` to its block
(`service`, `process`, `agent`, `frontend`, `snippet` and `ess_system` to `workloads`, `volume`
to `resources`, `human` and `remote_agent` to `actors`, and `endpoint` to `edge`, the block its
parent `endpoints` is aliased to). A kind that is the name of a block of `blocks/` (`scope`)
needs no alias of its own. A kind that is a contract of cloudspec (`queue`, `model_endpoint`, a
file of `contracts/`) is no block of `blocks/` and needs `blocks.contracts: { path: contracts,
layer: { number: 1, name: contracts } }`, which draws it in a block of its own in layer 1 (see
"Decided: contract blocks"). A kind cloudspec does not know, which an external part may keep
(`kind: payment_api`), stays in a block the pack does not have. A document of
cloudspec format 1 writes `block` on every part, which is read first; one of format 2
(`cloudspec-architecture/2`) writes `kind` alone.

Rules of the manifest:

- It is metaspec's file and lies outside the pack: under `packs/` for a public pack metaspec
  knows, anywhere outside this repository for a private one. A pack directory holds no file
  named like it; `scripts/check-pack-dirs.sh` fails on one.
- Every path is inside the pack. A path that leaves it is refused.
- A document class may name `exclude: [<glob>]`: a file its `paths` match and an `exclude` glob
  matches is not read. The glob matches the whole path in the pack and `*` does not cross a
  slash (a glob has no negation, and a pack may keep other files beside its documents). A
  leading `./` is no part of the match. An exclude that matches none of the files the paths
  match is named (`exclude_matches_nothing`).
- A document class may name `formats: [<value>, …]` (D285, `story:cloudspec-architecture-files`):
  a file its `paths` match belongs to the class when its top-level `format` is one of the values
  or it has no `format` (the retired form; a `format` that is no text, null, a number, a list
  or a mapping, counts as none, D301); any other file is left out as `exclude` leaves it
  out: no page, not counted, no finding. A class whose `formats` leave out every file is named
  (`class_empty`). The page of the class adds `, those whose format is one of <values> or
  absent`. Without `formats` every file is read, as before.
- `blocks.field` is optional: the part field that carries the block word, or an ordered list of
  them; `[block]` without it. A part's word is that of the first listed field it has as one
  word (see "Decided: the block word field").
- `blocks.aliases: { <word>: <block> }` is optional: a part whose block word is a key of the map
  is a part of the block its value names. It is applied once, when the graph of a document is
  read for its page; the graph carries the block and not the word written, so the style, a
  view's `blocks`, `hubs.blocks` and the grouping of the parts read the block. A value that is
  no block of the pack (a contract block counts as one), or a key that is a block of
  `blocks.path` or the domain of one (its name before `strip_prefix`), refuses the manifest (`manifest_invalid`, subject `alias:<word>`) at
  every command that loads the pack. A view's `blocks`, `hubs.blocks` or `collapse.blocks`, or a family's
  `blocks`, that names a key is a warning that names its block (`view_alias_block`,
  `family_alias_block`: "<word> is an alias of <block>; name <block>"). The keys are words of
  the pack (`metaspec pack words`, kind `block`). A word no key names and no block has stays as
  written and is drawn in the group of a block the pack does not have.
- `blocks.contracts: { path: <dir>, layer: { number: <n>, name: <text> } }` is optional, `layer`
  within it too: every `.yaml` or `.yml` file at any depth under the directory is a contract of
  the pack, and a block named after the file's stem (a contract block) that a part's word, after
  `blocks.aliases`, may name. It is drawn in `layer`, else in no layer. A path that is no
  directory of the pack, and a stem that is the domain of a block under another name, refuse it
  (see "Decided: contract blocks"). `also: [<glob>, ...]` and `strip: <suffix>` name contract
  files elsewhere in the pack (see "Decided: contract files beside the documents").
- A `parts-links/1` class may name `focus`: `false` writes no focus page of its documents,
  `{ min_links: <n> }` one only for a part with n links or more; without it every part has one
  (see "Decided: focus pages"); `sides` draws them with the callers left and the callees right
  (see "Decided: focus pages in sides"); `fold` writes their tables of parts and links folded
  (see "Decided: folded focus tables").
- A `parts-links/1` class may name `ignore: [<key>]`: top-level keys of its documents left unread
  on purpose. Any other top-level key metaspec does not read is a finding `unread_key` that does
  not gate (see "Decided: what metaspec does not read").
- A `parts-links/1` class may name `refs: [{ field, carries?, split? }]`, part fields whose
  values are links, and `tables` of its focus pages, `at` a part field (see "Decided: structured
  part fields").
- A `parts-links/1` class may name `nests: { field }`, the part field whose text is the digest of
  a document the part nests (see "Decided: a part that nests a document").
- A class may name `describe: [<field>, ...]`, the fields whose text describes a part or a link,
  the first one held as a text that is not blank; without it `summary`, then `description` (see
  "Decided: whether a pack carries meaningful metadata").
- `presentation` is optional. Without it a block's row is the layer of its domain and its colour
  is the colour of its layer, from a palette of metaspec. This is the one place a pack states a
  colour or an icon; a pack that needs none writes none.
- No number about the pack is written in the manifest or in any copy: counts are counted.
- `extends` names another pack: a pack metaspec knows (`packs/<name>.yaml`), or one whose manifest
  is given at run time (`--extends <file>`); see "Private packs". A manifest with `extends` may
  leave out `blocks`, `kpis` and `tool`: each is the base pack's, read in the base pack's directory
  (`--base-pack <dir>`); see "Decided: a pack that extends inherits".

### Levels of adoption, cheapest first

A pack is useful from the first level and may stop at any.

- **L0 blocks.** `blocks.path` only. Layer map, one page per block (depends on, used by,
  entities with lifecycle, commands, events, views, types). Works for any ESS system in numbered
  layers. Nothing is executed but `ess specify compile`.
- **L1 KPIs.** The catalogue: a searchable table, and the KPIs on each block's page.
- **L2 documents.** Document classes with a shape. Every document is a page; a `parts-links/1`
  document is drawn. Nothing of the pack is executed.
- **L3 check.** The manifest's adapter for `check`: the pack's tool runs on a document, and its
  findings are drawn on the graph and listed, per document and as a table over all documents.
- **L4 runs.** The tool `simulate` gives KPI values of a document from a run; the search of metaspec needs only L3.
- **L5 edit.** The tool's `apply`, or metaspec's generic edits: drafts, revisions, comparison,
  the agent channel.

orgspec today reaches L3: its manifest in metaspec reads `orgspec check --json` through an
adapter. agenticspec reaches L4: its manifest reads `agenticspec sim check --json` and declares
`simulate` as `agenticspec sim score` (see "Gaps per pack"). A manifest with `simulate` is L4
(it has `check`, which the schema requires); `metaspec search` runs at L3.

## Neutral formats

metaspec's own formats. A pack's formats stay the pack's.

- `metaspec-pack/1`: the manifest, with the adapters of the pack's tool. One producer: metaspec's
  maintainers (`packs/`), or the owner of a private pack (a file outside this repository). Schema
  `schema/metaspec-pack-1.schema.json`. The search stories added to it, the version unchanged:
  `kpis.directions` (`{ higher: [words], lower: [words] }`, the pack's words for a direction),
  `tool.verbs.simulate` (`$defs/simulate_adapter`, with `$defs/kpi_map`) and `batch` inside the
  adapter of `check` and of `simulate` (`story:search-batch-scoring`; `manifest::parse` enforces
  `limit` of 2 to 1000 as the schema does). `story:pack-kpi-catalogues` added `kpis.path` as a
  list of catalogues and the top-level `counts`; a manifest of one path and no counts is written
  as before.
- `metaspec-pack-check/1`: what `metaspec pack check --json` prints. `valid`, `errors` and
  `warnings` (`{code, subject, message}`); for a pack that loads also its name, visibility,
  `extends`, the level it declares, `counts` (blocks, layers, KPIs, planned blocks, document
  classes, documents), the layers with their blocks, the documents per class, and the state of
  the tool (`none`, `found`, `not_found`). One producer: metaspec.
- `metaspec-model/1`: the blocks, from the compiled ESS model. Layers, blocks, dependency edges
  with counts, and per block its entities, lifecycles, commands, events, views, types and source
  lines. One producer: metaspec, from `ess specify compile --format json`.
- `metaspec-kpis/1`: the catalogue with neutral field names (`measure`, `modes`), the pack's
  words for their values kept as data, and the pack's own columns kept as extra columns. Two
  producers, both metaspec: its own catalogue `kpis/catalogue.yaml` (rows as a pack writes them:
  `modes` a map from a mode to its direction, `gate` absent where no threshold is set), and the
  KpiCatalogue data of a generated KPI page (top-level `measure` and `modes` name the pack's own
  columns, `modes` of a row a list, the pack's other columns in `extra`, plus `layer`, `planned`
  and `route`). Schema `schema/metaspec-kpis-1.schema.json` takes both.
- `metaspec-graph/1`: one composed document. `parts[{id, block, kind, fields, inside, per,
  on_border, markers}]`, `links[{id, from, to, carries, fields, added_by}]`, `groups` from
  containment. `added_by` names what added a link the document did not write: the `field` of the
  class's `refs` entry (see "Decided: structured part fields"). Produced by metaspec's reader for `parts-links/1`, or by an adapter of the tool's
  `graph`. Revision of the search: the marker `vary` of a place (`$defs/marker.vary` of
  `schema/metaspec-graph-1.schema.json`) is a non-empty list of values or a mapping `{ min, max,
  step }`; the version unchanged. `unread` (optional, left out when empty, the version
  unchanged): the pointer of each top-level key of the document metaspec does not read.
- `metaspec-findings/1`: a check result. `valid`, and `findings[{rule, gate, subject, message}]`
  where `subject` is `part:<id>`, `link:<id>` or `document`. Counts per rule, and `kpis`, the
  KPI values of the document by KPI id, when the adapter declares them. Produced by
  metaspec only: the adapter of the manifest maps the tool's own answer to it.
- `metaspec-scene/1`: a laid-out view of a graph: boxes, groups, edge paths, labels, in
  coordinates. Produced by metaspec's layout, deterministic for the same input. The docs site
  and the studio draw the same scene. The badges of a view with hubs (`badges`, each a link
  drawn on its caller's box) and a box's `hub` are written only when the view has them. A
  collapsed region's box (`collapsed`: `parts`, `view`, `findings`) and a rolled-up edge's
  `count` and `links` are written only when the view collapses a region. A box's `nested` (the
  drawing of the document its part nests) and a graph part's `nests` are written only for a part
  that nests a document (see "Decided: a part that nests a document"), the versions unchanged.
- `metaspec-score/1` (`schema/metaspec-score-1.schema.json`): the score of one document, what
  `metaspec score --json` prints and each baseline and variant of a result holds. `state` (`ran`,
  `no_tool`, `no_check`, `not_trusted`, `timed_out`, `refused`, `failed`); for `ran` also `valid`,
  `gated` (the number of gated findings), `findings` (`metaspec-findings/1`) and `kpis`, one entry
  per KPI value in id order: `id`, `value`, `direction` (`higher`, `lower`, `none`), `gate` (the
  catalogue row's; shown, not tested), `source` (`check` or `simulate`) and `per_part` (part name
  to number) when a simulation gave them; any other state has `message` and no KPI values, and a
  state `timed_out`, `refused` or `failed` of a simulation that did not answer carries the check's
  validity, gated count and findings too, all three or none. `verdicts`, a KPI id to `better`, `worse`, `same` or `not_ordered`
  against the baseline, only on a score whose state is `ran` in a result. One producer: metaspec,
  from the tool's own answers.
- `metaspec-result/1` (`schema/metaspec-result-1.schema.json`): the result of a search. `pack`,
  `document`, `digest` of the document as read, `verb` (`search`), `baseline` (`{ score }`), `seed`
  (an integer, or null when nothing was drawn), `budget`, `deadline_seconds`, the optional
  `time_limit_seconds` (the wall clock of the whole search), `runs` (the tool runs the search
  used), `variants` (`{ id, edits, score }`, ids `v1` up in the order scored, `edits` a
  `metaspec-patch/1` from the original document), `trace` and `stop` (`{ reason, evaluated }`).
  The optional `front` (the non-dominated candidates, `baseline` for the original) and `best`
  (the one variant of a front of one variant better than the original), both recomputed on read
  ("Decided: shared search"); the optional `strategy` (`enumerate`, `hill_climb`, `beam`) and
  `beam_width` (with `beam` only); and, in a search with a reference, `order` (`distance`) with
  `reference` (`{ path, digest }`), each requiring the other; without `order` the front is by the
  KPIs. One producer: metaspec's search; an adapter of a pack's own `search`
  verb would map to it too, which is not built. agenticspec's `agenticspec-sim-result/1` was the
  first model for it.
- `metaspec-patch/1` (`schema/metaspec-patch-1.schema.json`): an ordered list of edits `{ format,
  edits }`, each tagged by `op` (`add_part`, `remove_part`, `set_field`, `add_link`, `remove_link`,
  `move`, `mark`, `unmark`, `set_border`, `pack_verb`), a subject `part:<name>`, `link:<id>` or
  `document`. A search writes `set_field` only. See "Operations".
- `metaspec-page/1`: one generated page: front matter, Markdown, and the data of its components.
- `metaspec-document/1`: the data of one page `metaspec render` writes (wave 2): the graph, the
  check, the findings with the views they are drawn in, the scenes. One producer: metaspec.
- `metaspec-trust/1`: the trust file in the user's state directory. One producer: metaspec.
- `metaspec-quality/1`: the report of one quality question over one pack, what
  `metaspec quality kpis --json` (question `kpi_catalogue`) and `metaspec quality spec --json`
  (question `specification`) print. `pack`, `visibility` (`public` or `private`, of the
  manifest the pack was measured with; additive, optional for a reader, D390), `question`,
  `source_digest` (`sha256:` over the manifest, the compiled blocks, the KPI rows, the documents
  and, when the pack has any, the contract blocks (name and layer) the measures read; no path of
  the checkout), `measurements[{measure, unit, direction, reading, behind}]`, one per measure of
  the question in metaspec's catalogue, in its order, unit and direction copied from that
  catalogue; a reading is `{kind: value, value}` or `{kind: gap, gap}`; `behind` is
  `[{kind, name}]` with the names as the pack writes them (kinds of
  `metaspec.quality.BehindKind`), empty for a gap (the schema refuses a name behind a gap
  reading). `gaps[{kind, feature, needs, summary}]`: each gap reading is also a gap of kind
  `measure` with the measure id as its feature; `needs` is the level of adoption whose input the
  pack lacks, or null for metaspec's own gap, a measure not built yet. One producer: metaspec;
  the command validates the report against the schema before it prints it.
- `metaspec-quality-baseline/1`: the baseline of one measure for one pack, the file
  `<pack>/<measure>.json` that `metaspec quality ratchet` writes: `format`, `pack`, `measure`,
  `value`, `direction` (the one it was taken with) and `source_digest` (of the report the value
  was taken from). One producer: metaspec.

Every format has a JSON Schema in `schema/` and a version in its name. A manifest in a version
metaspec does not know is refused with both versions named. A pack's tool answers in the pack's
own format; metaspec never asks it for one of its own.

## The tool adapter

The pack's tool is a process the pack ships for its own use; it knows nothing of metaspec. For
each verb metaspec offers, the manifest's `tool.verbs` holds an adapter: how metaspec runs the
tool and how it maps the tool's own answer to a neutral format. The mapping is declarative and
generic in metaspec's code; no adapter names a word of a pack in the code. A verb the manifest
does not declare is not offered for that pack; nothing is asked of the tool (there is no
`describe`).

`check` (L3) is the verb built today. metaspec runs `<tool.run> <args> <document>` in the pack
directory with stdin closed and reads stdout as JSON:

- `exit`: the exit codes that come with an answer (default `[0]`). Another exit code is a failed
  run, unless `error` finds a text.
- `at`: a JSON pointer to the document's result in the answer (default: the whole answer).
  Every other pointer is relative to it.
- `error`: a pointer to a text that, when the result has it, refuses the document with that
  text, whatever the exit code.
- `valid`: a test, `{ at: <pointer> }` for a boolean or `{ at: <pointer>, equals: <value> }`;
  without it, a document is valid when no finding is gated.
- `counts`: a pointer to a mapping from a rule to a count.
- `kpis`: a pointer to the KPI values of the document, a mapping from a KPI id to a number (an
  answer without it: no values; a value that is no number: a failed check). The document's page
  has a section "KPIs" with one row per value, in the order of the pack's KPI catalogue and
  with its unit and summary, then the ids the catalogue does not hold. These are values the
  tool reads from the document as written, before any run; a simulation's values come from
  `simulate`.
- `findings`: lists of findings, each `{at, rule, gate, message, subject}`, in the order the
  findings are shown. `rule` and `message` are templates: `{<pointer>}` stands for the text at
  that pointer in one entry. `gate` is `true`, `false` or a test of the entry. `subject` is
  `document`, or a rule: `id` (a template) and either `link_when_contains: <text>` (an id that
  contains the text is a link, any other a part) or `kind: <template>` with `kinds` (the
  template's value names `part`, `link` or `document`). `unknown: document` makes an id that the
  drawn graph does not have a finding about the document, with the id put before the message
  unless it is the document's name.
- `not_run`: `{ at: <pointer>, message: <text> }`, the rules the tool did not run on the
  document, a list of rule ids (left out of the answer, or null: none). Each is a finding that
  does not gate, about the document, with `message` (without it, metaspec's own), after the
  findings of `findings`. An entry that is no non-empty text is an answer the adapter cannot
  read. Such a finding carries `not_run: true` in `metaspec-findings/1` (an optional member;
  left out, false). A rule not run never makes a document invalid, and the page and the score
  list it, so a document is not drawn as checked by a rule that did not run. The rules page
  counts it in a column of its own, "not run on" (written only when a document has such a
  finding), never among the documents that break the rule, and the rule's gate is read from
  its breaks alone; a rule only ever not run has no row and is named below the table.
- `outcome` on a finding list and on `not_run` (D610 to D619): an outcome beyond a break,
  `unknown` (the tool could not decide the rule) or `excepted` (the tool accepts the break).
  Written as the outcome itself, every finding of the list (or every rule not run) has it; as
  `{ at: <pointer>, map: { <text>: unknown | excepted } }`, the value at `at` (in the entry for a
  finding list, in the result for `not_run`; a text, or a number or boolean written out) is
  looked up in `map`, and a value `map` does not name, or none, is no outcome. The finding
  carries `outcome` in `metaspec-findings/1` (optional; left out, an ordinary finding) and never
  gates: an entry mapped to an outcome whose `gate` is true is an answer the adapter cannot
  read, and a finding list with `gate: true` and an outcome written as itself is refused by the
  pack schema (D637). `valid` and the check sentence do not change; the rules page counts such a
  finding among the documents a rule was "not run on", never among those that break it, with
  the outcome after the count (D640), and the gate cell of a page and the title of the
  finding's mark on a graph or a matrix read the outcome (D639).
- `classes`: `{ <class>: { args, at } }`, per document class of the same manifest, the
  arguments its documents are checked with in place of `args` (the document's path still
  appended) and where their result is in place of `at` (left out: `at`). Every other pointer
  reads that result. A key that is no class of the manifest refuses it (`manifest_invalid`).
  metaspec finds a document's class by its path; a search checks its candidates as documents of
  the class of the document it varies, and in no batch when that class has an entry. It lies
  inside `tool`, so the trust of the tool covers it.
- `ignore`: `[<member>]`, top-level members of the result left unread on purpose (echoes of the
  input). Any other member outside the first segment of the pointers above (`valid`, `error`,
  `counts`, `kpis`, each `findings[].at`, `not_run.at`, `not_run.outcome.at`) is a finding
  `unread_member` that does not gate, about the document, its message starting with the
  member's pointer; an empty pointer reads the whole result, and an answer read through an
  entry of `classes` gives none.
  After those, each key of the graph's `unread` is a finding `unread_key`, alike. `ignore` lies
  in `tool`: changing it means trusting the tool again. Both come after the tool's findings and its rules not run, and only when
  the tool answered (see "Decided: what metaspec does not read").

The result is `metaspec-findings/1`, validated against its schema; an answer the adapter cannot
read is a failed check, shown as such. orgspec's adapter reads `orgspec check --json`,
agenticspec's reads `agenticspec sim check --json`; the two
fixture packs answer in two other shapes (a list with exit 1 for an invalid plan, and an object
with a verdict word and a kind field per finding), so the mapping is tested on both.

What a known pack's tool answers is also recorded: `fixtures/answers/<pack>/<class>/` holds
invented documents, the tool's stdout and exit code for each (`scripts/record-answers.sh <pack>
<pack-dir>`, run by hand on a checkout of the pack), and the `metaspec-findings/1` the adapter
of `packs/<pack>.yaml` reads from them. The tests compare that result byte for byte and run no
pack's tool; the acceptance runs the tool itself on the same documents.

`simulate` (L4, `story:search-simulate-adapter`) takes the same form and is built. metaspec runs
`<tool.run> <args> <document>` in the pack directory, stdin closed, under the deadline of a run,
and reads stdout as JSON. `args`, `exit`, `at`, `error` and `valid` read as in `check`, except
that the exit code decides before the error text: an exit outside `exit` is a failed run, with
the text at `error` as its message when the answer has one; only with an exit in `exit` does
that text refuse the document, and `valid` false refuses it too. `kpis: { at, value }` is a
mapping from a KPI id to a number, or to an object with the number at `value` (required in the
answer); `per_part: { at, value }` a mapping from a part name to such a mapping. A value that is
no number fails the run; a value per part of a KPI id the simulation gave no value for is
dropped. `subjects: { <axis>: { at, value } }` (`story:keyed-figures`, D273) reads, per axis, a
mapping from a subject's name to such a mapping; the axis is a word of the manifest, matched to
nothing of the catalogue (its `over:` stays unread), and an axis the answer does not hold gives
nothing. Each value is a figure of the score (`figures`: `id`, `axis`, `subject`, `value`, the
row's `direction` and `gate`, `source: simulate`), apart from `kpis`, whose `value` is the whole
document's (D272). The order is dominance over the KPI values and the figures, each figure by its
id, axis and subject, a KPI by its id, never one for the other (D286). In `verdicts` and
`gate_failed` a figure is written `<id> of <axis> <subject>` and a KPI by its id, each part with `~`
as `~0` and a space as `~s`: a written part holds no space, so no two keys share a name. A figure
one score lacks counts as a missing KPI does, and a figure gates through its row's `gate`. No goal
per figure (D274). The result is the KPI values of a score (`metaspec-score/1`, `source:
simulate`), not a result of its own. What a pack tool must accept and answer for it: one document path as the last
argument, fixed arguments in `args` (a profile inside the pack, a fixed seed), JSON on stdout
by the KPI ids of the pack's catalogue (an id the catalogue does not list gets the direction
`none` and is not refused), and the same answer for one document every time. A manifest with
`simulate` has `check` (the schema requires it) and is L4; the digest `metaspec trust` records
covers the verb, so a pack that adds it asks for trust again.

`compare` (L4 beside `simulate`, `story:reference-distance`, D277 to D281) compares the
simulation of a document with a reference, a measured file inside the pack. It runs only with
`--reference` (`score --simulate`, `search --simulate`), after the simulation of a document
answered: metaspec writes that answer into a file `simulated-<n>.json` of a scratch directory of
its own and runs `<tool.run> <args>` with no document appended. The answer is the value at the
simulate adapter's `at`, written as JSON, the same whether the simulation ran alone or in a batch
(for a batch, its entry): a compare reads one document's simulation, never the whole stdout of a
run (D303). The scratch directory is the candidate's directory in a search, else
`<state>/compare/<pid>-<n>/` under metaspec's state directory, made new for the run and removed
after it (D302). In each argument `{reference}` stands for the reference's path and `{simulated}`
for that file, both replaced in one pass from left to right: a placeholder inside a value put in
(a reference named `{simulated}.yaml`) stays as it is (D304). An exit outside `exit` fails the
run, and the document's score is `failed` with the check's validity and findings and without KPI
values, as a simulation that did not answer leaves it (D280); the other candidates keep their
scores. `groups: { <group>: { at, per_subject?, verdict? } }` reads per group, a word of the
manifest, a mapping from a KPI id to an entry, or with `per_subject` from a subject to such a
mapping; `verdict`, `difference`, `measured`, `simulated`, `unit` and `reason` point inside an
entry. A group's own `verdict` is the word for an entry with no text at the adapter's `verdict`:
a tool may list figures apart, without a verdict of their own (cloudspec's figures with no KPI
yet); without the word such an entry fails the run (D305). Each entry is one element of the
score's `distance`: `group`, `subject` only when the group has subjects (a group without them has
no `subject`, not a null one), `id`, `verdict`, and for an entry with a number at `difference`
also `measured`, `simulated`, `difference` and `distance`. `distance` is `|difference|`, lower is
better, an integer while the difference is one. An entry without a number at `difference` is not
comparable: it keeps the tool's `verdict` and `reason` and has no numbers (D302). Every figure of
the tool's answer is in `distance`, those listed apart included (D305). The verdict and the
tolerance are the tool's data: metaspec has no tolerance of its own (D279), and a figure the tool
did not compare is listed with its reason and has no distance to rank. A reference that leaves the
pack or names no file is refused as a document is; `--reference` needs `--simulate` and a
manifest with `compare`. The exit codes (D302): `--reference` without `--simulate` is bad usage,
exit 2, in `score` and `search`; a manifest without `compare` refuses it, exit 1; a reference
outside the pack is exit 2 in `score` (bad usage, as a document outside it) and exit 1 in `search`
(its run refuses it as it refuses a pack). Without it no compare runs and a score or a search is
as before, byte for byte (D278). A manifest with `compare` has
`simulate` (the schema requires it); the digest covers the verb. A search with a reference ranks
by distance ("Decided: shared search", `story:reference-ranking`).

`batch` is an optional part of the `check` adapter and of the `simulate` adapter, for a tool whose
start costs more than a document (`story:search-batch-scoring`, built): `{ args, limit, at }`. `args` follow `tool.run` for a batch run (the single-document
`args` are not used); `limit` is the most documents of one run, an integer from 2 to 1000 (the schema and
`manifest::parse` both refuse any other), so a batch holds at most 1000 candidates; `at` is a JSON pointer to the list of results, and every
other pointer of the adapter (`valid`, `findings`, `counts`, `kpis`, `per_part`, `error`) is
relative to one entry of that list, as `at` of the single adapter is relative to the answer. A
pack tool for it:

1. accepts `<tool.run> <batch.args> <path-1> ... <path-n>`, 1 to `limit` document paths last,
   stdin closed, the pack directory as working directory, no network;
2. prints one JSON answer whose list at `at` has exactly one entry per path, in the order of the
   arguments, each entry shaped like the single-document answer at its own `at`;
3. answers a document it refuses as an entry that carries the text `error` points at, the other
   entries still answered; an exit code listed in `exit` comes with an answer, any other exit, a
   missing list or an entry count other than n fails the whole run;
4. gives the same answer for one set of documents whatever the order and the batch size, so a
   candidate has one score.

An entry's error text is a refusal of that candidate (unlike the single `simulate` adapter, where
the exit code decides first: a batch has one exit for all its entries); an exit outside `exit`
fails the whole batch. metaspec uses a batch only in a search, and only where the manifest
declares it for the verb: the group of next candidates is the largest `limit` in use, never more
than the budget left, and each verb splits a group by its own `limit`; the tool runs once per
part, and each entry is mapped as a single answer. The baseline is one single run. `--deadline` is
the deadline of one run, a batch included: a batch over it is killed with everything it started
and each of its candidates is `timed_out`; a failed batch marks its candidates `failed` and the
search goes on with the next batch. A search gives the same result with a batch and with one run
per candidate on the same document and seed, apart from `runs`. For `check` the two always agree,
since an error text refuses a document whatever the exit. For `simulate` they agree when the
tool's refusal exit is listed in `exit`: the single run then reads the refusal from an exit that
comes with an answer, as a batch entry does. `runs` counts the batch runs plus the baseline, per
verb.

`search` is not a verb of the manifest: metaspec runs the search, generates candidates from the
marked places and asks the tool to score each through `check` and `simulate` ("Score and
search"). A pack may still declare a verb `search` of its own; that is not built (the schema of
`metaspec-pack/1` refuses it today), and metaspec would then show both results. `graph` and
`apply` stay to come, in the same form: `graph` (an adapter to `metaspec-graph/1`, where the
generic reader is not enough, such as a pack whose defaults add links) and `apply` (a
`metaspec-patch/1` translated to the tool's own edit, or metaspec's generic edits).

Running a pack's tool is running code from a repository. So:

- L0 to L2 execute nothing of the pack.
- metaspec runs a tool only for a pack the user trusted: `metaspec trust <name> --pack <dir>` (or
  `--manifest <file>`) records the digest of the manifest's `tool` section, adapters included.
  A changed `tool` section asks again. `metaspec trust --remove <name> --pack <dir>` withdraws
  the trust of that directory.
- The tool gets the pack directory as its working directory and no network by default.

## Score and search

metaspec scores and searches for every pack whose manifest has a `check` adapter. It scores
nothing itself: validity, findings and KPI values are the tool's answers, read through the
adapters above.

- `metaspec score <NAME | --manifest FILE> --pack <DIR> <DOCUMENT> [--json] [--deadline SECONDS]
  [--simulate [--reference FILE]]` scores one document (a path inside the pack; one that leaves it is bad usage,
  exit 2): the `check` of the pack's tool, run only for a trusted pack, as `render` runs it. It
  prints `metaspec-score/1`. With `--simulate` the KPI values come from the simulation as well: it
  runs after the check answered, a KPI id both answered takes the simulated value (`source:
  simulate`), validity and findings stay the check's. A manifest without `simulate` refuses the
  flag, exit 1. With `--reference` the simulation is then compared with that file by the pack's
  `compare` and the score holds `distance` (above); `--reference` without `--simulate` and a
  reference that leaves the pack are bad usage, exit 2, and a manifest without `compare` refuses
  the flag, exit 1. Exit 0 when scored, 1 when the pack is refused or the tool did not answer (its
  state printed), 2 on bad usage.
- The direction of a KPI is the catalogue row's `direction` word read through the manifest's
  `kpis.directions` (without it the words are `higher_is_better` and `lower_is_better`, those of
  metaspec's catalogue). A word in neither list, and a KPI id with no catalogue row, is `none`;
  a word in both lists, or a blank one, refuses the manifest. A verdict of a KPI against a
  reference score is `better`, `worse` or `same` in its direction, and `not_ordered` for direction
  `none`, a KPI in one score only or two directions; integers are compared exactly, other numbers
  as f64.
- `metaspec search <NAME | --manifest FILE> --pack <DIR> <DOCUMENT>
  [--strategy enumerate|hill_climb|beam] [--beam-width N] [--budget N] [--time-limit SECONDS]
  [--deadline SECONDS] [--seed N] [--simulate [--reference FILE]] [--out FILE]` searches the marked values of one
  `parts-links/1` document and writes `metaspec-result/1`, to `--out` or stdout, validated first.
  `--strategy` takes `enumerate` (the default), `hill_climb` and `beam`; `--beam-width` (at least
  1, default 4) is read by `beam` only: given with another strategy, the default `enumerate`
  included, it is refused with exit 2 and one line naming the flag and the strategy. It scores the original document (the baseline), then the candidates of the
  document's space, each by one `check` run of the tool on the candidate (and with `--simulate` one
  `simulate` run too; without the flag a search never runs `simulate`). With `--reference` each document whose
  simulation answered is compared with the reference too, one `compare` run each, and its score
  holds `distance`, and the front, `best` and the moves order by distance ("Decided: shared
  search"); `--reference` without `--simulate` is bad usage, exit 2, and a reference
  outside the pack, or a manifest without `compare`, is refused with exit 1. The original is not
  changed. Every scored candidate is a variant with its `set_field` edits and its score with
  verdicts against the baseline. A refused, failed or timed-out candidate is listed in its
  state and does not stop the search. Exit 0 when a result is written, 1 when the pack is refused,
  its tool is not trusted, its manifest has no `check`, the document is no `parts-links/1`
  document of the pack or has no marked place, or its space is too large to number, 2 on bad usage.
- The space is the document's marked places, `{ value, vary }`, in document order (parts, links,
  the document), and a candidate changes only those, each by `set_field` ("Operations"). The
  points of the space are numbered: 0 the original, 1 upward the other combinations, the last
  place fastest.
- Bounded enumeration scores the points from 1 up when they fit `--budget` (default 50), and
  draws nothing; when there are more it draws `--budget` of them without repeat ("Decided: shared
  search"), so a space too wide to list is searched in its budget. The deadline of a run is the
  smaller of `--deadline` (default 30 s) and the time left of `--time-limit` (default 300 s, the
  whole search); a run over it is killed with everything it started and its candidate is
  `timed_out`.
- A pack's tool runs only for a trusted pack, a search included: `metaspec trust`.

## Presentation

One table per pack, in the manifest, read by every part of metaspec. It replaces the three copies
in agenticspec.

- A family groups blocks under one colour and one icon. Colours are names of a palette of
  metaspec that passes the contrast rules in both themes; a pack never writes a colour value.
- A block in no family is drawn with the colour of its layer, and metaspec says so in
  `metaspec pack check`. No block is ever "other".
- A view of a document class says which blocks and which link names it shows and how it is laid
  out: `rows` (a part's row is its block's layer or its family's row), `nested` (a part is
  drawn inside the part that contains it), `matrix` (a table of callers by targets, see
  "Decided: matrix view") or `lanes` (one band per sequence of the document, see "Decided:
  sequences and lanes"). A view may draw hubs apart (`hubs`): each hub once,
  each link to it a badge on its caller. A view may collapse regions (`collapse`): each
  collapsed region one box, with a view of its own parts.
- Words: a pack may rename a block or a link name for display (`vocabulary`). The identifier
  stays visible on hover and in every link.

## Docs

One site for every pack, titled metaspec ("Decided: one site for every pack"):
`metaspec docs build --pack <NAME|FILE>=<dir> [--pack ...] --out <dir>` (or
`[NAME | --manifest <file>] --pack <dir>` for a site of one pack) writes pages and data, each
pack's under `/<pack>`; `--check` compares bytes with a fresh generation and lists files it does
not own. No file of the output is edited by hand.

Pages, all generated:

- The layer map: every block on its layer, dependency edges on hover.
- One page per block: what it depends on, what uses it, each entity with its lifecycle as a
  diagram, commands with their refusals, events, views, types, its KPIs, the documents that use
  it.
- Planned blocks: blocks the KPI catalogue or the pack's design names before `blocks/` has them.
- The KPI catalogue: search, filter by block, measure, status and gate.
- Per document class an index, and one page per document: its views as graphs, its check result,
  its parts and links as tables, its marked places, and the result of a search when the build is
  given one (`--result`).
- Per `records/1` class one page per document with the tables the manifest names.
- A rules page: every rule id the tool reports across all documents, with the documents that
  break it. For a pack with broken examples (one per rule) this is the proof that each rule can
  refuse. It lists the tool's rules only: metaspec's own findings `unread_key` and
  `unread_member` stay on the document pages and count in no rule broken on the pack's page.

Hand-written pages stay in the pack (`docs/`), as today.

Delivery: a Docusaurus preset, `@beyond10x/metaspec-docusaurus`, on `@beyond10x/docs-system`. A
pack's `website/` holds its identity and its hand-written pages; the preset adds the generated
pages, the sidebar and the components. The docs build runs no search and no simulation: a
page shows the result it is given, or says it has none. A result is given to the build with
`--result <FILE>` (`story:search-result-page`), repeatable, one per document: a
`metaspec-result/1` that `metaspec search` wrote, which must name a pack of the site, a
`parts-links/1` document of that pack and the digest of the document as read, each of its scores
naming that pack and document. A result for another pack or document, an invalid one, a digest that
differs or a second result of one document refuses the build, exit 1, naming the file. The page
draws the section "Run" (`ResultSections`): the baseline, the seed, the budget, the number of tool
runs, why the search stopped, and one row per variant with its edits, state, validity, gated
findings and KPI values with the verdict the result records; it computes no comparison.

`ResultSections` draws the front and the best variant as the result records them
(`story:search-result-best`): the front is listed as its own block above the table of variants,
its member `baseline` as the baseline row, the document as written, and each variant of it with a
link to its row and its edits (a click on the link clears the search and the state filter of the
table, so the row is drawn and reached); in the table each variant of the front carries the mark "front" and
the variant `best` names carries the mark "best", each a word with an accessible name and not a
colour alone. A variant whose score records `feasible` false is shown as not feasible and is never
marked. The facts name `strategy` and `beam_width` when the result has them. The component reads
`front`, `best` and `feasible`, states no predicate and computes no order. The hand-written results
`fixtures/expected/search/best/beam-best.json` (a beam of width 2 whose front is one variant that is
best, beside one variant that is not feasible) and `baseline-front.json` (a front of the baseline and
one variant incomparable with it, no best) are its test data.

The components are a package, `@beyond10x/metaspec-ui`: `LayerMap`, `BlockHeader`, `Lifecycle`,
`KpiCatalogue`, `GraphView` (draws a `metaspec-scene/1` as SVG in the page, no frame),
`FindingsList`, `RecordTable`, `ResultSections`, `PageLinks`, `pairSelection` (no component: what
one view selected, as the refs another view marks; "Decided: paired views"). They take data and a
presentation table and know no pack.

## Studio

`metaspec serve --pack <dir> [--pack <dir>]` serves on the loopback address only.

### Screens

- **Pack**: the layer map, counts, the state of the pack (valid, warnings, what
  `metaspec pack check` says), the documents with their check status.
- **Reference**: the docs pages, live. A change of a file of the pack shows without a reload.
- **Document**: the graph in its views; the findings beside it and on it; a part or link opens
  its fields, its block's page and its KPIs. The check runs when the file changes.
- **Draft**: the document as an editor. Every edit is checked before it is taken; a refused
  edit shows the rule and changes nothing. Revisions, undo, comparison of two revisions side by
  side (graph and findings and KPIs).
- **Runs**: start a run of the tool on a document or a draft; the result; KPIs per part,
  baseline against best; the variants; accept a variant as a new revision of the draft.
- **Agent**: a conversation with an agent that works on the open draft through the same
  operations as the user.

### Operations

One operation set for the user, the agent and the search of metaspec, as agenticspec's draft epic
states it: select, then transform. A search emits only `set_field` edits, on marked places
(`decision-blocker:search-edits`, answer A; so the code is today); a pack's own edit verbs are not
part of a search.

- Generic edits, valid for every `parts-links/1` document: `add_part`, `remove_part`,
  `set_field`, `add_link`, `remove_link`, `move` (containment), `mark` and `unmark` (a place a
  search may vary), `set_border`.
- A pack's own edit verbs are declared in its manifest with an adapter: agenticspec's `wrap` and
  `replicate` are such verbs. Not built: the adapter is `apply`, deferred to a later epic by the
  answer of `decision-blocker:search-edits`.
- A `metaspec-patch/1` is an ordered list of edits. It is applied as a whole or refused as a
  whole, and it is one revision.
- The agent has four tools: `query`, `apply` (with `dry_run`), `check`, `simulate`. They are the
  server's commands, also offered as an MCP server (`metaspec mcp`), so an agent session outside
  the studio works on the same draft.

A draft is a base document (its digest) and its patches. It lives in the studio's state, not in
the pack, until the user saves it: then metaspec writes the document file with the edits and
nothing else changed, comments included. An edit that cannot be written that way is refused.

### Server

- The studio's own nouns are an ESS system, `metaspec`: pack, document, draft, revision, patch,
  finding, run, variant, agent session, tool call. Its views and commands are the server's API,
  generated; a channel carries changes to the browser. The UI is modelled in `ess-ui/1` and
  held by `ess ui check`. This is modelled before the server is written.
- Pack data is derived from the files and cached by the digest of its sources. Drafts, runs and
  agent sessions are in a store in the user's state directory, one per pack.
- Layout runs in the server; the browser draws scenes. The same layout code produces the scenes
  of the docs build.

## Private packs

A pack of one real organization is private. metaspec is public. The rules:

- metaspec's repository holds no content of any real pack: no block, no document, no finding.
  It holds the manifests of the public packs it knows (`packs/`, and only there). Its fixtures
  are two invented packs with different vocabulary (see "Proof of generality").
- A private pack's manifest is never in metaspec's repository: it lives outside it (with the
  owner of the private pack, never in the pack itself) and is given by its path at run time
  (`--manifest <file>`).
- `visibility: private` in the manifest: `docs build` marks every page as private and refuses a
  publication target; `serve` shows a private marker in the header.
- `extends`: a private pack's manifest names the public pack it builds on and adds documents,
  document paths (a type path) and presentation. The name resolves to `packs/<name>.yaml`, or to
  a manifest given at run time (`--extends <file>`). The blocks, the KPI catalogue and the tool
  it leaves out are the public pack's, read in that pack's checkout (`--base-pack <dir>`). The public pack never names the private
  one. The studio loads both and shows which pack a document comes from.
- The studio makes no network request of its own: fonts and scripts are served from the binary.
- The agent channel sends what the agent reads to a model provider. For a private pack it is
  off until the user turns it on for that pack.
- Drafts, runs and the cache of a private pack are in the user's state directory, never in the
  metaspec checkout.
- metaspec's gate carries the same guard as orgspec's: a deny list outside the repository,
  checked before commit and push.

## UX rules and gates

Taken from the rules agenticspec's site already holds, as the floor:

- Layout: no sideways page scroll, nothing past the viewport except code, no cut text without a
  title, 0 serious or critical accessibility violations (axe, WCAG 2 A to 2.2 AA), both themes.
- Viewports that gate: 1440×900 and 1280×800. Measured and reported: 1024×768, 768×1024,
  390×844.
- A ratchet: a baseline of counts per scenario; a better value is taken into the baseline, a
  worse one fails. A closed finding without a regression test fails.
- Tests draw from fixtures, never from a running server per test. A test is killed at 60 s and
  the test step ends within 120 s.
- A graph is readable without colour: a block's family is also an icon and a label; a finding
  is also a mark and a row in the list.
- Every scene, table and filter state has a URL.

## Proof of generality

metaspec must not become agenticspec's UI with a second skin, nor orgspec's. It is the top-level
application over all spec packs: whatever it can do with one pack it must do with every pack it
knows (agenticspec, orgspec and cloudspec). Four gates:

- **Two fixture packs** in `fixtures/packs/`, both invented and small, with different words,
  different containment (`in` against `per`), different KPI field names and a tool written as a
  shell script that answers from files in a format of its own, a different shape per pack.
  Their manifests are metaspec's, `fixtures/manifests/<name>.yaml`; a fixture pack directory
  holds nothing of metaspec (`scripts/check-pack-dirs.sh`). Every test of the generator, the
  layout and the components runs on both.
- **No pack vocabulary in the code.** A check fails when a block name, link name, rule id or
  KPI id of a real pack or of a fixture pack appears under `crates/` or `web/*/src`. The
  manifests (`packs/`, `fixtures/manifests/`) are where those words belong and are not searched.
- **No feature for one pack only.** A feature that one pack's tool supports is offered for
  every pack through the manifest's adapter. What a pack lacks for it is written down in "Gaps
  per pack", per pack, not worked around in the code.
- **The acceptance test of each wave** loads the three real packs from their checkouts
  (`metaspec pack check <name> --pack <dir>`, manifests from `packs/`) and compares counts with
  what each pack's own gate prints; no pack directory it is given holds a manifest of metaspec.

## Gaps per pack

What each known pack lacks for a feature metaspec offers. A gap is closed in the pack (its own
tool, its own documents) or in a neutral format, never by code for one pack.

- **orgspec** (L3). Its defaults add links the generic reader cannot see: a finding on such a
  link is a row, not a mark, until an adapter for `graph` reads the links its checker adds (no
  broken design or example needs it today). No `presentation` yet. Score and search
  (`story:search-orgspec`, at its main): its catalogue writes `higher` and `lower` for a
  direction, mapped by `kpis.directions` (no gap). `orgspec check --json` answers a count per
  rule at `/kpis` of its one entry, read as `counts` and as `kpis`; 19 of the catalogue's 111 KPIs
  (status `checked`, each `lower` and gated) are among them, so a score orders only KPIs better
  when lower. Three examples mark places `{ value, vary }` (no gap); the acceptance searches a
  copy of an example with one field it marks. Gaps: the rules of its types and of its reader are
  counted at the same place with no catalogue row, so they enter a score as KPIs with direction
  `none`; its 7 `simulated` KPIs have no verb of its tool
  that answers them, so no `simulate` adapter; its 85 `planned` KPIs, every `higher` one among
  them, have no value; the answer's 8 `measures` (`agent_seats`, `positions`,
  `reporting_depth_max`, `seats`, `span_max`, `subjects`, `subjects_with_accountable`, `units`)
  have no catalogue row and are not read.
- **agenticspec** (L4). Its manifest reads `agenticspec sim check --json <architecture>`
  (`agenticspec-check/1`). A file the tool cannot read is answered on stderr with no JSON, so
  it is shown as a failed check, not a refusal: the adapter's `error` has nothing to point at.
  The pack has no broken architectures, so its rules page lists no rule; the acceptance proves
  the mapping on the invented cases of `fixtures/answers/agenticspec/`. The KPIs of an
  architecture as a whole (its catalogue's block `architecture`, read from the document before
  any simulation) come with an accepted architecture's answer at `/kpis` and are read by the
  adapter's `kpis`; a refused architecture's answer has none, so its page has no section
  "KPIs". Not shown: the answer's `single_points` (the parts the architecture cannot lose: a
  list of part ids with no neutral field; a mark per part would need findings that are not
  violations), `nested` and `ingresses`; and the comparison of every architecture on these KPIs
  in one sortable table that agenticspec's catalog index has (the class index of metaspec lists
  checks, not values). Sections of its own pages at its main with no counterpart yet (parity):
  "Policies", "Contract" (the contract `agenticspec sim contract` derives), "Nested
  architectures" and "Packs and fields". Its manifest declares `simulate` as `agenticspec sim
  score` (agenticspec main d34ea91 or later; it takes one architecture document, answers JSON
  on stdout, exit 0 answered, 3 refused, 1 and 2 failed), so its KPI values come from a run; `sim
  run` takes an experiment and writes files, and no adapter reads it. No batch verb: a search
  scores one candidate per run. Its own search stays: its tool's search is not a verb metaspec
  declares, and metaspec's search runs on its `check` and `simulate`. The gaps of its architectures listed in "Decided in wave 2" stand: two blocks the
  documents use are no block of `blocks/`, a link `over` a part has no neutral field, part
  fields that name other parts are fields only, and `architectures/ladder/` is outside the
  manifest's glob. metaspec reads two KPI catalogues, `kpis/catalogue.yaml` and
  `fields/coding/kpis.yaml` (the manifest's `kpis.path`), so the directed KPIs of the second
  (`false_completions_shipped`, `merge_conflicts`) carry the direction of their rows; the 14 ids
  of its `kpis/counts.yaml` are the manifest's `counts` and enter no score
  (`story:pack-kpi-catalogues`). The KPI catalogues of its packs (`packs/*/kpis.yaml`, 25 KPIs at
  its main) are not named and not read.
- **cloudspec** (L4). Its manifest reads `cloudspec check --json --batch --binding-beside
  <architecture>`, `{"results": [...]}` with one entry per file, each checked with the binding
  beside it when there is one; the rules that read a binding and did not run (`not_run`) are
  findings that do not gate. Its KPI catalogue `kpis/catalogue.yaml` has 93 rows (6 `simulated`,
  87 `checked`), each `higher` or `lower`, mapped by `kpis.directions`. The answer's `kpis` is a
  count per rule, read as `counts` and as `kpis`: every rule id it answers is a `checked` row of
  the catalogue, so the manifest has no `counts`. Its manifest declares `simulate` as `cloudspec
  simulate --load architectures/journeys.load.yaml --seed 1` (cloudspec main 74a1185 or later;
  exit 0 answered, 1 refused at `/error`), which answers the 6 `simulated` KPIs at `/kpis` and
  per part at `/per_part` (`per_journey` is not read), with a `batch` of at most 144
  architectures (`story:cloudspec-simulate`). The profile names the journeys of
  `architectures/journeys.yaml`; another architecture is refused by it. The adapter's
  `subjects` read `route` at `/per_route` and `session` at `/per_session` as figures
  (`story:keyed-figures`, cloudspec main 5e3fefd or later); the shipped profile declares no
  requests and no sessions, so only a profile that does (`fixtures/simulate/routes.load.yaml`,
  `sessions.load.yaml`, through a manifest of the run) answers them (D275). Its `compare`
  (`story:reference-distance`, cloudspec main 5e3fefd or later) runs `cloudspec compare --measured
  {reference} --simulated {simulated} --tolerance fixtures/measured/journeys.tolerance.yaml --json`
  (`cloudspec-compare/1`, exit 0 within, 1 some outside) and reads `overall` at `/overall` and the
  groups `journey`, `part` and `route` per subject at `/journeys`, `/parts` and `/routes`. Figures
  measured that no KPI takes up yet (a snapshot's `no_field` with a value) cloudspec lists apart
  under `/no_kpi`, `{overall: {<figure>: {value, unit, reason}}, journeys|parts|routes:
  {<subject>: {<figure>: ...}}}`, without a verdict; the manifest reads them as four groups
  `overall_no_kpi`, `journey_no_kpi`, `part_no_kpi` and `route_no_kpi` with the group verdict
  `no_kpi`, each not comparable with cloudspec's reason (D305). Four groups, not one: a subject
  can be a part and a route at once (`search`), and one group would give two entries one key. The
  committed snapshot `fixtures/measured/journeys.measured/2026-11-20T1700Z.yaml` names its binding
  and load itself; against it the baseline of `architectures/journeys.yaml` has 7 figures within,
  0 outside, 3 not comparable and none listed apart; the row `compare:no-kpi` adds two `no_field`
  values to a copy of it. Gap: the tolerance file is fixed in the arguments, one for every
  reference. A violation whose
  subject names no part and no link of the document (a border, a contract, a parity scope, the
  architecture itself) is a finding on the document, its message led by the subject.
  `architectures/` also holds bindings (`*.binding.yaml`), contracts (`*.contract.yaml`) and
  load profiles (`*.load.yaml`); the manifest's `exclude` leaves them out of the architectures,
  so a binding is read only by the tool, beside its architecture, and a contract
  (`cloudspec-contract/1`) is neither drawn nor checked. The broken load profiles are the class
  `broken-load-profile` (`records/1`), each checked against the architecture it names; gaps: a
  load profile names its architecture only in the prose of its `summary`, so the manifest names
  that architecture once for all of them; the profiles beside the architectures
  (`architectures/*.load.yaml`) are no class, since an argument cannot name the architecture
  beside each; and a page of a `records/1` document shows no check, so the refusal of a broken
  profile is read through `metaspec score`. Its contracts (`contracts/`) are contract blocks in
  layer 1 (`blocks.contracts`, "Decided: contract blocks"); gap: an external part of a kind
  cloudspec does not know (`payment_api`) is drawn in a block the pack does not have, where
  cloudspec's own page draws a band "outside the layers", which no neutral field names. A view may select parts
  by a field (`where`) and links by a name prefix (`carries: [store.*]`, "Decided: view
  selectors"), and draw a region (`in:`) collapsed; `packs/cloudspec.yaml` declares no such view
  yet, so its pages are as before. A large architecture with a few
  targets of many links reads with `hubs` (story:hub-badges); `packs/cloudspec.yaml` declares no
  view with hubs, so its pages are as before. Not compared: its own page,
  `cloudspec render html` (no parity script as for agenticspec). Its own search stays: metaspec's
  search runs on its `check` and `simulate` (`story:cloudspec-runs`). `check` declares a `batch`
  (`check --json --batch --binding-beside`, at most 256 architectures, entries at `/results`), so
  a search checks its candidates in one run per 256; the class `broken-load-profile`, which has
  arguments of its own, is still checked one run per document. At cloudspec main e48329b
  `architectures/journeys.yaml` marks two places (the replicas of `search`, 3 to 6, and of
  `payments`, 2, 3 or 4), 12 points: `metaspec search` scores the baseline and 11 variants in 2
  tool runs (12 without the batch), with `--simulate` in 4 (24 without both batches), the result
  the same apart from `runs`. Its checked KPIs are equal for every candidate there (the check
  does not count those replicas); only the simulated ones differ. The acceptance therefore also
  searches a copy of it with `parts.orders.spread.required` marked (`false` or `true`), on which
  the check's answers differ, so a batch result handed to the wrong candidate shows.

## What moves and what stays

- From agenticspec into metaspec: the generator's reading of the compiled model and its page
  writers; the layout and the SVG of the renderer; the five React components. Each becomes
  generic on the way in. agenticspec keeps its simulator, its architecture check, its session
  application and its hand-written pages. It gains nothing of metaspec: its manifest and the
  adapters of its tool are in metaspec's `packs/agenticspec.yaml`.
- agenticspec's generator and renderer are deleted from agenticspec when metaspec produces the
  same pages for it: the list of pages and their sections is the parity test.
- orgspec gains nothing of metaspec: its manifest, with the adapter of `orgspec check --json`, is
  metaspec's `packs/orgspec.yaml`. Its scratch viewer is not kept. Where its site lives is wave 3's
  question.
- `@beyond10x/docs-system` stays what it is: the site contract, the tokens and the landing page.
- `ess-ui-templates` draws any ESS model as one page with its lifecycles played. metaspec links
  to that page from a block where a pack builds it; whether its lifecycle drawing replaces
  metaspec's own is open (Q7).

## What metaspec does not do

- It does not check a document, simulate anything or know a rule. The pack's tool does.
- It scores nothing and simulates nothing: its search generates candidates and the tool of the pack scores each.
- It does not author ESS. The blocks are written in the pack with the ESS tools.
- It does not publish. A pack's own workflow publishes its site.
- It is not the session application of agenticspec; a pack may link its own applications from
  the pack screen.

## Repository layout

```text
design/                 this document
schema/                 JSON Schemas of the neutral formats
scripts/                the vocabulary check, the pack directory check, the acceptance script,
                        the planning-only path list, the recorder of a known pack's answers,
                        the release steps (`release.sh`) and the ess stand-in of their smoke
packs/                  the manifests of the public packs metaspec knows, `<name>.yaml`
spec/                   the ESS system `metaspec` and its ess-ui model
crates/metaspec-core/   manifest, pack loading, the neutral model
crates/metaspec-layout/ graph layout to a scene
crates/metaspec-docs/   the generator
crates/metaspec-graph/  pure predicates over a metaspec-graph/1 graph, for adopters (D580)
crates/metaspec-server/ serve, the store, the tool runner
crates/metaspec/        the CLI: pack check, docs build, serve, trust, mcp
web/ui/                 @beyond10x/metaspec-ui (React)
web/docusaurus/         @beyond10x/metaspec-docusaurus
web/studio/             the studio (React, Vite)
fixtures/packs/         two invented packs, nothing of metaspec in them
fixtures/manifests/     their manifests, `<name>.yaml`
fixtures/expected/      what each fixture pack's check must count
fixtures/answers/       recorded answers of the known packs' tools on invented documents
ux/                     adapter, baseline, rounds of the UI loop
```

## Build order

Each wave ends with its acceptance on the real packs and both fixture packs.

1. **Contract.** The manifest format, the schemas, the two fixture packs, `metaspec pack check`.
   Acceptance: both real packs load from a manifest written in their checkouts; the counts of
   blocks, layers, KPIs and documents equal what each pack's gate prints.
2. **Graph.** The `parts-links/1` reader, layout, scenes, a static page per document with the
   findings of the tool. Acceptance: every example of orgspec and every architecture of
   agenticspec is drawn; every broken design of orgspec shows its rule on the part it names.
3. **Docs.** The generator, the component package, the Docusaurus preset. Acceptance: orgspec
   has a site; agenticspec's site is generated by metaspec with the parity list green.
4. **Model of the studio.** The ESS system `metaspec` and its `ess-ui/1` model, validated.
5. **Studio, read-only.** `serve`: pack, reference and document screens, live on file change.
6. **Drafts.** Generic edits, patches, revisions, comparison, save.
7. **Runs.** The search of metaspec ("Score and search", "Decided: shared search"): `metaspec
   score`, `metaspec search` with bounded enumeration, the `simulate` adapter, the result page
   (`docs build --result`) and the formats `metaspec-score/1`, `metaspec-result/1` and
   `metaspec-patch/1` are built; agenticspec first, which declares `simulate`. The batch adapter
   (`story:search-batch-scoring`) is built too: `batch` in the `check` and `simulate` adapters,
   used by a search where declared. Open: the studio page of a run
   (`dependency-blocker:metaspec-studio`), and a pack's own edit verbs, an `apply` adapter of a
   later epic (`decision-blocker:search-edits`). The strategies other than `enumerate`, the order
   of valid candidates, the gate test of a KPI value and the best are decided
   (`decision-blocker:kpi-order`, `decision-blocker:gate-threshold`) and owned by their own
   stories (`story:search-gate`, `story:search-dominance`, `story:search-hill-climb`,
   `story:search-beam`, `story:search-result-best`), each writing its own paragraph; `--strategy`
   takes `enumerate`, `hill_climb` and `beam`. orgspec's row of "Gaps per pack" for the search is written by
   `story:search-orgspec`.
8. **Agent.** The four tools, the agent screen, `metaspec mcp`.

## Decided in wave 1

What the build of wave 1 decided where this design was open or wrong. The open questions Q1 to
Q8 below kept their defaults.

- `contain` is `{ in: <field> }` or `{ per: <field> }`, exactly one key; the value names the
  part's field. The first draft wrote `{ field: in }` for orgspec, which the schema refuses.
  Both keys at once since 2026-11-28 ("Decided: containment by `in` and `per` at once").
- `visibility` is required: a manifest that forgets it is refused rather than published.
- `extends` is the name of a pack, not a path. Where that pack is checked out is given when
  metaspec is started, so a manifest names no path outside its pack.
- The KPI catalogue keeps its rows in a list `kpis`. `kpis.fields` defaults to `measure` and
  `modes`.
- A block is a domain of the compiled system, the domain of identifiers included. Its layer is
  the numbered directory, directly under `blocks.path`, of its file in the system's
  `ess-inputs.yaml` specification list.
- A block that the KPI catalogue names and that is neither a block nor a contract block is a
  planned block: counted (`counts.planned_blocks`), not a warning (D208).
- `pack check` runs nothing of the pack, also not `describe`. It says whether `tool.run`'s
  program can be started: a first element with a slash is a path inside the pack to an
  executable file, any other is looked up on PATH. `describe` is a verb every tool answers;
  `tool.verbs` lists the others (`graph`, `check`, `simulate`, `search`, `apply`). Since
  2026-11-28 there is no `describe`, and `tool.verbs` maps each verb to its adapter; `search` is no
  verb of it ("The tool adapter").
- The level a pack is at is the highest one its manifest declares (`level` in the report).
- The palette has twelve names: blue, violet, green, teal, amber, orange, red, pink, cyan, lime,
  brown, slate (thirteen since `story:contract-blocks`: fuchsia before slate, see "Decided:
  contract blocks").
- The manifest is validated against its JSON Schema under `schema/` when it is read; the
  schema is the contract, not a copy of the code.
- orgspec's manifest has no `presentation`: the families of the first draft named
  `decision_class`, which is no block of orgspec, and every block in a family would be a choice
  of orgspec's authors. Without it a block takes the colour of its layer. It has no `tool` until
  orgspec answers a check (wave 2).
- The words of a pack come from `metaspec pack words <dir>`: block and layer names, link names
  (`carries` of documents and views, keys of a `links` mapping in a document), KPI ids (the
  catalogue and `kpis` lists in documents) and rule ids (`rules` lists in documents).
  `scripts/check-vocabulary.sh` finds a word with an underscore, hyphen or digit as a whole word
  anywhere under `crates/` and `web/src/`, and a word of letters only as a whole string literal
  (`"word"`): block names such as `tool` or `kpi` are common nouns, and metaspec's own code uses
  them; a table of a pack's block names in the code is a set of string literals.
- A rule id that a pack keeps only in its tool's source is not found by `pack words`.
  agenticspec has seven such rule ids today; its tool's `describe` will list them when
  agenticspec answers the protocol.
- The acceptance compares with the packs' own tooling: `check-layers.sh` (blocks, and layers
  from `--graph`), `check-kpis.sh` (KPIs), `orgspec check --json` and
  `orgspec type check --json` (orgspec's documents), and agenticspec's generated pages
  (`docs/architectures/`, `website/src/generated/blocks.json`) for its architectures and layers.

## Decided in wave 2

What the build of wave 2 decided where this design was open or wrong. Q1 to Q8 kept their
defaults.

- The reader (`metaspec-core::graph`, `schema/metaspec-graph-1.schema.json`): a part's `fields`
  are every field but the one `blocks.field` read the block word from when that is `block` (the
  default; a key `block` that `blocks.field` does not list stays a field, and every other listed
  field, such as `kind`, stays too), a marked place read as its value; `kind` is the part's field
  `kind` when it is one text; `inside` or `per` is the field `contain` names. A link's id is
  `<from>-><to>:<carries>`, `?` for a missing end or name, `#<n>` appended to the n-th repeat:
  the same text orgspec's checker names a link with, so a finding's subject needs no table.
  `border` keeps the names as written, and `markers` of the graph holds the marked places
  outside parts and links (agenticspec's `policies`).
- A view without `blocks` shows every part, without `carries` every link. A link is shown when
  both its ends are shown or are no part at all; a name no part has is drawn as a dashed ghost
  box, so a finding on such a link is drawn too. (Since "Decided: view selectors" a view also
  selects parts by `where` and links by prefix patterns in `carries`.)
- Nothing of a document is hidden: when the views of a class leave a part or a link out, or the
  class declares none, metaspec adds the view "All parts and links" (`rows`, `implicit: true`).
- `rows` puts the highest layer on top. A view may say `rows: family` (new optional manifest
  field, default `layer`): a block in a family takes the family's row, ranked by the lowest
  layer of its blocks. A part that exists once per instance of another part (`per`) is drawn
  inside that part's box; a part that sits `in` another keeps its own row and says "in X".
  Names no part has get the bottom row, parts of a block the pack does not have the row above.
- `nested` draws both `in` and `per` inside the container. Parts flow left to right and wrap;
  an edge is a straight segment between box borders, and its label takes the first place along
  or beside it that covers no box text. Labels can still cross a line in a dense design; `rows`
  is the layout that guarantees no overlap. A link between a container and a part directly
  inside it is a stub across a gap under the container's head, its label beside the stub in the
  gap (D315).
- Hubs (`hubs: {in_degree: N}`, `{parts: [id]}`, `{blocks: [block]}`, one key or more, no empty
  list): a hub is a shown part with at least N incoming links the view shows, or one the manifest
  names. It is drawn once: `rows` puts it in the bottom band `hubs` and never inside a `per` host;
  `nested` starts a row of the hubs no shown part contains after the other parts, and a contained
  hub stays in its container. A link to a hub from a part that is no hub, or from a name no part
  has, is a badge `→ <hub> · <link>` inside its caller's box, below the box's text, wrapped to the
  box's width, and not an edge; a part drawn inside its `per` host carries its badges in its own
  box. A badge never widens its box (D313): the badges wrap in the width the box has without them
  (less its padding), and a badge wider than that is cut to it, its label drawn with `…` and its
  `<title>` beginning with the whole label; the scene keeps the whole label in `label`. A cut
  badge is never narrower than the marks of its findings, 14 px of padding and `…` (D325): when
  that is wider than the room, the badge takes it and the box grows to hold it, never to the
  whole label, so the marks stay on the pill and in the box. The docs site draws a badge as the
  static page does (D326): `web/ui/src/text.ts` ports the layout's text widths and its cut, and
  `fixtures/text/fit.json` holds the cases both must draw alike. Without marks the least width
  (24 px) fits every box (at least 112 px wide, a part inside its host 92), so a box of a view
  with hubs whose badges carry no finding is no wider than in its `<id>/edges` view; the scene
  can still be wider, as the order of the boxes in the bands of `rows` follows the links left as
  edges (D314). Links between hubs and out of a hub stay edges. A finding on an elided link is a
  mark at the left of its badge. A view with hubs that elides a link of the document is followed
  by the view `<id>/edges` (title `<title>, every link an edge`), the same view with every link
  an edge: the static page has no script, so it shows two views; the docs site shows one view
  with a switch (`GraphSwitch`).
- Lifted from agenticspec's renderer and made generic: rows with label rows between them,
  barycentre sweeps keeping the order with the fewest crossings, placement by isotonic
  regression, text widths by character class. Not lifted: the table of block names, channel
  cards, chips of a run.
- The palette's values: per colour a fill and a stroke per theme; text on a fill at least 4.5:1,
  a stroke on the page and on its fill at least 3:1, in both themes (`palette.rs`, held by a
  test). A block in no family takes the colour of its layer's position, in palette order.
  metaspec draws 17 icon names (`icons.rs`); any other icon name is drawn as its first letter.
- A finding's number is its position in the tool's answer. It is a mark `!<n>` at the top right
  of its part's box or at the left of its link's label (filled: gated; outlined: not gated), the
  marked link is dashed, and the row `<n>` of the findings list names the views it is drawn in.
  A finding about the document, or about a part or link the graph does not have, is a row only.
- Trust: `trust.json` in `$XDG_STATE_HOME/metaspec` (default `~/.local/state/metaspec`) maps the
  resolved pack directory to `sha256:` of the JSON of the manifest's `tool` section. Trust
  belongs to the directory, not to the manifest file: a second manifest with the same `tool`
  section is trusted too.
- A run: working directory the pack, stdin closed, its own process group, killed with all it
  started when it passes the deadline (`metaspec render --deadline`, default 30 s). The answer is
  validated against `metaspec-findings/1`; another version is refused with both named. The run
  is not cut off from the network yet, and it inherits the environment.
- `metaspec render --pack <dir> [--manifest <file>] --out <dir>` writes `index.html` and
  `<class>/<file stem>.html` per `parts-links/1` document. A page is one file: CSS and SVG
  inline, no font, no script that runs, no request; its data is `metaspec-document/1` in a
  `<script type="application/json">` element. A `records/1` class is listed on the index with
  its count; its pages come with the docs (wave 3). The drawing keeps its size and scrolls
  inside its frame rather than shrinking text.
- orgspec answers `check` with a subcommand of its own (`check <design>`); its manifest runs
  orgspec's built binary (Q8: metaspec builds nothing; `pack check` says when the binary
  is missing). Reversed on 2026-11-28: see "Decided: reversed the dependency". A violation's
  subject is `part:` when it names a part, `link:` when it names a link the design wrote or a
  default added, else `document` with the name kept at the start of the message (a name the
  border lists, the organization). A refused type is a gated finding about the document.
- orgspec's defaults add links the generic reader cannot see; a finding on such a link is a row,
  not a mark. orgspec's `graph` verb closes that; no broken design or example needs it today.
- The format keys `value`, `vary` and `message` are also words of real packs (a layer of orgspec,
  a link of agenticspec). metaspec reads them through typed structures, so the vocabulary check
  stays strict.
- Gaps of agenticspec's architectures, left to agenticspec: two blocks the documents use
  (`pool`, `schedule`) are no block of `blocks/`, so their parts are drawn as "block the pack
  does not have"; a link `over` a part (a channel) has no neutral field and is a field only;
  part fields that name other parts (`egress`, `acts_for`) are fields only; the architectures
  under `architectures/ladder/` are outside the manifest's glob.

## Decided: reversed the dependency (2026-11-28)

Ordered by the owner on 2026-11-28: a pack must know nothing of metaspec; metaspec may know the
packs. Until then orgspec carried the manifest in its own tree and a subcommand (`check`,
`describe`) that answered metaspec's protocol. What changed:

- The manifests of the public packs are metaspec's: `packs/orgspec.yaml` (restored from the
  manifest in orgspec's tree) and `packs/agenticspec.yaml` (the draft that was kept outside both
  repositories). They are embedded in the binary when it is built, so a pack is named by its
  name (`metaspec pack check orgspec --pack <dir>`, `metaspec pack known`). Any other manifest is
  given by its path (`--manifest <file>`). metaspec no longer reads a manifest from a pack
  directory; nothing published used it, so there is no fallback.
- The tool protocol (`describe`, `check` in `metaspec-findings/1`, exit 2 with `{error}`) is
  gone, and `metaspec-tool/1` with it. A manifest declares its verbs, each with an adapter that
  runs the pack's own command and maps its own answer (see "The tool adapter"). orgspec's
  adapter reads `orgspec check --json`: findings from `refusals` (each a gated finding about the
  document, the refused subject before the message) and `violations` (`rule`, `gate`,
  `message`; a subject with `->` is a link id, any other a part id, and an id the drawn graph
  does not have is about the document with the id before the message). The result is the same
  as the subcommand's: the 30 broken designs show the same rule ids as `orgspec check --json`,
  27 of 27 findings with a part or link subject are marked.
- The manifest format is `metaspec-pack/1`: `tool.verbs` changed from a list of names to a
  mapping from a verb to its adapter, which a reader of the first manifest format cannot read.
  A manifest in another format or version is refused with both named.
- Trust stays the digest of the manifest's `tool` section, adapters included.
- `extends` names a pack metaspec knows or one whose manifest is given (`--extends <file>`);
  `pack check` warns when it resolves to neither (`extends_not_found`) or to another pack.
- The fixture packs model the same rule: their manifests are `fixtures/manifests/<name>.yaml`,
  their directories hold nothing of metaspec, and their tools answer in two shapes of their own.
  `scripts/check-pack-dirs.sh` fails when a fixture pack, or a pack directory the acceptance is
  given, holds a file named like a manifest of metaspec.
- Added the same day by the owner: metaspec is the top-level application over all spec packs.
  No feature is built for one pack only; a feature one pack's tool supports is offered for
  every pack through the adapter, and each pack's gaps are listed ("Gaps per pack"). cloudspec
  is the third known pack; its manifest comes when it has blocks.

## Decided in wave 3

What the build of wave 3 decided where this design was open or wrong. Q1, Q2 and Q4 kept their
defaults. Rebased onto "Decided: reversed the dependency": the docs build takes the pack like
every other command.

- `metaspec docs build [NAME | --manifest <file>] --pack <dir> --out <dir> [--check]
  [--deadline <s>]` writes four kinds of file: `docs/<id>.mdx` (front matter, imports, Markdown, component tags),
  `pages/<id>.json` (`metaspec-page/1`: id, kind, front matter, the components the page draws and
  their data), `site.json` (`metaspec-site/1`: counts, page list, sidebar, presentation table) and
  `palette.css` (the colour classes `sa-c-<name>` and the page variables, light and dark). The
  output is the same bytes for the same pack and tool answers; `--check` prints `changed:`,
  `missing:` and `not owned:` lines and exits 1 when there is one. A write refuses a directory
  that holds files and no `site.json` of a docs build, and removes the files it no longer owns.
- A page's MDX imports its own JSON, `site.json` and the components from
  `@beyond10x/metaspec-ui`, and writes a tag per drawing:
  `<GraphView data={page.data["scene-1"]} presentation={site.presentation} />`. A view with hubs
  and its view `<id>/edges` are one tag, `<GraphSwitch data={page.data["scene-1"]} ... />` with
  `{views: [<scene>, <scene>]}`. No MDX component table is swizzled, and a page is readable as
  Markdown without the components.
- Page ids: `index` (the pack: what it holds and its counts), `blocks/index` (layer map),
  `blocks/<N>-<layer>/<block>` (or `blocks/no-layer/<block>`), `blocks/planned`, `kpis`,
  `rules`, and per class `<class>/index` plus `<class>/<file stem>`. A class whose name is one
  of `blocks`, `kpis`, `rules`, `index`, `documents` gets `documents/<class>`. Repeated stems get
  `-2`, `-3`; a stem `index` gets `index-document`.
- A block's file comes from `ess-inputs.yaml`, and a block's domain is the longest domain prefix
  of a name (agenticspec's generator took two segments). The layer map is agenticspec's layout
  made generic: the lowest layer is drawn as a band only when it holds one block that every other
  block depends on; up to 5,040 orders per row are searched, above that barycentre sweeps.
- KPIs are grouped by the value of the manifest's `measure` field and filtered by measure,
  status, gate and block; the filter state is the URL query, so a filtered view is a link.
- A document page shows the check sentence, one section per view (`GraphView`), the findings
  (`FindingsList`), parts, links, border and marked places as tables, and `ResultSections` only
  when the manifest declares the verb `simulate` or `search` (`metaspec-pack/1` declares only
  `check` so far, so no page draws it yet). With no result committed beside the document it
  says so; the docs build runs no simulation. A `records/1` document is one `RecordTable` per
  table of its class. Since `story:search-result-page` `ResultSections` has a result: a build
  given `--result` draws the section "Run" of that document whether or not the manifest declares
  `simulate` or `search` (see "Docs").
- New field of `metaspec-pack/1`, `source_file_url` (optional, `https://...{path}`): the front
  matter's `source_url` of each page, so the docs-system header links the file a page was
  written from. It joins `/2` before any release of `/2`, so the version stays.
  `packs/orgspec.yaml` and `packs/agenticspec.yaml` set it to the file on the pack's `main`
  branch; the fixture manifests leave it out.
- A pack that is not public is refused by the preset unless the site's `url` is localhost or
  127.0.0.1, and every page of such a pack carries a banner that says so.
- `@beyond10x/metaspec-docusaurus` exports `withMetaspecSite(config, {out, siteDir,
  routeBasePath})`: one docs plugin instance (id `metaspec`, `numberPrefixParser: false` so
  `1-shore` stays in the route) over `<out>/docs` with the sidebar of `site.json`, and a plugin
  that loads the components' CSS and `palette.css` and passes Docusaurus's `Link` and the route
  base to the components (`configure`). Paths in the plugin options are relative to the site, so
  no machine path reaches the bundle. The site then wraps the config with docs-system's
  `withProductSite`. The packages are private and built to `dist/` (Docusaurus does not compile
  TypeScript under `node_modules`); a site outside `web/` installs them with
  `npm install --no-save --install-links <dir>`, which copies rather than links, so React is
  loaded once.
- A site needs a `browserslist` like agenticspec's: without one, Docusaurus's CSS step raises
  the specificity of Infima's defaults over docs-system's colours and links fail contrast.
- The fixture packs' sites are committed (`fixtures/expected/<pack>/site`), compared byte for
  byte by a test (`METASPEC_BLESS=1` rewrites them) and by `task check:docs`; the vitest suite of
  `web/ui` draws every component tag of every committed page. A real pack's site is generated at
  build time and not committed.
- A pack carries nothing of metaspec ("Decided: reversed the dependency"). A real pack's site is
  built from metaspec's side: `metaspec docs build orgspec --pack <orgspec>` and the site shell
  of `web/site` over the output (`METASPEC_SITE_OUT`). Where a real pack's site shell lives in
  metaspec (for example `sites/`) is the next step's decision. This replaces "A pack's
  `website/` holds its identity" above.
- The Playwright and axe-core gates (both fixture sites, 1440x900 and 1280x800, both themes,
  no serious or critical violation, no sideways scroll) are the lane `task ux`, outside
  `task check`: building two sites does not fit the 120 s step with the rest of the gate.
- Parity with agenticspec (`scripts/parity.sh`, outside `task check`): every block page, the
  layer map, planned blocks, every architecture page, the KPI catalogue with all rows and every
  component have a counterpart. Missing: the `Policies` section of an architecture page (the
  marked places outside parts and links are in the graph, `markers`, but not drawn as a section
  of their own). Expected missing: the catalog and every section of agenticspec's own run result
  (metaspec's section "Run" draws a result of `metaspec search` only).

## Decided for the meta model (wave 4, 2026-11-28)

The owner's decisions of 2026-11-28 and what writing `spec/` decided. The ESS system is
`metaspec`.

- A pack knows nothing of metaspec. metaspec holds the manifests (and the adapters that map a
  pack's own tool output) of the public packs it knows, `packs/<name>.yaml`; a private pack's
  manifest is given by path at run time.
- metaspec is the top-level application over all packs: what it does for one pack it offers for
  every pack, and the features a pack cannot use yet are listed per pack.
- The meta model of a pack lives in metaspec as the ESS system `spec/` (chosen over a format
  owned by ESS and over a repository of its own). It has two groups of domains: the pack's
  meta model (`packs`, `blocks`, `documents`, `checks`) and the studio (`drafts`, `runs`,
  `agents`), plus `quality`: measures of every pack's KPI catalogue and specification, their
  values per pack and report, and a baseline that takes a better value and fails a worse one.
- `spec/ess-inputs.yaml` pins its ess release (`requires: ess 0.99.11`); every ess command runs
  inside `spec/`, where the pin applies. `task check` runs `check:spec`
  (`scripts/check-spec-conform.sh`): validate with `--strict-requires`, then the conformance
  suite on the interpreted target, synthesized once per digest of the sources under
  `target/spec-conform/`. `spec/known-failing.txt` lists the scenarios that fail because the
  synthesized scenario is wrong.
- Pack data is read from files: those entities are `provided: true` and no command creates them.
  What the pack's tool answers enters through commands of the tool runner (`RecordCheck`,
  `RecordFinding`, `EndRun`, `RecordVariant`).
- The level of adoption is a field of the pack held to the manifest by six invariants (the
  rule of "Decided in wave 1"); ESS has no conditional value, so it is checked, not computed.
- The generic edits are the variants of one `Edit` union carried by a patch; `apply` with
  `dry_run` is two commands, `ApplyPatch` and `DryRunPatch`, because ess 0.99.9 answers no typed
  response from a branch that writes nothing beside one that creates a revision.
- A variant is written as a patch (the search uses the same operation set) and is accepted when
  a revision takes it; it keeps one state.
- The `ess-ui/1` model of the screens is not written yet: `ess ui check` needs a component
  reached over the network and refuses the reads of the domains that have no command.

The 22 `UNMAPPED:` markers of the first pass, settled on the owner's rule "decide, don't ask"
with the author's recommendation (marker locations as in that pass; `spec/` holds none of them
now):

- D1 `packs.yaml:113` adapter: the manifest is metaspec-pack/1; `Pack.check_adapter` is a
  `CheckAdapter` (args, exit, at, error, valid test, counts, finding lists of pointer templates
  with a gate test and a subject rule), present exactly when `check` is a tool verb. Reason: it
  is what `crates/metaspec-core/src/adapter.rs` does. ESS form: `check` is the only verb with an
  adapter (the code has no other); there is no format name (the code maps onto
  metaspec-findings/1 only); the untagged `gate` and `subject` of the manifest are tagged unions,
  as ESS has no untagged union.
- D2 `packs.yaml:197` gap key: one gap per pack and feature, `kind` (screen, measure, verb) and
  `feature` (its id). Reason: a level is too coarse to say what a pack cannot use.
- D3 `blocks.yaml:70` dependency edges: a provided `Dependency` row (pack, from, to, count).
  Reason: an edge has its own count and the layering measure reads edges, not blocks.
- D4 `blocks.yaml:128` KPI columns: `direction` and `status` typed as the pack's words
  (`Optional<String>`), `gate` a `Boolean` (whether the KPI gates); `how` stays in `columns`.
  Reason: the KPI-quality measures read them, and every catalogue writes `gate` as a Boolean on
  every row: orgspec `kpis/catalogue.yaml` 62 `gate: false` and 49 `gate: true` (111 rows),
  agenticspec 91 false and 34 true (125 rows), and both fixture catalogues `true`/`false`.
- D5 `checks.yaml:84` check result: it references its document; a check of a draft's revision
  records one, with an optional `revision_id` (RecordCheck and CheckRevision, D17). Reason: a
  result is a record of a run, not a part of the document.
- D6 `checks.yaml:125` finding to rule: an optional `rule_id` reference beside the tool's text.
  Reason: a rule the pack's rules do not list must still be recorded.
- D7 `drafts.yaml:21` edit targets: a part by its name, a link by its id
  (`<from>-><to>:<carries>`, `#<n>` for repeats). Reason: the same ids the reader and findings
  use (wave 2).
- D8 `drafts.yaml:40` `set_field` reaches parts, links and the document's own keys. Reason: one
  edit for every value a subject names.
- D9 `drafts.yaml:100` pack edit verb: one `Edit` variant `pack_verb {verb, arguments: Json}`.
  Reason: metaspec passes a pack's arguments on and keeps no pack vocabulary.
- D10 `drafts.yaml:150` after save: `Saved` is final; undo is a new revision that reverts.
  Reason: revisions are only ever added, so side-by-side comparison keeps every step.
- D11 `drafts.yaml:175` revision findings and KPIs: stored with the revision (`findings`); the
  KPI values wait for a schema of metaspec-result/1. Reason: a comparison must not re-run the
  tool.
- D12 `drafts.yaml:347` accepted variant: only into the draft whose revision its run read; a
  variant of a run on the file goes into a draft of that document, opened first. Reason: a
  variant is a patch on that base. ESS form: an `external:` refusal (`other-draft`,
  `NotTheRunsDraft`). A typed guard over a copy of the run's draft on `Run` and `Variant`
  validated, but ess 0.99.9 synthesis then built no scenario of AcceptVariant (ESS-SYNTH-003)
  and left StartRun without a revision unwitnessed (ESS-SYNTH-020).
- D13 `runs.yaml:57` run result: no typed members until metaspec-result/1 has a schema (a
  comment). Reason: no contract to type it from.
- D14 `runs.yaml:103` variant KPI values: the same, with metaspec-result/1.
- D15 `agents.yaml:80` session's pack: carried by the draft (`Draft.pack`, read from the new
  `Document.pack` when the draft is opened); the session keeps only `draft_id`. Reason: one
  source for the pack, checked when the draft is opened.
- D16 `agents.yaml:104` tool call: one record written after the answer, one state. Reason: the
  answer is what is kept.
- D17 `agents.yaml:120` agent tools: `query` reads views and is no command; `check` is the
  command `CheckRevision` (agent and user), which records a `CheckResult` of the revision.
  Reason: a check of a draft is a run of the tool like any other. ESS form: only a check the tool
  answered is recorded (`answer: ran`); one it did not answer is the `external:` refusal
  `NoAnswer`. A recorded answer the runner supplies broke the invariant "`ran` has `valid`" on
  the interpreted target (ESS-CF-TARGET), and ESS has no conditional value.
- D18 `agents.yaml:243` consent: a channel per pack, as written. ESS form: the private-pack
  refusal stays `external:`, as ess 0.99.9 cannot guard the pack's visibility and its channel
  rows in one predicate.
- D19 `quality.yaml:38` directions: `higher_is_better` / `lower_is_better`. Reason: metaspec's
  own words; a pack's catalogue keeps its own.
- D20 `quality.yaml:89` metaspec is a pack with its own KPI catalogue; `Measure.kpi_id` is
  required. Reason: every measure is a KPI row.
- D21 `quality.yaml:150` ids behind a value: one `Evidence` row per id (`RecordEvidence`), with
  optional typed references to a KPI, rule, document, finding or block; the `behind` list is
  gone. Reason: ESS relates one field, not the elements of a list.
- D22 `quality.yaml:179` baseline: a file committed in metaspec, one per measure and pack.
  Reason: a ratchet is reviewed in the diff like the code it guards.

The design review of 2026-11-28 (`spec/hardening/design-review-1.md`) and what fixing it decided.
A rule ESS can declare is a typed guard or invariant where ess 0.99.9 synthesis writes a
scenario for it; where the typed form costs scenarios (a guard over a provided row's fields, or a
row-set guard that blocks the arrangement of another command), it is an `external:` refusal with
a comment in `spec/` that names the typed form and the refusal it got.

- D23 `Document.pack` is the pack the document comes from (the pack whose manifest's paths
  select its file), not the pack of its class: with `extends` a private pack's document of a
  public pack's class carries the private pack, so its drafts fall under the private-pack consent.
- D24 The agent-channel consent holds for every call of the agent, not only for StartSession:
  ApplyPatch, DryRunPatch, CheckRevision, StartRun and RecordToolCall carry the external refusal
  `agent-channel-off` (one `outcome_groups:` entry in `agents.yaml`; external for D18's reason).
  TurnOnChannel refuses a second channel of a pack (`ChannelExists`).
- D25 SaveDraft ends the open agent sessions of the draft it saves (an `affects:` move), and
  StartSession refuses a saved draft. Reason: the agent works on the open draft.
- D26 A pack has its resolved `directory`; `Pack.trust` references the Trust row of that
  directory (none: not trusted). TrustPack takes the pack, the directory and the digest the user
  was shown, and refuses another directory, a pack without a tool and a digest that is not the
  pack's (external: guards over the provided Pack's fields get no scenario, ESS-SYNTH-004).
  StartRun's `not-trusted` covers a trust of another digest (a changed tool section asks again);
  a tool without the verb is its own refusal `no-verb`.
- D27 RecordCheck records a check of the document file and takes no revision; a check of a
  revision is CheckRevision, which holds the revision to its draft (amends D5). A revision copies
  its draft's `document_id`, so StartRun refuses a revision that does not exist or belongs to
  another document (its `other-document` refusal gets no scenario from ess 0.99.9 synthesis,
  ESS-SYNTH-003). `DocumentChecked` and `RevisionChecked` are two events.
- D28 A private pack's baselines are in the user's state directory, keyed by the pack's name; a
  public or fixture pack's are committed in metaspec (owner, 2026-11-28; amends D22). A
  baseline's direction is the measure's, and one baseline per pack and measure is refused as a
  second (both external: the typed forms cost Ratchet's scenarios).
- D29 New rows the design names: `checks.RuleCount` (counts per rule, metaspec-findings/1),
  `runs.KpiValue` (a KPI value per document and per part of a finished run, metaspec-result/1;
  amends D13) and `blocks.Declaration` (entities with their lifecycles, commands with their
  refusals, events, views and types of a block, with source lines; metaspec-model/1). The best's
  and the variants' values are not KpiValue rows: D14 stands (a comment in `spec/`).
- D30 A measurement has an optional breakdown key (a rule id, a mutant class: the pack's data, no
  vocabulary of metaspec) and a `value` or a `gap_id` referencing the pack's Gap, replacing the
  `Reading` union; evidence has an optional `value`. A measure of another question than its
  report is refused (external: it reads the provided Measure).
- D31 A document class carries an optional `expect: invalid` for a class of broken examples
  (decided in the plan store); gate fidelity and refusal power read it.
- D32 A document has the `digest` of its file; a draft starts from it, and a check result records
  the digest of the text it checked and when (`checked_at`), so the newest result is a
  document's check status and a result of another digest is stale.
- D33 A draft of a records/1 document takes only the pack's edit verbs (`pack_verb`); a generic
  edit of it is refused as PatchRefused. The agent's StartRun refuses `search` (external
  `agent-search`: ESS has no guard over the caller's actor). `UntrustPack` is
  `metaspec trust --remove <name> --pack <dir>`.
- D34 Not declared, ESS limits, each with a comment in `spec/`: a pack with `extends` is private
  (the invariant validates, and the interpreted target then mints no provided Pack, ESS-CF-TARGET);
  one gap per pack and feature (no command creates a Gap, and a struct identity breaks the
  `gaps` relation, ESS-ENTITY-005); revisions numbered from 1 in order (no value source counts
  rows); a measurement's gap is its report's pack's and names its measure (a cross-row comparison
  of text); a measurement holds not both a value and a gap (synthesis then writes no scenario of
  RecordMeasurement, ESS-SYNTH-003).

## Decided: one site for every pack (2026-11-28)

The owner, on the orgspec site: "the header says orgspec all the time, but this is now about
metaspec", "or navigation". One site holds every pack; this replaces the site per pack of
"Decided in wave 3" (one docs plugin instance `metaspec`, the pack's title in the navbar,
`METASPEC_SITE_PACK`, `fixtures/expected/<pack>/site`).

- The title of the site and of every page's header is `metaspec`. The navbar has one item per
  pack, with the pack's title, that opens the pack's own sidebar.
- `metaspec docs build --pack <NAME|FILE>=<dir> [--pack ...] --out <dir> [--check]
  [--deadline <s>]` writes one site over every pack given: NAME is a pack metaspec knows, FILE a
  manifest (a path with a `/`, or ending in `.yaml` or `.yml`). The single-pack form
  `[NAME | --manifest <file>] --pack <dir> [--extends <file>]` stays and writes a site of that
  one pack, in the same layout. Two packs of one name are bad usage (exit 2).
- Layout of the output, per pack `<pack>/docs/<id>.mdx`, `<pack>/pages/<id>.json` and
  `<pack>/site.json` (`metaspec-site/1`, unchanged in shape); for the site `index.json`
  (`metaspec-index/1`, `schema/metaspec-index-1.schema.json`: the title and, per pack ordered by
  name, its identity, route `/<pack>`, the file of its part, its counts and the check of its
  documents), `_index/index.mdx` (the page `/`) and one `palette.css`. `_index` is a name no
  pack can take (`^[a-z][a-z0-9-]*$`), and a pages plugin over the output's root would also
  compile the packs' MDX. A write accepts a directory with an `index.json` of a docs build, or a
  `site.json` of the earlier layout, and refuses any other that holds files.
- A pack's pages are routed below `/<pack>`: the `slug` of each page in `site.json` and every
  `route` in the components' data carry the prefix, so the components link with no base of their
  own (`configure({base: ''})`). The MDX of the pages is byte for byte what the site per pack
  wrote; only the routes in the data changed.
- The check of a pack on `/`: per drawn document, `valid` when the tool ran and found it valid,
  `refused` when the tool refused it or found it invalid, else `not checked` (no tool, not
  trusted, timed out, failed). The pack is `refused` when one document is refused, `valid` when
  every drawn document was checked and none refused, else `not checked`. Records documents are
  not checked and not counted.
- The page `/` is Markdown, readable without components: one table row per pack with its title
  (a link to `/<pack>`), summary, blocks, documents, KPIs and the check with its counts.
- `@beyond10x/metaspec-docusaurus`: `withMetaspecSite(config, {out, siteDir})` adds one docs
  plugin instance per pack (id and route base the pack's name, its sidebar from its
  `site.json`), a pages plugin instance `metaspec-index` over `<out>/_index`, and the plugin of
  the styles and links; `packNavbarItems(index)` gives the navbar items (`docSidebar`), and
  `readIndex(out)` / `readSite(out, pack)` read the files. A site with a pack that is not public
  is refused unless its `url` is this machine.
- `web/site` builds the site of `METASPEC_SITE_OUT`, by default the committed
  `fixtures/expected/site`, the one site of both fixture packs, compared byte for byte by a test
  and by `task check:docs`. The UX lane builds it once (`web/site/build/fixtures`), serves it
  once, and checks `/` and every page of both packs; on each page the navbar title is metaspec
  and every pack is a navbar item, and `/` lists every pack with its counts and check.
- `scripts/acceptance.sh` builds the one site of both real packs (`target/acceptance/docs-site`,
  through `web/site` into `target/acceptance/site`): per pack its HTML pages equal its pages, and
  the site has its page `/`. `scripts/parity.sh` reads the pack's part, `<out>/<pack>`.

## Decided for the quality layout (2026-11-28)

- The quality layout (`story:kpi-quality-catalogue-shape`): `metaspec quality` with verbs
  `kpis`, `spec`, `ratchet`, and `render --quality <report.json>` (repeatable), wired once in
  `crates/metaspec/src/main.rs`; the arguments and the shared run of a question are in
  `crates/metaspec/src/quality/mod.rs`. `metaspec_core::quality::registry` maps each measure id
  to a `Module` (`file`, `measure`, `built`) in the file of the story that builds it; the module
  says itself which of its measures it builds, so a story that fills a stub changes its own file
  only. A measure reads an `Input` (the pack, the state directory of trust, the deadline) whose
  check of every document runs at most once (`Input::check_pass`, `quality/check_pass.rs`). A
  catalogue row of status `measured` whose entry is a stub (`measure_not_built`) or absent
  (`measure_not_registered`), and a registry measure without a row (`measure_without_row`), are
  refused before anything is measured.
- `completeness.fields`, decided where the story left it open: "a direction per mode" asks for a
  direction for every mode any row of the catalogue writes (the modes field of
  `kpis.fields.modes`); a catalogue that writes no mode asks for none. A gate value that is
  neither a number, `true`, `false` nor absent is no threshold metaspec can read and counts as
  incomplete. A share over nothing (no blocks, no KPI rows) is a gap, never 0.
- A name behind a value is never blank: a KPI row without an id, or with an empty or blank one,
  is named `#<index>` by its place; a block with a blank name (a `strip_prefix` that takes the
  whole domain) by its domain.
- The quality page (`story:kpi-quality-page`): `render --quality` writes `quality.html` from the
  reports given, one section per report in the order of the questions (`kpi_catalogue`, then
  `specification`), one row per measurement the report holds, so a later measure needs no change
  of the page. The page carries each report as it is, format `metaspec-quality/1`, in its own
  data element `metaspec-quality-<question>`; no new format. The index links the page only when
  a report is given (one `<nav aria-label="Pages">` line after `<main>`), so the index goldens
  stay as they are. A report that is unreadable, not of the format, of another pack, or a second
  report of one question is refused with exit 1 and no page; every render first removes a
  `quality.html` an earlier render left. The goldens read recorded reports
  `fixtures/quality-reports/<pack>/kpis.json`, never the live output of `quality kpis`; they are
  written again only when the page is meant to change.
- The specification section of the quality page (`story:spec-quality-page`): the goldens are
  rendered from both recorded reports, `kpis.json` and `spec.json` (`quality spec` with the stub
  `fixtures/ess/ess`), never from the live output of `quality spec`, so a measure story of the
  specification question changes neither.
- `validity.refusals` counts what `ess specify validate --format json` refuses: each entry of
  `problems` of a refusal (`compiled: false`, exit 1), written `[<code>] <subject>: <message>` and
  named `<code> <subject>`, and each entry of `scenario_refusals` of a report (`valid: false`,
  exit 1), named `<code> <scenario>` (its origin where it names no scenario). The `diagnostics` of
  a refusal are counted only when it lists no problem (named `<code> <span.path>`), so a refusal
  that names anything never counts 0. `validity.warnings` counts `warnings`, named `<code>
  <span.path>`. A name behind a value is never blank (`#<index>`).
- ESS completeness reads `completeness.counts`; a report without `completeness` owes nothing (ess
  leaves it out then), so the counts are 0. A refusal, and a report whose `completeness` lists
  `unsynthesizable`, make the three rows gaps (`needs: L0`) naming the refusal: nothing was
  synthesized, so a zero would be silent. Behind: `<code> <subject>` of each unscenarioed
  construct and each unanswered question (kind `finding`), each scenario held outside (kind
  `scenario`).
- `honesty` counts lines, as `grep -ra 'UNMAPPED:'` does: two markers on one line are one, and
  every regular file under `blocks.path` is read, hidden ones and files that are no YAML included;
  symbolic links are not followed. Behind: `<file>:<line>` relative to the pack (kind `marker`).
- `adoption_level` is `Manifest::level` as a number. The verbs metaspec offers are the fields of
  `manifest::Verbs`, each with the level that needs it (`OFFERED_VERBS`: `check`, L3); a verb the
  manifest does not declare is a gap of kind `verb` of the report, added by
  `static_measures::report` after the registry's run (the registry adds gaps of kind `measure`
  only). Found while building: `packs/agenticspec.yaml` declares `check` since 2026-11-28
  (b788cc3), so agenticspec has no verb gap; the acceptance shows the gap on a manifest of the run
  made from it without `tool`.
- The answer of `ess` (`quality/spec/static_measures/ess_answer.rs`): `ess <words> --path .
  <options>` run with the blocks directory as working directory, as ess asks: ess 0.99.11, the
  release `spec/ess-inputs.yaml` pins, refuses a run from the pack directory whose
  `blocks/ess-inputs.yaml` pins another release (exit 1, nothing on stdout), and from the blocks
  directory hands the run to the pinned release; `ess --version` runs in the same directory, so
  the cache key names the release that answers. Stdin is closed; after 600 s, or the seconds of
  `METASPEC_ESS_DEADLINE` (raised to 1 ms when below), the process group gets SIGTERM and 2 s
  later SIGKILL; the pipes are read on threads that keep what they read, and are read 200 ms more
  after SIGKILL, so a process that left the group (as a conformance target does) and holds a pipe
  does not keep the run: it lasts at most the deadline + 2.2 s. When ess exits and a process it
  left in its group keeps a pipe open, the pipes are read until the deadline, 2 s after the exit
  at most, and the group is then stopped the same way. The 600 s: a synthesis of agenticspec's
  blocks took 67 s, orgspec's 43 s, over the 30 s `--deadline` of the pack's tool, which does not
  apply to ess. A run that gives no answer is a gap naming the first five lines of ess's stderr,
  `note:` lines left out when it said more; within one `scoped` run the same request is not run
  again after a failure. Cached by the SHA-256 of `ess --version`, the words and options, and the
  path and content of every file under `blocks.path`, in `$XDG_CACHE_HOME/metaspec/ess` (an
  absolute path only), else `$HOME/.cache/metaspec/ess`, never in the checkout; nothing is cached
  without either, and a failed run is never cached. `METASPEC_ESS` names the program (default
  `ess` on PATH); `ess_answer::scoped` gives the program and cache for one run on the thread and
  asks each answer once in it. Later stories call `ess_answer::answer` with their own words and do
  not change the file.
- The stub `fixtures/ess/ess` (POSIX sh) answers `--version` with `ess stub` and `ess <words>
  <verb> [--options]` with `fixtures/ess/<pack>/<verb>.json`, the pack being the name of the
  directory above its working directory (the blocks directory); exit 2 naming the pack and verb
  when no answer is recorded, and exit 2 for a `--path` other than `.`, so a run that names
  another path fails the tests as it fails with the real ess. The recorded validate answers of
  harbor and orchard are invented in ess 0.99.2's shape (a report with one scenario refusal, one
  warning and completeness counts); the fixture packs' own blocks answer nothing owed.
- A pack word that is also a word of one of metaspec's own formats is metaspec's word, not a leak:
  `scripts/check-vocabulary.sh` leaves out every property name and every string enum or const
  value of `schema/metaspec-*.schema.json` (read with jq) before it searches, and its last line
  says how many it left out (`37 word(s) of 2 pack(s), 0 of them metaspec's own, none in the
  code`); `scripts/check-vocabulary.test.sh` holds both sides.
- The ratchet (`story:quality-ratchet`): `metaspec quality ratchet <report.json>...
  [--baselines <dir>]` holds every value of the reports against one baseline per pack and
  measure, `<dir>/<pack>/<measure>.json`, format `metaspec-quality-baseline/1`
  (`schema/metaspec-quality-baseline-1.schema.json`: `format`, `pack`, `measure`, `value`,
  `direction`, `source_digest`). The first value sets it with the direction of the measure's
  row in `kpis/catalogue.yaml`; a better value is written into it; an equal value is taken and
  the file is not touched, its `source_digest` included (D394); a worse one exits 1 naming the
  measure, the value and the baseline, and the file stays; a gap reading keeps the baseline and
  is printed. A baseline whose direction is not the row's is refused (exit 1). Every report is
  checked against `metaspec-quality/1` before anything is written. Without `--baselines` the
  place follows the report's `visibility`, that of the manifest it was measured with
  (`decision-blocker:private-pack-baseline`, A; D390): a public report, and a report of a
  fixture pack measured with the manifest metaspec carries, in `quality/baselines/<pack>/` of
  the metaspec checkout that holds the current directory (the nearest one with
  `kpis/catalogue.yaml` and the baseline schema; none: exit 2, D391); every other report in
  `$XDG_STATE_HOME/metaspec/quality/baselines/<pack>/` (default `~/.local/state/metaspec`),
  never in the checkout. Two runs of the ratchet on one directory of baselines at once are not
  supported: each reads, decides and renames with no lock, so one can write over the other's
  value. The acceptance row `scripts/acceptance.d/zz-quality-ratchet.sh` runs last, over the
  reports of `target/acceptance/quality/<pack>/` whose pack is `<pack>`; the baselines of its
  first run are committed, and a later measure story commits those of its own measures.
  Decided after the adversary's pass (2026-11-29):
  - D390: where a baseline goes is decided by the visibility of the manifest that produced the
    report, not by the pack's name. `metaspec-quality/1` reports carry `visibility` (`public` or
    `private`, from the manifest); the field is additive and the format keeps its version. A
    report that is `private`, or has no `visibility` (written before the field), goes to the
    state directory; a `public` one to the checkout. A fixture pack goes to the checkout
    explicitly, and only when the checkout carries it (`fixtures/manifests/<pack>.yaml` and
    `fixtures/packs/<pack>/`) and the report's pack and `source_digest` are those of that pack
    loaded with that manifest: the ratchet loads it once per run with `ess specify compile` and
    compares the digests. So the private fixture orchard keeps its baselines in the checkout and
    its manifest stays private, while a private copy of a fixture or public manifest that keeps
    the name (another manifest or other sources, so another digest) goes to the state directory.
    A fixture pack that does not load is held as a private pack's, with one line saying why.
  - D391: with no checkout found, a report that would go to the checkout exits 2.
  - D392: the cases hold both sides of the place by the pack: a fixture pack and a public pack
    of `packs/` land in the checkout and nothing in the state directory.
  - D393: when the baseline and the new value are both JSON integers they are compared exactly
    (as 128-bit integers); any other pair as `f64`, so `1.0` equals `1`.
  - D394: an equal value leaves the baseline file untouched; only a first or a better value
    writes it, so the committed baselines stay as they are when a consumer's sources change
    without a change of value.
  - D395: the row `quality:ratchet-files` checks that every measure read as a value has its
    file; a measure read as a gap may keep an older file and is not counted against the row. A
    file of a measure no report of the pack names is.
  - D396: metaspec's own specification carries the field: `metaspec.quality.QualityReport` has
    the optional `visibility` (`metaspec.packs.Visibility`, `public` or `private`), as
    `metaspec-quality/1` has it.

- `layering` (`story:spec-quality-layering`, `quality/spec/layering.rs`) reads the compiled
  model the pack was loaded with (`Pack::model`, `ess specify compile --format json`); ess does
  not run again. Block A depends on block B when a member of A (an entity, command, event, view,
  error or type of its domain) names a declared type of B, directly or through the declared
  types it names, or the identity type of an entity of B, or when an entity of A has a relation
  to an entity of B: one edge per pair of blocks, with one reference per member and per relation
  behind it (`layering::dependencies`). The value is the edges to a higher layer plus the edges
  inside one layer that lie on a cycle inside it; behind: those edges, kind `edge`,
  `<from>-><to>` by the blocks' names, in the order of the blocks. The recorded answer
  `fixtures/ess/layering/compile.json` is a fixture pack's compiled model with one upward edge
  and one cycle of two blocks inside one layer added; the tests load that pack with it in place
  of ess and read 3. The acceptance rows (`scripts/acceptance.d/spec-quality-layering.sh`) count
  the same edges apart from metaspec, with jq on the pack's own compile answer and layer
  directories, and hold orgspec and agenticspec against their own `scripts/check-layers.sh`.
  - D420: a name belongs to the domain whose entity it identifies, else to the domain whose
    member lists in `domains` name it, else to the longest domain of the model it starts with
    followed by a dot; never to a fixed number of its segments (orgspec's script takes two).
  - D421: a block in no numbered layer directory makes the measure a gap (`needs: L0`) naming
    every such block: its edges have no layer to be held against, and a value without them would
    be a silent zero.
  - D422: layers are compared by their number, as the packs' scripts compare them.
  - D423: a binding of `components.yaml` from an event of A to a command of B, which
    agenticspec's script also counts, is not an edge here: the compiled model's bindings are
    wiring, and three kinds of reference are what every pack's script shares. Found while
    building: cloudspec measures 1 (a value type of its layer-0 block names the identity type
    of an entity of a higher block), while its own `scripts/check-layers.sh`
    passes, because it lets a value type of that block name the identifiers it holds. The
    measure keeps the rule of the other two scripts; cloudspec is not among the acceptance rows.
  - D424: a compiled model with a table or list the dependencies are read from missing where
    the model needs it or of another shape makes the measure a gap (`needs: L0`) naming it,
    never a value (`layering::unreadable`): `domains` and each domain a map, a domain's member
    lists lists of names, a member table a map when it is there and there when a domain lists
    a member of its kind, each listed member in its table, each member a map, the relations of
    an entity a list when they are there, each relation a map with a target. ess writes all of
    them; a model without one would read as fewer edges, a silent zero. A table of a kind no
    domain lists may be missing.
  - D425: the recorded answer is held to its source. `scripts/record-layering.sh` (`task
    record:layering`) copies the fixture pack's blocks, applies
    `fixtures/ess/layering/source.patch` (two fields of one entity, naming the identity types
    of an entity of a higher block and of a block of its own layer that depends on it), runs
    ess there and writes the answer and `fixtures/ess/layering/sources.sha256`: the sha256 of
    every file of those blocks, of the patch, of the script and of the answer. A test compares
    those digests and runs no ess; a change to a source fails it. The slow lane `task
    check:layering:slow` compiles again and compares the bytes.
  - D426: the row `quality:layering-pairs` of orgspec and agenticspec compares the set of
    dependency pairs metaspec reads (`layering::dependencies`, printed by the example
    `layering_pairs` of metaspec-core on the pack's compile answer) with the pairs the pack's
    own `scripts/check-layers.sh` reads (the `edges.txt` it writes under its
    `target/check-layers/`, without bindings, D423), not only the value 0 against its exit. A
    rule the jq copy of the rows shares with metaspec is thereby held to the pack's own script.
    A script that writes no such list gives `-` and a reason saying so. The fixture packs have
    no script of their own; their rows keep the jq copy.

## Decided: grounding and lifecycle coverage (2026-11-30)

`story:kpi-quality-grounding` builds `grounding` and `coverage.lifecycles` in
`quality/kpis/grounding.rs`, the compiled blocks read in its child `grounding/model.rs` from
`Pack::model`, the answer of `ess specify compile --format json` pack loading already has.

- D400: `reads` is the shared column name of the events a KPI reads, as `block` and `unit` are;
  the manifest maps no other name (`kpis.fields` names the measure and the modes only). It is
  read as the KPI pages read it: a list of names, or one name; a blank name is no event, and an
  event named twice in one row counts once. A catalogue with no `reads` on any row, and a
  manifest without `kpis`, is a gap of both measures (`needs: L1`) naming the column or the
  section. A catalogue whose every `reads` is empty is a gap of grounding (`L1`), never 0; a
  pack whose compiled blocks have no entity lifecycle is a gap of coverage.lifecycles (`L0`).
- D401: an entity lifecycle is an entity of the model's `entities` whose `lifecycle` is a
  mapping, named as the model names the entity (`<domain>.<Entity>`, no `strip_prefix`). Its
  events are the `emits` of each outcome whose `subject` is the entity with `effect` `creates`,
  `updates` or `moves` (a transition is an update), and of each outcome that names the entity
  in `affects`. An outcome that `deletes` or `preserves` its subject changes no lifecycle.
- D402: a declared event is a key of the model's `events`, matched as the catalogue writes the
  name (orgspec's `scripts/check-kpis.sh` rule 6 matches the qualified names of the blocks'
  `events:` the same way). Behind grounding: the KPIs that read an undeclared event, in the
  order of the catalogues (kind `kpi`, `#<index>` without an id), then each such event once, in
  the order first read (kind `event`).
- D403: metaspec reads the events of `blocks.path` only. Some of agenticspec's KPIs read events
  of its session IR (`spec/domains/session.yaml`), which its own `scripts/check-kpis.sh` counts
  as declared and its `blocks/` does not compile (on 7e9c076: 30 of 169 KPIs, 10 events), so
  its grounding is below 1 and names those events: a reading of what the compiled blocks
  declare, not a fault of its catalogue.
- D404: a `reads` that is null, empty, of blank names only, or neither a list nor a name counts
  as no `reads`. A catalogue where no row has one is the gap of both measures (`needs: L1`)
  naming the column; this replaces D400's split, where an empty `reads` on every row was a gap
  of grounding and coverage.lifecycles read 0. orgspec's `scripts/check-kpis.sh` reads a
  `reads: null` as a missing `reads` the same way.
- D405: an entity whose lifecycle has one state and no transition (`transitions` empty or
  absent) has no lifecycle to cover: it is left out of coverage.lifecycles' numerator and
  denominator, and named nowhere behind it. One state with a transition stays a lifecycle. The
  compiled blocks give every entity a `lifecycle` mapping, so D401's test alone left out nothing.
  A pack whose every lifecycle is of this kind is the `L0` gap of D400. On orgspec main and
  agenticspec 7e9c076: orgspec 48 of 58 (0.827586) becomes 44 of 46 (0.956522), 12 entities left
  out; agenticspec 46 of 73 (0.630137) becomes 35 of 51 (0.686275), 22 left out; harbor (3 of 4)
  and orchard (3 of 5) have no such entity.
- D406: the acceptance row `quality:grounding-own` compares the events behind grounding with the
  events a pack's own `scripts/check-kpis.sh` names in its messages "reads X, which is not a
  declared event", as sets, for the catalogues of `kpis.path`; `quality:grounding-own-exit`
  keeps orgspec's comparison with the exit code. A message of another rule of that script is
  printed and named in the rows' text and fails neither row: the exit row then wants what the
  event messages say. A script that stops before its rules (exit 2 without yq, a catalogue that
  does not parse) fails the row. agenticspec's script prints the same message under its rule 5
  ("... it may read", per catalogue); its row first takes the events of its session IR, which
  the script declares (D403), from the events behind grounding.

- alive, discrimination and redundancy (`story:kpi-quality-values`), in `quality/kpis/values.rs`,
  read the check of every document (`quality/check_pass.rs`):
  - D410: the check pass runs the manifest's check adapter on every readable document of every
    `parts-links/1` class, as `metaspec render` does (trust in the state directory, the deadline
    of `--deadline`, the adapter of the document's class, the document as metaspec draws it),
    once per run of the question. The value of a KPI on a document is the entry of the check's
    `counts` whose key equals the KPI id; a document whose check did not answer is left out, and
    one that answered without `counts` gives no KPI a value. When no document answered the three
    readings are gaps naming the first document's message.
  - D411: the gaps, each `needs: L3` and named in this order: no check adapter (no
    `tool.verbs.check`), a check adapter without `counts` (orchard), a tool the user has not
    trusted (naming `metaspec trust`). No KPI catalogue is the gap of L1 the other KPI measures
    name. A missing `counts` is named before trust: trusting the tool would not supply it.
  - D412: discrimination counts an alive KPI with at least two distinct values over the
    documents that have one; no alive KPI is a gap, never a share of 0 over 0. redundancy counts
    the pairs of KPIs with at least two values whose values are equal on every document checked,
    a document without a value agreeing only with one without a value. Behind it: the two KPIs of
    each pair, pair after pair in the order of the catalogue, so a KPI in two pairs is named
    twice. No pair is the value 0, also with no alive KPI.
  - D413: `expect: invalid` (D31) is an optional field of every document class in
    `metaspec-pack/1`; `metaspec pack check` writes `counts.broken_documents`, the documents of
    such classes (0 without one). The field is additive and optional in
    `metaspec-pack-check/1`, which keeps its version. `packs/orgspec.yaml` has the class `broken`
    over `organizations/broken/*.yaml`, and `scripts/acceptance.sh` reads the broken designs from
    the render of orgspec with that manifest: the manifest of its run made with `sed` is gone, and
    the row `pages:organization` counts the pages of the class `organization` only. harbor has
    the class `broken` (`broken/no_quay.yaml`, failing `berth_without_quay` alone); its recorded
    answers `inlet.json`, `reef.json` and `no_quay.json` count `vessel_unmoored_count` in their
    `tally`, beside every bylaw as `reef.json` did.
  - D414: found while building: `packs/agenticspec.yaml` declares `check` with `counts: /counts`
    (b788cc3), and `agenticspec sim check --json` counts rules there, 26 of which are ids of its
    172 KPIs, so agenticspec reads values, not the gap "no check adapter" the story expected. The
    acceptance shows that gap on `agenticspec-no-check`, a manifest of its run made from
    `packs/agenticspec.yaml` without `tool`, and the gap naming `metaspec trust` on harbor with a
    state directory in which nothing is trusted (`scripts/acceptance.d/kpi-quality-values.sh`).
  Decided after the adversary's pass (2026-11-30):
  - D415: a KPI is alive when the pack's tool reports a value for it on some document, read by
    the check adapter at its `kpis` pointer or in its `counts`, either; a value of 0 counts as
    reported. Where both name the KPI on one document, the entry at `kpis` is the value.
    discrimination and redundancy read the same values; a value is a number, so `0` and `0.0`
    are one value. This replaces "the entry of the check's `counts`" of D410, and the gap of
    D411 for a missing input becomes a check adapter that reads neither `counts` nor `kpis`
    (orchard). The row file reads both the same way from each tool's own answer: harbor
    `.[0].gauges` and `.[0].tally`, orgspec `.[0].kpis`, agenticspec `.kpis` and `.counts`.
  - D416: the documents of a class marked `expect: invalid` do not enter alive, discrimination
    or redundancy; they count only in `broken_documents`. The check pass still runs them (a
    later measure reads them); the three measures leave them out, and a pack whose only
    answered documents are broken examples reads the gap "the check of no document answered".
    orgspec's discrimination is measured over its organizations alone, and its baseline holds
    that value.
  - D417: the check summary of the docs site (`check` of each pack in `index.json`) reads
    `expect: invalid`. A document of such a class that the tool refuses is counted as
    `refused_as_expected` and does not make the pack read `refused`; one the tool accepts is a
    finding, counted as `broken_accepted`, and the pack reads `broken accepted` unless a
    document of another class is refused. Both fields are additive and optional in
    `metaspec-index/1`, which keeps its version; metaspec always writes them. A broken class
    that is not marked (cloudspec's `broken-architecture`) is counted as before.

## Decided: containment by `in` and `per` at once (2026-11-28)

`story:contain-in-and-per` of `epic:cloudspec-pack`: cloudspec places one part `in` a part and
`per` another at once. This replaces "exactly one key" of wave 1 and "`inside` or `per`" of
wave 2.

- The manifest's `contain` is `{ in: <field> }`, `{ per: <field> }` or `{ in: <field>, per:
  <field> }` (`metaspec-pack/1`, at least one key). The single forms read as before.
- `metaspec-graph/1` is unchanged in shape: a part keeps `inside` and `per` both. `groups` stays
  one group per containing part and word: a part that holds parts by `in` and by `per` has an
  `in` group and a `per` group, the `in` group first, so `contain` stays `in` or `per`.
- `nested` draws a part with both inside its `in` container (its `per` container when the `in`
  one is not shown) and writes the other as a line of its box, `per <part>`. `rows` draws it
  inside its `per` host as before, and its line there ends `· in <part>`. A part with one of the
  two is drawn as before, so no existing scene changes.
- The table of parts on a document's page says `in <part>, per <part>`.
- The fixture pack harbor holds it: `contain: { in: within, per: one_per }` and the plan
  `harbors/lagoon.yaml`, whose berth sits in the quay and exists once per ferry.
- `spec/`: `metaspec.documents.Contain` has the two optional fields of the code (`inside` for
  the key `in`, and `per`), so it cannot hold two entries of one kind; Part's invariant "not
  both" is gone. The draft edit `move` names its kind, `in` or `per`, and writes the field the
  class names for that kind; the kind may be left out only when the class has one key.

## Decided: the cloudspec manifest (2026-11-28)

`story:cloudspec-manifest` of `epic:cloudspec-pack`: metaspec knows cloudspec
(`packs/cloudspec.yaml`, levels L0, L2, L3 and L4).

- A document class takes `exclude: [<glob>]` (`metaspec-pack/1`, optional, a list of paths
  inside the pack): a file its `paths` match and an `exclude` glob matches is not read. The glob
  matches the whole path in the pack and `*` does not cross a slash. The `glob` crate has no
  negation, and cloudspec keeps its bindings and contracts beside its architectures. The page of
  the class says `read from <paths> except <exclude>`. `spec/`: `DocumentClass` has the field.
- Broken documents are a second class of the same shape, `broken-architecture`
  (`architectures/broken/*.yaml`), as the acceptance does for orgspec's broken designs with a
  manifest of its run; a class of its own puts them on the site.
- The acceptance takes cloudspec as the third real pack: level L4; blocks against the domains of
  `blocks/system.yaml` and of `ess specify compile`; layers against the numbered directories of
  `blocks/`; each class against the files `cloudspec check --json` reads as an architecture; one
  page per document of each class; per page the rule ids equal to `cloudspec check --json`, and
  every finding on a part (a key of `parts`) or a link (`<from>-><to>:<carries>` of `links`) of
  the document drawn with its rule and subject; its docs site, the site of the three real packs,
  and its words in the vocabulary check.
- A field name of ESS's compiled model is ESS's format word, which metaspec has to read, not a
  pack's word (coordinator's decision, 2026-11-28): cloudspec's blocks `actors` and `identity`
  are also fields of that model, which `metaspec-docs` reads. Like the property names of the
  schemas, `scripts/check-vocabulary.sh` leaves out the field names of the declarations of
  `ess specify compile --format json` of the fixture packs' blocks: a key without a dot below a
  qualified name (a domain, an entity). A dotted key is a name of a pack, and a top-level key of
  the model is a collection that no declaration carries (`workloads`, a block of cloudspec, is
  one), so neither is left out. `scripts/check-vocabulary.test.sh` holds both sides.
- A link without `carries` is `<from>-><to>:?` in `metaspec-graph/1`; a tool that names it
  `<from>-><to>:` (the empty text) is mapped to it, so its finding is on the link.

## Decided: collapsed regions (2026-11-28)

`story:collapsed-regions` of `epic:cloudspec-pack`: a large architecture holds regions (parts
other parts sit `in`) whose parts make a page too wide to read; a view draws such a region as one
box and gives its parts a view of their own.

- A view's `collapse` (`metaspec-pack/1`, optional) is a list of part ids, `all`, or `{ blocks:
  [<block>] }` (the coordinator's D54: a consumer holds eight regions of one block per
  environment). A region is a shown part that a shown part sits `in`; `all` takes every region
  that sits in no shown region but a root (D284), `blocks` every region whose block, after
  `blocks.aliases`, is listed. A region inside a collapsed region is inside its box. A block the
  pack does not have is a `view_unknown_block` warning, as for `hubs.blocks`. `per` makes no
  region: `rows` already draws a part inside its `per` host.
- An id of `collapse: [...]` that is a region of no document of the class (no part has it, or
  parts are only `per` it) is a `view_unknown_collapse` warning naming it.
- A part whose id is `edges` is never collapsed: its view would take the id `<id>/edges` of the
  view of a view with hubs that draws every link as an edge. It stays expanded, with and without
  hubs, and `metaspec pack check` names it (`view_region_edges`, with the documents where the
  view would collapse it). Coordinator's decision, 2026-11-28.
- The box is the region's own box, not a container; its text adds `<n> parts inside` (at any
  depth) and `<m> findings inside`. A link from or to the region or a part inside it is drawn
  from or to the box, and the links with the same two drawn ends and one name are one edge
  (`<from>-><to>:<name>` of the drawn ends, `count`, `links`, label `<name> ×<n>` from two links
  on); its marks are the findings of its links. A link between two parts of one region is drawn
  only in the region's view.
- A rolled-up link to a hub is a badge like any link to a hub; it carries `count` and `links`
  as an edge does, its label ends `×<n>` from two links on, and its marks are the findings of its
  links. Whether a view draws a badge, and so has a view `<id>/edges`, is decided on the links
  after the roll-up, where the drawing decides it: a hub by `in_degree` counts a rolled-up link
  once.
- Drill-down: each collapsed region of a document adds the view `<id>/<region>` after its view
  and its `<id>/edges`: the view without `collapse` and `hubs`, showing the region and the parts
  inside it. The static page has no script, so it draws it as a view of its own and the box is a
  link to it; the docs site does the same in `GraphView`. A finding on a part inside, or on a
  link between two parts of the region, is counted on the box and marked in the region's view.
- What is written only when a view collapses a region (a box's `collapsed`, an edge's `count`
  and `links`, the CSS of a collapsed box inside the SVG) keeps the scenes, pages and sites of
  packs without `collapse` byte for byte.

## Decided: a pack that extends inherits (2026-11-28)

`story:extends-inherits` of `epic:cloudspec-pack`: a private pack that extends cloudspec copied
cloudspec's `blocks` and `tool` sections into its own manifest, and a copied tool path pointed into
the private pack's directory, where the base's tool is not.

- A manifest with `extends` may leave out `blocks`, `kpis` and `tool` (the coordinator's D42 for
  `blocks` and `tool`, D56 for `kpis`). A section it leaves out is the base pack's, whole: the
  base's `blocks.aliases` with its blocks, and the alias target check runs against the base's
  blocks. A section the manifest writes is its own, whole, read in its own pack; there is no merge
  with the base's. `documents` and `presentation` are never inherited: the extending pack names
  its own documents, which is how documents kept outside the base pack's checkout are drawn.
- The base's manifest comes as before: the pack metaspec knows by the name, or the file of
  `--extends <file>`. Its directory is given by `--base-pack <dir>` on the single-pack commands
  (`pack check`, `pack words`, `trust`, `render`, and `docs build` of one pack); `docs build` of
  several packs takes no `--base-pack`. An inherited section's paths are read in that directory and
  stay inside it; the extending pack's paths stay inside its own. With a base in play a refused
  path names its pack: `(a path of the pack <name>)` or `(a path of the base pack <name>, read in
  --base-pack)`.
- A manifest that leaves out `blocks` and is run without `--base-pack` is refused
  (`base_pack_missing`, saying what to give). A manifest with `extends` that writes its own
  `blocks` and is run without `--base-pack` loads as before: it inherits nothing, its omitted
  `kpis` and `tool` stay absent, and nothing refuses it; with `--base-pack` its omitted `kpis`
  and `tool` are the base's (the coordinator's D67). Metaspec searches no directory for the base
  and downloads nothing. `--base-pack` given to a manifest without `extends` is a warning
  (`base_pack_unused`).
- A base that itself extends a pack refuses a manifest that inherits a section (`extends_chain`;
  the coordinator's D44): metaspec reads one base pack, not a chain. A manifest that writes all
  three sections inherits nothing and loads as before.
- A base that cannot be read (`extends_not_found`, `extends_other_pack`, `extends_unreadable`)
  stays a warning for a manifest with its own `blocks`; one that leaves out `blocks` is refused
  with it.
- The schema no longer requires `blocks`; the loader holds the rule: a manifest without `extends`
  that leaves out `blocks` is refused (`manifest_invalid`) as before.
- An inherited tool runs with the base pack's directory as its root and working directory; the
  extending pack's document is handed to it by its whole path. Its trust covers the canonical base
  directory (the coordinator's D66): the inherited tool carries that directory (`base_dir`, not
  written in a manifest), and the digest is that of the base's `tool` section with it. `metaspec
  trust` records the digest for the extending pack's directory and prints the base directory it
  trusted; a changed base tool, or a run with another `--base-pack`, is `not_trusted` until
  trusted again. `metaspec trust` needs `--base-pack` only when the tool is inherited. The digest
  of a tool a manifest writes is the same as before.
- A tool program inside a pack (a first element of `tool.run` with a slash) is run only where it
  resolves, links followed, inside its tool root, the pack's own directory or the base's for an
  inherited tool; else the check is `failed` with a message that names the pack. This held for
  `pack check` (`tool_not_started`) and not for the run, also for a pack without `extends`.
- A docs page of an inherited section (the blocks, a block, the KPI catalogue, planned blocks)
  names no source file: the extending pack's `source_file_url` does not reach the base's files.
- `spec/`: the fields of `Pack` that a section gives (`blocks_path`, `declares_kpis`, `tool_run`,
  `tool_digest`) say that an omitted section is the base's; no new field.
- Fixtures: an invented base pack and a private pack that extends it under `fixtures/extends/`,
  the base's tool a POSIX sh stub that answers with its working directory and the document it was
  given; the tests are named `inherit_<case>`. The acceptance has two cloudspec rows through a
  manifest of its run that extends cloudspec.

## Decided: the block word field (2026-11-29)

`story:part-block-field` of `epic:cloudspec-pack`: metaspec read a part's block word from the
field `block` only, and cloudspec moves to parts that name only `kind:` (format
`cloudspec-architecture/2`, in progress), so every part would lose its block.

- `blocks.field` (`metaspec-pack/1`, optional) names the part field that carries the block word,
  or an ordered list of them: `blocks: { path: blocks, field: [block, kind], aliases: { service:
  workloads } }`. Without it the list is `[block]`, so a pack that does not write it keeps its
  graphs, pages and words byte for byte. One name or a non-empty list of names without repeats,
  each a `$defs/key`; `field: []` and a repeated name are refused by the schema
  (`manifest_invalid` at `/blocks/field`), nowhere else. A list lets a pack read both forms while
  its format changes (the coordinator's D70).
- The word of a part is that of the first listed field the part has as a text, a number or a
  boolean, read as `block` was. A part with two of them takes the first listed; a part with none
  has no block. A listed field that holds a mapping or a list is passed over to the next (D73):
  that is how a mapping in `block` read before, no word. An empty text counts as no value and is
  passed over too, as an empty `by` is (D78, like D65): no view's `blocks`, `hubs.blocks` or
  `collapse.blocks` could name the block `""`. This holds for `block` in the default list as
  well, where `block: ""` read as the block `""` before. A word no alias and no block names stays
  as written. The marked form `{ value, vary }` in a listed field is read by
  `story:search-candidate-space`, not here.
- It is applied at the one place that reads a block word, `graph::read_with_aliases`, which takes
  the list (`Blocks::fields()`) with the alias map; `graph::read` keeps its signature and reads
  `[block]`. The graph keeps the block, not the word, so the style, the views' `blocks`,
  `hubs.blocks`, `collapse.blocks` and the grouping read the resolved block unchanged. A view's
  `where` does not: it reads a field's raw word from `Part.fields`, also for a field
  `blocks.field` lists (`where: { kind: [<word>] }` matches the word written, not the block
  it stands for), and it keeps refusing the key `block` (D79).
- The key `block` stays out of `Part.fields` when `block` is listed, as before; every other listed
  field stays in `Part.fields` (and `kind` in `Part.kind`, D75), because a view's `where` and the
  page's parts table read it. A pack that does not list `block` sees a key `block` as one more
  field.
- `metaspec pack words` lists the keys of `blocks.aliases` as block words, as before; the field
  names are no words.
- `field` is a member of `blocks`: an extending manifest that leaves out `blocks` inherits it with
  `path`, `strip_prefix` and `aliases`; one that writes `blocks` writes all of it, without a merge.
- metaspec reads no pack format file. cloudspec's `crates/cloudspec/format/format.json` maps a
  part's `kind` to its block (`blocks.<block>.kinds`, and in format 2 also the map `kinds` of every
  kind to its block); `packs/cloudspec.yaml` states the same mapping as `field: [block, kind]` and
  aliases from each kind to its block, or to the block the pack's alias of that block names
  (`endpoint` to `edge`, since `endpoints` is aliased to `edge`). The acceptance row
  `field:aliases_follow_format` compares the two in shell, so they cannot drift unseen (D72). The
  alias and field rows read a part's word through `blocks.field`, so they hold on a checkout of
  format 1 (every part writes `block`) and of format 2 (no part writes it).
- `fixtures/expected/<pack>/words.txt` (the output of `metaspec pack words`) and
  `fixtures/expected/<pack>/graphs/<document path with / as ->.json` (the graph of each
  `parts-links/1` document read with `graph::read`, pretty JSON) are committed baselines. They
  are not rewritten by `METASPEC_BLESS`: a change of them is a change of the format.
- `spec/`: `Pack` has the field `block_field`. The tests are named `block_field_<case>`.

## Decided: contract blocks (2026-11-29)

`story:contract-blocks` of `epic:cloudspec-pack`: a part whose kind is a contract of cloudspec,
not a domain under `blocks/`, was drawn in a block the pack does not have. At cloudspec main
74a1185, 3 parts of `architectures/` (`model-gateway`: the external `provider`, kind
`model_endpoint`; `groups`: `payment-provider` and `mail-relay`) and 20 parts of its fixtures
were. metaspec read only `blocks/`; cloudspec's contracts are the files of `contracts/`
(`contracts/core/queue.yaml`, `cloudspec-contract/1`), its layer 1, which `blocks/` does not
declare.

- `blocks.contracts: { path, layer? }` (`metaspec-pack/1`, the version unchanged, optional)
  names a directory of the pack. Every `.yaml` or `.yml` file at any depth under it is a contract
  block, named after the file's stem; only the file names are read, so metaspec reads no format
  of the pack and no field of a contract. A name that starts with a dot is passed over, and a
  link to a directory is not followed. `layer: { number, name }` is the layer of every contract
  block, as a layer directory of the blocks (`<number>-<name>`) names one; without it a contract
  block is in no layer. `packs/cloudspec.yaml` writes `contracts: { path: contracts, layer: {
  number: 1, name: contracts } }`.
- Why a block of its own and not aliases alone: an alias maps a word to a block the pack has,
  and cloudspec has no block a contract belongs to (no domain of layer 1). One alias per
  contract to some domain would draw a queue as a resource. The aliases still apply first: a
  manifest may alias a contract word to a block of `blocks/` (the alias wins), and an alias may
  name a contract block as its target.
- A stem that names a block of `blocks.path` adds nothing: the block wins. A stem that is the
  domain of a block under another name (its name before `strip_prefix`) refuses the manifest
  (`manifest_invalid`, subject `contract:<stem>`, D187), as an alias whose key is a domain does:
  it would be a second block named like that domain. A contract word may be
  a key of `blocks.aliases`; a contract block counts as a block for an alias's value, a view's
  `blocks`, `hubs.blocks`, `collapse.blocks` and `collapse.groups`, and a family's `blocks`, so
  none of them warns `view_unknown_block` or `family_unknown_block` for it.
- Read where the blocks are read: in the pack whose blocks these are, the base pack's directory
  when `blocks` is inherited (`contracts` is a member of `blocks`). A path that leaves the pack or
  does not exist refuses the pack as `blocks.path` does (`path_leaves_pack`, `path_missing`); a
  path to a file refuses it with `contracts_missing`.
- `Pack::contracts` holds them, by name, apart from `Pack::blocks`. What draws a part reads
  both: the style (`Style::of_pack`: the colour of the layer, from the palette in the order of
  every layer, the contract layer included, or of a family) and the presentation table of the
  site (a row per contract block, with no route: it has no page). `metaspec pack words` lists
  each contract block as a block word and the contract layer's name as a layer word (D186), so
  the vocabulary check keeps them out of the code. Nothing that describes the blocks reads them:
  `pack check` (counts and layers are those of `blocks.path`, so the acceptance's counts against
  `ess` and the numbered directories stand), the block pages and the layer map, a KPI row's
  block (until D208 a row naming a contract block was planned) and the quality measures but
  `planned`, which reads them since D212 ("Decided: contract files beside the documents").
- The graph keeps the word as the block, as for any word no alias names, so
  `fixtures/expected/<pack>/graphs/` and the scenes do not change, and no fixture manifest
  declares contracts. The palette's order changes for a pack that declares a contract
  layer: cloudspec has 11 layers under `blocks/`, 12 with layer 1.
- No layer takes slate (D185): slate is the colour of a block the pack does not have, of a part
  with no block and of a block in no layer and no family, so a reader tells an unknown block from
  a known one. A block in no family takes the colour of its layer from the other names of the
  palette in turn (`palette::layer_colour`), starting again after the last; before, the twelfth
  layer took slate, and with layer 1 cloudspec's `actors` (layer 13) did. A family may still name
  slate: that is the pack's own choice.
- The palette has a thirteenth name, fuchsia, before slate (D189; light fill `#fae8ff`, stroke
  `#a21caf`, dark fill `#4a044e`, stroke `#e879f9`, inside the contrast rules of the palette's
  test), so 12 layers take 12 colours: cloudspec's 12 (11 under `blocks/` and layer 1) are
  pairwise apart, `actors` fuchsia. A pack of 13 layers or more repeats a colour. The fixture
  packs have fewer than 12 layers, so no colour of their scenes, pages or site changes; their
  committed pages and site gain the two rules of the new class in the palette's CSS (`.c-fuchsia`,
  light and dark; `.sa-c-fuchsia` in the site's `palette.css`), nothing else.
- A layer is its number and its name (D188): a contract layer on the number of a layer of the
  blocks under another name is a layer of its own, with a group and a colour of its own, in the
  order of number then name. The fixture packs have one name per number, so their colours stay.
- The test `contract_blocks_no_known_block_takes_the_unknown_colour` holds, for a pack of 14
  layers, that no block takes slate and that the first 12 layers take 12 colours. The acceptance
  rows `contracts:unknown_colour` (the blocks of cloudspec's site in the colour of a block the
  pack does not have, read from a probe of the run with one part of a word no pack has, against
  0, D190) and `contracts:group_colours` (the colours of the site's groups, one per group) hold
  it on cloudspec.
- Left in a block the pack does not have, as cloudspec draws them outside its layers
  (`docs/layers/rendering.md`): an external part that keeps a kind of its source that is no kind
  of cloudspec's format and no contract. At 74a1185 these are 2 parts of `architectures/`
  (`payment_api`, `mail_relay` in `groups`) and 10 of its fixtures (`model` 7, `store` 2,
  `tool`). The broken architecture `unknown_block` keeps its unknown kind `relay` there too.
- The acceptance rows `scripts/acceptance.d/cloudspec-contract-blocks.sh`: for `architectures/`
  and for cloudspec's fixtures (through a manifest of the run), the parts drawn in a block the
  pack does not have whose word cloudspec knows (a kind or block of `format.json`, a contract, a
  block of `pack check`) against 0; all parts drawn there against the external parts of a kind
  cloudspec does not know, read from the documents with yq; and the parts whose word is a
  contract drawn in a block the pack has against all of them.
- `spec/` is not changed: the studio has no screen or route that reads the contracts. The tests
  are named `contract_blocks_<case>`, in the integration binaries of `metaspec-core`,
  `metaspec-layout` and `metaspec`, on a scratch copy of each fixture pack with invented
  contracts.

## Decided: contract files beside the documents (2026-11-29)

`story:contract-files-beside`: cloudspec 258794f added KPI rows of `credential_pool` and
`model_endpoint`. `credential_pool` is a contract in `architectures/credential_pool.contract.yaml`,
beside the architectures, which `blocks.contracts.path` does not read; `model_endpoint` is a
contract of `contracts/`. Both counted as planned blocks (`planned_blocks: 2` at cloudspec
7cc0c24), and the site drew both as planned rows: `credential_pool` in slate, so the acceptance
row `contracts:unknown_colour` read 1.

- D207: `blocks.contracts` gains `also: [<glob>, ...]` (globs relative to the pack, `*` does not
  cross a slash and matches no name that starts with a dot) and `strip: <suffix>`. Every `.yaml`
  or `.yml` file a glob matches is a contract block named after its stem with `strip` taken off
  its end (when the stem ends with it and more is left), under the rules of the files under
  `path`: a name of a block of `blocks.path` adds nothing, a name that is the domain of a block
  under another name refuses the manifest, and the block is in the contract layer. A match that
  resolves outside the pack (through a symbolic link) refuses it (`path_leaves_pack`, subject
  `path:<glob>`); the schema refuses a glob with a `..` component or a leading slash. Read where
  `path` is read: the base pack's directory when `blocks` is inherited. `packs/cloudspec.yaml`
  writes `also: [architectures/*.contract.yaml]`, `strip: .contract`; the 4 files of
  `architectures/broken/` are not matched.
- D208: a KPI row's `block` is known when it names a block or a contract block. `pack check`
  counts the other words as planned blocks, and the site draws only them as planned (a page
  section, a row in group `planned`). A row of a contract block has the contract layer's group
  and colour in the presentation table, no route; on the KPI catalogue its row has the contract
  layer and is not planned, and "By block" lists it as a contract, without a link.
- D212: D208 covers the quality measure `planned` of `metaspec quality kpis` too: a row of a
  contract block is no planned KPI. `coverage.blocks` still reads the blocks of `blocks.path`
  alone. The report's `source_digest` reads the contract blocks (name and layer) when the pack
  has any, so a new contract file changes it; a pack without contract blocks keeps its digest,
  and the committed quality reports of the fixture packs do not change. On cloudspec 7cc0c24
  the measure reads 0 (25 before). The acceptance row `contracts:quality-planned`
  (`scripts/acceptance.d/cloudspec-quality-planned.sh`) holds it.
- No fixture manifest declares `also`, so no committed page or site changes. The tests
  `contract_blocks_also_*` and `contract_blocks_a_kpi_row_*` run on scratch copies of both
  fixture packs. The acceptance rows `contracts:also`, `contracts:planned` and
  `contracts:kpi-contract-rows` (`scripts/acceptance.d/cloudspec-contract-blocks.sh`) read their
  wants from cloudspec's files.

## Decided: block groups (2026-11-28)

`story:block-groups` of `epic:cloudspec-pack`: an architecture of a consumer that extends
cloudspec holds many parts of one block that sit in no region, each drawn as a box of its own;
collapsed regions do not reach them.

- `collapse`'s object form takes `groups` beside `blocks`: `{ groups: [{ block: <block>, by:
  <field> }, { block: <block> }] }` or `{ blocks: [...], groups: [...] }`; one of the two keys is
  required, `groups` names one entry or more, `by` is optional. `all` and a list of ids cannot
  hold groups. The same block twice in `groups` is refused by the parser, whatever its `by`.
- A group is made from the shown parts of its block in no region: a part that sits `in` no shown
  part, that no shown part sits `in`, that has no shown `per` host and that `hubs.parts` and
  `hubs.blocks` do not name. They are one box per value of `by`, or one box per block. A value is
  a scalar (text, number, boolean); a part without the field, with a list or mapping in it, or
  with an empty text has none and is in the box `<block>=`, titled `<block> (no <by>)` (D65).
  Amended by D354 (2026-11-29): `by` is a path (D350), and a list of scalars it reaches has a
  value (D351, the set of its items by D358); a part without the path, or with a mapping, null,
  an empty text or an empty list at it, has none and stays in `<block>=`, titled `<block> (no
  <by>)`. A group of one part stays a plain part, with no view. A block named in both `blocks` and `groups`
  has its regions collapsed and its other parts grouped.
- The box id is `<block>` without `by` and `<block>=<value>` with it (a list's items written as
  an id by D359, its title `<block>=<value>`). An id that equals a part's
  id, a name a link gives that no part has, a part id a finding of the document names that no
  part has, or an earlier box's id takes `#2` (then `#3`), so no finding is drawn on a box:
  `views_of_checked` and `layout` name the boxes the same with the same findings (`views_of` is
  `views_of_checked` without findings). A group whose box id is `edges` is never made, as a
  region named `edges` (`view_region_edges`).
- View keys (D68): a view id holds any text a group value has. Where a view id becomes an HTML
  id, a fragment, an `aria-labelledby` token or an SVG prefix (the static page and the docs
  site's components), it stands as its key: each byte outside `[A-Za-z0-9_/-]` is `~` and two
  lowercase hex digits, `~` itself `~7e` (`metaspec_layout::svg::view_key`, `viewKey` of the
  UI). The key is injective and holds no whitespace; the SVG prefix is `v-` and the key with `/`
  as `.` (`view_prefix`), which no key holds. An id made only of `[A-Za-z0-9_/-]` keeps its
  bytes, so pages and sites of views without groups do not change; a group id with `=`, `.`, a
  space or `#` does. Titles, visible text and the JSON of a scene keep the raw id.
- The docs site draws a view and its `<id>/edges` as one view with a switch only when the layout
  made the second as that view's edges view: `SceneView::edges_of` (from `ViewSpec::edges_of`, a
  view made of a declared view that is no region's and no group's), never written into the scene.
  A group of the value `x/edges` beside one of `x` is two views.
- One roll-up: a group is a `Region` without a part, with the box id, the group's block, the
  member ids (D62); the fold appends each group box to the folded graph as a part of that id and
  block with no fields (D64), so everything after the fold (rows, nested, hubs, badges) draws it
  as a part. Links roll up, are counted and badged as for a collapsed region; a link between two
  members is drawn only in the group's view.
- Hubs (D63): parts that `hubs.parts` or `hubs.blocks` name are never members (`metaspec pack
  check` names a block in both `hubs.blocks` and `groups`, `view_group_hub`); an `in_degree` hub
  is judged after the roll-up, so a part that would be a hub only by `in_degree` joins its group,
  and a group box is a hub when its rolled-up incoming links reach `in_degree`. The view
  `<id>/edges` keeps its view's groups: its spec carries that view's hubs (`apart`) for the
  membership only.
- The box's text is `<n> parts` (and `<m> findings inside`); its title starts with the box id
  (or `<block> (no <by>)`), lists the member ids one per line in the document's order and names
  the drill-down view. Its `collapsed` (`metaspec-scene/1`) holds `parts`, `view`, `findings` and,
  for a group only, `members` and `by` (`{ field, value }`, absent without `by`).
- Drill-down: each group adds the view `<id>/<box id>` after the view, its `<id>/edges` and its
  region views; the view without `collapse` and `hubs`, whose `group` holds the member ids, so it
  draws the members and the links among them.
- `metaspec pack check`: a block of `groups` the pack does not have is `view_unknown_block`, an
  alias word `view_alias_block`, a `by` no part of the block has in a document of the class
  `view_unknown_group_field`. For an alias word the `by` is looked up on the alias's target
  block, so an alias whose block has the field is `view_alias_block` alone.
- A page and the docs site say groups in their own sentence, only for a scene that has one; a
  scene, page and site without groups keeps its bytes.

## Decided: group by a path (2026-11-29)

`story:group-by-path` of `epic:cloudspec-pack`: a contract need of cloudspec keeps its engines in
a mapping of lists (`engines: { required: [..], refused: [..] }`), and `required` may hold
several. `by` read a scalar field only, so `by: engines.required` warned
`view_unknown_group_field` and drew every need in the one box `<block>=`.

- **D350.** `by` is a path: keys joined with `.`, a number segment a position in a list (the
  convention of `Marker.path`; D357 says which segments are one). A part field whose key is the
  whole `by`, `.` and all, wins over the path. A plain key reads as before.
- **D351.** The value at the path: a scalar is its text (a number or a boolean as its text); a
  list of scalars is the set of its items (amended by D358: deduplicated and sorted by their
  text, no longer in document order), joined with `, `, so one item is the item. A mapping,
  null, an empty text, an empty list and a list with an item that is no scalar or an empty text
  have none. `by: engines.required` gives `valkey`, or `memcached, valkey` for a need open to
  two engines in either order; `engines.required.0` gives the first in the document alone.
- **D352.** One function reads it, `metaspec_core::manifest::group_by_items` beside
  `where_selects` (`group_by_value` is its items joined with `, `); the layout and `metaspec pack
  check` call it, so the check and the layout cannot differ. `view_unknown_group_field` fires when no part of the block in a document of the
  class resolves the path: a key at every segment, where a mapping, null and an empty list count
  as present.
- **D353.** `cards.summary` keeps the scalar rule of D65; only a group's `by` reads a path.
- **D354.** D65 amended: a list reached by the path gives a value as D351; a part without the
  path, or with no value at it, stays in `<block>=`, titled `<block> (no <by>)`. The box id is
  `<block>=<value>` and the scene's `collapsed.by.field` is the path as written. A `by` that is
  a plain key of a scalar gives the ids and members it gave before; scenes, pages and sites of
  such views keep their bytes.
- **D355.** `where` stays scalar-only; not in this story.
- **D356.** No new fixture pack: the tests draw hand-built graphs and add a document of invented
  words to a copy of each fixture pack. Rows `group-path:*`
  (`scripts/acceptance.d/cloudspec-group-path.sh`) render a scratch pack of cloudspec's blocks
  and two architectures made from its `fixtures/render/shop.yaml`, and cloudspec itself with a
  scratch view grouped by plain scalar keys; the wants come from the documents with `yq`.
  `packs/cloudspec.yaml` does not change.
- **D357.** A segment is a list position only as plain ASCII digits equal to `i.to_string()`, as
  `Marker.path` writes a position: `+0`, `01` and ` 0` read nothing on a list. On a mapping
  every segment is a key, `01` the key `01`. `view_unknown_group_field` follows, as D352.
- **D358.** Amends D351 (P2 of the story): a list of scalars is a set. Its items' texts are
  deduplicated and sorted by their bytes before they make the value, so `[valkey, memcached]`,
  `[memcached, valkey]` and `[memcached, valkey, valkey]` are one box, `memcached, valkey`, and
  `[memcached, memcached]` is `memcached`. A number is its text first: `[10, 9]` is `10, 9`, and
  `9` and `"9"` are one item. A position (D350) still reads the list in document order.
- **D359.** A group is its block and its item list, not the joined text. The box title and the
  scene's `collapsed.by.value` show the items joined with `, `; the box id is `<block>=` and the
  items as an id: one item is its text, so a scalar's value, id and title keep their bytes; two
  items or more are their texts with `\` and `,` each escaped by a `\`, joined with `,`. So
  `[valkey, memcached]` is the box `key_value_store=memcached,valkey`, titled
  `key_value_store=memcached, valkey`, and `["valkey, memcached"]` and `[valkey, memcached]` are
  two boxes with two ids. The id of a list is injective among lists; a scalar whose text equals a
  list's id (`"memcached,valkey"`) is another group, and the later box of the two takes `#2` as an
  id another box took (D65), so two groups never share a box. A view where no part has a list at
  the path keeps its bytes.
- **D359a.** The row `group-path:scalar` checks membership both ways: no box holds a part of
  another value than its id names, and a part of a grouped block that sits in no part, holds
  none and has no `per` host is drawn plain only when no box of its block has its value and no
  other such part shares it; `by` and `contain` are read from the scratch manifest and every
  value from the document, not from the page. A unit case groups by a number, as a scalar and
  in a list; cloudspec reaches none.

## Decided: band wrap (2026-11-28)

`story:band-wrap` of `epic:cloudspec-pack`: a drill-down view of a consumer that extends
cloudspec was 9221 px wide for 22 boxes, because `rows` draws every box of a band in one row.

- A view of layout `rows` may say `wrap: <n>`, an integer of 2 or more (`metaspec-pack/1`).
  A band of more than `n` boxes is drawn in rows of at most `n` boxes, top to bottom. A box is a
  node of `rows`: a part with the parts drawn inside it by `per`, a ghost, a hub, a collapsed
  region or a group box is one box. Every band wraps: hubs and names no part has too.
- Which box lands in which row is the order `rows` already makes (the boxes in the order the
  links first name them, then the document's, then the names no part has), cut into consecutive
  rows of `n`. The cut is made before the barycentre sweeps, which then order the boxes inside
  each row; no text is measured and no hash order is read, so the same input gives the same
  bytes. A cut that keeps linked boxes in one row, and a bound by width, are not made: box widths
  follow their text, and the count already gives a deterministic result.
- Each row of a wrapped band is a row of its own, with a label row between it and the next. An
  edge between two rows of one band is an edge across rows, its label in the label row between
  them; an edge inside one row goes up to its label in the label row above. Ports spread as
  before. A view reads better, not with fewer crossings: more rows are more label rows.
- The scene has one band per row (`metaspec-scene/1` does not change). A band that wrapped is
  titled `<title> (<k>/<m>)` on each of its rows; a band that fits keeps its title, so a scene in
  which every band fits equals the scene without `wrap`.
- The views made of a view (`<id>/edges`, `<id>/<region>`, `<id>/<box id>`) have its `wrap`; the
  implicit view "All parts and links" has none. A drill-down view does not get a number of its
  own.
- `nested` wraps by width already and ignores `wrap`; `metaspec pack check` warns
  `view_wrap_nested` for it, naming the view.
- A view without `wrap` keeps its scenes, pages and sites byte for byte: with no `wrap` every
  band is one row, the code path that existed. The harbor fixture has the view `wrapped`
  (`rows: family`, `wrap: 3`); on the document `marina` its band of 8 boxes is three rows of 3,
  3 and 2.

## Decided: view selectors (2026-11-28)

`story:view-selectors` of `epic:cloudspec-pack`: an architecture of about 100 parts and 200
links does not read as one picture, a view of one concern cuts across blocks, and cloudspec's
link names are protocols and contract operations (`http`, `store.put`, `queue.enqueue`).

- A view's `carries` (`metaspec-pack/1`) takes, beside link names, prefix patterns: an entry
  that ends in `*` and holds no other `*` selects every link whose name starts with the text
  before the `*` (`store.*` selects `store.put`, not `store` or `restore.put`). An entry without
  `*` stays an exact name; a link without a name is selected only by a view without `carries`.
  An entry is any text now, not only a key, so a name with a dot can be listed exactly.
- A view's `where` (`metaspec-pack/1`, optional) maps a part field to its values, one or more:
  `where: { kind: [worker, job] }`. A part is selected when, for every field, its value is a
  scalar whose text (a string as it is, a number or a boolean as its text, a marked place by its
  value) is one of the values. A part without the field, or with a list, a mapping or null in
  it, is not selected. Fields are those of `metaspec-graph/1` (every field but the one
  `blocks.field` read the block word from when that is `block`; see "Decided: the block word
  field"); the schema refuses the key `block`, which `blocks` selects by. With `blocks` both
  hold.
- A link is shown when its name is selected and both its ends are shown or are no part at all,
  as before: a part `where` leaves out is not drawn as a ghost, and a link to it is not shown.
- Selection happens first, on the document's graph; `collapse`, `groups`, the roll-up, `hubs`,
  `wrap` and the layout see only the selected parts and links. So a region is a selected part
  that a selected part sits `in`, and a region whose holder `where` leaves out is no region; a
  collapsed box counts its selected parts only, and its rolled-up edges stand for selected links
  only. A group is made of the selected parts of its block; `by` reads the same fields `where`
  does, and the two may name one field. `hubs` judges `in_degree` on the selected links, and
  `hubs.parts` naming a part `where` leaves out draws nothing. `wrap` cuts the bands of what is
  drawn. `blocks.aliases` applies before selection, so `blocks` names the target block; `where`
  reads the fields, which aliases do not touch.
- The views made of a view (`<id>/edges`, `<id>/<region>`, `<id>/<box id>`) are copies of its
  spec (`..spec.clone()`) and keep `carries` and `where`: the view of a region draws the region
  and its selected parts only, the view of a group its selected members.
- The implicit view "All parts and links" has no selector and follows whenever the declared
  views leave a part or link out, which a selector usually does. A view that selects nothing in
  a document is drawn empty for it (`0 part(s)`), as a view of `blocks` the document lacks.
- `metaspec pack check` reads `where` where it judges regions (`view_unknown_collapse`,
  `view_region_edges`). A part `collapse` lists that is a region of a document but not of what
  the view selects is still `view_unknown_collapse`, and its message says that `<x> is left out
  by the view's where` (or that the parts inside it are); a part that is a region of no document
  keeps the message "a region of no document of the class". It names no `where` field that no
  part has: such a view is drawn empty.
- `metaspec pack words` lists a view's `carries` entry as a link word unless it is a pattern;
  the links a pattern selects are words by their own names.
- The harbor fixture's document `marina` gives most parts a field `basin`, and the view `north`
  (`carries: [moor*]`, `where: { basin: [north] }`) draws the two moorings of the north basin,
  leaves out the guiding link between two of its parts, and is empty on the other plans. A view
  without `where` and without a pattern keeps its scenes, pages and sites byte for byte.

## Decided: matrix view (2026-11-28)

`story:matrix-view` of `epic:cloudspec-pack`: for document classes where a node-link drawing
fails (many links into few targets), the consumer asked (V3) for a matrix: callers as rows,
targets as columns, the link name in the cell.

- A view may say `layout: matrix` (`metaspec-pack/1`) and `targets: { in_degree: <n>, parts:
  [<id>] }`, one key or both, `in_degree` 1 or more. The targets are the shown parts with at least
  `in_degree` incoming links shown, and the parts `parts` names; without `targets` a matrix takes
  `in_degree: 3`. A name `parts` gives that no shown part has is no target.
- The columns are the targets; the rows the shown parts with a link to one of them (a target that
  calls a target is both); a cell holds the names of the links from its row to its column, in the
  pack's words, sorted, each once. Rows and columns are grouped by block: the blocks in the order
  of their first part, the parts of a block in the document's order.
- Every shown part that is no row and no column, and every shown link in no cell (to a part that
  is no target, from or to a name no part has), is listed below the matrix, so the view hides
  nothing. A link from a name no part has counts toward `in_degree`, as for `hubs`, and is listed.
- Selection comes first: `blocks`, `carries` and `where` choose the parts and links, then
  `collapse` and the roll-up, then the matrix. A collapsed region's or a group's box is a part of
  the folded graph like any other, so it is a row, a column or a listed part: its head links the
  view of its parts and says how many parts it stands for. A rolled-up link counts once toward
  `in_degree` (as for a hub), its name in a cell is `<name> ×<n>` from two links on, and the cell
  says how many of the document's links it stands for (`count`). The roll-up already makes these
  names and counts; the matrix only reads them.
- `hubs` and `wrap` do not apply: a matrix draws no badge and no band. The layout drops them from
  the view's spec, so a matrix with hubs has no view `<id>/edges`; `metaspec pack check` warns
  `view_hubs_matrix` and `view_wrap_matrix`. With hubs dropped, a block in `hubs.blocks` and in
  `collapse.groups` makes its group (no `view_group_hub`), and hub parts count as members of a
  group of the block `edges` (`view_region_edges`). `targets` on a view of layout `rows` or
  `nested` is `view_targets_not_matrix`. `rows` (layer or family) and `per` draw nothing in a matrix.
- The views made of a view are copies of its spec (`..spec.clone()`): the view `<id>/<region>`
  or `<id>/<box id>` of a matrix is a matrix of the region's or group's parts, with the same
  `targets`.
- `metaspec-scene/1` gains `matrix` (written only for layout `matrix`; such a scene has width and
  height 0 and no rows, boxes, edges, badges or marks): `targets`, `callers` and `parts` (heads:
  id, block, block in the pack's words, colour, group, findings, hover text, `collapsed` as on a
  box), `cells` (caller, target, names, the ids of the links, findings, and `count` only when a
  rolled-up link is in it), `links` (the listed links, `count` and `links` for a rolled-up one)
  and `marks` (each finding the matrix marks with its rule and gate). The region-level matrix of
  link counts (`cells: count`, "Decided: matrix counts") writes `count` in every cell and adds
  `shade` and `total`.
- A finding on a part is marked on its head or listed row, a finding on a link in its cell (a
  rolled-up link: the findings of the links it stands for) or on its listed row. A finding on a
  name no part has (kept by `unknown: keep`) is marked on the listed rows of the links naming it,
  since the matrix draws no dashed box. Its row in the list of findings says the matrix draws it
  (`Scene::marked`).
- The static page draws a matrix as a table in a wrapper that scrolls both ways: the column heads
  stick to its top, the row heads to its left; a header row of blocks spans each block's columns,
  and one row of a block's name opens each block's rows. A finding is a numbered mark that links
  its row. The parts and links outside follow in two tables. The CSS of a matrix is in the head of
  a page that has one only. The docs site draws the same table in `GraphView`.
- The fixtures: the harbor view `berths` and the orchard view `reach`, each `layout: matrix` and
  `targets: { in_degree: 2 }`; the orchard's finding on a link into its target is marked in its
  cell, and the harbor plans without a target list every part and link. The tests are named
  `matrix_<case>`. A scene, page and site without a matrix keeps its bytes.

## Decided: matrix counts (2026-11-29)

`story:region-matrix-counts`, split from story:region-overview (D231): a region-level picture of
how much talks to what needs every cell counted, the diagonal included, and a total. D236 to D238.

- A view of layout `matrix` may say `cells: count` (`metaspec-pack/1`, the version unchanged; the
  only word). On another layout `metaspec pack check` warns `view_cells_not_matrix` and the layout
  ignores it. The views made of the view (`<id>/<region>`, `<id>/<box id>`) and a focus page's
  view of a document whose first view that is neither lanes nor cards (D248) has it count the
  same.
- Every cell carries `count`, the number of the document's links it stands for (a rolled-up link
  by the links it stands for), and `shade`, `ceil(4 * count / max)` with `max` the largest count
  of the matrix's cells: 1 to 4.
- A collapsed region or group with links inside it (`Region.links`: between two of its parts, or
  a part and the region) is a column and a row, whatever `targets` says, and its diagonal cell
  holds those links: their names, ids and findings, so a finding on such a link is marked there.
- Links with an end no part has stay listed below the matrix. `Matrix.total` is the cell counts
  plus the listed links, a rolled-up one by its count: with no selection, every link of the
  document.
- `metaspec-scene/1` gains `Cell.shade` and `Matrix.total`, both written only with `cells:
  count`. A view without `cells` draws as before, byte for byte: no diagonal cell, `count` only
  on a rolled-up cell, the same CSS, caption and sentence.
- The static page writes the count before the names in the cell, the shade as the cell's class
  `shade-<n>` (its CSS is in the head of a page with a counted matrix only), says the total in
  the view's sentence, and its caption says a cell holds the number. The docs site's sentence
  (`matrix_sentence`) says the same; `MatrixTable` draws the count, the class
  `sa-matrix__shade-<n>` and the total below the table. The count is written, so the shade
  carries nothing alone.
- `packs/cloudspec.yaml` gains the view `regions` on both drawn classes (`collapse: all`,
  `targets: { in_degree: 1 }`, `cells: count`), after its other views, so the default scene of a
  page stays the first. The acceptance rows `overview:matrix-total` (the total against the file
  and against the links drawn), `overview:matrix-drawn`, `overview:matrix-cells` (each
  off-diagonal cell against the file's links per pair of outermost holders, D247),
  `overview:matrix-diagonal` and `overview:matrix-shade`
  (`scripts/acceptance.d/cloudspec-overview.sh`) read their wants from cloudspec's files with yq.
- No new fixture pack (D238): the tests run on hand-built graphs (`matrix_counts_<case>` in
  metaspec-layout and metaspec-core) and on a manifest derived in scratch from each fixture
  manifest (the binary's `matrix_counts` module); there a part's `in` field also makes a link to
  its region through `refs`, because no fixture document links two parts of one region.

## Decided: focus pages (2026-11-29)

`story:focus-pages` of `epic:cloudspec-pack`: the consumer asked (V4) to select a part and see
only its one-hop neighbourhood. metaspec's static pages run no script, so the selection is a link
to a page.

- Per document of a `parts-links/1` class, one focus page per part: the part, every part one link
  away in either direction (a link to a name no part has brings no part), and the links of the
  document whose two ends are among them, each in the document's order. The containment groups
  and the border keep what lies inside; the document's marked places stay on its page.
- It is drawn in the layout of the document's first view (the implicit view when the class
  declares none; later the first that is neither lanes nor cards, D248, and the layout `sides`
  when the class's `focus` has `sides`, D223), with that view's `rows`, `wrap` and `targets` and without its `blocks`,
  `carries`, `where`, `hubs` and `collapse`, so it draws every part and link of the
  neighbourhood. Its one view has the id `focus` and the title `Neighbourhood of <part>`.
- Its findings are those of the document's check that its drawing marks, numbered as on the
  document's page; a finding about the document stays on the document's page.
- The file of a focus page is `<document's page>/focus/<name>`: the part's id with every
  character but letters, digits, `-` and `_` as `-`, a leading `_` as `-` (Docusaurus builds no
  file whose name starts with `_`), cut to 100 bytes; `-<n>` is appended to a name an earlier
  part of the document has already, ignoring case (a disk that ignores case would hold one file),
  and to `index`, `readme` and `focus` in any case (Docusaurus takes such a doc for the index of
  its directory) (D83, D84). `metaspec render` writes
  `<class>/<stem>/focus/<name>.html` and removes that directory of an earlier render first; the
  docs site writes the page `<class dir>/<stem>/focus/<name>` of kind `focus`
  (`metaspec-page/1`), outside the sidebar. The data of a rendered focus page is
  `metaspec-document/1` of the neighbourhood: its graph, its one scene and its findings.
- Each part in the table of parts of the document page links its focus page, on the static page
  and on the docs site; the table of a focus page links the focus pages of its parts, and its
  header links the document page. The box of a part in each drawing of a document page or a
  focus page opens the part's focus page too (D82): `metaspec-scene/1` gains the optional
  `focus` of a box, which a page writer sets (the static page a path from the page, which its
  SVG wraps the box in a link to; the docs site the route, which `GraphView` links); the layout
  writes none, so the committed scenes keep their bytes. A collapsed region's and a group's box
  keep their link to their view, a ghost gets none, and a matrix links no head. A page of a
  document stays as it was but for these links. A part's links to names no part has stay off its
  focus page (D85).
- `focus` of a document class (`metaspec-pack/1`, optional) limits them: absent or `true`, every
  part has one; `false` writes none; `{ min_links: <n> }`, n 1 or more, only a part that is an
  end of n links of the document or more (a link to a name no part has counts), so a large
  document does not multiply pages without need. A `records/1` class takes no `focus`.
- `metaspec render` prints `render: <n> page(s) for <m> drawn document(s), <f> focus page(s), and
  index.html`. The acceptance counts document pages at `<class>/<stem>.html` only, and a row
  `focus:pages` per pack: one focus page per part of each drawn document.
- `spec/`: `DocumentClass` has the field `focus`. The tests are named `focus_<case>`.

## Decided: focus pages in sides (2026-11-29)

`story:focus-sections` of `epic:cloudspec-pack` (D223 to D230, D253 to D256): the focus page of
one part with its callers left and its callees right, each side in sections, grouped by holder
within a section, with a card and a selector.

- `focus` takes `{ min_links?, sides?: { by?, order?, label?, card?, group_over? } }`, one key or
  more; `sides` takes one key or more, `order` needs `by`, `label` and `card` are non-empty
  lists, `group_over` is 1 or more (8 by default) (D224).
- `sides` is a layout of focus pages only (D223): no declared view names it, and neither
  `ViewSpec`, `Layout` nor `fold` change. The focus pages of a class with `sides` draw in it;
  the view's id is `focus`, its layout `sides`.
- Three columns (D225): the callers (parts with a link to the part) left, the part in the middle,
  the callees right; a part that is both is on both sides, a self link and a link between two
  neighbours are not drawn and stay in the page's graph and table of links (D227). Each side is
  cut into container boxes `side:<side>:<value>`, one per value of the part field `by` (a scalar;
  `other` for a part without one), the values of `order` first, the others in the document's
  order; without `by` one section `all`. A section without parts is not drawn. One straight edge
  of two points per link, labelled by the first entry of `label` the link holds a scalar in, in
  the listed order; the entry `carries` reads the link's name, not one of its fields (D254); else
  by its name in the pack's words. A box is at least as tall as its edges need: one label height
  and a gap per edge, so the label boxes of one box's edges do not overlap (D256).
- A side of more than `group_over` parts (D226) draws the parts that share their `in` holder and
  their `by` value, two or more, as one box `group:<holder>` in that value's section (D253: a
  group never crosses a section, so every `by` value of a side keeps its section). Box ids stay
  unique (D257): a group is `group:<holder>` when its holder has one group on the page, else
  `group:<holder>:<value>` by its section's value, and `group:<holder>:<side>:<value>` when the
  holder has a group of that value on both sides. A part both caller and callee is the one box
  drawn twice under its id (D225); the drawings number their elements, so no HTML id repeats.
  Its parts are in the
  box's lines and in `members`; it carries its members' findings and their marks, as `fold` does
  for a collapsed group (D255); one edge labelled by the sorted, distinct labels of its links and
  `×<k>`, `count` k and `links` their ids.
- The middle box is the card (D228): one line `<field>: <value>` per `card` field the part holds,
  `<n> callers`, `<m> callees` (distinct parts, before grouping), one line per finding about the
  part, `<rule>: <message>` and ` · <field>: <value>` per field of the finding (a line cut to 72
  characters, the hover text whole).
- A focus page in sides lists every finding about its parts and links, each drawn in the focus
  view when the scene marks it. It ends with a selector (D229): links to the focus pages of the
  document's regions (the parts other parts are `in`), then of the parts of this part's region
  (the part when it holds parts, else its holder), each only when it has a focus page;
  `metaspec-document/1` carries it as `selector`. The docs site writes the same lists with links
  to the pages it writes. `DocumentPage.graph` stays the neighbourhood (D230).
- Tests: on hand-built graphs (layout), on a manifest made in scratch from the harbor fixture
  (command line); no fixture pack changes. The acceptance rows `sides:*` read their wants from
  cloudspec's files.

## Decided: folded focus tables (2026-11-29)

`story:focus-fold` of `epic:cloudspec-pack` (D262 to D264, D293 to D295): a consumer that extends
the cloudspec pack reported a focus page 7421 px tall, about 5100 px of it the tables of parts
and links. A link between two neighbours is not drawn on a page in sides and is in the table of
links only, so a table is folded, never dropped.

- D262: `focus` takes `fold: [parts, links]`, one name or both, each once, beside `min_links`
  and `sides`. A listed table is written inside a closed `<details>` below its heading, whose
  `<summary>` names the table and its row count, `<Parts|Links> · <n> row(s)`: on the static page
  (`<details><summary>…</summary>` around the table's wrapper, inside its section) and on the
  docs site's focus page (a `<details>` block around the Markdown table). The rows are those
  written without `fold`. The document page never folds. The class key `tables`
  keeps its meaning and is not folded. Without `fold` every page and the committed site are as
  before, byte for byte.
- D263: the pack schema refuses any other name in `fold`, an empty list and a name twice.
- D293: a listed table without rows (a part without links: 276 of 562 focus pages of cloudspec
  7a52ba1) is not folded: it is written as without `fold`, so no page holds a closed
  `Links · 0 rows`. `DocumentClass::focus_folds(table, rows)` is the one rule of the static page
  and the docs site.
- D294: the row `focus:fold` counts a row as folded only when its section ends
  `</details></section>` (the table closes inside its details), and its wants have a floor
  from cloudspec's files: the focus pages expected are the parts of the documents, read with yq.
- D264: no new fixture pack. Tests on manifests made in scratch from the fixture manifests
  (`focus_fold_*`); the acceptance rows `focus:fold*` (`scripts/acceptance.d/cloudspec-focus-fold.sh`)
  on a scratch copy of `packs/cloudspec.yaml` with `fold: [parts, links]`, rendered in a state
  directory of its own, against the pages of `packs/cloudspec.yaml` itself. `packs/cloudspec.yaml`
  is not changed.
- `spec/`: `Focus` has the field `fold`, a list of `FocusTable` (`parts`, `links`).

## Decided: structured part fields (2026-11-29)

`story:part-structured-fields`: a part field that names another part (a record's `via`, `at`)
was shown only as JSON text in the Fields column, and a part field that holds a list of records
only there and in the hover title.

- D200: a `parts-links/1` class may name `refs: [{ field, carries?, split? }]`. `field` is
  `<name>` (the part field holds a text or a list of texts) or `<name>[].<key>` (a list of
  records whose `key` holds a text); any other form refuses the manifest. Each text makes a link
  from the part that holds it to the part named by the text before the first `split` (the whole
  text without `split`); a name no part has is a ghost end. A text (a number or a boolean as its
  text) that names nothing, empty or empty before the `split`, and a value that is a list or a
  mapping in place of a text, make none. `carries` names
  the sibling key (of the record; of the part for `<name>`) whose value is the link's name; the
  link's fields are the record's other keys (none for `<name>`). A marked place `{value, vary}`
  is read as its value and stays a marker of its part. The links follow those of `links`, per
  part in document order and per entry of `refs` in declared order, with ids as `links` makes
  them (`#<n>` on a repeat). Their `added_by` is the entry's `field`, so each scene draws them as
  added links (`sa-scene__edge--added`). A `records/1` class takes no `refs`.
- D201: `tables` are allowed on a `parts-links/1` class, `at` naming a part field: a part whose
  field holds a non-empty list of records (mappings) gets one table of those rows on its focus
  page (`metaspec-document/1` gains the optional `tables`, `{title, at, key, columns, rows}` as a
  record page writes them; the static page a section per table after the links, the docs site a
  `RecordTable` each); any other part none. The document page, the Fields column and the hover
  title stay as they are: a pack without `refs` or `tables` draws byte for byte as before.
- D202: the acceptance rows that compare a page's links with the pack's own count
  (`examples:parts-links`, `broken:parts-links`) count only links without `added_by`.
- `metaspec pack words` reads the links a document writes; a link a ref adds brings no word.
- D213: a link rolled up for a collapsed region or group keeps the `added_by` that every link
  rolled into it has, so it is drawn as added when all of them are; none when they differ.
- D214: the acceptance row `fields:tables-rows` names the fields it counts (`provides`, `routes`,
  `devices`) itself and compares each, so a table the manifest drops turns it red; the wants of
  the `fields:*` rows read a name as D200 does (a marked place as its value, a number or a
  boolean as its text).
- D215: the links column of a drawn class's index on the docs site counts the links the document
  writes, without those its refs add, as the acceptance does (D202).
- D216: a cell of a focus-page table that is no text is written as the Fields column of the docs
  site writes a value (`key value, ...` for a mapping, a list joined), not as JSON; the cells of
  a `records/1` page stay as they were.

## Decided: shared search

`epic:shared-search`, `architecture-decision-record:shared-search` (the owner, 2026-11-28, option
B of three; this section, 2026-11-29): metaspec runs the search once for every pack; a pack's tool scores a candidate. It
replaces the earlier text that made `search` a verb of the tool, to which metaspec passed a budget
and a deadline. Every score comes from the tool through `check` and `simulate`; metaspec
generates the candidates and orders nothing it did not get from the tool. What is built is
described in "Score and search", "The tool adapter" and "Docs"; this section records what the
stories decided.

- Two forms of `vary` (`story:search-candidate-space`): a non-empty list of values of any JSON
  type, or a mapping `{ min, max, step }`, each a number or each a text of a number with one
  unit suffix (`2`, `0.5`, `3s`). The range is `min`, `min + step`, ... up to `max`, counted
  exactly in decimal; without `step` it is 1 in the unit of `min` (decision D96, since the story
  said `{min, max, step}` and real documents write `{ min: 2, max: 8 }`). The original `value` is
  always in the range. A mapping gives at most 100000 values; a `{ value, vary }` whose `vary` is
  in neither form, or over the bound, is no marker and stays the field it is. A place the search
  passed over (a malformed `vary`, a marker in a link's `from`, `to` or `carries`, a second place
  with a path already taken) is listed as ignored, with its reason.
- A marked `block`: a marked place in a field `blocks.field` lists is a marker with that field as
  its path, and its value is that field's word in listed order; a marked first field wins over a
  plain second, and a marker whose value is an empty text, like a malformed one, is passed over to
  the next listed field.
- Candidates are written to a scratch directory: the candidate document as YAML, under the file
  name of the original, in a new directory under `<state>/search/` (`$XDG_STATE_HOME/metaspec/
  search/`), removed when the candidate is dropped. The original is never changed and comments of
  the original are not kept in a candidate.
- Seeded drawing when the space exceeds the budget: the draw is a partial forward Fisher-Yates
  over the point numbers (`metaspec_core::search::rng::Sample`): for k from 0, draw r, j = k + r
  mod (n - k), swap items k and j of the virtual list whose item i is point i + 1, score item k.
  It holds only the swaps in memory, so a space too wide to list is searched within its budget.
  The stream is SplitMix64 with its state set to `--seed` (default 0), one stream for a whole run,
  so one seed on one document gives one result byte for byte. `seed` in the result is null when
  nothing is drawn (the space fits the budget). A space of more points than a 64-bit number holds
  is refused.
- The result has the optional `time_limit_seconds` (an integer of at least 1), the wall clock of
  the whole search; a result without it stays valid, and the format stays `metaspec-result/1`. A
  candidate cut by the time limit is `timed_out` with the same message each time, so a search
  stopped by its time limit writes the same bytes each time.

Stop reasons by precedence: `deadline`, `budget`, `no_better_neighbour`, `exhausted`.

They are written once, here, and come from `search::run::stop_reason` (`story:search-enumerate`):
the first that holds is the reason. `deadline`: a run hit the deadline or the time limit.
`budget`: the candidates scored reach `--budget`. `no_better_neighbour`: a step made no move
and points are left. `exhausted`: no point is left. Bounded enumeration never writes
`no_better_neighbour`. The paragraphs of the strategy stories name the reason by which their
strategy ends and restate none.

The gate test of a KPI value (`story:search-gate`, option A of `decision-blocker:gate-threshold`):
the original document is the floor. A variant whose check ran fails the gate of a KPI with `gate`
true when its verdict against the baseline is `worse`, or when the baseline answered the KPI with
a direction and the variant does not; a KPI with direction `none` never fails. No threshold and no
new format of a pack are needed. `search::score::gate_failed` computes it once, and the score of
the variant carries the failed ids as `gate_failed`, omitted when empty. A variant is feasible when
its state is `ran`, it is valid and it fails no gate (`search::score::feasible`); the score of
every variant carries `feasible`, the baseline's carries neither. An infeasible variant stays in
the result with its score; how it ranks is `story:search-dominance`. A page reads `feasible` and
computes nothing.

The order of candidates (`story:search-dominance`, option A of `decision-blocker:kpi-order`):
dominance. A candidate dominates another when every KPI with a direction is at least as good in it
and one is better: its verdict against the other (`search::score::compare`) is `worse` for no KPI
and `better` for at least one, and it answers every KPI the other answers with a direction. A
missing value cannot show that the candidate is no worse, as in the gate test; any other KPI that
is `not_ordered` (direction `none`, answered by the candidate only, or with two directions) is left
out. `search::order::better` is the whole order: a feasible candidate beats an infeasible one, two
feasible ones compare by dominance, and among infeasible ones one that ran beats one that did not,
then fewer gated findings win, then fewer failed gates; anything else is no order. No weight, no
priority list and no tie-break. The front (`search::order::front`) is the feasible candidates of a
list that no candidate of it is better than, in list order; two with equal values are both in it.
`search::run` computes it once at the end of a search over the baseline followed by every variant
and writes it as `front`, a variant by its id and the baseline, when it is feasible and no variant
dominates it, as `baseline`; `best` is the one variant of a front of exactly one variant that
dominates a feasible baseline or stands beside an infeasible one, and is absent otherwise.
`metaspec-result/1` gains four optional properties, the format unchanged: `best`, `front`,
`strategy` (`enumerate`, `hill_climb`, `beam`; absent means `enumerate`) and `beam_width` (at least
1), the last two written by the strategy stories. `search::result::validate` recomputes `front` and
`best` of a result that records either, with the gate test of each variant computed afresh.
`beam_width` goes with `strategy` `beam` only: the schema requires it beside `beam` and refuses it
beside any other strategy or none, and `search::result::validate` names either fault at `/beam_width`.

The order of a search with a reference (`story:reference-ranking`, D282, D283, D307, D308): with
`--reference` the front, `best` and the moves of `hill_climb` and `beam` compare two feasible
candidates by dominance over their distance, not their KPIs (`search::order::Order::Distance`,
`search::run::Run::order`). Each comparable entry of a score's `distance` is keyed by its group,
subject and id; one candidate dominates another when, over the keys both have, its `distance` is
nowhere higher and somewhere lower (`search::order::dominates_on_distance`). An entry that is not
comparable takes no part, nor does a key one of them lacks, and two candidates without a key in
common have no order. The KPIs and figures stay in each score, with their verdicts and the gate
test, which still decides feasibility; only the dominance between feasible candidates changes.
A candidate whose check, simulation or compare failed is not `ran` and so never feasible, and by
distance a score without a `distance` is not feasible either (`search::order::feasible_by`):
neither is ever in the front or `best`. Among infeasible candidates the order is the one above.
The result records `order: distance` and `reference: { path, digest }`, the reference's path
inside the pack and `sha256:` of its bytes as read when the search started; the schema requires
each beside the other and takes no other `order`. `search::result::validate` recomputes `front`
and `best` in the result's order, and a result without `order` reads as dominance over the KPIs.
Without `--reference` nothing of this is written and a search is as before, byte for byte. The
digest is recorded, not checked: a reader of a result does not compare it with the reference.

Dominance on distance is not transitive (D310): it compares two candidates over the keys both
have, so candidates whose keys overlap pairwise can each dominate the next in a ring. Hill
climbing therefore moves only to a neighbour that is not on its path so far; when every better
neighbour is on the path the step makes no move and the climb stops `no_better_neighbour` (or
`exhausted`), so a climb makes at most as many moves as the space has points. In the order by the
KPIs, which is transitive, a point of the path is never better than the current candidate, and
the rule changes nothing, byte for byte. Beam search needs no such rule: its candidates are only
points not scored before, so it never revisits a point and ends when no point is left; a round
whose feasible candidates dominate one another in a ring has an empty front, which makes an empty
beam, so the next round has no candidate and the beam stops `no_better_neighbour` (`exhausted` when
no point is left). The `front` of a result over such a ring is empty too.

Hill climbing (`story:search-hill-climb`, `--strategy hill_climb`, `search::climb`): a neighbour of
a point is the point in which exactly one marked place takes the next or the previous value of its
range and every other place stays (`search::neighbours::of`, in ascending point order; a place of one
value has none). The original is scored first and is the current candidate. Each step scores the
whole neighbourhood of the current candidate that is not scored yet, in ascending point order,
through `search::run::score_points`, so `--simulate` and a declared `batch` apply as in bounded
enumeration; a point is scored once, and every scored point is a variant in the order scored. The
neighbours, scored in this step or before, are put in the order of `search::rng::shuffle` (a
Fisher-Yates from the back: for k from the last item down to 1, draw r, swap items k and r mod
(k + 1)) on the run's one stream, and the first that `search::order::better` ranks above the current
candidate becomes the current candidate: dominance between feasible ones, and from an infeasible
current candidate any candidate ranked above it. `search::run::stop_reason` decides after each step,
and the move is made only when it decides none; the climb ends `no_better_neighbour`, `budget`,
`deadline` or `exhausted`. The result writes `strategy` `hill_climb`, and `seed` when a step drew.

Beam search (`story:search-beam`, `--strategy beam`, `--beam-width N`, `search::beam`): the beam is
a set of at most `--beam-width` points (at least 1, default 4), at first the original alone. Each
round scores the whole neighbourhood (`search::neighbours::of`) of every member of the beam that is
not scored yet, in ascending point order and each point once, through `search::run::score_points`,
so `--simulate` and a declared `batch` apply as in bounded enumeration; the points scored in the
round are its candidates, and the original and the members of earlier beams are never candidates
again. When a candidate of the round is feasible, the next beam is `search::order::front` of the
round's candidates in the order scored; a front wider than the width is put in the order of
`search::rng::shuffle` on the run's one stream and its first `--beam-width` members are kept. When
no candidate of the round is feasible, the candidates are put in the order of `search::rng::shuffle`
and then, up to the width, the first remaining candidate that no other remaining one is
`search::order::better` than is taken, so ties stay in the seeded order. A round with no candidate
makes no move. `search::run::stop_reason` decides after each round; the beam ends
`no_better_neighbour`, `budget`, `deadline` or `exhausted`. The result writes `strategy` `beam`,
`beam_width`, and `seed` when a shuffle drew.

- For a simulate run the exit code decides before the error text: an exit outside `exit` is a
  failed run, with the text at `error` as its message when the answer has one; only an exit in
  `exit` lets that text refuse the document. (`check` differs: an error text refuses whatever the
  exit.) In a batch an entry's error text is a refusal.
- The batch contract is in "The tool adapter": `batch: { args, limit, at }` in the `check` and
  `simulate` adapters, `limit` 2 to 1000, a refusal an entry with the error text, an exit outside
  `exit` failing the whole batch, the same result as one run per candidate apart from `runs` (for
  `simulate`, when the tool's refusal exit is listed in `exit`). A pack without a batch is scored one candidate per run (an inferred cost, not
  measured).
- The words of a direction per pack: the manifest's `kpis.directions`, `{ higher: [words], lower:
  [words] }`. agenticspec and both fixture packs write `higher` and `lower`; a pack that writes
  none reads `higher_is_better` and `lower_is_better`, the words of metaspec's catalogue. A word in
  neither list is direction `none`, and `none` is never ordered. A manifest names one KPI
  catalogue or a list of them, and the ids its tools answer that are no KPI in `counts`, which
  enter no score (`story:pack-kpi-catalogues`).
- A search runs a pack's tool, so it runs only for a trusted pack, as every run does. The trust
  digest covers `simulate` and `batch`.

What stays open, each with its blocker: the studio page of a run
(`dependency-blocker:metaspec-studio`), and a pack's own edit verbs, which a search cannot use
until an `apply` adapter exists (deferred to a later epic by the answer of
`decision-blocker:search-edits`). The strategies other than `enumerate`, the order of valid
candidates, the gate test of a KPI value and the best are decided
(`decision-blocker:kpi-order`, `decision-blocker:gate-threshold`); each story writes its own
paragraph here: the gate test's (`story:search-gate`), the order's (`story:search-dominance`) and
hill climbing's (`story:search-hill-climb`) and beam search's (`story:search-beam`) are written
above, and that of `story:search-result-best` is not written yet.

## Decided: how much a pack offers to optimize (2026-11-29)

`story:spec-quality-tunability` of `epic:spec-quality`: four rows of the question
`specification` say what a search may vary in a pack. Accepted P1 to P9:

- P1. The source is the search's own: `quality/spec/tunability.rs` calls `Space::read` on every
  document of a class of shape `parts-links/1` but the classes of broken examples
  (`expect: invalid`, D620), with the manifest's `blocks.fields()` and `blocks.aliases`, as
  `search::run` does. No manifest key and no YAML read of its own, so measure and search cannot
  disagree on a document the measure reads. The search still takes the documents of the
  left-out classes: the measure reads a narrower set than the search may take (D622, D636).
- P2. `tunability.dimensions` (count): the places over all documents. `tunability.documents`
  (share): the documents with at least one place over the documents. `tunability.space` (count):
  the sum of `Space::size` (the original point included) over the documents with a place,
  saturating at u64::MAX. `tunability.ignored` (count): `Space::ignored` over all documents.
- P3. The first three are `higher_is_better`, `tunability.ignored` `lower_is_better`: the ratchet
  only forbids a pack losing what it offers. No row sets `gate`.
- P4. The documents are those of every class of shape `parts-links/1`, broken examples
  included (no class says it holds broken examples, and no pack word may be read). A `records/1`
  class, and a document whose value is no mapping, take no part. Since `expect: invalid` says
  which class holds broken examples, D620 leaves them out.
- P5. A manifest without `tool.verbs.check` makes the four rows gaps that need L3 (a search
  needs the check); one without a class of shape `parts-links/1` (apart from classes of broken
  examples, D621) gaps that need L2. Documents
  without a mark score 0 on dimensions, space and ignored, a true zero; classes that hold no
  document make `tunability.documents` a gap (a share over nothing).
- P6. Behind, never blank: `tunability.dimensions` one `<document>#<subject>:<path> <n> values`
  per place (kind `place`, the subject as `Place::subject` writes it); `tunability.documents` the
  documents without a place (kind `document`); `tunability.space` `<document> <points>` per
  document with a place (kind `document`); `tunability.ignored` `<document>#<subject>:<path>
  <reason>` (kind `place`). `place` is a kind of `behind` of `metaspec-quality/1`, an additive
  value of an enum: the format keeps its version.
- P7. The rows land `status: measured` with their function; the registry check proves them.
- P8. Which dimension reaches a KPI is not measured: a proxy through a part's block would guess.
  The follow-up is a `slow`-lane measure over a `metaspec-result/1`.
- P9. Ordered after `story:quality-ratchet` and before `story:spec-quality-metadata`.

Decided while building:

- D430: a mark the search passes over is read as the search reads it, so a link whose `to` (or
  `from`, `carries`) is a mark is named by the id the graph gives it, `?` in place of the end
  (`link:<from>->?:<carries>`), and the marks of its other fields carry that subject too. The
  cases of the test's own copy make five marks (a part's field, a link's field, a malformed
  `vary`, a link's `to`, the link's field again under a dotted key) and read 2 dimensions and 3
  ignored, `dimensions + ignored` equal to the five.
- D431: the acceptance (`scripts/acceptance.d/spec-quality-tunability.sh`) resolves the documents
  from the manifest's `paths`, `exclude` and `formats` with the shell's globs and checks their
  number against `metaspec pack check --json`; a `case` pattern lets `*` cross a slash, where the
  manifest's does not, which no exclude of a known pack depends on. Its reading of a
  `{min, max, step}` range is `floor((max-min)/step)+1`, so a value off the steps (which the
  search adds to the range) and a second place at a taken path are not read there; no pack
  writes either today. cloudspec's report is written to `$work/tunability/`, outside
  `$work/quality/`, so the ratchet keeps no baselines of cloudspec, and with
  `METASPEC_ESS_DEADLINE=1`: on 2026-11-30 `ess specify validate` of cloudspec's blocks ran over
  the 600 s deadline, a run without an answer is never cached, so each acceptance would wait the
  600 s again for five measures no row of the story reads (they are gaps in that report).
- D432: a mark nested inside a mark, in its `value` or its `vary` at any depth, is passed over
  with its reason (`a mark inside a mark's value is not searched`) and counted in
  `tunability.ignored`, so `dimensions + ignored` is every mapping of exactly `value` and `vary`
  of a document. `graph::read_found` lists it, below the subject of the outer mark at
  `<path>.value...` or `<path>.vary...`; `Space::read` reads the same list, so measure and search
  agree. The class is every mark the walk did not list: a mark inside a link's `from`, `to` or
  `carries` that is no mark itself, inside a part's `block` field that is no mark, and a part, a
  link, `parts`, `links` or the document that is one itself, or one under a `parts`, a part, a
  `links` or a link of a shape the graph does not read. The walk lists each of them as no marker,
  and a sweep after it lists any mark of the document not yet listed, so no mark falls outside
  both counts. The places do not change: a search set a nested mark's value with its outer mark
  and varied none of them before, and `search::run` reads `Space::places` and `Space::size`, never
  `Space::ignored`. A part, a link or `parts` that is a mark is read as before, as a part, a
  link or the parts, and only the mapping itself is passed over.
- D433: a document whose space passes u64::MAX points (`Space::too_large`, which `search::run`
  refuses with the same test) is no document a search takes: its places are passed over with
  the reason `space too large to search` and counted in `tunability.ignored`, not in
  `tunability.dimensions`; it is no document with a place in `tunability.documents`, and
  `tunability.space` sums only the documents a search takes, saturating at u64::MAX.
- D434: the acceptance counts a range's points exactly: `min`, `max` and `step` are scaled to
  whole numbers by the most decimals any of them writes before the floor
  (`{min: 0.1, max: 0.7, step: 0.1}` is 7 points), a `value` off the steps adds its point, and
  it reads D432, D433, a second place at a taken path and the bound of 100000 values as the
  reader does. This replaces D431's reading of a range. Above 2^53 points jq's numbers are not
  exact; no pack is near.

`story:tunability-broken-examples` (2026-11-30): `story:kpi-quality-values` gave the manifest
`expect: invalid` for a class of broken examples, so P4's reason to count them is gone. Decided on
their defaults by the coordinator:

- D620: one filter at the top of `quality/spec/tunability.rs` leaves out the classes of shape
  `parts-links/1` whose `expect` is `invalid`, for all four measures, as D570 does for metadata.
  Their documents are meant to fail a rule; a share over them says nothing of what a pack offers
  to optimize. `tunability.documents` goes back to 1/6 on harbor (from 1/7) and to 3/8 on
  orgspec (from 3/38); the other three keep their values, as no broken example of either pack
  marks a place. The acceptance (`scripts/acceptance.d/spec-quality-tunability.sh`) resolves its
  documents and the count of `pack check --json` with the same filter. Reversible: drop the
  filter.
- D621: a manifest whose classes of shape `parts-links/1` are all classes of broken examples
  keeps the L2 gap of P5; its text keeps `parts-links/1` and adds "apart from classes of broken
  examples", as does the gap of a share over classes that hold no document.
- D622: a search still takes a broken document (`search::run` does not read `expect`): the
  measure counts a narrower set than the search may take, and P1's "measure and search cannot
  disagree" holds for every document the measure counts.
- D623: the ratchet takes 1/6 (harbor) and 3/8 (orgspec) as better values; no baseline is
  edited by hand.
- D624: the `summary` of `tunability.documents` and the `how` of the four rows in
  `kpis/catalogue.yaml` name the classes of broken examples they leave out.

Decided by the coordinator on the adversary's report of the same story:

- D633: the adversary's case `tests/cases/quality/tunability_broken_adversary.rs` of
  `metaspec-core` stays. It is the only case that pins D621's text of the share over classes that
  hold no document: on each fixture pack it keeps only the broken examples of the classes of shape
  `parts-links/1`.
- D634: `scripts/acceptance.d/spec-quality-tunability.sh` wants the gap, as the code gives it, for
  `tunability.dimensions`, `tunability.space` and `tunability.ignored` when no class of shape
  `parts-links/1` is left once those of `expect: invalid` are out, and when the manifest has no
  such class at all (P5, D621). Before, it wanted 0 for those three. No pack the acceptance reads
  is in that state; a manifest built for it made the rows red before and green after.
- D635: the recorded report `fixtures/quality-reports/harbor/spec.json` and the golden page
  `fixtures/expected/harbor/pages/quality.html` move with this story, written again by the
  repository's commands (`regenerate_spec` in `crates/metaspec/tests/main.rs`, then
  `METASPEC_BLESS=1`). Only `tunability.documents` moves: 1/6, and `broken/no_quay.yaml` leaves
  `behind`. The KPI reports and orchard's spec report come out the same bytes.
- D636: P1 names the left-out classes and the difference of D622 between what the measure reads
  and what the search may take.

## Decided: whether a pack carries meaningful metadata (2026-11-30)

`story:spec-quality-metadata` of `epic:spec-quality`: seven rows of the question `specification`
say whether a pack's items carry a description. Accepted P1 to P9:

- P1. Blocks and declarations are read from the compiled model pack loading already holds
  (`Pack.model`, `naming.summary`): no new `ess` call, no synthesis, no cache, no YAML read of the
  blocks. A `#` comment is no metadata: the compile drops it.
- P2. A text describes an item when it is not blank after trimming and its ASCII letters and
  digits, lower case, are not those of the item's own short name (a summary that repeats the name
  says nothing more). Placeholders and length are not judged.
- P3. Seven shares, `higher_is_better`, no `gate`: `metadata.blocks` (the compiled domains),
  `metadata.declarations` (entities, commands, events and authored types, every type but the
  `state_type` an entity names), `metadata.fields` (entity fields, `<entity>.<field>`),
  `metadata.documents` (documents whose value is a mapping, by their top-level `summary`),
  `metadata.parts` and `metadata.links` (parts and links of `parts-links/1` documents, by the
  field P4 names) and `metadata.kpis` (KPI rows with both `summary` and `how`). Left out: errors
  (ESS requires their summary), views, actors and state types (derived), lifecycle states and
  transitions (the compile drops their summaries), command inputs, event fields, entity identity
  fields and the manifest's titles (the schema requires them).
- P4. The field that describes a part or a link is the class's: a new optional
  `describe: [<field>, ...]` of a document class (`metaspec-pack/1`, version kept: an additive
  key), a non-empty list of names that are not blank, without repeats. The first listed field a
  part or link holds as a text that is not blank is its description; without the key, `summary`
  and then `description`. `packs/orgspec.yaml` names `describe: [purpose]` on its two classes of
  shape `parts-links/1`; the other packs keep the default.
- P5. Gaps: `metadata.kpis` without a `kpis` section (L1); `metadata.documents`,
  `metadata.parts` and `metadata.links` without a class (L2); a share over nothing is a gap of the
  level its input belongs to (L0 for the blocks, L1 for the KPIs, L2 for the documents).
- P6. Behind, every item without a description, no cap: kinds `block`, `declaration` (the
  qualified name as compiled), `field`, `document` (the path), `part` and `link`
  (`<document>#<part id>`, `<document>#<link id>`) and `kpi`. `declaration`, `field`, `part` and
  `link` are added to the enum of `behind.kind` of `metaspec-quality/1`, an additive change: the
  format keeps its version.
- P7. The question is `specification`, as asked; `metadata.kpis` reads columns no row of
  `kpi_catalogue` reads.
- P8. The rows land `status: measured` with their function in `quality/spec/metadata.rs`.
- P9. Ordered after `story:spec-quality-tunability` and `story:quality-ratchet`.

Decided while building:

- D570: the classes whose `expect` is `invalid` take no part in `metadata.documents`,
  `metadata.parts` and `metadata.links`: their documents are broken examples, meant to fail a
  rule, and the story's table of the five packs counts without them (harbor 7 documents, 30
  parts, 17 links; orgspec 177 parts and 174 links of its 8 organizations, not the 652 parts of
  its 63 broken designs). A manifest whose only classes are such classes is the gap of P5.
  Reversible: drop the filter.
- D571: the own name P2 holds a text against: a domain's and a declaration's last segment of the
  qualified name, a field's name, a document's name as the graph reads it (the key the class
  names, else the file's stem), a part's id, a link's `carries` (a link without one has the empty
  name), and a KPI's id as written, against which both `summary` and `how` are held. "As
  written" is D575; a name without an ASCII letter or digit is D577.
- D572: `metadata.links` reads the links a document writes; a link a `refs` field adds
  (`added_by`) has no field of its own to describe it and takes no part. A part's and a link's
  fields are those the graph reads (`Part.fields`, `Link.fields`), a marked place read as its
  value.
- D573: a share over nothing of the compiled model is a gap that needs L0 (`the compiled blocks
  have no domain`, `... declare no entity, command, event or type`, `the entities ... have no
  field`), so a pack without a field is never read as a 0.
- D574: the acceptance (`scripts/acceptance.d/spec-quality-metadata.sh`) is sourced before
  `spec-quality-static.sh` (name order) and writes its own reports to `$work/metadata/<pack>/`,
  outside `$work/quality/`, as `spec-quality-layering.sh` does; the ratchet holds the rows
  through the reports of `spec-quality-static.sh`, and `quality:spec-page-catalogue` of
  `spec-quality-page.sh` holds the seven rows of the quality page. cloudspec runs with
  `METASPEC_ESS_DEADLINE=1` (D431) and has no committed baselines. orgspec main `1f7853f` reads 32
  domains, 156 of 603 declarations and 75 of 421 fields: the story's table (30, 139/554, 70/374)
  was read from an earlier orgspec; the rows read the wants from the pack files, so they hold
  either.

Adversary pass 1 on the story, accepted by the coordinator:

- **D575.** A KPI's id is read as the graph reads a name (`graph::name_of`): a text as it is, a
  number or a boolean as its text. A row with `id: 7` is held against `7` and listed behind as
  `7`. A row whose id is none (missing, null, a list, a mapping) or blank is listed as
  `#<index>`, its place among the rows of every catalogue, and its texts are held against the
  empty name (D577). This is what D571 means by "as written". The acceptance reads the id with
  `nm` and lists such a row as `#<index>` too.
- **D576.** The measure follows the graph. A marked place is read as its value. A mapping of
  exactly `value` and `vary` whose `vary` is in neither form of `range` is no marker
  (`graph::marked`): the graph keeps it as a mapping, a mapping is no text, and a part or link
  whose describing field holds one is not described. The acceptance's `unmark` reads a marker by
  the same rule, that of `points` in `spec-quality-tunability.sh`. It also leaves a part's key
  `block` out of its fields when `block` is a block field, and names a document whose stem is
  empty (`.hidden`) by its whole file name, as the graph does.
- **D577.** A name with no ASCII letter or digit after P2's folding matches no text. A link
  without `carries`, a part whose id has no ASCII letter or digit, and a KPI row without an id
  are described by any text that is not blank. The gap that remains: a repeat in letters P2 does
  not fold (a Cyrillic id written again as its summary) is not detected. The acceptance's `ok`
  holds the same rule.
- **D578.** The adversary's cases stay
  (`crates/metaspec-core/tests/cases/quality/metadata_adversary.rs`). They kill the 16 of 30
  mutants of `metadata.rs` that the first cases missed: the repeat-name checks of fields,
  documents, links and a KPI's `how`, the document-name fallbacks, the gap level of every share
  over nothing, and the filter on shape `parts-links/1`.

## Decided: the documents beside a check (2026-11-29)

`story:cloudspec-check-companions` of `epic:cloudspec-pack`. A read-only run of cloudspec main
74a1185 through metaspec 6a0a112 drew 9 of its 82 broken architectures valid. Eight are refused
only when the binding beside the architecture is read: cloudspec then names their rules in the
answer's `not_run`, which the adapter dropped. Its 5 broken load profiles were checked by
nothing; cloudspec refuses them only as `check --load <profile> <architecture>`.

- **Rules not run are findings that do not gate.** The adapter's finding lists cannot read a
  list of plain rule ids: a template names a text inside an entry (`{/rule}`), not the entry
  itself, and writing `{}` for the entry would change the meaning of a template an older reader
  keeps as text. So the check adapter takes a pointer of its own, `not_run: { at, message }`
  (`metaspec-pack/1`, optional); an older reader refuses the field instead of misreading it.
  Each rule id there is a finding, `gate: false`, about the document, after the other findings;
  `valid` is the tool's, so a rule not run never refuses a document. The finding carries
  `not_run: true` (`metaspec-findings/1`, optional, the version unchanged), so whatever reads
  findings can tell a rule not run from a break: the page lists it as "not run", the score keeps
  it, and the rules page counts the documents a rule was not run on in a column of its own,
  "not run on", apart from the documents that break it, and ORs the rule's gate over its breaks
  alone (at 74a1185 each binding rule was listed as gated and broken by 92 documents, valid ones
  among them).
- **A companion the tool finds itself is an argument.** cloudspec reads the binding beside an
  architecture when it is given `--batch --binding-beside` (`--binding <file>` names one file,
  which an argument cannot do per document). So `packs/cloudspec.yaml` runs that form for every
  architecture and reads the batch's one entry at `/results/0`; metaspec learns no file
  suffix.
- **A document read against another is a class with arguments of its own.** `classes` of the
  check adapter gives a class of the same manifest its own `args` and `at`; every other pointer
  is shared. The broken load profiles are the class `broken-load-profile` of `records/1` (a page
  per profile, no drawing), checked as `check --json architectures/journeys.yaml --load
  <profile>` with `at: /0`, since cloudspec answers a run without `--batch` as a list and takes
  no `--load` with `--batch`. The document's path stays the last argument, as for every check:
  cloudspec reads its flags after the architecture as before it. A load profile has no field
  that names its architecture; each broken one names `architectures/journeys.yaml` in its
  `summary` ("Checked with ...") and cloudspec's own test checks every one against it, so the
  manifest names it once; the acceptance compares that name with the summary of each profile.
  `classes` lies in `tool`, so the trust digest covers it; a key that is no class refuses the
  manifest. metaspec finds a document's class by its path; a search checks its candidates as
  documents of its document's class and, when that class has an entry, in single runs.
- **A candidate has its companions beside it.** A search writes each candidate into a
  directory of its own under `<state>/search/`, and a tool that reads a file beside a document
  (`--binding-beside`) found none there: the baseline was refused with its binding and every
  candidate came out valid without it. So `Candidate::write_beside` copies beside the candidate
  every regular file in the directory of the document it varies whose name is the document's
  stem followed by a dot (`journeys.binding.yaml` and `journeys.load.yaml` beside
  `journeys.yaml`), the document itself excepted, links not followed. metaspec reads no suffix:
  the stem and the dot are the whole rule, for every pack.
- Not built: the check on the page of a `records/1` document (the refusal of a broken profile is
  read through `metaspec score`); a class whose arguments name a file beside each document (the
  profiles beside the architectures, `architectures/*.load.yaml`, are no class); and a
  recorded answer of cloudspec under `fixtures/answers/` (the tests use a stub, and the
  acceptance runs cloudspec itself).
- The acceptance (`scripts/acceptance.d/cloudspec-check-companions.sh`) counts, at cloudspec
  74a1185: of the broken architectures, 1 valid (`single_point_of_failure`, a warning rule) as in
  cloudspec's own answer, and each of the 8 with a binding beside it not valid; the 5 broken
  load profiles each refused by `metaspec score` with cloudspec's rules; and every valid
  architecture with rules not run (18) lists each as a finding that does not gate. The page rows
  of cloudspec compare with the same form, `check --json --batch --binding-beside`, and count
  the rules not run among the rule ids and the findings not gated.

## Decided: what metaspec does not read (2026-11-29)

`story:dropped-keys-findings`. A read-only run of cloudspec main 74a1185 through metaspec 6a0a112,
counted again on 7cc0c24, found fields metaspec drops without a word: the top-level keys of an
architecture other than `parts`, `links`, `border`, its name and `summary` (in the 23
architectures of 7cc0c24: `journeys` 5, `parity` 4, `contracts` 4), and the top-level members
`ports` (every architecture) and `resilience` (5) of cloudspec's check answer. A dropped field
should at least surface as a finding (the operator's direction, 2026-11-29).

- **D203.** `metaspec-graph/1` gains `unread` (optional, the version unchanged): one JSON
  pointer per top-level key of the document that is not `format`, `summary`, `parts`, `links`,
  `border` or the key the class names, not in the class's `ignore`, and holds no marked place.
  The check turns each into a finding `{ rule: unread_key, gate: false, subject: document }`
  whose message starts with the pointer. `format` is a known key, so no committed fixture page
  changes. A part's keys are read already (every key but `block` lands in its fields), so no
  pointer under `/parts` is listed.
- **D204.** A `parts-links/1` class takes `ignore: [<key>]`, keys left unread on purpose; a
  `records/1` class takes none.
- **D205.** The check adapter takes `ignore: [<member>]`. A top-level member of the result
  outside the first segment of the adapter's pointers (`valid`, `error`, `counts`, `kpis`,
  `findings[].at`, `not_run.at`) and outside `ignore` is a finding `{ rule: unread_member, gate:
  false, subject: document }` whose message starts with the member's pointer; an empty pointer
  reads the whole result. `packs/cloudspec.yaml` ignores the echoes `file`, `architecture`,
  `contract`, `parts`, `links`, `binding` and `load`; each fixture manifest ignores its tool's
  echo of the document's name. The members of a violation entry are not looked at.
- **D206.** Neither finding gates: a page's validity and a score's `valid` and `gated` do not
  change. Both come after the tool's findings and its rules not run, and only when the tool
  answered: a refused, failed or untrusted check has none. `metaspec-findings/1` is unchanged;
  the pointer is in the message. The acceptance's comparisons with a pack's own rule ids
  (`rules()`, `journeys:warnings`) leave the two rules out.
- **D209.** The two are metaspec's findings, not rules of the tool: the docs site's rules page
  lists the tool's rules only, and the pack page's count of rules broken counts neither of them
  (nor a rule only not run). A document's page, static or on the docs site, lists them with its
  other findings. A tool rule named `unread_key` or `unread_member` is taken as metaspec's.
- **D210.** The adapter's `ignore` lies in `tool`, so the trust digest covers it: a manifest
  that gains or changes it is trusted again (`metaspec trust`); `packs/cloudspec.yaml` gains
  one with this story.
- **D211.** An answer read through an entry of `classes` is about the document that entry's
  arguments name (cloudspec's broken load profiles are checked through
  `architectures/journeys.yaml` at `/0`), so it gives no `unread_member`; only the verb's own
  answer does. The document's own `unread_key` findings stay.
- The packs whose manifests name no `ignore` (agenticspec, orgspec) get these findings too:
  their recorded cases under `fixtures/answers/` show agenticspec's answer members
  (`architecture`, `format`, `links`, `parts`, ...) and orgspec's document keys (`type`,
  `origin`). Whether their manifests ignore some of them is left to a story of its own.

## Decided: region cards (2026-11-29)

`story:region-overview`, a view of few edges by construction. On cloudspec main 7a52ba1 the
24 architectures and 90 broken architectures hold 120 outermost `in` holders (30 and 90) with 231
parts inside them. Code says card, region, group, entry and summary; the pack's words are the
manifest's text.

- **D231.** The counting matrix of regions is a story of its own (`story:region-matrix-counts`);
  this one is the cards view.
- **D232.** A view may say `layout: cards` with `cards: { summary?: <part field>, entries?:
  [<block>] }`. It draws one card per region `collapse` collapses (the outermost `in` holders
  under `collapse: all`), per group of `collapse.groups` and per other shown part, no edge and
  no badge (it drops `hubs`). A region's card holds the lines of a collapsed region of today
  (`<n> parts inside`, `<m> findings inside`, the marked border), the text of `summary` of the
  region's part, folded at 40 characters, and `sequences: <names>`, the graph's sequences with
  a step whose link (`Graph::steps_of`), or else whose written ends, start or end at the region
  or a part inside it; `collapsed.summary` and `collapsed.sequences` carry the same for a
  reader. A group's card lists its members, the first 6, then `+<k> more`. Bands from the top:
  `entries` (the shown parts outside regions of the `entries` blocks, and groups of them),
  `reached from an entry` (a region that a link the view shows leads to, from an entry part to
  the region or a part inside it), `other regions` (also a region nothing links to), `groups`
  (by their block's layer, a block without one last) and `other parts`; an empty band is not
  drawn, and `wrap` cuts a band into rows titled `(k/m)`.
- **D233.** A card of a region or group opens its view `<id>/<box id>` (`Collapsed.view`),
  drawn in layout rows with the links among its parts; it does not wait for the focus selector
  of `story:focus-sections`. A cards view counts for every part it stands for and for no link,
  so a class whose only view is cards also gets the implicit view of every part and link.
- **D234.** No `outside` key: `blocks`, `carries` and `where` select the parts as in every
  view. `metaspec pack check` warns `view_cards_not_cards` for `cards` on another layout, and
  names an `entries` block the blocks do not have (`view_unknown_block`) or an alias word there
  (`view_alias_block`).
- **D248.** A focus page draws in the document's first view that is neither lanes nor cards
  (`Layout::draws_focus`, one rule for the generator, the docs site and the static page): a
  cards scene draws no link, so a neighbourhood drawn in it would hide the links it counts.
- **D249.** A cards view drops `hubs` as a matrix does: `metaspec pack check` warns
  `view_hubs_cards`, and a block in `hubs.blocks` and `collapse.groups` makes its group there,
  so no `view_group_hub`.
- **D251.** A group card comes from `collapse.groups` only. On cloudspec format /2 a part of
  `kind: group` is an `in` holder, so it is a region card or sits inside one; nothing of it is a
  group card.
- **D235.** No new fixture pack: the tests draw hand-built graphs of invented words and a
  manifest derived in scratch from a fixture's; the committed fixture pages and site keep their
  bytes. `packs/cloudspec.yaml` gains a view `overview` (`collapse: all`, `wrap: 8`, `cards: {
  summary: summary, entries: [actors, edge] }`) on both drawn classes. Rows `overview:*`
  (`scripts/acceptance.d/cloudspec-cards.sh`) compare the cards with the outermost holders,
  parts inside, findings inside and journeys read from cloudspec's files and check answers in
  cloudspec's own words (`in`, `journeys`, `path`, `subject`), never from the manifest under
  test; `overview:findings-extra` and `overview:every-card` also hold every card and no extra
  finding (D250).

## Decided: one collapsed region (2026-11-29)

`story:collapse-one-region`. `collapse: all` collapses the outermost `in` holders, so a document
whose one scope part holds every other part was drawn as one box. On cloudspec main 7a52ba1 that
was 10 of 24 architectures in the views `regions` and `overview` of `packs/cloudspec.yaml`, their
matrices 0 by 0; the next highest share of one region was 82 %.

- **D268.** `metaspec pack check` warns `view_collapse_one_region`, once per view, naming the
  documents in which one region the view collapses (the region and the parts inside it at any
  depth) holds more than 90 % of the shown parts of a document with two shown parts or more. The
  region rule is the layout's (`collapse: all`: the outermost holders, through a root, D284; a
  list of ids: the regions it names; `blocks`: the regions of those blocks; a region inside a
  collapsed one is inside its box; `edges` is never collapsed); the shown parts are those
  `blocks` and `where` select. A view of layout lanes, which ignores `collapse`, is not judged
  (D298). A warning does not change the exit code.
- **D284** (replaces D269). `collapse: all` passes through a root: a shown part in no shown part
  but the roots before it that holds every other shown part that is no root, at any depth
  (`metaspec_core::graph::collapse_roots`, one rule for the layout and `pack check`). A root is
  not collapsed; the outermost regions inside it are, and the rule repeats when one part inside
  the root again holds everything. The root is drawn as without collapse: a container in
  nested, a part of its own in a matrix, a plain card in cards with its regions inside as region
  cards. A document without a root is drawn byte for byte as before; a list of ids and
  `blocks` pass through no root. After D284 `view_collapse_one_region` fires for no root, e.g.
  when a holder holds all parts but one of a document of more than ten, and `view_region_edges`
  names a region `edges` that sits in a root. `packs/cloudspec.yaml` keeps `collapse: all` on
  `regions` and `overview`; the rows `overview:*` and `overview:matrix-*` read the outermost
  holder through a root from cloudspec's files.
- **D270.** No new fixture pack: the tests write invented documents into a scratch copy of each
  fixture pack that contains by `in` (`collapse_one_region` in metaspec-core) and draw
  hand-written graphs (`collapse_root` in metaspec-layout). Rows `collapse:*`
  (`scripts/acceptance.d/cloudspec-collapse.sh`): `collapse:root` (the documents with a root draw
  more than one card and, with a link between two heads, a matrix with a target),
  `collapse:warned` (a scratch copy of the manifest whose views of the class architecture
  collapse the list of the roots, a list passing through none, against the documents the files
  give under the 90 % rule) and `collapse:none` (the manifest itself and its overview scenes).

## Decided: sequences and lanes (2026-11-29)

`story:journey-lanes`. A document may list ordered paths through its parts (cloudspec main
7a52ba1: `journeys` entries `{name, from, path}`, `path` a list of link references `from->to` or
`from->to:carries`; 5 of 24 architectures hold the key, 8 journeys and 20 steps). Until now the
key was an `unread_key`. metaspec reads it generically: code says sequence, start and step; the
pack's words are the manifest's text.

- **D217.** A step is a link reference in metaspec's link id grammar. `Graph::steps_of` resolves
  it, among the links the document writes (no `added_by`), to the link with that id, else to
  the one link with that `from->to` (and that `carries` when the step names one), as
  cloudspec's own grammar does (D244, 2026-11-29: amended from "the first link"); none or several
  such links are no link. A step that resolves to no link is drawn as a `?` edge to a
  dashed box named after the step's `to` (the whole step when it has no `->`); a path whose
  steps do not chain starts a new box without a connector.
- **D218.** A `parts-links/1` class takes `sequences: { at, name, start?, steps, findings?: { by,
  part, reason } }`, each a key, not a pointer. `metaspec-graph/1` gains `sequences` (optional,
  `{name, start?, steps}` per entry that is a mapping, in the document's order; a missing name is
  `?`). The key `at` is read, so it is no `unread_key`. Refused (`manifest_invalid`): a class
  `ignore` that lists `at`, `sequences` on a `records/1` class, and a `findings.by`, `part` or
  `reason` that no finding list of the check maps in its `fields`. A manifest that inherits its
  tool through `extends` is checked against the inherited tool when the inheritance is resolved
  (D243, 2026-11-29).
- **D219.** A finding list takes `fields: { <name>: <pointer> }`: the finding keeps the text
  (a number or boolean written out) at each pointer of the entry; a pointer the entry lacks, or
  one at null, a list or a mapping, leaves the field out. `metaspec-findings/1` gains the
  optional `fields` of a finding, not written when empty, so a manifest without `fields` writes
  the findings of before. `fields` lies in `tool`, so the trust digest covers it.
- **D220.** A view may say `layout: lanes`: one band per sequence, titled `<name> · <start> · <n>
  links · <m> findings` (`<name> · <n> links · <m> findings` for a sequence without a start;
  `n` the steps that name a link, `m` the findings bound to the sequence), its boxes in one row in the order of the path (the start, then each step's `to`), a
  part as often as the path names it, a straight edge per step labelled as `link_label` labels
  its link. A finding whose field `by` names the sequence marks the first box of the part its
  field `part` names in that lane only, the text of its field `reason` a line of the box and of
  its hover text; other findings mark nothing in a lanes scene. `wrap` cuts a lane into rows of
  at most `wrap` boxes, each row's band titled `(k/m)` after the lane's title; the edge across a
  row break runs from the bottom of one box to the top of the next. A lanes view keeps no
  selection, `hubs`, `collapse`, `targets` or `cells`. It is drawn only for a document with
  sequences, counts for no part or link the declared views must show (so the implicit view of
  every part follows a class whose only view is lanes), and a focus page draws in the first view
  that is not lanes (nor cards, D248). The scene is an ordinary `metaspec-scene/1` scene
  (layout `lanes`; its box ids may repeat); the static page, the docs site and the UI draw it unchanged, straight because its
  layout is not `rows`. The sentence above a drawn view counts distinct parts and dashed boxes.
- **D221.** `metaspec pack check` warns `sequence_empty` (no document of the class holds `at`),
  `sequence_unknown_step` (per step that resolves to no link of its document) and
  `view_lanes_no_sequences` (a lanes view on a class without `sequences`).
- **D222.** No new fixture pack: tests write invented words and derive a manifest in scratch from
  a fixture's; the committed fixture pages and site keep their bytes.
- `packs/cloudspec.yaml` declares `sequences: { at: journeys, name: name, start: from, steps:
  path, findings: { by: journey, part: part, reason: reason } }`, `fields: { journey, part,
  reason }` on its `/warnings` list, and a view `lanes` (`wrap: 8`) after `layers` on both drawn
  classes. Rows `lanes:*` (`scripts/acceptance.d/cloudspec-lanes.sh`) compare the lanes with the
  journeys and warnings read from cloudspec's files and answers in cloudspec's own words
  (`journeys`, `path`, the warning members `journey` and `part`), never from the manifest under
  test, so a manifest that reads another key turns them red (D245, 2026-11-29); `unread:*` read
  `journeys` as a known key.

## Decided: wrap by width (2026-11-29)

`story:view-wrap-width` of `epic:cloudspec-pack`: a consumer that extends cloudspec reported
cards and lanes scenes wider than the 1198 px frame of the docs site, and `wrap: <n>` cuts by box
count, which trades width for height. On cloudspec main 7a52ba1, 9 of 234 `rows` scenes were
wider than 1198 px (the widest 2646).

- **D265.** A view may say `wrap_width: <px>`, an integer of 1 or more (`metaspec-pack/1`),
  beside `wrap`. A band of `rows` or `cards`, or a lane of `lanes`, is cut into rows by the
  accumulated width of its boxes, in the order `wrap` cuts (`rows`: the node order before the
  sweeps; `cards`: the band's order; `lanes`: the path): a row ends before the box that would
  make it, with the layout's margins and the gaps between its boxes (in `lanes` the room of each
  connector and its label), wider than the bound. Each row of a band that wrapped is titled
  `(k/m)` as `wrap` titles it. With both keys the earlier cut wins. A box wider than the bound
  stands alone in its row. In `rows` the sweeps may spread a row or a row of labels past the
  bound; such a row is pulled in from the right, its order and gaps kept, as far as the left
  margin allows. The views made of a view have its `wrap_width`, as the focus view has its
  first view's; the implicit view "All parts and links" has none. Without `wrap_width`, and with
  one no band reaches, the scenes are as before, byte for byte.
- **D266.** `wrap_width` on a view of layout `nested` or `matrix` is the `pack check` warning
  `view_wrap_width_ignored`, naming the view; the layout drops it from a matrix. Not on the
  view whose bound the focus pages in `sides` keep to (D324).
- **D271.** The heads of the parts of a matrix table wrap on the static page and in
  `MatrixTable` (no `white-space: nowrap` on them), so a table with long part names narrows; the
  cells and the heads of the blocks keep one line. A matrix scene does not change; the
  committed fixture pages that hold a matrix table change in their CSS only.
- **D290.** With `wrap_width` a scene stays within the bound unless one box, one label or one
  title is itself wider. In `rows` the cut counts the label row above a row too: the labels of
  the links inside the row and of those from the row just above it, with 10 px between two
  labels and the margins; a row ends before the box that would make its boxes or that label row
  wider than the bound. The labels of longer links (between rows further apart) and the gaps
  their routes pass are counted after the cut: a row of labels still past the bound is stacked
  on lines (D560), and a band whose row of boxes passes it with its gaps is cut once more with
  the gaps counted (D563). A band's title is not cut: a title (with its `(k/m)`)
  wider than the bound makes the scene that wide, whatever the cut; counting it in the span
  would only stand every box alone.
- **D267.** No new fixture pack: the tests draw hand-built graphs of invented words. Rows
  `width:*` (`scripts/acceptance.d/cloudspec-width.sh`) render cloudspec with scratch copies of
  `packs/cloudspec.yaml`: one gives its `rows`, `cards` and `lanes` views `wrap_width: 1198`, one
  its `cards` and `lanes` views `wrap_width: 400`, a bound cloudspec's cards and lanes scenes
  reach (D292). The wants come from the render without the key and the bounds. The byte check
  of `width:default` is on the fixture packs and the committed site (D291).
  `packs/cloudspec.yaml` does not change.

## Decided: release binaries (2026-11-29)

`story:release-binaries`: 0.1.0 and 0.2.0 were published with no binary; a user built from
source. The owner approved prebuilt binaries for Linux, macOS and Windows.

- **D319.** A release attaches `metaspec-<version>-<target>.tar.gz` for
  `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin` and
  `aarch64-apple-darwin`, `metaspec-<version>-x86_64-pc-windows-msvc.zip`, and one `SHA256SUMS`
  over the five in the form `sha256sum` writes and checks, as ess does. Each archive holds one
  directory `metaspec-<version>-<target>/` with the binary (`metaspec`, `metaspec.exe` on
  Windows), `LICENSE` and `README.md`. `scripts/release.sh archive` and `sums` make them, the
  same locally and in the workflow.
- **D320.** `.github/workflows/release.yml` builds each target on a native runner
  (`ubuntu-22.04`, `ubuntu-22.04-arm`, `macos-15-intel`, `macos-15`, `windows-2022`) with the
  rustc of `rust-toolchain.toml`, `cargo build --locked --release -p metaspec --target
  <target>`. A tag `<major>.<minor>.<patch>` whose version is the workspace version builds, and
  attaches the archives and `SHA256SUMS` to that tag's release, which must exist (else the job
  says so and fails; it creates none), without replacing an asset (D372). `workflow_dispatch`, and a pull request that changes
  `release.yml`, `scripts/release.sh` or `scripts/ess-replay.rs`, upload them as the workflow
  artifact `metaspec-<version>` and attach nothing. The job that attaches alone has
  `contents: write`.
- **D321.** Each runner smokes its own binary (`scripts/release.sh smoke`): `metaspec --version`
  names the workspace version, and `metaspec pack check` of the fixture pack `harbor` exits 0.
  ess publishes no Windows binary, so every runner answers `pack check`'s one call of ess, `ess
  specify compile --path . --format json`, with `scripts/ess-replay.rs` (built there with
  `rustc`): it replays the answer the ess release the pack's blocks pin gave on the same blocks,
  recorded once per run on Linux. The tests stay on Linux in `gate.yml`. The Unix-only code
  builds on Windows behind `cfg` (`metaspec-core`'s `group`): a run's group is a process group
  on Unix (SIGTERM, SIGKILL) and a job object on Windows, ended at once, since Windows has no
  request to end; a process the child started before it joined the job is outside it, and
  without a job only the child is ended. On Windows a pack's tool is a program only as an
  `.exe`, `.com`, `.bat` or `.cmd` file; any other file name is checked with `.exe` appended,
  as `std::process::Command` starts it (D375, `paths::windows_program`), so a shell script is
  the warning `tool_not_started`; the home directory is `HOME`, else `USERPROFILE`.
- **D322.** The binary needs no file beside it: the schemas, the KPI catalogue and the manifests
  of the known packs are built in, and every verb reads only the files and directories it is
  given. `docs build` writes the pages of a site (MDX and JSON); the HTML is built from a
  checkout's `web/` with npm, which no archive carries.
- **D371.** The guards of publication in `release.yml` (permissions, which event attaches,
  which pull requests run it, which binary is smoked and packed, the version and `SHA256SUMS`
  steps) are checked once, by `scripts/release-adversary.test.sh`; `scripts/release.test.sh`
  checks the steps of `scripts/release.sh`, the targets with their runners, the triggers and
  that the workflow calls those steps.
- **D372.** `attach` replaces nothing on a release (`scripts/release.sh attach`): an asset of
  that name on the release is downloaded and compared by sha256; the same bytes are skipped,
  other bytes fail the job naming the asset, before anything is uploaded; the rest is uploaded.
- **D373.** The Windows binary links the C runtime statically: `.cargo/config.toml` gives
  `x86_64-pc-windows-msvc` alone `-C target-feature=+crt-static`, so every build of that target
  (the release, a build from source, the gate's lint) has it, and no `RUSTFLAGS` of a workflow
  overrides other flags. On `windows-2022` the workflow lists the DLLs the binary imports
  (`dumpbin /dependents`) and fails when one is a `VCRUNTIME*.dll` (`scripts/release.sh
  imports`), which a smoke on a runner with the runtime installed cannot see.
- **D374.** The Windows paths are guarded in the gate between releases: `rust-toolchain.toml`
  names the target `x86_64-pc-windows-msvc`, `gate.yml` installs the targets it names, and
  `task check:rust` lints the workspace for it (`cargo clippy --locked --workspace --target
  x86_64-pc-windows-msvc -- -D warnings`, on Linux, no link).

## Decided: links to a member (2026-11-29)

`story:container-member-links` of `epic:cloudspec-pack`: in `nested` a link from a container to a
part inside it was a 6 px stub, because the parts start right under the container's head, and
its label took the first free place outside the container. On cloudspec main 7a52ba1 all 4 such
links come from `refs` (`provides[].via`), and each label crossed the border of a box.

- **D315.** A container with a shown link to a part directly inside it (either way round) keeps a
  gap under its head, one or more rows of 28 px (`LINK_GAP`, the label height and a margin of
  10): its parts start below the gap, and the link's stub runs from the part across the gap into
  the head. The stub stands at the middle of the part's top edge, else 12 px from either end of
  it. The label sits beside its stub inside the gap, right of it, else left of it, else pushed
  back inside the container, in the first row where it covers no other label; best a place that
  crosses no stub, its own included; else one that crosses another link's stub; only a label too
  wide for every place beside its stub crosses its own. A label that finds no room in a row gets
  a row of its own. The stubs and labels of a container are planned before the parts are placed,
  in the order of the links. The gap changes no width. A container without such a link keeps
  its size, so every scene without one is as before, byte for byte; the committed fixtures
  change in the harbor chart `bay` and in the focus pages (layout `nested`) that hold such a
  link. Rows `member-links:*` (`scripts/acceptance.d/cloudspec-member-links.sh`) read the wants
  from the `provides[].via` entries of cloudspec's files.
- **D331.** The labels of the links to a member are placed before every other label of the
  scene, and the rows of a gap are no place for any other label: on cloudspec,
  `gateway->pool` took the gap of `llm` in `model-gateway` and `model-gateway-host`, and
  `llm->gateway` fell back across its own stub. A label pushed out of a gap takes the next place
  it had before, which may be below the parts.
- **D332.** A label of a link to a member that is wider than its container takes no row of the
  gap (no 28 px for nothing): when no label of a container fits, the container keeps its size,
  and such a label is placed along or beside its stub as before (pre-existing).
- **D333.** The row `member-links:labels` also counts a label that overlaps its container's head
  text (or a badge) or crosses the stub of any link to a member, its own included.
- **D339.** A stub tries the middle of the part's top edge, then 12 px (`INSET`) from either end
  of it; a label that fits its container but no place beside any of these stubs sits across its
  own stub inside the gap, as a last resort.
- **D370.** No label crosses a box border it did not cross before this story because of it. A
  label of a link that is not one to a member loses its place to a gap when the first of its
  places that box text and the other such labels leave free lies in a gap or under a label of a
  link to a member; such a label takes the first free place, of its places and then the place
  below the innermost box that holds both its ends, that crosses no box border, and only when
  none exists the first free place as before. On cloudspec, `gateway->pool` of
  `model-gateway-host` moves from across `llm`'s bottom border to below `llm`, inside
  `workstation`; on `model-gateway` it crosses `platform` and `llm` as it did before the story.
  The row `member-links:others` counts, on the pages with a link to a member, the labels of the
  other links that cross a box border, against the same count rendered by metaspec at
  33af574, and the crossings that render does not have, against 0.
- **D316.** A link from a container to a deeper part (a part of one of its parts) is drawn as
  before, with no gap; it is not in this story.

## Decided: links outside the pack (2026-11-29)

`story:document-links`: a consumer that extends cloudspec needs one link per document from the
metaspec page to a page of its own for the same document. The static page had no way to link
outside the pack: the pack's `summary` is escaped text, `source_url` is drawn on the docs site
only, and a document class had no link key.

- **D327.** A manifest may name `links: [{ title, href }]` (`metaspec-pack/1`, `$defs/link`) at
  its root, drawn on the pack's index (the static `index.html` and the docs site's pack page),
  and on a document class, drawn on each document page of the class and beside the document in
  the index (a column "Outside the pack" on the static index, "outside the pack" in the class's
  index on the docs site; a `records/1` class's links on its record pages and its index on the
  docs site, which the static page does not draw). `title` is text, escaped like every text.
  Like `documents`, `links` is never inherited through `extends`.
- **D330.** In a class's `href`, `{document}` stands for the document's id as its page path
  names it (D377) and `{path}` for its path inside the pack (relative to the pack directory)
  without `.yaml`: `cluster-a/env-1.yaml` gives `env-1` and `cluster-a/env-1`, so
  `drawings/{path}/index.html` works (D376). `{path}` is URL-encoded per segment (every byte but
  `A-Z a-z 0-9 - . _ ~` as `%XX`) and `/` kept; only `.yaml` is cut. No other placeholder:
  another `{` or `}` in a class's `href`, or any in a root `href`, refuses the pack.
- **D328.** An `href` is an absolute `https://` or `http://` URL (either case) or a relative
  reference (a path, `?…` or `#…`, whose first segment holds no `:`). Any other scheme
  (`javascript:`, `data:`, `file:`), a leading `//`, a space, a control character or a backslash
  refuses the pack: `pack check` errors `link_href_refused`, the message naming the key
  (`at /documents/<c>/links/<i>/href`). The link is drawn with `rel="noopener"`: on the static
  page as an anchor in a `<nav aria-label="Outside the pack">` of the header and in the index
  row, on the docs site by the component `PageLinks` (`{links: [{title, href}]}` under the
  page's key `links`, or `links-<n>` in the cell of the n-th document of a class's index). A
  relative `href` leads from the output root wherever it is drawn (D376). A document page's data
  (`metaspec-document/1`) carries the put-in links as `links`, each `href` as the manifest
  writes it with the placeholders put in, a relative one still relative to the output root.
- **D329.** A pack without `links` draws every page byte for byte as before: no column, no
  component, no key in the data. The fixture pack orchard names root links (one title holding
  `<b>`, one relative `href`) and class links on both its classes; harbor names none.
- **D376.** A relative `href` of a link (no scheme, starting with none of `/`, `#` and `?`), at
  the root or on a class, is relative to the pack's static output root, where `index.html` lies.
  Each renderer puts the page's way to that root before it: the static index (at the root) writes
  it unchanged; a static document page `<class>/<doc>.html` puts `../` before it once per
  directory level of its page path. On the docs site every page of the pack (the pack page, a
  class's index, a document or record page) puts the pack's route base before it, `/<pack>/`
  (the `base` the site already gives the pack's routes, the route of its pack page), so the class
  index `/<pack>/<class dir>` and the document `/<pack>/<class dir>/<doc>` lead to the same
  target. An `href` starting with `/`, `#` or `?`, and an absolute `http(s)://` URL, is drawn as
  written. The fixture's drawing link is `drawings/{path}/index.html` (it was written relative to
  the document page, `../drawings/…`, which led elsewhere from the index row).
- **D377.** `{document}` is the document's id as its page path names it: the last segment of the
  page name that `page_names` (`metaspec-docs`) gives, the one function that names the page
  (`file_stem`: each character outside `A-Z a-z 0-9 - _` becomes `-`; `-2`, `-3`, … for a
  repeat; `index.yaml` gives `index-2`, since `index` is the class index's), URL-encoded like a
  segment of `{path}`. `v1.2.yaml` gives `v1-2`. The link of a record page takes the id of its
  page the same way.

## Decided: band order (2026-11-29)

`story:rows-band-order` of `epic:cloudspec-pack`: a consumer wants its own band order for a
layered overview. The bands of `rows` follow the layers, highest first (`rows: family`: by family
rank); cloudspec's `layers` view of `architectures/groups.yaml` draws `13 actors | 9 composition |
5 workloads (1/4)..(4/4) | 3 scope | block the pack does not have`. Only the sort of the band keys
reads a layer number, so a reordered list changes no later step but the cut of `wrap_width`, which
reads the band drawn above (D344). `focus.sides.order` is the precedent: listed values first, the
others after them in default order.

- **D340.** A view may say `order: [<word>, ...]`, one word or more, each once
  (`metaspec-pack/1`). A band's word is its title without the number: a layer name, a family name
  (`rows: family`, or a family's block without a layer), or one of `hubs`, `names no part has`,
  `no layer`, `no block` and `block the pack does not have`. The bands the list names come first,
  in its order; the others follow in the order they have without it. Bands of one word (two
  layers of one name) keep their order among themselves. A band that wrapped stays together, its
  `(k/m)` rows one after another. `order` moves whole bands and changes nothing else: the same
  boxes of the same widths, the same edges; the routes follow the new rows. Under `wrap_width`
  each band is cut against the band drawn above it, so a band's split into `(k/m)` rows may
  differ from the split without `order` (D344).
- **D341.** `metaspec pack check` warns `view_unknown_band`, naming the view and the word, for a
  word of a `rows` view that is no layer name of the blocks or contract blocks, no family name and
  no fixed word; one warning per word. On a view of layout `nested`, `matrix`, `lanes` or `cards`
  it warns `view_order_ignored` instead, and checks no word: the layout drops the key, and a cards
  view's drill-down views (drawn in rows) do not take it.
- **D342.** The views made of a view (`<id>/edges`, `<id>/<region>`, `<id>/<box id>`) share
  `order`; a word that names no band of one of them is skipped there. The focus view does not take
  it, and the implicit view "All parts and links" has none. Without `order` the scenes, pages and
  the committed site are as before, byte for byte.
- **D343.** The layer words come from the manifest and the blocks at run time; the code names
  none. The fixed words are metaspec's own (`manifest::BAND_WORDS`), and a test draws each fixed
  band and finds its title there. Rows `band-order:*`
  (`scripts/acceptance.d/cloudspec-band-order.sh`) render cloudspec with a scratch copy of
  `packs/cloudspec.yaml` whose `rows` views say `order: [scope, actors]`; the wants are the band
  titles of the render without the key, moved by the list. `packs/cloudspec.yaml` does not change.
- **D344.** Under `wrap_width` a band's cut counts the labels of the row drawn just above it
  (D290), so with `order` each band is cut against the band drawn above it, not the one above it
  without `order`. This stays: the cut fits the drawing as drawn. A band's split into `(k/m)` rows
  may therefore differ from its split without `order`; the bands, the parts of each band, the
  boxes of the same widths and the edges do not. Without `wrap_width` the titles with `order` are
  those without it, moved by the list.

## Decided: focus drawings keep to the view's width (2026-11-29)

`story:focus-wrap-width` of `epic:cloudspec-pack`: a consumer that extends cloudspec reported
focus pages (layout `sides`) wider than the page, 18 of its 545 focus drawings over 1190 px (the
widest 1283). `sides` read no `wrap_width`, though D265 gives the focus view its first view's.
On cloudspec main f0b606e the 580 focus scenes are at most 958 px wide, 13 of them over 750.

- **D317.** The layout `sides` reads the focus view's `wrap_width`: that of the class's first
  view that is neither lanes nor cards (D248, D265), whatever that view's layout. No new key.
  With it a focus drawing stays within the bound unless its columns alone are wider (D323).
  Without `wrap_width`, or with one no focus drawing reaches, every focus scene is as before,
  byte for byte.
- **D318.** The width a drawing gets on the static page is 1190 px: the page's body is at most
  1240 px wide with 20 px of padding on each side (1200 px), a figure has a 1 px border
  (inside it the 1198 px frame) and 4 px of padding on each side (`figure.drawing` in
  `crates/metaspec/src/page.rs`). 1190 is the value of `wrap_width` for a drawing that must
  not scroll there; with 1198 a drawing still scrolls by 8 px. The page keeps its padding.
  (D379 corrects the docs-site half.) On the docs site every scene, focus pages included, is
  drawn by `GraphView` inside `.sa-graph__frame` (`web/ui/src/styles.css`, no padding, no
  border), not `.sa-map__frame`. Measured on the built docs site of the fixture packs
  (2026-11-29, headless chromium, window 1400 px, six focus pages of both packs): the frame is
  823 px wide on every one: the doc column beside the table of contents is 855 px of the
  1140 px row, with 16 px of padding on each side. A drawing of 823 px does not scroll there, one of 824 px does; 1190 scrolls there by
  367 px. 1190 stays the value for the static page; on the docs site a drawing wider than
  823 px scrolls inside its frame, and the page itself does not scroll sideways. (D520 to D529
  replace the scroll: the frame clips, and a wider drawing opens fitted, at least at the floor
  of 12 px for 11 px text, and zooms and pans.)
- **D323.** When a focus drawing's width is over the bound, the finding lines of the card are
  cut to the room the bound leaves, with `…`, never below the card's width without findings;
  each line keeps as much of its text as that room holds. The full finding stays in the box's
  hover text and in the page's findings table. The card's height and line count, the sections,
  the boxes and the edges do not change. A scene stays wider than the bound when its columns
  alone (the sides, the room of the labels and the card at its width without findings) are
  wider; edge labels and side boxes are not narrowed.
- **D378.** The floor of a cut card (D323) counts its finding marks: it is the larger of the
  card's width without findings and the width its marks need, one mark per finding placed from
  the top right corner (D255) plus the card's left inset (`PAD`). No mark starts left of the
  card or of x 0. A card whose marks need more than its width without a bound is not cut and not
  widened. The columns alone of D323 hold the card at this floor. The layout and the
  rows read one floor: `sides::card_floor` with `marks_width` beside `attach`, and the rows read
  it from a render whose copy gives the same views `wrap_width: 1`, where every card stands at
  its floor; no constant is copied into the rows.
- **D324.** `view_wrap_width_ignored` does not name the first view that is neither lanes nor
  cards of a class with `focus.sides`, whose bound reaches its focus pages
  (`DocumentClass::sides_bound_view`, the one view both the warning and the drawing read); a
  later view of layout `nested` or `matrix` is named as before. The schema and spec texts that
  say nested and matrix ignore `wrap_width` say so.
- Tests on hand-built graphs of invented words (`crates/metaspec-layout/tests/cases/sides.rs`,
  `sides_adversary.rs`, the scene without a bound committed as
  `fixtures/expected/sides/wide-card.json`) and on the fixture packs' manifests for the warning
  (`crates/metaspec-core/tests/cases/wrap_width.rs`). Rows `focus-width:*`
  (`scripts/acceptance.d/cloudspec-focus-width.sh`) render cloudspec with three scratch copies
  of `packs/cloudspec.yaml` that give the first view that draws focus of `architecture` and
  `broken-architecture` `wrap_width: 1190`, `750` and `1` (the floor, D378); at 750, 9 focus
  scenes are cut and 4 are excused by their columns; in no render does a mark of the card start
  left of it. 750 because at 700 three scenes sit within 29 px of the floor, at
  750 none. `packs/cloudspec.yaml` does not change.

## Decided: the embedded graph tells the host what was selected (2026-11-30)

`story:graph-select-out`: a host page outside metaspec draws a scene with `GraphView` and needs
to know what the user picked, while the drawing itself opens nothing.

- **D450.** `GraphView` and `GraphSwitch` take `interaction: 'navigate' | 'select'`, `onSelect`
  and `selected` (`SelectProps` in `web/ui/src/types.ts`). The default is `navigate`: the view
  draws as before and ignores `onSelect` and `selected`. The docs site sets none of them, so
  every committed page draws as before, byte for byte.
- **D451.** In select mode a part box emits `{kind: 'part', id}`, an edge and a hub badge
  `{kind: 'link', id}`. A collapsed region emits its region id; a group box (`members`, or
  `collapsed.members`) adds `members`; a rolled-up edge or badge (`links`) adds `links`. A ghost
  and a section container `side:…` are inert. A part drawn twice emits one event per click.
  The scene format does not change: every id it emits is in the scene.
- **D452.** Select mode draws no `<a>` and no `href`: no box opens its focus page or its
  region's view, and a finding mark is drawn without its link. The SVG's role is `group`. Each
  part, edge and badge is one element with `role="button"`, `tabIndex` 0 and `aria-pressed`,
  with nothing focusable inside it; Enter and Space emit what a click emits. On the docs site a
  drawing that holds a link is `role="group"` too, so no link sits inside an element of role
  `img` (D593, `story:scene-nested-interactive`).
- **D453.** `selected` lists parts and links by kind and id. Each element drawn for one of them
  has `aria-pressed` true and the class `sa-scene__box--selected`, `sa-scene__edge--selected`
  or `sa-scene__badge--selected`; a part drawn twice is marked twice. An element is also marked
  when `selected` names a link it stands for or a member of its group (D459). A change of
  `selected` emits nothing.
- **D454.** A matrix in select mode draws its heads and the parts and links listed below it as
  native buttons (`sa-matrix__select`) that emit `part` or `link`, and its finding marks as text,
  not links; a cell is inert.
- **D455.** An edge in select mode has a second path with the same `d`, transparent and 12 px
  wide (`sa-scene__edge-hit`), so a thin line is easy to hit; its pill is a target too. The
  hit paths lie in one layer beneath the boxes (D457).
- **D456.** The web component over `GraphView` and its `metaspec-select` event belong to
  `story:graph-renderer-embed`, which reads `onSelect`; this story ships the React props only.
- **D457.** In select mode the hit paths of all edges are drawn in one layer
  (`sa-scene__edge-hits`) above the bands and beneath the boxes; a click on one emits its edge.
  A click on a box or on another edge's pill reaches that box or pill. The visible line and its
  pill keep their order, above the boxes. Reason: drawn with its edge, a hit path covered the
  middle of boxes that a nested view's edge runs through, and other edges' pills; in Chromium 11
  box centres and 3 pills of the committed scenes selected another edge.
- **D458.** One press emits one selection: a keydown with `repeat` set is ignored for Enter and
  Space, and its default is still prevented, so a held Space does not scroll the page. A native
  button of a matrix prevents the default of a repeated Enter or Space, since Chromium clicks a
  button on each repeated keydown of a held Enter (5 clicks for 5 keydowns, 1 with the default
  prevented).
- **D459.** `selected` also marks an edge or badge whose `links` holds a selected link id, and a
  group box whose `members` holds a selected part id, with `aria-pressed` and the selected
  class; the same holds for a head or listed link of a matrix. An element is marked when
  `selected` names any id its click emits. In select mode a finding mark takes no pointer
  events, so a click on a mark reaches the box or edge under it.
- A roving tabindex for a view with many parts is not part of this story; it goes to
  `story:graph-viewport`.

## Decided: live state per part (2026-11-30)

`story:graph-live-state`: a host page outside metaspec draws a running system's architecture with
`GraphView` and gives it a stream of events `{part_id, kind, value, at}`; a part shows its status
and counters from them. The component form a host mounts (story:graph-renderer-embed) is still
open, so this story builds the two pieces any form reuses, and no wrapper.

- **D440.** A live store, `createLiveStore({legend, scenes})` in `web/ui/src/live.ts`, knows no
  framework: `apply(event)`, `subscribe(partId, fn)` (returns the function that ends it),
  `get(partId)` (a new object at each change, else the same), and the counts `dropped` and
  `stale` a host reads. `LiveMarks` (`web/ui/src/LiveMarks.tsx`) is the React layer that draws
  it; `GraphView` draws it when given the store (`live`), as the last layer of the drawing. A
  table (layout `matrix`) draws none. Both are exported from `web/ui/src/index.ts`. Without a
  store `GraphView` draws what it drew before, byte for byte; with a store and no event it adds
  one empty group, `.sa-scene__live-layer`, with an empty group per box. The scene is read, never
  written, and live state is no input of the layout; the static page (`svg.rs`) has no live
  layer.
- **D441.** A counter's `value` is absolute, not a delta, so a replayed or lost event leaves it
  right. `at` (a number, or an RFC 3339 date-time, D446) orders the events of one part and kind: an
  event older than the newest seen is ignored and counted `stale`; one of the same `at` is taken.
  The newest `at` is kept per part and kind even when the value repeats, so a later event with an
  `at` between the two changes nothing. A status never expires and is never announced: no
  `aria-live` region, the host decides on one; each mark has a `<title>`.
- **D442.** Five tones, `ok`, `info`, `warn`, `bad` and `idle`; the host's legend (`LiveLegend`)
  maps each status value to a tone and a word, and names each counter kind with its word and `cap`
  (default 99; a larger value is drawn `<cap>+`). The tone is a class `sa-live--<tone>` on the box's
  live group; its colour is the variable `--sa-live-<tone>`, with a default in `styles.css`, so a
  theme sets it.
- **D443.** A box's live group (`g.sa-scene__live`, `data-part` its part id) draws a strip on a
  border of the box, 14 px high: the status (a dot and the word), then the counters in the legend's
  order. Where it goes and what it keeps clear of is D445. The marks of a box run leftwards from its
  top right corner (`box_marks`, `crates/metaspec-layout/src/lib.rs`), so the strip and the marks
  share the top edge from opposite ends; its badges lie below its text. The group's `<title>` holds
  the whole state, the part the strip has no room for too. Each group subscribes to its own part: an
  event re-renders the marks of its part and neither the drawing nor another part's marks.
- **D444.** An event no box can show is dropped and counted in `dropped`: an unknown part id; a kind
  the legend has not; a status value the legend has not; a counter value that is not a finite
  number; an `at` that is no finite number or RFC 3339 date-time (D446); a ghost box, a collapsed
  region, a group of parts (`collapsed.members`, a box with `members`), and every part inside them,
  since their ids are no part ids and a region's box does not list its parts. No roll-up into a
  collapsed box. A part drawn in several boxes (`lanes`, `sides`) updates every box of it.
- **D445.** The live strip never covers anything drawn. It keeps 3 px sideways from, and does not
  overlap: every finding mark, badge and edge label pill; the arrowhead at the end of every edge
  (the marker's triangle, 7 stroke widths of the edge, 1.4 px or 2.4 px when marked); the line of
  every edge, as wide as its stroke, the curve of a `rows` edge in pieces of at most 4 px, so an
  edge that passes over a box's border is kept clear of too; the text and icon of every box, so in
  layout `sides` the title of the section the box sits in, and the title of a container or region;
  and the title of every band (`liveAvoid`). Places, in this order: the top border from the box's
  left inset; further right along the top border, past each thing in the way; the bottom border the
  same way. A place lies within the box's insets. The strip with the most items that has a free
  place is drawn there: the status with its word and every counter, then with one counter less and
  so on, then the status as a dot alone with the counters the same way. With no free place for any
  of them no strip is drawn: the box's live group carries the tone class, the class
  `sa-scene__live--unplaced` and the `<title>` with the whole state, so the state stays readable
  without colour, and the store counts the box in `unplaced` (a number the host reads) while it is
  drawn so. Its coordinates are on the tenth-pixel grid `LiveMarks` draws on, so the rectangle
  checked is the one drawn. Measured with `live:covers-nothing` over the 113 drawings of
  `fixtures/expected` with a status and a counter on every part: the strips of D443 overlapped 324
  of these things (142 edge lines, 93 arrowheads, 80 band titles, 6 label pills, 3 section titles,
  no finding mark or badge), these 0; 371 of the 373 boxes draw a strip, 2 (one box in two drawings,
  between two rows of badges) have no free place.
- **D446.** `at` is a finite number or an RFC 3339 date-time (section 5.6): `YYYY-MM-DDThh:mm:ss`,
  an optional fraction of any number of digits, and `Z` or an offset `+hh:mm`/`-hh:mm`; `T` and `Z`
  in either case. A strict pattern and the range of each field decide it (month, day of that month,
  hour 0 to 23, minute 0 to 59, second 0 to 60, offset to 23:59), not `Date.parse`, which takes
  `2026-11-30`, `Nov 30` or `12`. Anything else is dropped and counted, as D444 says. Events order
  by the instant, the offset applied, to the nanosecond: the first nine digits of the fraction;
  second 60 is read as the next minute's first. A number is milliseconds since 1970 when it meets a
  date-time. `LivePart` keeps the `at` the host gave.
- Tests on stub scenes, a stub legend and stub events: `web/ui/test/live-state.test.tsx`, rows
  `live:*`; `live:covers-nothing` reads every committed drawing of `fixtures/expected` (scenes and
  site pages). Adversary cases `web/ui/test/live-state-adversary.test.tsx`, rows `live-adv:*`. `task
  check:web` prints its ten slowest tests from the junit file of vitest (`target/vitest/junit.xml`),
  as `task test` does for nextest.

## Decided: direct routes (2026-11-29)

`story:rows-route-direct` of `epic:cloudspec-pack`: a consumer's layered overview fills the page.
`rows` already draws every edge as a curve; what widens it is one label pill per edge in a row of
labels and one 8 px gap in every row of boxes the edge crosses. cloudspec 812f2e8, the scene
`layers` of `architectures/groups.yaml`: 31 links, 31 pills, 28 gaps, 1595 x 972 px, 17 pairs of
edges that cross as drawn (D368); its widest row by its boxes alone is 1399 px.

- **D360.** A view may say `route: layered | direct` (`metaspec-pack/1`), layout `rows` only.
  `layered`, the default, is the drawing before this story: a view without the key keeps its
  scenes, pages and sites byte for byte. The views made of a view (`<id>/edges`, `<id>/<region>`,
  `<id>/<box id>`) share it; the focus view, the implicit view "All parts and links" and the
  drill-down views of a cards view are `layered`. `metaspec pack check` warns
  `view_route_ignored` for either value on a view of layout nested, matrix, lanes or cards.
- **D361.** `direct` draws each link as one curve of two points, from a port on the lower side of
  the upper box to a port on the upper side of the lower box; a link inside one row (or from a
  box to itself) is an arc over the row from the upper sides, its control points 32 px above its
  ends (`rows::ARC`), or under it (D368). No row of labels and no gap is drawn, so a row is as
  wide as its boxes: `wrap_width` cuts by the boxes alone, and every row is pulled in from the
  right to the widest row of boxes (with `wrap_width`, to the narrower of the two), its order and
  gaps kept. The ports of a box side are spread in the order of the other ends.
- **D362.** The order is that of the layered sweeps with each direct edge passing a point of no
  width in every layer between its boxes, so a box weighs every neighbour, in any row, through
  the layers between; the two ends of a link inside one row are each other's neighbours (D368).
  The boxes are then placed alone, each pulled toward the mean place of the boxes it links to.
  Of the orders the sweeps reach, the one whose curves cross least as drawn (D368) is kept; then
  one box moves to another place in its row, alone or with every other row put in the order of
  where its boxes' neighbours lie, while that lowers the count, at most eight rounds. Counted as
  drawn, `groups.yaml` `layers` crosses 8 times direct and 17 layered. The count is not bounded
  by the layered drawing in general: a curve cannot go around a box, and a scene whose rows are
  full may cross more (a hand-built grid of four rows of five boxes: 9 against 3; the fixture
  view `wrapped` of `harbors/marina.yaml`: 1 against 0). Over the 117 pages of cloudspec's
  architectures and broken architectures the scenes `layers` cross 33 times layered and 10
  direct, and 9 against 3 in a rows view with `collapse: all`.
- **D363.** A direct edge draws no pill: its label stays in its `<title>` and in the page's
  tables, and the scene's description says so. An edge with a finding keeps a pill on its curve,
  where `attach` puts its marks (`label_at`, placed by D366). Its line is
  `1.4 + 0.8 * log2(weight)` px wide, at most 6, 1.4 for one link (a `style` on the path when the
  weight is 2 or more; a marked line by D367). The arrowhead of a direct scene is
  `markerUnits="userSpaceOnUse"`, 10 x 10 px, so a heavy line keeps a small head.
- **D364.** On a direct scene the edges are drawn after the bands and before the boxes, so a
  curve that passes a box goes behind it. The marks, and the pills of the edges with a finding
  (D366), stay on top.
- **D365.** `metaspec-scene/1` gains an optional `weight` on an edge: the links it stands for, its
  `count` or 1, written for every edge of a direct view and for no other edge. It is additive, so
  the version stays and an older scene stays valid; the docs site and the studio read it to draw
  a scene direct. The alternative was `metaspec-scene/2`; it is flagged to the owner. Rows
  `route:*` (`scripts/acceptance.d/cloudspec-route.sh`) render cloudspec with scratch copies of
  `packs/cloudspec.yaml`: a rows view `collapsed` (`collapse: all`) added to every class with
  views, then `route: direct` or `route: layered` on every rows view; the wants are read from
  the render without the key. `packs/cloudspec.yaml` does not change.
- **D366.** A direct edge with a finding keeps its pill and its marks visible, on the static SVG
  and in the studio alike. Its `label_at` is the first place along its curve where the pill
  overlaps no box and no band's title: its middle first, then points 1/16 of the curve apart on
  either side of it; else the first such place that overlaps no box but the edge's ends; else
  the middle. The pill is drawn over the boxes, in the layer of the marks and below them, in a
  group with the edge's classes, title and `data-id`; the edge's line has none. Row
  `route:findings` checks that the pill is in that layer and overlaps no box but the edge's ends
  (a box it ends on, its host, or a box inside one of those), not only that it exists: on
  cloudspec 6 of 6 marked edges of the `layers` views; over every direct scene of the render 13
  marked edges and none over another box, against 6 hidden under a box on 5 pages before.
- **D367.** A marked direct edge's line is `max(2.4, 1.4 + 0.8 * log2(weight))` px
  (`svg::direct_stroke`), in svg.rs and the studio alike. The CSS draws a marked edge 2.4 px; a
  `style` says the width only when it is more, from weight 3 on, so weight still shows above
  2.4 px. A marked edge of 2 links is drawn 2.4 px, as one of 1 link.
- **D368.** Crossings are counted on the curves as drawn, arcs included: each curve sampled as
  svg.rs draws it, at 23 steps; two edges cross when a segment of each crosses the other
  properly. It is the measure of the order's search (D362), of the unit tests and of the rows
  `route:groups-crossings` and `route:groups-drawn-crossings`
  (`scripts/acceptance.d/cloudspec-routex-drawn.sh`); the count on the points is gone. A link
  inside one row pulls on the box order like any other link. Its arc is over the row or under it,
  whichever crosses fewer edges as drawn, chosen once the order is: over it from the upper sides
  of its boxes, its control points 32 px above its ends; under it from their lower sides, 32 px
  below the lower of its ends. An arc under the last row grows the scene to hold it.
  `metaspec-scene/1` gains an optional `bend` on such an edge, the height of both control
  points; it is additive like `weight` (D365), so the version stays, and svg.rs and the studio
  draw an arc at its `bend`. On `groups.yaml` `layers`, counted as drawn: 39 with the order as
  first built (judged on the points, where an arc lies flat and crosses nothing), 10 with the
  pull of in-row links, the drawn count and the moves of D362, 8 with arcs also bent under their
  row; layered 17.
- **D369.** An arc stays clear of a band's title text (11 px bold from x 12, taken with 2 px
  around): an arc over its row that would meet its band's title bends under the row instead, and
  stays there; under a row no title is in its way, since the next band's title begins below the
  arc's lowest point. The pill of a marked arc covers no band's title: the places D366 tries skip
  every title, and a marked arc over its row with no such place bends under it. Should no place
  under the row be clear either, the pill stays at the middle; no rows view of the fixture packs
  comes to that. Case `route_direct_arcs_and_their_pills_stay_clear_of_the_band_titles`: three
  boxes in a row under a title wider than two of them, each linked to the other two; every rows
  view of both fixture packs drawn direct is checked the same way.

## Decided: a part that nests a document (2026-11-30)

`story:graph-nested-expand`: an operator console outside metaspec draws a running system's
architecture through the embedded renderer, and a part of it stands for another document of the
pack. That part expands and collapses in place, by the digest of the document it nests (gap 4 of
the consumer's list of 2026-11-30).

- **D460.** A `parts-links/1` class names `nests: { field }`: the part field whose text is the
  digest of a document the part nests, `sha256:` and the SHA-256 of the document's bytes as read
  (`search::result::digest`, the digest a search result names its document by). The loader keeps
  each document's digest (`pack::Document::digest`); the reader writes the text as the part's
  `nests` in the graph and keeps the field in `fields`. The key sits beside `refs`; no word of a
  pack enters the code.
- **D461.** The room of the nested drawing is reserved in the outer layout, in Rust at build
  time: the part's box grows to at least the width of the drawing and by its height, below the
  box's text and badges (`Elision::reserve`, after `grow`), in the layouts `nested` and `rows`.
  The scene box carries the drawing as `nested`: `digest`, `document`, `view`, `layout`, the
  room's `x`, `y`, `w` and `h`, and the nested document's `boxes`, `edges` and `badges` in the
  outer scene's coordinates. The box's text has one line more, `nests <name>`. No layout runs in
  the browser.
- **D462.** The drawing is the nested document's first view of layout `nested` or `rows`, laid out
  as alone (no findings) and moved into the room: the room is the size of that scene, its
  margins inside. A document whose class has no such view is drawn as a plain box. The pack's
  style is the outer's.
- **D463.** An edge to or from a part that nests ends on the part's box, the room inside it, in
  both states: showing the drawing moves no box and no edge. The room is in the one scene; a
  viewer only shows or hides the drawing.
- **D464.** A digest no document of the pack has draws the part as a plain box, the scene as
  without `nests`, and is one finding `nest_unknown` about the part that does not gate, after
  the tool's findings (`Nests::findings`, added in `document::build` when the tool answered,
  like `unread_key`). `is_unread` counts it as metaspec's own note: the page lists it, the rules
  page does not.
- **D465.** A document that nests itself, directly or through others, is cut where the chain
  closes: the part whose digest is one of the documents drawn around it is a plain box. Depth
  is capped at 3 (`nests::MAX_DEPTH`); a part past the cap is a plain box. (A digest of the bytes
  makes a cycle of real files impossible; the cut holds for any map of digests.)
- **D466.** Every addition is optional and inside version 1: `nests` of a class in
  `metaspec-pack/1`, `nests` of a part in `metaspec-graph/1`, `nested` of a box in
  `metaspec-scene/1` (`$defs/nested`), as `hub` and `focus` were added. A pack without `nests`
  reads nothing more (`Nests::of_pack` is empty) and gives the same bytes on every page, scene and
  site as before.
- **D467.** `GraphView` draws per part that nests a button at the top left of the room, in its
  margin, outside any link of the box (the box of a part with a focus page is a link, a collapsed
  region's box too): `role="button"`, `aria-expanded`, Enter and Space toggle it, its state in
  `GraphView` (`NestLayer`). Expanded, the nested drawing is drawn in the room
  (`g.sa-scene__nested`), its parts that nest in turn with buttons of their own. A focus page
  draws its parts plain.
- **D468.** The static SVG of a scene (`svg::svg`, the pages of `metaspec render`) shows the
  collapsed state: the box at its full size with the room empty.
- **D469.** Found by the adversary of `story:graph-nested-expand`, decided by the coordinator:
  - a. The svg `GraphView` draws has role `group`, not `img`, when a box of the scene has
    `nested`, as when it has finding marks: the children of an `img` are presentational, so the
    expand button inside it would not be exposed.
  - b. A part `rows` draws inside its host (it exists `per` another) and that nests a document
    the drawing has gets its drawing and room like any other box (D461 has no exception). Its one
    line inside the host holds no room, so it is drawn as a box of its own, `per <host>` among
    its lines, and the parts per it are drawn inside it.
  - c. An empty `nests` text is no nesting: the reader drops it, so the graph has no `nests: ""`
    and the part is a plain box without a finding.
  - d. A drawing of layout `rows` keeps its bands: `nested` carries `rows`, the bands of the
    scene of that view alone moved into the room, and `GraphView` draws them across the room
    with their titles. The key is optional (`$defs/nested` of `metaspec-scene/1`) and absent for
    a drawing of layout `nested`; a scene without nesting keeps its bytes.
  - e. No edge of the outer scene enters a room: the stub of a link from a container that nests
    to a part inside it starts below the room (the room ends the container's head), not 6 px
    above the head's bottom.
- Tests on the invented packs `fixtures/nests/manifests/<pack>.yaml`, each extending one fixture
  pack (`fixtures/nests/<pack>/`), and on hand-built graphs with stub digests
  (`crates/metaspec-layout/tests/cases/nests.rs`); `metaspec pack check` and `render` of both
  (`crates/metaspec/tests/nests/`); the committed scenes `fixtures/expected/nests/` and the
  component test `web/ui/test/nested-expand.test.tsx` on them. The fixture packs and their site
  are unchanged.

## Decided: an outside page draws a graph (2026-11-30)

`story:graph-renderer-embed`: an operations platform draws its control plane with metaspec's
renderer, in a page that is not the docs site and not only React (its first gap: the graph mounts
in a plain HTML page and in a Vue 3 page from one build, with the same SVG). Form C of the story,
the owner's default.

- **D470.** One web component, `<metaspec-graph>` (`web/ui/src/element.tsx`, export `./element`
  of `@beyond10x/metaspec-ui`), drawn in an open shadow root. Properties `scene`,
  `presentation` and `selected`; event `metaspec-select` (bubbling, composed, the selection as
  `detail`). It mounts `GraphView` or `GraphSwitch` in select mode (`interaction: 'select'`,
  story:graph-select-out), where a box or edge is no link, so it needs no per-instance link
  props; `configure` stays as it is for the docs site. `selected` takes one ref, an array or
  none and is passed on as an array. A Vue or React page sets the properties; no wrapper.
- **D471.** The input is what `metaspec docs build` writes, at build time: `data["scene-N"]` of
  `<out>/<pack>/pages/<id>.json`, a `metaspec-scene/1` or a `GraphSwitchData`, and
  `presentation` of `site.json`. No layout in the page, no WASM, no new verb.
- **D472.** The shadow root's one style sheet is `styles.css` and `palette.css` with `:root` as
  `:host`. `src/palette.css` is a copy of `fixtures/expected/site/palette.css`, compared byte for
  byte by a test, and ships as `dist/palette.css`. The dark selectors stay as they are and do not
  reach into the shadow root; theming is `story:graph-theme-tokens`.
- **D473.** `ICONS` (`src/icons.ts`) is the table of `crates/metaspec-layout/src/icons.rs`, with
  the sha256 of that file; a test rewrites or compares it. The element draws with it where the
  presentation names no icon, so a page without `site.json` still draws metaspec's icons.
- **D474.** esbuild bundles the element with React (production, minified) into one file,
  `dist/element.js`, which a page loads with no bundler; `sideEffects` names it, so a
  consumer's bundler keeps its `customElements.define`. A React page that uses it carries a
  second React; the element's root is its own.
- **D475.** The ids of an element's drawing come from its view id (D510), not from a prefix per
  element: two embeds of one scene carry the same ids, each in its own shadow root, where every
  reference resolves. A removal unmounts the root after the task, a move keeps it; a property set
  before the element was defined is taken when it upgrades.
- **D476.** The package's version is the workspace version (`scripts/ui-version.sh check`, in
  `check:scripts` and the `version` job of `release.yml`; `sync` rewrites it and the two exact
  pins). `publish-ui.yml` runs `npm publish --dry-run` with no token on a pull request; the
  publish job runs on a version tag only, in the protected environment `npm`, after the pack
  job. The first real publish waits for the owner's word; whether the npm scope `@beyond10x` is
  held is not established here.
- **D477.** The shadow sheet starts with a `:host` rule (`HOST_RESET`) that resets the text
  properties an ancestor passes on by inheritance: `direction: ltr; letter-spacing: normal;
  word-spacing: normal; text-transform: none; font-style: normal; font-variant: normal;
  line-height: normal; text-align: start`, and with them the rest of that class, which also moves
  or widens a label metaspec measured: `writing-mode`, `font-weight`, `font-stretch`,
  `font-kerning`, `font-feature-settings`, `font-variation-settings`, `font-size-adjust`,
  `text-indent`, `text-shadow`, `white-space`, `word-break`, `-webkit-text-stroke-width`. A
  right-to-left page or a styled container leaves the drawing's text as on a plain page.
  `font-family` and `font-size` are not reset: the drawing sets both, and the page's font
  variables (`--b10x-font-sans`) are meant to reach it.
- **D478.** `scene` takes an object or its JSON text, set as a property or as the attribute
  `scene` (observed); so do `presentation` and `selected`. A scene is a `metaspec-scene/1` whose
  top-level fields have their types (`readScene`), or a `GraphSwitchData` of two; a presentation
  has `blocks`, `groups`, `icons` and `vocabulary` (`readPresentation`). Input that is neither
  draws nothing, never throws, and dispatches `metaspec-error` (bubbling, composed) with
  `{reason}`; a scene of the right shape that still fails to draw is caught by an error boundary
  and is the same event. A `selected` that is no ref is the event too, and the drawing shows none
  selected.
- **D479.** The publish job needs the job `allowed`, which runs only when the repository variable
  `METASPEC_UI_PUBLISH` is `yes`; a job whose need was skipped is skipped. So a version tag
  publishes only with that variable, the protected environment `npm` and its token `NPM_TOKEN`,
  the owner's three settings (`web/ui/README.md`, "Publishing"); until then a tag publishes
  nothing and creates no environment. `scripts/publish-ui.test.sh` compares the triggers, the
  jobs and each `if:` whole and runs itself on nine mutants of the workflow (an added
  `workflow_dispatch`, an `||` in a condition, a dropped need), each of which it must refuse.
- `scripts/check-ui-package.sh` reads `npm pack --json` of npm 10 (a list) and of npm 11 and
  later (an object by package name) through `scripts/ui-pack-files.mjs`, and typechecks the
  README's React form against the tarball's types (`React.JSX.IntrinsicElements` of
  `<metaspec-graph>`, declared by `element.tsx`). `react` and `react-dom` are optional peers
  (`peerDependenciesMeta`), since the element bundles its own React. The README's plain HTML page
  loads `dist/element.js` by its path; a bare import needs an import map or a bundler.
- Tests on hand-written scenes of invented words (`web/ui/test/element.test.tsx`,
  `web/ui/test/embed-assets.test.tsx`, `scripts/ui-version.test.sh`,
  `scripts/publish-ui.test.sh`, `scripts/check-ui-package.test.sh`); `scripts/check-ui-package.sh`
  packs the tarball and bundles it in a scratch consumer under `target/ui-consumer`; the UX lane
  draws the element under hostile global `svg` rules, under an ancestor that sets every text
  property of D477, and as the README's plain HTML page from the README's own text
  (`web/site/e2e/element.spec.ts`). Adversary cases: `web/ui/test/element-adversary.test.tsx`,
  `web/ui/test/element-jsx.test.tsx`, `web/site/e2e/element-adversary.spec.ts`,
  `scripts/publish-ui-adversary.test.sh`.

## Decided: inactive parts are dimmed with their links (2026-11-30)

`story:graph-inactive-parts`: a host page that draws a running system with `GraphView` marks the
parts that are not running, and the drawing dims them and their links without a new layout.

- **D530.** `GraphView` and `GraphSwitch` take `inactive`, a list of part ids (`InactiveProps` in
  `web/ui/src/types.ts`). It needs no live store and is no field of the document. Absent or empty,
  the view draws as before, byte for byte; the docs site sets none, so every committed page draws
  as before.
- **D531.** A box is dimmed when its own id is named: a part's box, a collapsed region's box, a
  container. A ghost is never dimmed. A part drawn in two boxes with one id dims both. The children
  of a dimmed container are not dimmed.
- **D532.** A group box (`members`, or `collapsed.members`) is dimmed only when every part it stands
  for is named, never by one of them.
- **D533.** An edge and a hub badge follow their end boxes: dimmed when the box at `from` or at `to`
  is dimmed, once when both are. The ids a rolled-up edge or badge stands for (`links`) are not
  read, so a region with one inactive part inside dims neither its box nor its edges.
- **D534.** An id no box draws (an unknown id, a part inside a collapsed region) and a ghost's id
  are ignored and not counted. `inactiveParts(scene, inactive)` (`web/ui/src/inactive.ts`, exported)
  derives the dimmed boxes, edges and badges on each render; it writes neither the scene nor the
  list.
- **D535.** A dimmed group carries `sa-scene__box--inactive`, `sa-scene__edge--inactive` or
  `sa-scene__badge--inactive`; one rule sets `opacity: var(--sa-inactive-opacity, 0.7)` on the
  three and nothing else, so nothing moves or changes size (the default: D540).
- **D536.** A dimmed group also carries `data-inactive="true"`, and its `<title>` ends in a line
  `inactive`, so the state does not rest on the colour alone.
- **D537.** The live strip (D443) and the finding marks of a dimmed part stay at full strength:
  they lie in layers of their own, outside the box group. In select mode a dimmed part stays a
  button that emits its selection, with its `aria-pressed` and no `aria-disabled`.
- **D538.** A matrix ignores `inactive` and draws no dimming, as it draws no live state.
- **D539.** The whole drawing re-renders when `inactive` changes. A toggle writes only the class,
  `data-inactive` and `<title>` of the groups of that part and of the edges and badges at it; a new
  list with the same ids writes nothing.
- **D540.** A dimmed part stays readable and operable: it is still a link or a button (D537), so
  the contrast rules of the palette hold for it. The whole group is dimmed, at a default high
  enough for that: at `0.7` on the committed palette, text on its dimmed fill or on the page keeps
  at least 5.72:1 (light) and 6.30:1 (dark), the selected stroke at least 3.11:1 and 4.52:1. A
  second rule sets `opacity: 1` on the three classes at `:focus-visible`, so the focus ring keeps
  its full contrast (6.70:1 and 10.48:1). Chosen over dimming only fills, strokes and lines
  because it needs the least CSS: one value and one rule. 0.4 put text at 2.35:1 and the ring at
  1.96:1. The title line still says `inactive` (D536).
- **D541.** Every group drawn for a dimmed edge is dimmed, the pill of a marked direct edge in the
  layer of the marks (D366) too. That pill is matched by the edge's place in the scene, the index
  `inactiveParts` names, never by its place among the marked edges.
- **D542.** `inactive:css` asserts the default of the rule by D540's figures (text 4.5:1, selected
  stroke 3:1, both themes, on the committed palette) and the `:focus-visible` rule, so a default of
  0 or 0.4 fails.
- Tests on stub scenes: `web/ui/test/inactive.test.tsx`, rows `inactive:*`; `inactive:no-layout`
  also renders every committed scene of `fixtures/expected/site` with and without `inactive`;
  `inactive:direct-pill` names each part of every scene of `fixtures/expected/route-direct` in
  turn. Adversary cases `web/ui/test/inactive-adversary.test.tsx`.

## Decided: inactive dimming reaches nested drawings and the embed element (2026-11-30)

`story:inactive-nested`: D530 to D542 dimmed only the top-level drawing. The boxes and edges of an
expanded nested drawing, the expand buttons and `<metaspec-graph>` were left out.

- **D600.** The one flat list `inactive` names parts at any depth by id. `inactiveParts` runs on
  each nested document on its own, on its boxes, edges and badges (its parameter is
  `Pick<Scene, 'boxes' | 'edges' | 'badges'>`, which a `SceneNested` is); D531 to D534 hold inside
  it as outside. A nested id equal to an outer id dims both, as D531 does for two boxes with one id.
- **D601.** A dimmed part does not dim its open nested drawing as a whole: the drawing follows its
  own ids, as D531 leaves a container's children undimmed. The room and every group of the drawing
  carry no `--inactive` unless the list names them.
- **D602.** The expand button of a dimmed part takes `sa-scene__expand--inactive`,
  `data-inactive="true"` and a last title line `inactive` (D536). It stays a button with its tab
  stop, `aria-expanded` and no `aria-disabled`, and opens and closes its drawing by click, Enter
  and Space (D537). The dim rule and the `:focus-visible` rule of D540 list the class, so it takes
  `--sa-inactive-opacity` and full opacity while focused. At 0.7 on the committed palette its sign
  (`--sa-fg` on its `--sa-bg` square, dimmed over a dimmed fill, the band or the page) keeps at
  least 6.57:1 (light) and 7.82:1 (dark). A nested `NestLayer` takes the dimmed set of its own
  drawing.
- **D603.** Edges and badges inside a nested drawing follow their end boxes there (D533); an edge
  to the nesting part is a top-level edge and follows that part's box.
- **D604.** `<metaspec-graph>` takes `inactive` as a property (a list of strings) and as an
  attribute (its JSON text), read by `readInactive` beside `readSelected`; `null`, `undefined` and
  no attribute are none. Any other value is `metaspec-error` with its reason (`inactive is not
  JSON: ...`, `inactive is not a list of part ids`) and dims nothing; it is not in `#refused`, so
  the scene and every other input are still drawn. It passes on to `GraphView` and `GraphSwitch`
  with the select props.
- **D605.** `inactive` joins `INPUTS` (so a value set before the element was upgraded is taken,
  over the attribute in the markup too, by D608) and `observedAttributes`, now `scene`, `presentation`, `selected`, `inactive`, `follow`,
  `min-label-px`; the pin in `element.test.tsx` moved with it. `MetaspecGraphProps` has
  `inactive`.
- **D606.** With `inactive` absent or empty every drawing is byte for byte as before, nested ones
  included: the digests of the committed nest scenes expanded at every depth in both modes, and of
  every committed scene of `fixtures/expected/site`, 93 in all, are equal before and after this
  story. No committed file moved.
- **D607.** The element reads an attribute only when its text changes, for every input alike
  (`scene`, `presentation`, `selected`, `inactive`, `follow`, `min-label-px`):
  `attributeChangedCallback` returns when the old and the new text are equal. Writing the same text
  again after a property write changes nothing; the property's value stays drawn. A page that
  wants the attribute's value back writes the property, or removes the attribute and writes it
  again.
- **D608.** An input set both as an own property and as an attribute in the markup before the
  element is upgraded is taken from the property, for every input of the upgrade loop (`scene`,
  `presentation`, `selected`, `inactive`, `follow`, `minLabelPx`, `theme`). The upgrade runs the
  attribute callbacks before `connectedCallback`, and a setter call there would write the own
  property that hides the setter; so `attributeChangedCallback` reads no attribute of an input
  whose own property is still there, and `connectedCallback` takes the property through the
  setter. `theme` is no observed attribute; its setter writes the attribute, so the property wins
  there as well.
- **D609.** The other nine adversary cases of `web/ui/test/inactive-nested-adversary.test.tsx`
  stay as written.
- Tests on stub scenes: rows `inactive:nested-*` in `web/ui/test/inactive.test.tsx`
  (`inactive:nested-no-layout` expands every committed scene of `fixtures/expected/nests`),
  `inactive:element*` in `web/ui/test/element.test.tsx`, and row 15 of
  `web/ui/test/determinism.test.tsx`. Adversary cases
  `web/ui/test/inactive-nested-adversary.test.tsx`; `adv:attr-after-prop-every` (D607) and
  `adv:upgrade-both`, `adv:upgrade-both-selected` and `adv:upgrade-both-every` (D608) cover each
  input.

## Decided: paired views (2026-11-30)

`story:graph-paired-layers`: a host draws two views of one system side by side (a design and its
deployment, say) and pairs their parts by id, so a selection in one view marks its pairs in the
other.

- **D480.** The pairing is one pure function of `web/ui`, `pairSelection(pairs, side, selection)`
  (`web/ui/src/pair.ts`, exported with the types `Pairs` and `Side` from the package's main entry
  and from its `./element` entry, D486). It takes a selection or a list of them and returns the `SelectionRef[]` for the other
  view's `selected`. It imports only the types `Selection` and `SelectionRef` of `types.ts` and
  touches no DOM; no component calls it. Layout stays the host's: there is no paired component and
  no two-document scene.
- **D481.** The host builds the pairs from its own data: `[id in view a, id in view b]`, many to
  many. metaspec does not read a pack's translation file or any other source of pairs. The sides
  are `a` and `b`, neutral words.
- **D482.** A part id in a pair on the selecting side pairs with each id across, in the order of
  the pairs. A part id that no pair names on that side pairs with the same id, so two views of one
  document pair without a map. A pair for an id replaces that identity: `[d1, u1]` maps `d1` to
  `u1` only.
- **D483.** A link pairs with the same link id only. A link id is built from part ids, and
  deriving one from a pair of parts would be a guess. A rolled-up edge or badge pairs its own id and
  each of its `links`; a group box its own id and each of its `members`.
- **D484.** The result holds each ref once, in the order of the selections and then of the pairs.
  A ref that names no box of the other view (absent, or inside a collapsed region) marks nothing
  there and raises no error; there is no roll-up to the region.
- **D485.** Deselecting is the host's: metaspec emits no deselect event. Setting `selected` emits
  no event, so the two listeners below cannot call each other.
- **D486.** `pairSelection`, `Pairs` and `Side` are also exported from the `./element` entry
  (`dist/element.js`, the one file a plain page loads), and the recipe below and the README import
  the function from `@beyond10x/metaspec-ui/element`. The main entry reaches React, which ships
  CommonJS only, so a page with no bundler cannot import it; this replaces the story's first
  reason (P1) for the main entry, that a page could tree-shake the helper out of it.
  `scripts/check-ui-package.sh` bundles and typechecks a consumer that imports `pairSelection`
  from `@beyond10x/metaspec-ui/element` out of the tarball, and fails when the tarball's
  `dist/element.js` does not export it.
- **D487.** A side other than `'a'` or `'b'` throws a `TypeError` that names the side. A plain-JS
  host could pass the name of its element (`'left'`); reading every other word as `'b'` would
  pair the wrong way without a sign.
- **D488.** No selection, `null` (what the element's `selected` holds after a deselect), pairs
  with `[]`; the signature takes `null`.
- **D489.** `web/ui/README.md` names `pairSelection` in its components section, with the recipe of
  the two listeners below.

The host recipe, with two `<metaspec-graph>` elements (`left` is view `a`, `right` view `b`):

```js
import {pairSelection} from '@beyond10x/metaspec-ui/element';
const pairs = [['zz_d1', 'zz_u1'], ['zz_d2', 'zz_u1']];
left.addEventListener('metaspec-select', (e) => {
  left.selected = e.detail;
  right.selected = pairSelection(pairs, 'a', e.detail);
});
right.addEventListener('metaspec-select', (e) => {
  right.selected = e.detail;
  left.selected = pairSelection(pairs, 'b', e.detail);
});
```

With React, two `GraphView`s in `interaction="select"` share one state the same way, through
`onSelect` and `selected`. Tests: `web/ui/test/pair.test.tsx` on invented ids: the function, two
`GraphView`s in one React host, and two `<metaspec-graph>` elements with the listeners above;
`web/ui/test/pair-adversary.test.tsx`: ids named on one side only, empty and `Object.prototype`
ids, a wrong side, `null`, the attribute path, and the recipe's import read against what a page
loading only `dist/element.js` can load.

## Decided: the embedded graph draws the same bytes (2026-11-30)

`story:graph-deterministic-embed`: the same input gives the same SVG bytes in the embedded
component, so a host can compare a drawing with a stored one (gap 10 of the operator console's
list). The coordinator took the scoper's defaults D1 to D7.

- **D510.** The id prefix of a drawing is `v-` and the view's key with `/` as `.` (`viewPrefix`,
  `web/ui/src/anchor.ts`), the static page's `view_prefix` (`crates/metaspec-layout/src/svg.rs`).
  `GraphView` calls no `useId`, and the element sets no `identifierPrefix` and counts no
  instances, so neither mount order nor an element made and dropped reaches the bytes; a switch
  that remounts its view draws the same ids again. One drawing per view id per document scope,
  unless `idPrefix` is set (D517). Ids are scoped by the shadow root in the
  element and by the page on the docs site, which draws each view once: on every committed page
  of both fixture packs no id occurs twice and every `aria-labelledby` and `url(#…)` resolves,
  with each switch on either view. That `url(#…)` and `aria-labelledby` resolve inside a shadow
  root is shown in Chromium only.
- **D511.** The unit of the same bytes is the `outerHTML` of each `svg.sa-scene`, not the shadow
  root's `innerHTML`: the frame around it becomes a focusable region when it scrolls (its width
  is the host's), and the svg does not change with it.
- **D512.** The element has `updateComplete`, a promise that settles once its last render is in
  the DOM (a layout effect beside the drawing, which draws nothing) and one microtask after it;
  with no render pending it settles at once, and a render a removal dropped is settled with the
  unmount. A reader's click (expand, switch) is flushed by React before that microtask. No
  `toSVG()` and no `flushSync`.
- **D513.** A nested drawing's ids take `n<i>` per level after the drawing's prefix and `-`, with
  no further `-` (its marker `v-<key>-n0arrow`, one level down `v-<key>-n0n1arrow`, before
  `<prefix>-n0-arrow`). So the part of every id after its last `-` holds none, and two views
  never share an id, as `a` and `a-n0` would.
- **D514.** The expanded parts and the shown view of a switch stay state of the element; neither
  is a property. The same clicks give the same bytes, and expanding and collapsing a part gives
  the bytes of never expanding it. Setting them from outside is a story of its own.
- **D515.** The element has no live input; the rows about live events run on `GraphView` with a
  store (story:graph-live-state). The same events give the same bytes, an older `at` that
  arrives later changes nothing, and events one by one equal a fresh view of the final state; no
  `at` is drawn.
- **D516.** The static writer is not changed and is not compared with the component's bytes
  beyond the id scheme. Raw and rounded attributes stay as they are: the output is
  deterministic, and a change would rewrite the docs site's markup.
- **D517.** `GraphView` takes an optional `idPrefix`, and `GraphSwitch` passes it to the view it
  shows. Without it the prefix is `viewPrefix(view.id)` as D510 says, so the docs site and the
  element draw the same bytes as before. A host that draws one view twice in one document scope (a
  stored and a current drawing side by side) gives one of them its own `idPrefix`; the nested
  drawings' ids follow it as in D513. The figure's anchor `view-<key>` (and a switch's anchor of
  its other view) is a link target of the docs site and keeps the view key.
- **D518.** `updateComplete` settles only after the frame measurements have run for the last
  render: the scroll region's (`useScrollRegion`) and the viewport's (`useViewport`, D520 to D529:
  whether the frame has a width, and with it the world group, the toolbar and the open height). So
  the whole shadow root, not only the svg, is what the inputs set so far draw: a frame that scrolls
  is a region when it settles, and a frame with a width is a viewport, with no later change. Both
  measurements run in layout effects, whose updates React commits before the commit that drew the
  frame returns, and so before the microtask that settles `updateComplete`. A later change of the
  host's width (a `ResizeObserver` callback) is no input and may still change the frame.
- **D519.** The test headers cite D510 to D519; the adversary's case of two `GraphView`s of one
  view id in one React page sets `idPrefix` on one of the two drawings.
- The docs site's React markup changes in its ids only (`sa-g` and React's id, `sa-g_r_0_-t`,
  become `v-<key>-t`, and the nested markers as in D513); the committed site
  `fixtures/expected/site` holds no React markup and does not change. The normalising step
  `norm()` of `web/ui/test/select-out.test.tsx`, and the same in
  `web/ui/test/live-state.test.tsx` and `web/ui/test/inactive.test.tsx`, are gone.
- Tests: `web/ui/test/determinism.test.tsx` (rows 1 to 13 of the story, on hand-written scenes of
  invented words and on every committed page, and row 14 for D517: one view drawn twice in one
  page, one with `idPrefix`, nested and switched), the rewritten row of
  `web/ui/test/element.test.tsx` (two embeds of one scene: the same ids, each resolved in its own
  root), and in the UX lane `web/site/e2e/determinism.spec.ts` (a second page load, elements made
  before the first mount, references inside nested shadow roots, a narrow and a wide host).
  Adversary cases: `web/ui/test/determinism-adversary.test.tsx`.

## Decided: two variants of a document (2026-11-30)

`story:graph-variant-diff`: the operator console draws two variants of a running system's
architecture, and only what differs is marked (gap 7 of the consumer's list of 2026-11-30). The
decisions A to K of the story, each its default, accepted by the coordinator.

- **D490.** A verb at build time in Rust, `metaspec diff [NAME | --manifest FILE] --pack DIR BASE
  OTHER [--out FILE] [--deadline SECONDS]` (`--extends` and `--base-pack` as for `score`). BASE and
  OTHER are `parts-links/1` documents of the one pack, relative to DIR. Each is checked by the
  pack's tool and laid out as `metaspec render` lays it out (`views_of_checked`, `layout_nesting`
  with the document's digest, the findings with `nest_unknown`). It writes `metaspec-diff/1`
  (`schema/metaspec-diff-1.schema.json`) to `--out` or stdout: `pack`, `base` and `other`
  (`document`, `digest`), `summary`, `changes` and `scenes` (`base`, `other`). Exit 0 when written;
  1 when the pack is refused or a check did not answer (`not_trusted`, `no_tool` and the others, as
  `score`: the state is printed and nothing is written), and when `--out` cannot be written
  (D547); 2 on bad usage, a document outside the
  pack, and a file of no `parts-links/1` class. No `docs build` flag and no layout in the browser.
- **D491.** The marks live in the scenes the verb writes (B): the base scenes mark what was
  `removed`, `changed` or is `inside`, the other scenes what was `added`, `changed` or is `inside`
  (D: a removed part is marked on the base, no ghost on the other, so neither layout changes).
- **D492.** A part that nests a document on both sides, with two digests, is compared by the
  graphs of the two documents (C, I): an inner part that differs is an entry with the path of the
  nesting parts before its id, and each nesting part above it is `inside`. Two digests whose
  documents read as equal graphs are no change. A graph is compared by its parts and links only;
  its path, name, top-level markers and sequences are not. A digest no document has on either side,
  a chain that closes (a digest already on the chain of its side) and a part at the depth cap
  (`nests::MAX_DEPTH`, as the drawing) are compared by the text of the digest: a different text is
  `changed` with the nesting field.
- **D493.** Identity and fields: a. a part by its id; b. a link by its id as it is (H), so a renamed
  link is `removed` plus `added` (repeats of one text: D543); c. a field by its value: a marked place is its value and its
  `vary` is not compared (E). `fields` of a `changed` entry are the names that differ, sorted:
  the part's or link's field keys, `block` for the block word, `border` for a part on the border of
  one side only, `added_by` for a link. The field that holds the two digests is left out when the
  documents are compared by their graphs. A part whose own fields differ is `changed` even when
  its document differs too; its inner entries follow it.
- **D494.** `changes` are in this order: the parts of the base in its order (each `removed`,
  `changed` or `inside`, a nesting part's inner entries right after it), then the parts only the
  other has in its order, then the links the same way. `summary` counts the entries of each change;
  a document against itself has no entry and four zeros. Two runs write the same bytes.
- **D495.** `change` is an optional key of a box, an edge and a badge of `metaspec-scene/1`
  (`$defs/change`, `added`, `removed`, `changed`, `inside`), inside version 1 as `hub`, `focus` and
  `nested` were added; nested boxes, edges and badges take it through the same items. It is set
  after layout (`metaspec_layout::diff::mark`, as `Scene::link_focus` sets `focus`), so no box
  moves, and is skipped when absent: every committed scene, the docs site and every page keep
  their bytes. `diff::unmark` drops it; a marked scene without it equals the unmarked one byte for
  byte.
- **D496.** A box that stands for several parts (G): a collapsed region's box takes the change of
  its own part, else `inside` when a part in the region (through `in`, at any depth) or a link
  between two of its parts differs; a group's box takes the change all its members share, else
  `inside`. An edge or a badge that stands for several links (`links`) takes the change they all
  share, else `inside`. A ghost is never marked.
- **D497.** No marks in a matrix scene and none in the static SVG (`svg.rs`) (F): `changes` still
  names them. Search variants (patches of `metaspec-result/1`) are out of scope (J).
- **D498.** `GraphView` draws a `change` on a box, an edge and a badge, at the top level and in a
  nested drawing: a class `sa-scene__<box|edge|badge>--<new|removed|changed|inside>` (an added
  part or link is `--new`: `sa-scene__edge--added` is a link a refs field added), the attribute
  `data-change` with the word, a last line of its `<title>` (`added in this variant`, `removed in
  this variant`, `changed in this variant`, `changed inside`), and on a box one outline rect
  `sa-scene__change` 6 px outside its body. The `<desc>` says how many differ. Solid, thick, dashed
  and dotted lines tell the four apart without colour; the colours are `--sa-change-added`,
  `--sa-change-removed`, `--sa-change-changed` and `--sa-change-inside`, falling back to
  `--sa-link`, `--sa-finding` and `--sa-muted`. No coordinate of a box, an edge or a pill changes;
  select and live layers work on a changed box as on any other. `<metaspec-graph>` draws it in its
  shadow root.
- **D499.** Tests on hand-built graphs of invented words with stub digests
  (`crates/metaspec-core/tests/cases/diff.rs`, `crates/metaspec-layout/tests/cases/diff.rs`), on the
  two packs of `fixtures/nests/` and on a copy of each in the target directory with a variant of the
  nested document beside it (`crates/metaspec/tests/diff/`), and on stub scenes and every committed
  scene (`web/ui/test/variant-diff.test.tsx`). That a scene without `change` draws as before is
  held by `web/ui/test/variant-diff.scenes.sha256`, the digest of `GraphView`'s markup of every
  committed scene with each nested drawing shown, written on the commit before this story;
  `METASPEC_BLESS=1` rewrites it, and its diff is part of the review of a change of the markup. No
  fixture pack changes. K: the story depends on `story:graph-nested-expand` for the nesting.

Adversary pass 1 on the story, accepted by the coordinator:

- **D543.** Repeats of one link text (`<from>-><to>:<carries>`, the second and later with `#<n>`,
  from refs records or repeated `links`) are paired first by equal fields (`fields` and
  `added_by`): a repeat with an equal repeat of the same id, then with the first equal one left in
  the other document's order. The rest pair by their order among the repeats, the same `#<n>`, so a
  `changed` pair has one id in both documents and each scene marks its own edge (D496); a repeat
  left without one is `removed` or `added`. Swapping two repeats is no change
  (`crates/metaspec-core/src/diff.rs`, `pair_links`).
- **D544.** Only the field the class's `nests.field` names is left out as the nesting field when
  the two documents are compared by their graphs; a graph read carries that name
  (`Graph::nests_field`, not written in `metaspec-graph/1`: the class names it). Another field
  holding the same digest text counts as a field change.
- **D545.** A `change` word outside `added`, `removed`, `changed` and `inside` (a scene of another
  writer or release) draws as no change in `GraphView`: no class, no `data-change`, no title line,
  no outline and not counted in the `<desc>`; the markup equals the scene's without `change`.
- **D546.** The drawing's `<desc>` counts every marked box, edge and badge of the scene, those of
  nested drawings included, whether a nested drawing is shown or not.
- **D547.** D490's exit list names an `--out` that cannot be written: exit 1, its path and the
  error on stderr, nothing on stdout (`crates/metaspec/src/diff.rs`), as the code does.

## Decided: a wide graph fits, zooms, pans and follows one part (2026-11-30)

`story:graph-viewport`: a consumer found that a graph wider than its frame only scrolls sideways,
and that the packs' own renderers open their pages at 24 to 31 % zoom, which its owner called
unreadable (gap 8 of the embed consumer: 40 and more parts readable, with pan and zoom, labels
at least 12 px on screen). The coordinator accepted the scoper's defaults D1 to D10 of the story.

- **D520.** The floor of the zoom is the scale at which 11 px text (box lines, edge labels, band
  titles, a child's label) draws at `minLabelPx`, a prop of `GraphView` and `GraphSwitch` and the
  attribute `min-label-px` of `<metaspec-graph>`: 12 by default, so 12/11 = 1.091. A drawing
  opens at max(floor, min(fit, 1)), fit being the frame's width over the scene's; zoom out stops
  at the floor. `minLabelPx` 0 turns the floor off; the least scale is then the open one. A
  finding mark and the live strip (10 px) do not count: counting them would put the floor at 1.2.
  A `min-label-px` that is no number of 0 or more is `metaspec-error`, and the default holds;
  its text is trimmed first, and an empty or blank one is no number (D552).
- **D521.** ctrl or meta and the wheel (and a trackpad's pinch, which the browser sends so)
  zoom about the pointer, by 1.25 per 100 of `deltaY`; shift and the wheel pan sideways; a plain
  wheel is the page's and scrolls it. A drag of one pointer pans by its length, once it moved
  4 px; two pointers zoom by the ratio of their distances about the point between them. A click
  that ends a drag or a pinch selects and opens nothing; a click of a key is never one (D548).
  The frame has `touch-action: none`, so
  one finger pans the drawing; the reader scrolls the page by touching outside it.
- **D522.** Zoom and pan change one transform, `translate(x y) scale(s)` of the world group
  `g.sa-scene__world` that holds everything drawn (the title and description stay on the svg);
  the viewport (`web/ui/src/viewport.ts`) writes it through a ref, so a wheel tick or a key
  renders nothing and changes no other element. At least 64 px of the scene stay in the frame
  (in a frame smaller than that, the frame stays filled, D553).
  The frame (`sa-graph__frame--view`) clips, `overflow: clip`, and never scrolls; the svg fills
  it. No layout runs in the page.
- **D523.** The stops of a drawing (`web/ui/src/stops.ts`): in select mode each part box (not a
  ghost, not a section container `side:`), each edge at its pill and each badge; in navigate
  mode each box that is a link and each finding mark; in both the expand button of each part that
  nests a document. Above 12 stops the drawing is one stop of the Tab key (the focused stop has
  tabindex 0, the others -1) and the arrows move to the nearest stop in their direction (scored
  by the distance along it plus twice the distance across), with no wrap; Home and End go to the
  first and last stop in reading order (top to bottom, then left to right). At 12 or fewer every
  stop keeps tabindex 0 and the arrows still move. A stop reached by the keyboard is panned into
  view with 16 px around it; one a pointer presses is not moved, touch included, whose focus
  follows its pointerup: the press counts until its click or the next press (D549). Enter and
  Space do what they did.
- **D524.** The toolbar (`web/ui/src/ViewportTools.tsx`) stands above the frame: three native
  buttons, Zoom in, Zoom out and Fit, which do what `+` (or `=`), `-` (or `_`) and `0` do with
  the focus in the frame; Fit returns to the open scale, not panned. Zoom out is off at the
  floor and zoom in at the largest scale (`aria-disabled="true"`, D550), set by the viewport
  without a render. A key with
  ctrl, meta or alt is the browser's. A drawing with no stop makes its frame the one stop, a
  region named after the view, whose arrows pan it by 40 px.
- **D525.** Following parts keeps the boxes that stand for them (their own, or a group whose
  `members` hold one), every edge and badge with one of those boxes at an end, the boxes at the
  other ends, and the container of each kept box up to the top; a rolled-up edge follows its end
  boxes only, not the links it stands for (`neighbourhood`, `web/ui/src/follow.ts`). A selection
  that no drawn box stands for dims nothing (D551). The element
  follows the parts its host selected when `follow` is set (a boolean attribute, or the
  property); `selected` stays the host's. The docs site has a fourth button, Follow, a toggle
  with `aria-pressed`: while on, the drawing is in select mode with a selection of its own (no
  box is a link), and a caption under it names the part followed with a link "open its page" to
  its focus page (a region: "open its view"). Off, the drawing is as before.
- **D526.** What following leaves out has the class `sa-scene__box--dim`,
  `sa-scene__edge--dim` or `sa-scene__badge--dim` and the opacity `--sa-follow-dim` (0.35); no
  title line. It is not the dim of `story:graph-inactive-parts`. Finding marks and live strips
  are not dimmed.
- **D527.** The largest scale is 4; a button or key step is 1.25. A switch of `GraphSwitch`
  draws the other view afresh (its key), fitted again: the two views differ.
- **D528.** Before its first effect (a server render, the first render of a hydrated page) a
  drawing is drawn as before: the svg at the scene's size with its `viewBox`, no world group, no
  toolbar, every stop tabindex 0. While its frame has no width (jsdom, a hidden tab) the svg
  keeps its size and there is no world group and no toolbar. The stops of D523 apply once the
  drawing is mounted, also before its frame has a width (D554); the viewport once it has one,
  which a resize observer notices. So the committed site `fixtures/expected/site`, the static
  page and every page without script keep their bytes and their tab order.
- **D529.** The frame's height is the scene's height times the open scale
  (`--sa-graph-open-height`, written by the viewport), at most 70 vh; a host sets
  `--sa-graph-height` to override both. When capped, the reader pans vertically too. The colours
  of the toolbar are variables of the palette, with no fallback, since `styles.css` writes no
  literal colour (D506).

The adversary's pass on the story found eight cases red (2026-11-30); the coordinator decided
D548 to D554 for them.

- **D548.** A click with `detail` 0 (a key such as Enter on a link, or assistive technology) is
  never swallowed, whatever drag came before it. The swallow a drag or a pinch sets ends after
  its pointerup, in the next task, when no click followed it (a touch pan sends none); a click
  or the next press ends it too (`web/ui/src/viewport.ts`).
- **D549.** A stop that a pointer press focuses, touch included, is not panned into view. The
  viewport remembers the press until its click or the next press, since a touch tap focuses
  with its compatibility mousedown after its pointerup; a drag, a pinch or a cancelled pointer
  is forgotten with its swallow (D548), as no click follows it. D523 says so.
- **D550.** Zoom in at the largest scale and Zoom out at the floor take `aria-disabled="true"`
  (removed again off the end) and ignore a press, instead of the native `disabled` of D524: a
  native disabled button drops the keyboard focus that pressed it to the page, so the next Tab
  started at the top of the page. The buttons keep their focus and their tab order; the
  viewport still writes the attribute without a render, and only when it changes.
- **D551.** A `follow` selection that no drawn box stands for (not a box's id, not in a group's
  or a region's `members`) dims nothing; with some ids drawn and some not, the drawn ones are
  followed. `neighbourhood` starts from the boxes that stand for the ids, never from a bare id.
  D525 says so.
- **D552.** `min-label-px` is trimmed before it is read; an empty or blank value is no number,
  so it is `metaspec-error` and the default holds, as D520 says for any value that is not a
  number of 0 or more. No attribute (or `null`, `undefined`) is the default with no error.
- **D553.** The pan bounds never cross: on each axis the part of the scene kept in the frame is
  the least of 64 px, the drawn scene and the frame, so in a frame lower (or narrower) than
  64 px every part of a zoomed scene can still be shown.
- **D554.** D528's text matches the code: the stops of D523 apply once the drawing is mounted,
  also before its frame has a width. Above 12 stops one of them is the tab stop and the arrows
  move between them from the first effect; at 12 or fewer every stop keeps tabindex 0 and the
  arrows move once the viewport is active. Only the viewport (the world group, the toolbar,
  panning a stop into view) waits for the width.
- Adversary cases: `web/ui/test/viewport-adversary.test.tsx`,
  `web/site/e2e/viewport-adversary.spec.ts`.
- Tests on hand-written scenes of invented words: `web/ui/test/viewport.test.tsx` (the frame's
  size stubbed; a MutationObserver and a React `Profiler` show that a zoom changes only the
  world group and renders nothing; a server render hydrates with no mismatch),
  `web/ui/test/roving.test.tsx`, `web/ui/test/follow.test.tsx`. The UX lane
  (`web/site/e2e/viewport.spec.ts`) opens the widest drawing of the committed docs site, found by
  scanning `fixtures/expected/site`, at 1440x900 and a stub of 45 parts in `<metaspec-graph>`
  900 px wide: no scrollbar, every label of 11 px or more at 11.99 px or more on screen, ctrl and
  the wheel, a drag, the keys, a pinch (Chromium touch events), follow, and axe-core in both
  themes.

## Decided: the host sets light or dark (2026-11-30)

`story:graph-theme-tokens`: a host page that embeds `<metaspec-graph>` sets light or dark from the
shared design tokens. The defaults of the story's decisions 1 to 10, but decision 5 (see D508).

- **D500.** The attribute and property `theme` of `<metaspec-graph>` picks the set of the palette:
  `dark`, or `light`. The page and live variables (`--sa-bg` to `--sa-link`, `--sa-live-<tone>`,
  `--sa-inactive-opacity`) set on the element itself override both sets: a rule of the page on
  `metaspec-graph`, or the element's `style`, comes from outside the shadow root and wins over
  its `:host` rules. `web/ui/README.md` lists the variables; `theme:contract-list` holds the list
  equal to those `styles.css` reads and `palette.css` sets.
- **D501.** `palette.css` stays the docs site's file, byte for byte (D472). The shadow sheet
  (`shadowCss`) writes its `:root` as `:host` and its `html[data-theme='dark']` as
  `:host([theme='dark'])`, so it holds neither `:root` nor `html[data-theme`. With no `theme`, or
  any value but `dark`, the element draws light, as before. It reads neither
  `prefers-color-scheme` nor the page's `data-theme`; this replaces the last sentence of D472.
- **D502.** `theme` redraws nothing: the getter reads the attribute, the setter writes it, and the
  attribute is not observed, so a change is a change of the cascade only. A `theme` a page set
  before the element was defined is taken when the element is attached, as `scene` is.
- **D503.** The five live tones are fields of `palette::Page` (`live_ok` to `live_idle`), per
  theme, so the contrast test of `palette.rs` holds them: each at least 3:1 on the page. The light
  set keeps the former fallbacks of `styles.css` but idle, which is the line colour `#6b7280`
  (the former `#9ca3af` was 2.54:1 on white); the dark set is `#4ade80`, `#60a5fa`, `#fbbf24`,
  `#f87171` and `#9ca3af`. `palette_css` writes them as `--sa-live-<tone>` in both sets and
  `styles.css` drops its fallbacks. `palette::css()` of the static page is unchanged: it draws no
  live state. The same test holds the link and finding colours at 3:1 on every fill.
- **D504.** With `theme` set, the element paints a backdrop of `--sa-bg`, on the host and on its
  mount box: the host is inline unless the page says otherwise, and an inline box paints nothing
  behind the block it holds (measured: on a black page the drawing lay on black). So the contrast
  of the drawing holds on a page of any colour. Without `theme` nothing is painted, as before.
- **D505.** `theme="dark"` sets `color-scheme: dark` on the host, so its scrollbars are dark.
- **D506.** `styles.css` writes no colour but the fallbacks of its three derived tokens
  (`--sa-card`, `--sa-edge`, `--sa-rule`); every other colour is a variable of the palette
  (`theme:no-literal`).
- **D507.** A variable set on an ancestor of the element is not read: the `:host` rules set every
  page variable on the element, which wins over what it would inherit. `--sa-graph-height` and the
  colours of a variant diff (`--sa-change-added`, `--sa-change-removed`, `--sa-change-changed`,
  `--sa-change-inside`) are no exception: like every other variable they are declared on `:host`,
  so a host sets them on the element itself. The README says so and
  `theme:ancestor-is-not-read` holds it.
- **D508.** The opacity of an inactive part stays D540's `var(--sa-inactive-opacity, 0.7)`, in
  both themes: decision 5's default of 0.4 is superseded, since 0.4 put text at 2.35:1. At 0.7 the
  figures of D540 hold in the dark set the element draws, which is the docs site's dark set.
- **D509.** No size variables and no JSON file of tokens. The fonts follow `--b10x-font-sans` and
  `--b10x-font-mono`; a wider font may overflow a box, since boxes are laid out at build time. A
  colour change moves no box (`theme:no-layout-change`).
- **D555.** `--sa-inactive-opacity: 0.7` is declared in the `:root` rule of `styles.css`, which the
  element writes as `:host`, so an ancestor's value does not reach the drawing, as the README and
  D507 say; the docs site keeps reading it from its own `:root`. The rule stays D540's
  `var(--sa-inactive-opacity, 0.7)`. Every variable the shadow sheet reads is declared on `:host`
  or by a colour class, but `--b10x-font-sans` and `--b10x-font-mono`, which follow the page
  (D509): `theme:host-declares-what-it-reads`, and `adv:host-sets-every-variable`,
  `adv:ancestor-opacity`.
- **D556.** `:host([theme])` sets `color-scheme: light`, ahead of the rule of D505, so a light
  element on a dark page keeps light scrollbars (D501): `theme:shadow-css`, `adv:light-scheme`.
  Without `theme` the element keeps the page's scheme, as before.
- **D557.** Each of the five dark live tones differs from its light tone. `theme:palette-contrast`
  asserts it per tone, so a dark tone set to the light one fails it (the adversary's mutant of
  `DARK.live_warn`, which passed the comparison of the whole set).
- **D558.** The CHANGELOG entry says that a site's `palette.css` is regenerated with this
  `styles.css`: the live tones have no fallbacks there any more, so with an older `palette.css` the
  live dots and pill borders lose their tones.
- Tests on stub scenes of invented words: `web/ui/test/theme.test.tsx` (rows `theme:attr`,
  `theme:upgrade`, `theme:no-rerender`, `theme:shadow-css`, `theme:host-declares-what-it-reads`,
  `theme:contract-list`, `theme:no-literal`), `crates/metaspec-layout/tests/cases/palette.rs`
  (`theme:palette-contrast`), and in the UX lane `web/site/e2e/element-theme.spec.ts` (the
  colours, layout, override, both limits, backdrop, two elements, the four states and axe, in a
  real browser). The four states (a live status, a selected part, a finding, an inactive part)
  are drawn there by the built package's `GraphView` and put in the element's shadow root, since
  the element takes no live store and no inactive list. Adversary cases
  `web/ui/test/theme-adversary.test.tsx`, `web/site/e2e/element-theme-adversary.spec.ts` and
  `crates/metaspec-layout/tests/cases/palette_adversary.rs`.

## Decided: a crate of graph predicates (2026-11-30)

`story:graph-predicates`: an adopter whose documents follow the parts and links of
`metaspec-graph/1` takes its graph checks from one crate instead of a private copy each.
The decisions D1 to D12 of the story, each taken on its default.

- **D580.** The crate is `metaspec-graph` (`crates/metaspec-graph`), named after the format. Its
  functions: `cycles` (P1), `reachable`, `reaching` and `path` (P2, P3), `layers` (P4),
  `project` (P5), `tree` (P6), `diff` (P7), and `nodes` and `edges`, what every one reads.
- **D581.** It does not depend on `metaspec-core`, which pulls a schema validator and five more
  libraries: it owns the three fields it reads (`Graph { parts: [Part { id }], links: [Link {
  from, to, carries }] }`, `Deserialize` only, no `deny_unknown_fields`, so a whole
  `metaspec-graph/1` document reads in) and depends on `serde` alone; `serde_json` only to test.
- **D582.** A node is a distinct part id. An edge is the triple (from, to, carries): parallel
  links with one triple are one edge, and a link with a missing field or an end that names no part
  is no edge. `diff` compares triples, never link ids, whose `#<n>` is positional.
- **D583.** `EdgeTypes` is `All` or `Only(set)`; an empty set follows no edge.
- **D584.** P5 is `project` (every node, the chosen edges) and `path(from, to, types)`. `cycles`,
  `reachable`, `reaching`, `path` and `tree` take the same `EdgeTypes`, and each equals its run on
  `project` with `All`. `layers` and `diff` read every type; for a subset they run on `project`.
- **D585.** P2's witness is `path`: of the shortest paths the least by its node ids, then by its
  types. A breadth-first search over adjacency sorted by (to, carries) finds it directly: the
  first edge to a node comes from the earliest node of the level before, which holds the least
  path. `reachable` and `reaching` include their start; an id that is no node reaches nothing.
- **D586.** P4 allows only the listed (from layer, to layer) pairs, one layer with itself only
  when listed. An edge with an unmapped end is no violation, and that end is named in `unmapped`.
- **D587.** P6 reads `from` as the parent (`Parent::From`) or `to` (`Parent::To`). A forest
  passes. The report names the cycles of the chosen types, the nodes with more than one distinct
  parent (sorted, each with its parents) and the roots, every node without a parent.
- **D588.** One order for every output (`order.rs`): ids by bytes, edges by (from, to, carries),
  paths in path order, each cycle sorted and the cycles by first member. Nodes are numbered in
  byte order, so the index sorts numbers. Sorted collections only: the crate's `clippy.toml`
  disallows `HashMap` and `HashSet`, which `task check:rust` runs. P1 is an iterative Tarjan,
  so no recursion meets the small stack of the Windows target.
- **D589.** The property cases use an inlined seeded generator (splitmix64; at most 16 nodes and
  40 links, 1 to 3 types, self-loops, parallel links, repeated part ids, dangling ends, missing
  fields) against naive oracles (closure and distance matrices, every shortest path listed), and
  every committed `fixtures/expected/<pack>/graphs/*.json` with its own types and each part's
  `block` as its layer. No new dependency (no `proptest`, `rand` or `petgraph`).
- **D590.** The crate stays `publish = false`; an adopter takes it by the git tag of a release
  (`crates/metaspec-graph/README.md`). Publishing it waits for the owner.
- **D591.** The workspace version stays 0.2.0; the release step moves it to 0.3.0, the first
  release with the crate.
- **D592.** `Graph`, `Part` and `Link` are `#[non_exhaustive]`, so a field added after 0.3.0 (a
  link id, a part's container) is no breaking change for an adopter. Their fields stay public
  to read; a value is made by the serde reading or by `Graph::new(parts, links)`,
  `Part::new(id)`, `Link::new(from, to, carries)` (all three set) and `Link::partial(from, to,
  carries)` (each an `Option<&str>`, for a link with a missing field). The tests and the README
  example build graphs only so.
- Tests: `crates/metaspec-graph/tests/` (one binary; rows 4 to 12 of the story), among them
  seven size cases, one per predicate, on 1,000 nodes and 20,000 edges in three shapes (random, a
  chain whose witness has 999 edges, one component), each answer under 5 s, the build untimed.

## Decided: wrap_width counts the rows of labels and the gaps (2026-11-30)

`story:rows-wrap-width-labels` of `epic:cloudspec-pack`: `wrap_width` did not bound a layered
`rows` scene whose width is made by a row of labels or by the gaps of the routes, a gap the cut of
D290 does not count. cloudspec 3819044, `architectures/groups.yaml`: a rows view
`collapse: { blocks: [architecture], groups: [{ block: edge }] }` with `wrap_width: 400` was
487 px (a row of 8 labels, 448 px with its gaps and margins, which the cut did not narrow); a
plain rows view with `wrap_width: 600` was 700 px (96 gaps for 31 links in its rows of boxes).

- **D560.** A row of labels that the sweeps and the pull-in (D265) leave past the bound stacks its
  pills on lines: its gaps are pulled in alone, then each pill, in the row's order, goes on the
  first line where it fits from the left margin, 10 px after the pill before it, its right edge
  within the bound less the margin; a pill that fits no line starts a new one. A row of labels
  within the bound, and every row of a view without `wrap_width`, keeps one line and its places.
- **D561.** Lines are one pill (18 px) and 4 px apart: a stacked row is 22 px higher per line
  after the first, and nothing else of the scene's height changes. An edge goes to its pill on
  its line; a gap passes the whole stacked row.
- **D562.** A pill keeps 10 px clear of each gap that crosses its row (8 px wide), as two items of
  a row of labels keep apart. A pill that fits a new line only over a gap is drawn at the left
  margin over it, within the bound.
- **D563.** After a first pass, a row of two boxes or more that is still past the bound (its
  boxes and the gaps of the links that cross it, after the pull-in) has its band cut once more:
  on a second pass the cut of that band counts in each row the links from a row above it to a
  row below it, each at the most room a gap can take in a row of boxes whatever the order
  (8 px and 10 px, and for two of them 8 px more: a gap beside a box at an end, 18 px). The other
  bands keep the cut of D290. At most two passes; the second's scene is drawn whether or not a
  row still passes, each band cut as D568 keeps it. The same input draws the same scene.
- **D564.** What may still pass the bound: one box, one label or one title wider than it (D290);
  a row of one box with more gaps than the bound holds, which no cut narrows; and a row of labels
  with more gaps than the bound holds (D569).
- **D565.** A view without `wrap_width`, a scene within its bound and a direct view take neither
  step: on cloudspec 3819044, with four rows views added to every class with views (the two above
  and the same two without the key), 721 of 722 pages are byte for byte as before; on the 722nd,
  `architecture/groups`, exactly the two scenes over their bound changed. The committed scenes,
  pages and site of the fixture packs do not change. A direct view (D361) has no row of labels and
  no gap, so its `wrap_width` was exact already.
- **D566.** cloudspec 3819044 `groups.yaml`: collapsed at 400, 487 to 400 px wide, 706 to 728 px
  high (one line more); plain at 600, 700 to 600 px wide, 14 to 16 rows, 1664 to 1900 px high;
  each scene with the boxes (id, width, height) of the view without the key. Row `width:labels`
  of `scripts/acceptance.d/cloudspec-width.sh` renders a scratch copy of `packs/cloudspec.yaml`
  with those four views; `packs/cloudspec.yaml` does not change.
- **D567.** The cases are `crates/metaspec-layout/tests/cases/wrap_width_labels.rs`: a row of
  twelve labels above a band of one box, a gap crossing a stacked row, the bound exactly met and
  one px less, a band cut again for its gaps, and a row whose two gaps lie at its ends, cut only
  when each counts 8 px more (D563); each under 0.2 s.

Adversary pass 1 on the story, accepted by the coordinator
(`crates/metaspec-layout/tests/cases/wrap_width_labels_adversary.rs`):

- **D568.** The second pass keeps a cut band only when its widest row with its gaps counted
  (D563) is narrower than that band was after the first pass (its widest row of boxes, after the
  pull-in); otherwise the band stays as the first pass drew it. A cut moves a box into a later row
  that the links of the boxes before it then cross: at `wrap_width` 292 a band of two boxes cut in
  two drew 566 px where the first pass was at most 358 px. So the second pass never widens the
  scene by a row of boxes.
- **D569.** D564 also lists a row of labels that holds the gaps of links crossing it from bands
  above and below (links that span three bands or more): between two rows of one box, 12 links
  that cross the row above it and 12 that cross the row below it put 24 gaps in it, 454 px at
  their tightest at `wrap_width` 400, while each row of boxes holds 12 and fits. No cut of one
  band narrows it; the scene is that row's width, and every row of boxes keeps within the bound.

## Decided: the metadata acceptance reads inherited KPI catalogues (2026-11-30)

`story:metadata-kpis-root`, filed from the fix round of `story:spec-quality-metadata`:
`scripts/acceptance.d/spec-quality-metadata.sh` read a pack's KPI catalogues and blocks from the
pack's own manifest and directory, while `metaspec quality spec` reads them from `kpis_root` and
`blocks_root`, the base pack's directory when a manifest that `extends` leaves the section out
(`pack::inherit`). No current pack extends another, so the two agreed.

- **D625.** The metadata acceptance resolves `blocks` and `kpis` each from the base manifest,
  read in the base directory, when it is given a base (`--extends`, `--base-pack`) and the
  extending manifest leaves the section out; `metaspec quality spec` of that pack gets the same
  two flags. A section the manifest writes is read from it as before, and without a base nothing
  changes: the five current packs have no `extends` and keep their rows (harbor and orchard
  compared row for row before and after).
- **D626.** The fixture is `fixtures/extends` (a base pack and a private pack that extends it),
  unchanged. The extending pack's manifest has no `blocks`, `kpis` or `tool`; its own directory
  holds a catalogue under `kpis/` that the manifest never names. The rows of the extending pack
  agree only when the names behind `metadata.kpis` are those of the base catalogue (2 rows without
  `how`, share 0), not the decoy's.
- **D627.** The extending case runs inside `spec-quality-metadata.sh`: for each manifest of
  `fixtures/extends/manifests/` with `extends`, its own `metaspec pack check --json` with
  `--extends manifests/<base>.yaml --base-pack <base>/` to `$work/metadata/<pack>.check.json`, then
  the rows of `md_metadata` under the pack's name. A refused pack stops the acceptance, as
  `check` of `scripts/acceptance.sh` does. `scripts/acceptance.sh` and `fixtures/manifests/` are
  not changed.
- **D628.** One Rust case pins it,
  `metadata_kpis_of_a_pack_that_inherits_its_catalogues_reads_the_base_rows` in
  `crates/metaspec-core/tests/cases/quality/metadata.rs`: `kpis_root` is the base directory, and
  `metadata.kpis` of the pair equals the share and the names read here from the base manifest's
  `kpis.path` files, ids as written and `#<n>` without one (D575), none of them a row of the
  catalogue in the extending pack's directory. It was green on the code as it was (the code
  already read `kpis_root`); with the inheritance of `kpis` switched off it fails.
- **D629.** The names come from the manifests, never written in the script or the case: the
  extending pack is the manifest with `extends`, its base `manifests/<extends>.yaml` and
  `<extends>/`, as `crates/metaspec-core/tests/cases/inherit.rs` finds the pair. Its last
  sentence, that the acceptance reads a catalogue named twice twice, is replaced by D631.

Adversary pass 1 on the story, decided by the coordinator; both findings were older than the
story and no pack reached them.

- **D630.** The acceptance reads the paths of a manifest one per line (`while IFS= read -r`), so a
  path with a space is one path and no command substitution expands a glob. This holds for every
  list of paths in `spec-quality-metadata.sh`: the `kpis.path` catalogues, the `paths` of a
  document class (each expanded as a glob only, its matches never split) and its `exclude`. Before,
  a catalogue path with a space read `gap` where the code read the catalogue, a document file
  whose name has a space was never listed, and an exclude with a space was split into patterns
  that could leave out every file.
- **D631.** The acceptance reads each catalogue once by the file it resolves to (`realpath`), as
  `pack.rs` reads it (`read.insert(resolved)`): a catalogue named under two spellings, or a
  symbolic link to it beside it, gives its rows once. The documents follow the same rule as the
  code's `files` set and `paths::shown`: a file two patterns match is listed once, and its name
  and the match of an exclude drop every `.` and empty component (`./d/a.yaml` is `d/a.yaml`).
- **D632.** The adversary's case `scripts/spec-quality-metadata-extends.adversary.test.sh` stays in
  `task check:scripts`. It copies `fixtures/extends` per scenario, sources the extends part of the
  script against the copy and compares every row of the extending pack but
  `quality:metadata-report` with `metaspec quality spec`; the fix round added the scenarios of
  D630 and D631 for the documents and a linked catalogue. It skips itself without
  `target/debug/metaspec`, `ess`, `yq` or `jq`.

## Decided: a drawing that holds a link is a group (2026-11-30)

`story:scene-nested-interactive`: the UX lane failed 34 of its 112 tests on the axe rule
`nested-interactive` (serious). WAI-ARIA 1.2 gives the role `img` "children presentational:
true", and the drawings of the harbor pages and of three orchard focus pages were `role="img"`
around boxes that link a focus page or a region's view.

- **D593.** `GraphView`'s svg is `role="group"` when it holds a link or a control: select mode,
  a finding mark, a nested part (its expand button), a box with a `focus` page or a `collapsed`
  box. Otherwise it is `role="img"`. The accessible name is the same either way (`aria-labelledby`
  on its `<title>` and `<desc>`).
- **D594.** The static svg (`svg::svg`, read by `metaspec render` and the HTML pages) follows the
  same rule for what it draws: `role="group"` when it draws an `<a>` (a box with `focus`, a
  `collapsed` box, a finding mark), `role="img"` otherwise. It draws no nested part and no
  select mode.
- **D595.** A drawing that holds no link keeps `role="img"` in both.
- **D596.** The `ux:axe` test (`web/site/e2e/viewport.spec.ts`) checks the whole page with no
  rule filtered out; the filter of `nested-interactive` is gone.
- **D597.** The UX lane keeps no baseline of axe counts; nothing is ratcheted. A serious or
  critical violation fails the page's test.
- **D598.** The committed pages are regenerated by `METASPEC_BLESS=1 cargo nextest run`: 48 files
  under `fixtures/expected/harbor/pages`, `fixtures/expected/orchard/pages` and
  `fixtures/expected/route-direct`, 77 drawings from `img` to `group` and no other byte. The
  four drawings left `img` draw no link. The focus test that compares a page with focus on to
  the page with focus off (`crates/metaspec/tests/focus/mod.rs`) takes the links out and gives a
  drawing left with no link its role `img` back.
- **D599.** Tests: `crates/metaspec-layout/tests/cases/svg_role.rs` (every view of both packs as
  laid out, without marks, and without marks with a focus page on every part: `group` exactly
  when the svg draws an `<a>`), `web/ui/test/scene-role.test.tsx` (a focus box, a collapsed box,
  a scene with no link, and every drawing of `fixtures/expected/site`: `img` exactly when it
  holds no link and no focusable element).

## Decided: a finding carries an outcome beyond pass and fail (2026-11-30)

`story:finding-outcome`. An adopter's check answers UNKNOWN (exit 3) and "excepted";
`metaspec-findings/1` had no field for either, so the adopter wrote `not_run` and `gate: false`
warnings, and `packs/topospec.yaml` carried a `not_run.message` saying that a page whose check
answered UNKNOWN is shown as valid. The decisions were taken on their defaults by the
coordinator on 2026-11-30, on the operator's condition that the change ships additive or names
the break.

- **D610.** The outcome lives on a finding: `outcome`, optional, `unknown` or `excepted`; absent,
  an ordinary finding. `metaspec-findings/1` says that a finding with `outcome` has
  `gate: false` (`if`/`then` on the item); `metaspec-document/1` says the same of a row.
  `not_run` stays as it is: a rule not run may carry an outcome too. A document-level outcome is
  a finding about the document with one; a verdict row per document on the page and in the
  score is another story.
- **D611.** A finding list takes `outcome`: the outcome itself, for every entry, or
  `{ at, map }`, `at` a pointer in the entry. The value there is looked up as text, or a number
  or boolean written out (as `fields` reads it, D219); a value `map` does not name, a list, a
  mapping, null or none is no outcome. An entry mapped to an outcome whose `gate` is true is an
  answer the adapter cannot read (a failed check, "entry n of the list at ..."), never a gated
  finding with an outcome.
- **D612.** `not_run` takes `outcome` in the same two forms; its `at` is a pointer in the result,
  as `not_run.at` is, so a tool's verdict member gives every rule not run its outcome. The
  unread-members check (D205) counts the first segment of `not_run.outcome.at` as read. A finding
  list's `at` is in its entry, below the list's own member, and reads no member of the result.
  The story's D3 wrote a constant on `not_run`; the mapping form is added so that a document's
  verdict can be read and dropped from `ignore` (D618).
- **D613.** `valid`, the check sentence of a page and the score do not change: an outcome never
  gates, so the default `valid` (no finding gated) is unchanged, and a tool's `valid` is the
  tool's.
- **D614.** The rules page counts a finding with an outcome among the documents a rule was "not
  run on", never among the documents that break it, and never in the rule's gate; a rule only
  ever with an outcome or not run has no row and is named below the table. The pack page's
  count of rules broken leaves such findings out.
- **D615.** A page row carries `outcome` (`metaspec-document/1`, optional), copied from the
  finding; the rendered page's gate cell reads `gate`, else the outcome, else `not gated`.
- **D616.** The findings list of the docs site (`FindingRow.outcome`, `web/ui`) reads `gate`,
  else the outcome, else `not run` for a rule not run, else `not gated`: a rule not run with an
  outcome reads the outcome.
- **D617.** The change is additive to `metaspec-findings/1`, `metaspec-document/1` and
  `metaspec-pack/1`; the versions stay, as `not_run` was added. Each closes its members, so a
  metaspec built before this key refuses a findings answer, a document page's data or a manifest
  that carries it (the CHANGELOG says so). Without an outcome nothing is written: every
  committed golden page, report and recorded answer is byte for byte as before, and a manifest
  without the key keeps its trust digest (the tool section is digested as written back).
- **D618.** `packs/topospec.yaml` (topospec 4b30247) reads the answer's `verdict` with
  `not_run.outcome: { at: /verdict, map: { UNKNOWN: unknown } }` and each warning of code TS017
  (incomplete evidence) with `outcome: { at: /code, map: { TS017: unknown } }`, the two causes
  of UNKNOWN in topospec's check. `verdict` leaves `ignore` and the long `not_run.message` is
  gone. Measured on a clone of 4b30247: `pack check` L3, valid, no warnings, before and after;
  the one ecosystem answers UNKNOWN and its two rules not run read `outcome: unknown`
  (before: no outcome, the old message); the example answers FAIL, its two rules not run carry no
  outcome and its one break stays gated; no page has an `unread_member`.
- **D619.** The ESS specification gains `not_run` and `outcome` on `checks.Finding`,
  `RecordFinding` and the `Findings` view, and `outcome` on `packs.FindingList` and
  `packs.NotRun` (types `packs.Outcome`, `packs.OutcomeRead` and the union `packs.OutcomeMap`).
  `checks.Finding` holds the invariant that a finding with an outcome does not gate, and
  `RecordFinding` refuses such a finding with `checks.GatedOutcome`. The conformance step stays
  in its budget: 135 scenarios before, 136 after, all passed, synthesis 3 s and 2 s, the step
  19 s and 15 s of wall time through slot.

The adversary's pass on the unit (2026-11-30) found four notes; the coordinator decided them:

- **D637.** A finding list with `gate: true` and an outcome written as itself is refused by
  `metaspec-pack/1` (a `not` on the finding list item): every entry of it would fail the check
  (D611), so no answer with an entry could be read. A gate read per entry (`{ at }`) or an
  outcome read per entry (`{ at, map }`) is accepted, since an entry may meet neither; such an
  entry still fails the check as D611 says. `manifest::parse` validates against the schema, so
  it refuses the manifest with no code of its own.
- **D638.** A metaspec built before the outcome refuses a `metaspec-result/1` that holds a
  finding with one too: `docs build --result` reads the result, and the result's reader checks
  the findings of each score against the closed `metaspec-findings/1`
  (`search/result.rs`, `schema_issues`). The CHANGELOG names it beside the findings answer and
  the manifest.
- **D639.** The mark of a finding on a graph and on a matrix carries its `outcome`
  (`metaspec-scene/1`, optional on `marks` and `matrix.marks`, not written when none), and its
  title reads " (unknown)" or " (excepted)" in place of " (not gated)": the SVG of
  `metaspec-layout` (`svg::mark_note`), `GraphView` and `MatrixTable` of `web/ui` (`markNote`
  in `text.ts`) alike, as the gate cell reads it (D615, D616). No committed scene, page or site
  carries an outcome, so no golden moves. The matrix of the rendered page writes no
  "(not gated)" in a mark's title and is unchanged.
- **D640.** The rules page labels each count of its "not run on" column with the outcome after
  it: "3 documents (unknown)"; a rule not run on some documents and answered on others has one
  count per kind, "1 document, 2 documents (unknown)". The list below the table names a rule
  with its counts by kind, "TS017 (unknown on 1 document)", and its sentence adds ", or answered
  unknown or excepted" only when a rule of that list has an outcome. A page whose findings carry
  no outcome is byte for byte as before. A rule that both breaks and is excepted appears in the
  table and in the column (D614), now labelled.
- **D641.** `scripts/acceptance.d/dropped-keys-findings.sh` counts `not_run.outcome.at` among
  the pointers whose first segment is read, as `unread_members` does (D612).

## Open questions

Each with the default this design takes.

- Q1 The studio in React, because the docs components are React and are shared. agenticspec's
  session application stays Vue. Default: React.
- Q2 The component package lives in metaspec, not in docs-system. Default: metaspec.
- Q3 Layout in Rust in the server, scenes to the browser. Dragging a part in the editor may need
  the layout in the browser later (the same crate compiled to WebAssembly). Default: server.
- Q4 agenticspec moves to metaspec after parity, not before. Default: after.
- Q5 Selectors. agenticspec's epic selects parts with its query language. Default: edits name
  ids first; selectors come when that language is a crate of its own.
- Q6 Saving a draft keeps comments and order of the YAML file. Default: yes, and an edit that
  cannot be written that way is refused; the alternative is a pack tool's `apply` that writes
  the file.
- Q7 Lifecycle drawing: metaspec's own component or the page of `ess-ui-templates`. Default:
  own component for the diagram on a block page, a link to that page for playback.
- Q8 A tool that is not installed. Default: `tool.run` is an argv the manifest names, and
  `metaspec pack check` says when it cannot be started; metaspec builds nothing of a pack.
