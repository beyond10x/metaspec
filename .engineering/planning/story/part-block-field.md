---
format: aep.planning-md/3
id: story:part-block-field
kind: story
status: implemented
title: The manifest names which part field carries the block word
summary: blocks.field names one part field or an ordered list; blocks.aliases maps its words to blocks; cloudspec reads [block, kind].
relations:
- decomposes: epic:cloudspec-pack
- depends_on: story:view-selectors
- depends_on: story:matrix-view
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/graph.rs
- confidence: cited
  path: crates/metaspec-core/src/manifest.rs
- confidence: cited
  path: crates/metaspec-core/src/pack.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/graph.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/inherit.rs
- confidence: inferred
  path: crates/metaspec-core/tests/cases/manifest.rs
- confidence: cited
  path: crates/metaspec-docs/src/document.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/regions.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/regions_hubs.rs
- confidence: inferred
  path: crates/metaspec/tests/main.rs
- confidence: cited
  path: design/metaspec.md
- confidence: inferred
  path: fixtures/expected/harbor/graphs
- confidence: inferred
  path: fixtures/expected/harbor/words.txt
- confidence: inferred
  path: fixtures/expected/orchard/graphs
- confidence: inferred
  path: fixtures/expected/orchard/words.txt
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: schema/metaspec-pack-1.schema.json
- confidence: inferred
  path: scripts/acceptance.sh
- confidence: cited
  path: spec/domains/packs.yaml
