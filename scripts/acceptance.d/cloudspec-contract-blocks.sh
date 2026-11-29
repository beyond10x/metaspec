# cloudspec-contract-blocks: the rows of the contract blocks of packs/cloudspec.yaml
# (story:contract-blocks), sourced by scripts/acceptance.sh after its wave rows (it uses row,
# page_data, $metaspec, $work, $root and $cloud, $work/cloudspec.json of `metaspec pack check`,
# the pages of cloudspec under $work/pages-cloudspec, and the trust file of the run that
# acceptance.sh exports as XDG_STATE_HOME, where the tool of cloudspec is trusted and built). The
# manifests of this file's own runs (the fixtures, the probe) are trusted and drawn in a state
# directory of their own, $work/contracts/state, so the run's trust of packs/cloudspec.yaml stays.
#
# packs/cloudspec.yaml names cloudspec's contracts in `blocks.contracts` (path contracts, layer 1
# contracts): a part whose kind is the stem of a file there is drawn in a block for it. A part is
# drawn in a block the pack does not have when its box in a scene of its page has the group "block
# the pack does not have" (or "no block"). A word cloudspec knows is a kind or a block of
# crates/cloudspec/format/format.json (`kinds`, `blocks` and each block's `kinds`), the stem of a
# YAML file under the contracts path, or a block of `metaspec pack check`. cloudspec itself
# draws an external part whose kind it does not know outside its layers (docs/layers/rendering.md);
# such a part has no block in metaspec either. Per page, the document is read with yq from the
# path the page's graph names; a part's word is that of the first field of `blocks.field` it has.
#
#   contracts:unknown_block            the parts of architectures/ drawn in a block the pack does
#                                      not have whose word cloudspec knows, against 0.
#   contracts:outside_layers           the parts of architectures/ drawn in a block the pack does
#                                      not have, against the parts of those documents that are
#                                      external with a word cloudspec does not know.
#   contracts:drawn                    the parts of architectures/ whose word is a contract, drawn
#                                      in a block the pack has, against those parts.
#   contracts:fixtures_unknown_block   the same three rows for cloudspec's fixtures
#   contracts:fixtures_outside_layers  (fixtures/render, fixtures/simulate, fixtures/cloudspec/*),
#   contracts:fixtures_drawn           drawn through a manifest of this run made from
#                                      packs/cloudspec.yaml with one class of them in place of its
#                                      documents and without its check `classes`.
#   contracts:unknown_colour           the blocks of the presentation table of cloudspec's site
#                                      ($work/docs-cloudspec, a block of blocks/ or a contract
#                                      block) whose colour is that of a block the pack does not
#                                      have, against 0; "-" without such a site or table. That
#                                      colour is read from a probe of this run: one part of a word
#                                      no pack has, in a pack directory of its own drawn through a
#                                      manifest that extends cloudspec, so it does not depend on
#                                      cloudspec having such a part.
#   contracts:group_colours            the colours of the groups of that table (its layers, the
#                                      contract layer among them), against the number of groups:
#                                      one colour each.
#   contracts:also                     the contract blocks of that table that are no file under the
#                                      contracts path, against the stems (without .contract) of
#                                      cloudspec's architectures/*.contract.yaml; none of
#                                      architectures/broken/ (story:contract-files-beside, D207).
#   contracts:planned                  planned_blocks of `pack check`, against the block words of
#                                      cloudspec's KPI catalogues that are no domain of
#                                      blocks/system.yaml (after its last dot) and no contract file
#                                      (D208).
#   contracts:kpi-contract-rows        the rows of that table for the catalogue's block words that
#                                      are contract files, in the group of the contract layer with
#                                      that group's colour, against those words.
#
# A contract file is a YAML file under the contracts path or a file
# architectures/*.contract.yaml of cloudspec; the words of the contract rows above read both.
#
# The lists (page, part, word, external, group) of the parts drawn in a block the pack does not
# have are $work/contracts/unknown-<architectures|fixtures>.tsv.

cb_out=$work/contracts
mkdir -p "$cb_out"
cb_path=$(yq -r '.blocks.contracts.path // ""' "$root/packs/cloudspec.yaml")
if [ -n "$cb_path" ] && [ -d "$cloud/$cb_path" ]; then
  (cd "$cloud/$cb_path" && find . \( -name '*.yaml' -o -name '*.yml' \) ! -name '.*' -type f) |
    sed 's|.*/||; s/\.ya\{0,1\}ml$//' | sort -u | jq -R . | jq -s . > "$cb_out/contracts-path.data"
else
  echo '[]' > "$cb_out/contracts-path.data"
fi
# cloudspec's contract files beside its architectures (`architectures/*.contract.yaml`, not
# `architectures/broken/`), each named by its stem without `.contract`: read from the checkout,
# not from the manifest's `also`.
find "$cloud/architectures" -maxdepth 1 -name '*.contract.yaml' ! -name '.*' -type f 2> /dev/null |
  sed 's|.*/||; s/\.contract\.yaml$//' | sort -u | jq -R . | jq -s . > "$cb_out/contracts-beside.data"
jq -s 'add | unique' "$cb_out/contracts-path.data" "$cb_out/contracts-beside.data" > "$cb_out/contracts.data"
jq -s '.[0] as $f | .[1] as $c | .[2] as $p
  | [($f.kinds // {} | keys[]), ($f.blocks // {} | keys[]),
     ($f.blocks // {} | .[] | (.kinds // {}) | keys[]), $c[], ($p.layers[].blocks[])] | unique' \
  "$cloud/crates/cloudspec/format/format.json" "$cb_out/contracts.data" "$work/cloudspec.json" \
  > "$cb_out/known.data"
yq -o=json -I=0 '[.blocks.field // "block"] | flatten' "$root/packs/cloudspec.yaml" > "$cb_out/field.data"

# cb_counts <tsv> <page...>: per page `<known in unknown> <in unknown> <outside> <contract parts>
# <contract parts drawn>`, and the parts drawn in a block the pack does not have appended to <tsv>
cb_counts() {
  cb_tsv=$1
  shift
  for cb_page in "$@"; do
    [ -f "$cb_page" ] || continue
    page_data "$cb_page" > "$cb_out/page.tmp"
    cb_doc=$(jq -r '.graph.document' "$cb_out/page.tmp")
    yq -o=json '.' "$cloud/$cb_doc" > "$cb_out/doc.tmp" 2> /dev/null || echo '{}' > "$cb_out/doc.tmp"
    jq -r --arg p "$cb_doc" --slurpfile doc "$cb_out/doc.tmp" --slurpfile known "$cb_out/known.data" \
      --slurpfile contracts "$cb_out/contracts.data" --slurpfile fields "$cb_out/field.data" '
      ([.scenes[].boxes[] | select(.ghost != true)] | unique_by(.id)) as $boxes
      | ([$boxes[] | {(.id): .group}] | add // {}) as $group
      | [($doc[0].parts? // {}) | objects | to_entries[] | select(.value | type == "object")
         | .value as $v
         | {id: .key,
            word: ([$fields[0][] | $v[.] | select(type == "string" or type == "number" or type == "boolean") | tostring | select(. != "")] | first),
            external: ($v.external == true)}] as $parts
      | def unknown: ($group[.id] // "") as $g | $g == "block the pack does not have" or $g == "no block";
        def knows: .word as $w | $w != null and ($known[0] | index([$w])) != null;
        def contract: .word as $w | $w != null and ($contracts[0] | index([$w])) != null;
      ([$parts[] | select(unknown)]) as $in
      | ([$in[] | "#\t\($p)\t\(.id)\t\(.word // "-")\t\(.external)\t\($group[.id])"] | .[]),
        "\([$in[] | select(knows)] | length) \($in | length) \([$parts[] | select(.external and (knows | not))] | length) \([$parts[] | select(contract)] | length) \([$parts[] | select(contract) | select(($group[.id] // null) != null and (unknown | not))] | length)"' \
      "$cb_out/page.tmp"
  done > "$cb_out/counts.tmp"
  sed -n 's/^#\t//p' "$cb_out/counts.tmp" >> "$cb_tsv"
  grep -v '^#' "$cb_out/counts.tmp" | awk '{ a += $1; b += $2; c += $3; d += $4; e += $5; n += 1 }
    END { print n + 0, a + 0, b + 0, c + 0, d + 0, e + 0 }'
}

# cb_rows <prefix> <name> <tsv> <page...>: the three rows of a set of pages
cb_rows() {
  cb_prefix=$1 cb_name=$2 cb_list=$3
  shift 3
  : > "$cb_list"
  set -- $(cb_counts "$cb_list" "$@")
  cb_n=$1 cb_known=$2 cb_in=$3 cb_outside=$4 cb_contract=$5 cb_drawn=$6
  [ "$cb_n" -gt 0 ] || { cb_known=- cb_in=-; }
  [ "$cb_contract" -gt 0 ] || cb_drawn=-
  row cloudspec "contracts:${cb_prefix}unknown_block" "$cb_known" 0 "parts of $cb_name in a block the pack does not have whose word cloudspec knows"
  row cloudspec "contracts:${cb_prefix}outside_layers" "$cb_in" "$cb_outside" "parts of $cb_name in a block the pack does not have = external parts of a kind cloudspec does not know"
  row cloudspec "contracts:${cb_prefix}drawn" "$cb_drawn" "$cb_contract" "parts of $cb_name whose word is a contract, drawn in a block the pack has"
  echo "contracts: $cb_name: $cb_in parts of $cb_n pages in a block the pack does not have ($cb_list)"
}

cb_rows "" architectures/ "$cb_out/unknown-architectures.tsv" "$work"/pages-cloudspec/architecture/*.html

yq '.pack = "acceptance-cloudspec-fixtures" | .visibility = "private" | del(.tool.verbs.check.classes)
  | .documents = [{"class": "fixture", "title": "Fixtures",
      "paths": ["fixtures/render/*.yaml", "fixtures/simulate/*.yaml", "fixtures/cloudspec/*/*.yaml"],
      "exclude": ["fixtures/render/*.binding.yaml", "fixtures/simulate/*.load.yaml"],
      "shape": "parts-links/1", "name": "architecture", "contain": {"in": "in", "per": "per"},
      "views": [{"id": "architecture", "title": "Architecture", "layout": "rows"}]}]' \
  "$root/packs/cloudspec.yaml" > "$cb_out/fixtures.yaml"
# The manifest of the fixtures is no manifest of the pack: its tool differs (no `classes`), so it
# is trusted, and drawn, in a state directory of its own. Trusted in the run's state directory it
# would replace the trust of packs/cloudspec.yaml for the same checkout, which the row files after
# this one (cloudspec-simulate.sh) run under. The probe below is drawn there too.
cb_state=$cb_out/state
XDG_STATE_HOME=$cb_state "$metaspec" trust --manifest "$cb_out/fixtures.yaml" --pack "$cloud" > /dev/null 2>&1 || true
if XDG_STATE_HOME=$cb_state "$metaspec" render --manifest "$cb_out/fixtures.yaml" --pack "$cloud" --out "$cb_out/pages-fixtures" > "$cb_out/pages-fixtures.log" 2>&1; then
  cb_rows fixtures_ "cloudspec's fixtures" "$cb_out/unknown-fixtures.tsv" "$cb_out"/pages-fixtures/fixture/*.html
else
  echo "acceptance: render of cloudspec's fixtures failed ($cb_out/pages-fixtures.log)" >&2
  row cloudspec contracts:fixtures_render failed 0 "metaspec render of cloudspec's fixtures"
fi

# The colour of a block the pack does not have, from a probe of this run that does not depend on
# cloudspec's documents: a pack directory with one document whose one part names a word no pack
# has, drawn through a manifest that extends cloudspec (blocks and tool inherited, --base-pack the
# checkout); then the blocks of the site's presentation table in that colour, and the colours of
# its groups.
cb_probe=$cb_out/probe
mkdir -p "$cb_probe/architectures"
printf '%s\n' 'architecture: zz_probe' 'parts:' '  zz_part: { kind: zz_no_such_block }' > "$cb_probe/architectures/zz_probe.yaml"
yq '{"format": .format, "pack": "acceptance-probe", "title": "Probe", "visibility": "private", "extends": .pack,
     "documents": [.documents[] | select(.class == "architecture") | del(.exclude) | .paths = ["architectures/*.yaml"]]}' \
  "$root/packs/cloudspec.yaml" > "$cb_out/probe.yaml"
cb_unknown=
if XDG_STATE_HOME=$cb_state "$metaspec" render --manifest "$cb_out/probe.yaml" --pack "$cb_probe" --base-pack "$cloud" --out "$cb_out/pages-probe" > "$cb_out/pages-probe.log" 2>&1 \
  && [ -f "$cb_out/pages-probe/architecture/zz_probe.html" ]; then
  cb_unknown=$(page_data "$cb_out/pages-probe/architecture/zz_probe.html" |
    jq -r '[.scenes[].boxes[] | select(.id == "zz_part" and .group == "block the pack does not have") | .colour][0] // empty')
fi
[ -n "$cb_unknown" ] || echo "acceptance: the probe drew no part in a block the pack does not have ($cb_out/pages-probe.log)" >&2
cb_site=$(find "$work/docs-cloudspec" -name site.json 2> /dev/null | head -n 1)
cb_slate=- cb_colours=- cb_groups=-
if [ -n "$cb_site" ] && [ "$(jq '.presentation.blocks | length' "$cb_site")" -gt 0 ]; then
  if [ -n "$cb_unknown" ]; then
    cb_slate=$(jq --arg c "$cb_unknown" '[.presentation.blocks | to_entries[] | select(.value.colour == $c)] | length' "$cb_site")
    jq -r --arg c "$cb_unknown" '.presentation.blocks | to_entries[] | select(.value.colour == $c) | .key' "$cb_site" > "$cb_out/unknown-colour.txt"
  fi
  cb_groups=$(jq '.presentation.groups | length' "$cb_site")
  cb_colours=$(jq '[.presentation.groups[].colour] | unique | length' "$cb_site")
fi
row cloudspec contracts:unknown_colour "$cb_slate" 0 "blocks of cloudspec's site in the colour of a block the pack does not have (${cb_unknown:-none}, from a probe)"
row cloudspec contracts:group_colours "$cb_colours" "$cb_groups" "colours of the groups of cloudspec's site, one per group"

# The contract files beside the architectures and the KPI rows of contract blocks
# (story:contract-files-beside). The wants are read from cloudspec's checkout: the files
# architectures/*.contract.yaml, the stems under the contracts path, the domains of
# blocks/system.yaml (the name after the last dot) and the block words of the KPI catalogues.
yq -o=json '[.domains[] | split(".") | .[-1]] | unique' "$cloud/blocks/system.yaml" > "$cb_out/blocks.data"
for cb_cat in $(yq -r '[.kpis.path] | flatten | .[]' "$root/packs/cloudspec.yaml"); do
  yq -o=json '[.kpis[].block | select(type == "!!str")]' "$cloud/$cb_cat"
done | jq -s 'add // [] | unique' > "$cb_out/kpi-blocks.data"
yq -o=json -I=0 '.blocks.contracts.layer // {}' "$root/packs/cloudspec.yaml" |
  jq -r 'if .number == null then "" else "\(.number) \(.name)" end' > "$cb_out/contract-group.txt"
cb_group=$(cat "$cb_out/contract-group.txt")
cb_also_want=$(jq -rs '(.[0] - .[1]) | sort | join(",") | if . == "" then "none" else . end' \
  "$cb_out/contracts-beside.data" "$cb_out/contracts-path.data")
cb_broken=$(find "$cloud/architectures/broken" -name '*.contract.yaml' -type f 2> /dev/null |
  sed 's|.*/||; s/\.contract\.yaml$//' | sort -u | jq -R . | jq -s -c .)
cb_also=- cb_also_broken=- cb_rows=-
if [ -n "$cb_site" ]; then
  cb_also=$(jq -r --slurpfile p "$cb_out/contracts-path.data" \
    '[.presentation.blocks | to_entries[] | select(.value.route == null and .value.group != "planned") | .key] - $p[0]
     | sort | join(",") | if . == "" then "none" else . end' "$cb_site")
  cb_also_broken=$(jq -r --argjson b "${cb_broken:-[]}" --slurpfile c "$cb_out/contracts.data" \
    '[.presentation.blocks | to_entries[] | select(.value.route == null and .value.group != "planned") | .key
      | select(. as $k | ($b | index([$k])) != null and ($c[0] | index([$k])) == null)] | length' "$cb_site")
  cb_rows=$(jq -r --slurpfile k "$cb_out/kpi-blocks.data" --slurpfile c "$cb_out/contracts.data" \
    --slurpfile bl "$cb_out/blocks.data" --arg g "$cb_group" '
    ([.presentation.groups[] | select(.label == $g) | .colour][0]) as $colour
    | .presentation.blocks as $rows
    | [($k[0] - $bl[0])[] | select(. as $w | ($c[0] | index([$w])) != null)
       | select($rows[.].group == $g and $colour != null and $rows[.].colour == $colour)] | length' "$cb_site")
fi
cb_planned_want=$(jq -rs '.[0] - .[1] - .[2] | length' "$cb_out/kpi-blocks.data" "$cb_out/blocks.data" "$cb_out/contracts.data")
cb_rows_want=$(jq -rs '.[2] as $c | [(.[0] - .[1])[] | select(. as $w | ($c | index([$w])) != null)] | length' \
  "$cb_out/kpi-blocks.data" "$cb_out/blocks.data" "$cb_out/contracts.data")
echo "contracts: also $cb_also, of architectures/broken/ $cb_also_broken; planned want $(jq -rcs '.[0] - .[1] - .[2]' "$cb_out/kpi-blocks.data" "$cb_out/blocks.data" "$cb_out/contracts.data")"
row cloudspec contracts:also "$cb_also" "$cb_also_want" "contract blocks of cloudspec's site that are no file under ${cb_path:-the contracts path} = architectures/*.contract.yaml (${cb_also_broken} of architectures/broken/)"
row cloudspec contracts:planned "$(jq -r '.counts.planned_blocks // "-"' "$work/cloudspec.json")" "$cb_planned_want" "planned_blocks of pack check = block words of the KPI catalogue that are no block of blocks/system.yaml and no contract file"
row cloudspec contracts:kpi-contract-rows "$cb_rows" "$cb_rows_want" "rows of cloudspec's site for the contract words of the KPI catalogue in the group ${cb_group:-none} with its colour"