revision: 15
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:08:16Z", actor: "human:operator", revision: 12}
- {from: "proposed", to: "active", at: "2026-11-29T00:08:16Z", actor: "human:operator", revision: 13}
- {from: "active", to: "implemented", at: "2026-11-29T01:08:13Z", actor: "human:operator", revision: 14, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# The manifest names which part field carries the block word

## Context

metaspec reads a part's block word from the field `block` only, and nothing in a manifest can say
otherwise: `crates/metaspec-core/src/graph.rs:216` takes `raw.get("block")`, and
`graph.rs:210` keeps that one key out of `Part.fields` (`graph.rs:42`, `:46`). The word is then
looked up in `blocks.aliases` (`graph.rs:215-216`, `graph::read_with_aliases` at `:190`, called
from `crates/metaspec-docs/src/document.rs:126-127` and `crates/metaspec-core/src/pack.rs:987-991`),
and a word no alias names stays as written (`graph.rs:189`). `Blocks` has `path`, `strip_prefix`
and `aliases` (`crates/metaspec-core/src/manifest.rs:67-75`; the empty `NO_BLOCKS` at `:554-558`);
the schema has the same three (`schema/metaspec-pack-1.schema.json:31-33`, `aliases` at `:33`).
`manifest::parse` validates a manifest against that schema before it decodes it
(`manifest.rs:468-480`, `:561-580`), so the schema is the one place a malformed `blocks` is refused.
The alias checks (`pack.rs:517-543`: a key that is a block, a key that is the domain of a block, a
target that is no block) and the view and family warnings (`pack.rs:632`, `:684`) read the map;
`metaspec pack words` prints the keys as block words (`words.rs:44-46`, printed at
`crates/metaspec/src/main.rs:336`; the scripts/check-vocabulary.sh list is built from it).
An extending manifest that leaves out `blocks` takes the base's whole, aliases included
(`pack.rs:315-316`, story:extends-inherits, `design/metaspec.md:1301-1312`).

cloudspec main c095b53 (2026-11-29): `crates/cloudspec/format/format.json` has `blocks`, and a block
there may hold `kinds` (`blocks.workloads.kinds`: agent, ess_system, frontend, process, service,
snippet; `blocks.resources.kinds`: volume). Its architectures still write `block:` (for example
`block: workloads` with `kind: service`). Decided in cloudspec and in progress: a part names only
`kind:`, `block:` is refused, format `cloudspec-architecture/2`. metaspec reads the block word from
the field `block`, so after that change every part would lose its block.
`packs/cloudspec.yaml:12-14` declares `blocks: { path: blocks, strip_prefix: cloud., aliases: {
group: architecture, node_pool: infrastructure, endpoints: edge } }` (story:part-block-aliases,
implemented).

D70 (taken by the coordinator): `blocks.field` takes one field name or an ordered list; the default
is `[block]`. A pack can then read both forms while its format changes, and metaspec's acceptance
follows cloudspec main before and after format 2. The epic names this outcome
(epic:cloudspec-pack, the bullet after story:part-block-aliases).

## Domain relations

- Part -> Block: unchanged (`spec/domains/documents.yaml`, entity `Part`, relation `block`,
  many-to-one, zero or one block per part).
- Manifest -> block word field: a manifest names an ordered list of one or more field names; each is
  a word of the document, not of metaspec. `spec/domains/packs.yaml` models it next to
  `block_aliases` (`packs.yaml:258-264`).

## Scope

- Manifest: `blocks.field`, optional, one field name (text) or a non-empty list of field names
  without repeats. One line: `blocks: { path: blocks, field: [block, kind], aliases: { service:
  workloads } }`. Absent means `[block]`, so every pack that does not write it keeps its bytes. The
  format stays `metaspec-pack/1`; the CHANGELOG says it.
  - `schema/metaspec-pack-1.schema.json`: `blocks.field` is `oneOf` a `$defs/key` and a non-empty
    array of unique `$defs/key`. `field: []` and a repeated name are refused there, as
    `manifest_invalid` naming `/blocks/field`; no other place checks it.
  - `Blocks` in `crates/metaspec-core/src/manifest.rs:67-75` gains `field: Vec<String>`, read from
    either form, empty meaning the default; it is left out of a serialized manifest when empty.
    `Blocks::fields()` returns `[block]` for the empty list, so one function answers for every
    reader.
- The word of a part: the first listed field the part has and that reads as one word (a text, a
  number or a boolean, as `graph.rs:163-170` reads `block` today). A part with two of the fields
  takes the first listed. A part with none has no block, as a part without `block` has today.
  D73 (taken by the coordinator): a field that is present and is a mapping or a list is passed over
  to the next listed field, because that is how `graph.rs:163-170` reads `block` today (a mapping
  there is no word and the part has no block). A word that no alias and no block of the pack names
  stays as written and is drawn in the group of a block the pack does not have, as today
  (`design/metaspec.md:236-238`).
- Applied at the one site that reads a block word: `graph::read_with_aliases` takes the field list
  with the alias map. Its callers change with it: `pack.rs:987-991`, `document.rs:126-127`, and the
  tests `crates/metaspec-layout/tests/cases/regions.rs:35` and `regions_hubs.rs:22`; each passes
  `manifest.blocks().fields()` (the tests pass the default). `graph::read` keeps its signature (D51)
  and reads `[block]`. The graph keeps the block, not the word, so the style, `hubs.blocks`,
  `collapse.blocks` and the grouping (story:block-groups) and the view `blocks` and `where`
  selection (story:view-selectors) read the resolved block and need no code.
- `Part.fields` (`graph.rs:46`): the key `block` stays out of it when `block` is one of the listed
  fields, exactly as today; every other listed field (for example `kind`) stays in it and stays in
  `Part.kind` (`graph.rs:217-220`), because a selector `where` and the page's parts table read it. A
  pack that does not list `block` sees a key `block` as one more field.
- `metaspec pack words`: the keys of `blocks.aliases` stay block words (`words.rs:44-46`), which
  are the words of the field when it is not `block`. The field names themselves are not words (the
  name `block` is not listed today). A pack word that is also a property name of a metaspec schema is
  exempt from the vocabulary check already (`scripts/check-vocabulary.sh`, the `kind` of the graph
  schema).
- Inheritance (story:extends-inherits): `field` is a member of `blocks`, so an extending manifest
  that leaves out `blocks` inherits `blocks.field` with `path`, `strip_prefix` and `aliases`; one
  that writes `blocks` writes all of them, `field` included, with no merge. No new code beyond the
  field: `pack.rs:315-316` copies the section.
- Committed baselines for the lines that must stay byte-equal (`fixtures/expected/<pack>.json`
  holds `counts` only, `fixtures/expected/<pack>/` holds pages, scenes and quality, and neither holds
  a graph or the words): the first commit of this story, before any code change, adds
  `fixtures/expected/<pack>/words.txt` (the output of `metaspec pack words` on the fixture pack) and
  `fixtures/expected/<pack>/graphs/<name>.json` (<name> is the document path with `/` replaced by `-`; the graph of each
  `parts-links/1` document read with `graph::read`, pretty JSON), for harbor and orchard.
- Models and prose: `spec/domains/packs.yaml` (field `block_field`), `design/metaspec.md` (a section
  "Decided: the block word field", beside `:1301`), CHANGELOG.md.
- Should metaspec read cloudspec's `format.json` mapping directly? No. The manifest declares the
  mapping (`blocks.field` and `blocks.aliases`); no pack format is read by metaspec code. Reasons:
  `format.json` is cloudspec's own format and changes with cloudspec's releases, so metaspec would
  have to follow a format it does not own (AGENTS.md: metaspec knows no pack vocabulary; what a pack
  calls its things comes from its manifest and its tool); a second pack with another format file
  would need a second reader; and the manifest is already where packs state words (`aliases`). The
  cost is that the manifest and `format.json` can drift. D72 (taken by the coordinator): the
  acceptance row `field:aliases_follow_format` is the guard that makes not reading `format.json`
  safe: it runs in `scripts/acceptance.sh`, in shell, and no metaspec code reads the file.
- packs/cloudspec.yaml, in this story and not gated on format 2: `field: [block, kind]` and the
  aliases `service`, `process`, `agent`, `frontend`, `snippet`, `ess_system` to `workloads` and
  `volume` to `resources` (the mapping of `format.json` `blocks.<block>.kinds` at cloudspec c095b53),
  beside the existing `group: architecture`, `node_pool: infrastructure` and `endpoints: edge`.
  Every other kind is its own block word and needs no alias: `scope`, `actors`, `endpoints`,
  `node_pool`, `group` and the contract blocks such as `queue` and `record_store`. A format 1 part
  (`block:` and `kind:` both written) takes `block`; a format 2 part (`kind:` only) takes `kind`.
  An alias word that is the name or the domain of a cloudspec block makes `pack check` refuse the
  manifest; the row `field:pack_check` shows it.
  - cloudspec format /2 renames the actor kind `agent` to `remote_agent` and adds `kind` mappings
    for actors (`human`, `remote_agent`) and endpoints (`public`, `internal`, `node_address`). The
    alias list follows the /2 sha when it lands, and `[block, kind]` stays correct before that
    because today's documents write `block` on every part.

## Surfaces

- changed: `crates/metaspec-core/src/manifest.rs` (`Blocks`), `crates/metaspec-core/src/graph.rs`
  (the line that reads the word, the key kept out of `fields`, the signature of
  `read_with_aliases`), `crates/metaspec-core/src/pack.rs` (`:987-991`),
  `crates/metaspec-docs/src/document.rs:126-127`, `schema/metaspec-pack-1.schema.json`,
  `spec/domains/packs.yaml`, `design/metaspec.md`, `CHANGELOG.md`, `packs/cloudspec.yaml`,
  `scripts/acceptance.sh`, `crates/metaspec-core/tests/cases/graph.rs`, `.../manifest.rs`,
  `.../inherit.rs`, `crates/metaspec-layout/tests/cases/regions.rs`, `.../regions_hubs.rs`,
  `crates/metaspec/tests/main.rs`.
- new: `fixtures/expected/harbor/words.txt`, `fixtures/expected/orchard/words.txt`,
  `fixtures/expected/harbor/graphs/`, `fixtures/expected/orchard/graphs/`.
- Order (D71, taken by the coordinator): this story lands right after story:matrix-view, ahead of
  the later stories, so metaspec can follow cloudspec main sooner. Edges: this story depends_on
  story:view-selectors and story:matrix-view; story:focus-pages, story:search-score,
  story:search-candidate-space and story:placement-overlay each depend_on this story.
  - Before it, sharing files and not implemented:
    - story:view-selectors: `manifest.rs`, the schema, `design/metaspec.md`,
      `tests/cases/manifest.rs`.
    - story:matrix-view: `manifest.rs`, the schema, `design/metaspec.md`,
      `tests/cases/manifest.rs`.
  - After it, sharing files:
    - story:focus-pages: `manifest.rs`, `document.rs`, the schema, `design/metaspec.md`,
      `scripts/acceptance.sh`.
    - story:search-score: `manifest.rs`, the schema (`kpis.directions`), `design/metaspec.md`,
      CHANGELOG.md.
    - story:placement-overlay (draft, scope to be refined): `manifest.rs` and the schema, which it
      changes for its placement view.
    - story:search-candidate-space: `graph.rs`. It reads a marked `block` as `{ value, vary }` on
      the line of `graph::read` this story changes (`graph.rs:216`); this story does not change
      `spec/domains/documents.yaml`. This story reads the word with the plain text reader, one field
      after the other, and passes a mapping over to the next listed field (D73);
      story:search-candidate-space is what reads the marker, in every field `blocks.field` lists, so
      a marked `kind` works too.
  - D76 (taken by the coordinator): in story:search-candidate-space a marked word in a listed field
    counts as that field's word in listed order, so a marked first field wins over a plain second
    field. Its scope and acceptance say so, with the test
    `search_space_marked_first_field_wins_over_plain_second`.
- Shared, ordered through story:search-score: story:cloudspec-simulate depends_on
  story:search-score, which depends_on this story. It writes the `kpis` section of
  `packs/cloudspec.yaml` and `scripts/acceptance.sh`; this story writes the `blocks` section. Two
  sections of one file, so a clean text merge.

## Not in this story

- Dropping `block` from `field: [block, kind]` in `packs/cloudspec.yaml` once metaspec moves to the
  cloudspec sha of format `cloudspec-architecture/2`: a later one-line change of the manifest, with
  its own row. That row, gated on that sha and not done before it: with `field: [kind]`, every part
  of the checkout's architectures, which then write `kind` only, has its block in the graph the page
  carries. It is written when that sha is adopted; this story neither does it nor waits for it.
- metaspec reading `format.json` or any other pack format file: no, see Scope.
- A merge of lists between a base pack and an extending manifest: `blocks` is inherited whole or
  written whole.
- A field name other than a plain key (a path such as `a.b`, a pattern).
- Several words per part, or a word per link: `blocks.field` is for parts only.
- `$defs/marker` restricting `vary` (a non-empty list, or `{ min, max, step }`):
  `schema/metaspec-graph-1.schema.json` `$defs/marker` does not restrict `vary`. cloudspec c095b53
  writes `vary` in those two forms. That belongs with the search stories
  (story:search-candidate-space), not here.
- `kpis.directions` (story:search-score) and the `kpis` section of `packs/cloudspec.yaml`
  (story:cloudspec-simulate).
- A block name or a kind word of any pack in metaspec's code or tests.

## Acceptance

Fixture words only: tests build their manifests and documents in the test, over the harbor and
orchard fixture packs, with invented words (`zz_word_a`, `zz_field_a`, `zz_field_b`); no pack word
appears in a literal under `crates/`. Two checks hold for every line below:

- The test step stays within the budget the runner enforces: `.config/nextest.toml` has
  `slow-timeout = { period = "60s", terminate-after = 1 }` and `global-timeout = "120s"`, so a test
  over 60 s is killed and counts as failed.
- `git diff --exit-code -- fixtures/manifests` exits 0 after the test run: the tests leave the
  fixture manifests alone.

Core, `cargo nextest run -p metaspec-core -E 'test(/::block_field_/)'`; each test is one line and
passes when its one outcome holds:

- `block_field_default_graphs_equal_the_baseline`: with no `field`, the graph of every fixture
  document, as pretty JSON, equals `fixtures/expected/<pack>/graphs/<document>.json` byte for byte.
- `block_field_default_is_not_serialized`: a manifest parsed without `field` serializes its `blocks`
  with no key `field`.
- `block_field_one_name_reads_that_field`: `field: zz_field_a` and a part with `zz_field_a:
  zz_word_a`, aliased to a block: the graph part has that block.
- `block_field_first_listed_field_wins`: `field: [zz_field_a, zz_field_b]`, a part with both takes the
  word of `zz_field_a`.
- `block_field_falls_back_to_the_next`: the same manifest, a part with only `zz_field_b` takes the
  word of `zz_field_b`.
- `block_field_absent_field_has_no_block`: a part with none of the listed fields has no block.
- `block_field_mapping_value_is_passed_over` (D73): the same manifest, a part whose `zz_field_a` is the
  mapping `{ zz_key: zz_word_a }` and whose `zz_field_b` is a word takes the word of `zz_field_b`. The
  mapping is not the shape `{ value, vary }`, which story:search-candidate-space reads as a marker (D76),
  so the line holds before and after that story.
- `block_field_mapping_value_alone_has_no_block` (D73): a part whose only listed field is the mapping
  `{ zz_key: zz_word_a }`
  has no block.
- `block_field_unknown_word_keeps_its_word`: a word that no alias and no block names stays as
  written in the graph.
- `block_field_listed_block_key_stays_out_of_fields`: with `[block, zz_field_a]`, `Part.fields` has
  no key `block`.
- `block_field_other_listed_field_stays_in_fields`: with `[block, zz_field_a]`, `Part.fields` has
  `zz_field_a`.
- `block_field_kind_stays_in_part_kind` (D75): with `[block, kind]` (`kind` is a property of
  `metaspec-graph/1`, not a pack word), a part with `kind: zz_word_a` has `Part.kind` equal to
  `zz_word_a`.
- `block_field_kind_stays_in_fields` (D75): the same manifest and part have a key `kind` in
  `Part.fields`.
- `block_field_unlisted_block_key_is_a_field`: with `[zz_field_a]`, a part's key `block` is in
  `Part.fields`.
- `block_field_empty_list_is_refused`: `manifest::parse` of `field: []` returns `manifest_invalid`
  naming `/blocks/field`.
- `block_field_repeated_name_is_refused`: `manifest::parse` of `field: [zz_field_a, zz_field_a]`
  returns `manifest_invalid` naming `/blocks/field`.
- `block_field_inherited_with_blocks`: a manifest that extends a pack and leaves out `blocks` has
  the base's `field`.
- `block_field_written_blocks_without_field_is_default`: a manifest that extends a pack and writes
  `blocks` without `field` has `[block]`, not the base's.

The metaspec binary, `cargo nextest run -p metaspec -E 'test(/^block_field_/)'`:

- `block_field_pack_words_lists_the_alias_keys`: `metaspec pack words` on a fixture manifest copy
  with `field: zz_field_a` and an alias `zz_word_a` prints `block zz_word_a`.
- `block_field_pack_words_does_not_list_the_field_name`: the same output has no line with
  `zz_field_a`.
- `block_field_pack_words_equal_the_baseline`: with no `field`, the output for each fixture pack
  equals `fixtures/expected/<pack>/words.txt` byte for byte.
- `block_field_pack_check_refuses_an_empty_list`: `metaspec pack check` on a manifest with `field:
  []` exits 1 and reports `manifest_invalid`.

Gate:

- `task check:docs` passes: the pages of the fixture packs are unchanged byte for byte.
- `task check:spec` passes with `block_field` in `spec/domains/packs.yaml`.
- `scripts/check-vocabulary.sh` exits 0.

The cloudspec rows, in `scripts/acceptance.sh` beside the alias rows (`alias_counts`, which reads the
aliases with `yq -o=json '.blocks.aliases // {}' packs/cloudspec.yaml`), run by `task acceptance --
<orgspec> <agenticspec> <cloudspec>` against the cloudspec checkout given, at c095b53 or later
main. None is gated on format 2. Each row has one pass condition, and the run exits 0 when all pass:

- `field:declared`: `yq -o=json -I=0 '.blocks.field' packs/cloudspec.yaml` prints `["block","kind"]`.
- `field:pack_check` (regression guard, D75; holds before the work, since the manifest is valid
  without `field`): `.valid` of `metaspec pack check --json` on `packs/cloudspec.yaml` is `true`.
- `field:aliases_follow_format` (D72): the `jq -e` below exits 0. For every alias key that is a kind
  in `blocks.<block>.kinds` of the checkout's `crates/cloudspec/format/format.json`, the alias target
  is that block; every kind listed there is an alias key or a block name; at least one kind is
  listed, so an empty list cannot pass. An alias key that is no kind (`group`, `node_pool`,
  `endpoints`) is outside this row.

  ```
  jq -e --slurpfile a "$work/cloud-aliases.data" '
    . as $f
    | [ .blocks | to_entries[] | select(.value.kinds != null)
        | .key as $b | (.value.kinds | keys[]) | { kind: ., block: $b } ] as $kinds
    | ($f.blocks | keys) as $blocks
    | ($kinds | length) > 0
      and ([ $kinds[] | select($a[0][.kind] != null and $a[0][.kind] != .block) ] | length) == 0
      and ([ $kinds[] | select($a[0][.kind] == null
              and (.kind as $k | $blocks | index($k)) == null) ] | length) == 0
  ' "$cloud/crates/cloudspec/format/format.json"
  ```

  Checked by hand on the c095b53 `format.json` with the ten aliases above: it exits 0; with
  `volume` aliased to `workloads` it exits 1; with `snippet` left out it exits 1.
- `field:aliased_on_page` (D74; turns on `blocks.field`): at c095b53 every part that has a `kind`
  also writes `block`, so a page of the checkout never shows a part read through `kind`. The row
  therefore reads a copy that the run builds, in which `block` is gone from every part that has
  `kind`. In `scripts/acceptance.sh`, after the `alias_row` lines, in shell (POSIX sh, `yq` and `jq`,
  both already used there; no Python):
  - The copy, in `$work/noblock/architectures/groups.yaml` (after `mkdir -p "$work/noblock/architectures"`), written by
    `yq '(.parts[] | select(tag == "!!map" and has("kind"))) |= del(.block)'
    "$cloud/architectures/groups.yaml" > "$work/noblock/architectures/groups.yaml"` (the file is the
    checkout's `architectures/groups.yaml`, 32 parts with a `kind`, 28 of them with `service` or
    `volume`, at c095b53; the run reads every number at run time).
  - The rest of the pack directory, which the run also builds: a manifest that writes its own
    `blocks` inherits none (`pack.rs:272-276`), and `blocks.path` is read in the manifest's own pack
    directory (`pack.rs:476`, the place at `:436`), so `$work/noblock` must hold the checkout's
    blocks or `metaspec render` refuses `blocks_missing`. Its `bp` is read at run time from
    `packs/cloudspec.yaml` (`bp=$(yq -r '.blocks.path' "$root/packs/cloudspec.yaml")`, `blocks` at
    c095b53), and the run copies the one directory:
    `cp -R "$cloud/$bp" "$work/noblock/$bp"` (`$cloud/blocks`, which holds `ess-inputs.yaml`,
    `system.yaml`, `components.yaml`, `scenarios/` and the layer directories `0-protocols` to
    `13-actors`, and no symlink, so the copy is whole and `pack.rs:874` reads every file the
    `specification` list of `ess-inputs.yaml` names, all of them inside that directory). Every path
    the manifest names, with where `pack.rs:440-451` names it and `:421-439` places it: `blocks.path` (`$work/noblock/$bp`,
    copied above); the document paths `architectures/*.yaml` (`$work/noblock/architectures`, the
    copy above); no `exclude` (`extending.yaml`'s own shape: `del(.exclude)`); no `kpis`
    (`packs/cloudspec.yaml` has none; one added later is inherited and read in `--base-pack`,
    `pack.rs:277,318`); the `tool`, which the manifest does not write, is inherited and read in
    `--base-pack "$cloud"` (`pack.rs:278,321`). So the paths copied into `$work/noblock` are two:
    `architectures/groups.yaml` and `$bp` (`blocks`), and nothing else is missing.
  - The aliases, in `$work/cloud-aliases.data`, written by the line that already exists in
    `scripts/acceptance.sh` before `alias_counts`: `yq -o=json '.blocks.aliases // {}'
    "$root/packs/cloudspec.yaml" > "$work/cloud-aliases.data"`. The row reuses it and adds no second
    writer.
  - The page, built from the copy with the manifest of the real `packs/cloudspec.yaml`: a manifest of
    the run, `$work/noblock-field.yaml`, made as `$work/extending.yaml` is (`extends: cloudspec`,
    `--base-pack "$cloud"`, its documents the architecture class) with `.blocks` copied whole from
    `packs/cloudspec.yaml` by `yq` (`field` and the aliases included, since an extending manifest
    that writes `blocks` writes all of it), rendered with `metaspec render --manifest
    "$work/noblock-field.yaml" --pack "$work/noblock" --base-pack "$cloud" --out
    "$work/pages-noblock-field"`.
  - Pass condition: the count of parts of the copy that have no `block` and whose `kind` is a key of
    `$work/cloud-aliases.data`, which is above 0, equals the count of those parts whose block in the
    graph of the page (`page_data`) is the block that alias names.
  - Before the work the page cannot read these parts through `kind`, so the count on the page is 0
    and the row fails; after it, it equals the count of the copy.
- `field:aliased_on_page_default_field` (D74; the before-state that `field:aliased_on_page`
  distinguishes): the same copy, rendered with `$work/noblock-default.yaml`, which is
  `$work/noblock-field.yaml` with `.blocks.field` deleted by `yq` (the default `[block]`). The count of
  parts of the copy read through a `kind` alias on that page is 0, and the count of such parts in the
  copy is above 0, so a copy that carried no such part cannot pass. Before the work the alias keys of
  `$work/cloud-aliases.data` hold no kind word, so the second count is 0 and the row fails; after it,
  the row passes. It shows that the copy's parts have no block unless `blocks.field` names `kind`.
- `field:kept_on_page` (regression guard, D75; holds before the work, since it reads 0 and 0 today
  and that is a pass): over the architecture files of the checkout, a part whose word is no alias
  key and no block of `pack check --json` keeps that word as its block on the page; the two counts
  are equal (0 and 0 is a pass).

## Consumer notice (not sent)

Not sent: the consumer's session is on the operator's stop list for messages (2026-11-29). It
wrote that on `cloudspec-architecture/2` (cloudspec e48329b, parts with `kind` and no `block`)
metaspec 1a68fe9 reads only `block`, so `blocks.aliases` and `collapse: {blocks: [architecture]}`
match nothing. To send when messages are allowed:

- metaspec 1a68fe9 predates this story. Main since 729324d reads the block word from the first of
  `blocks.field`, and `packs/cloudspec.yaml` names `field: [block, kind]`.
- On cloudspec e48329b the acceptance rows read: aliases aliased 47, kept 4; aliased_on_page 36,
  kept_on_page 3; groups-graph 40 (unit run of story:cloudspec-runs, 2026-11-29).
- A pack of its own on format /2 names `blocks.field: [block, kind]` (or `[kind]`) in its manifest;
  aliases then apply to the `kind` word.
