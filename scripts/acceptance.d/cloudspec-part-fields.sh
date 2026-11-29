# cloudspec-part-fields: the rows of story:part-structured-fields (D200 to D202), sourced by
# scripts/acceptance.sh after its wave rows. It uses row, page_data, $root, $work, $cloud, $rows,
# the lists $work/cloud-architectures and $work/cloud-broken, and the pages acceptance.sh rendered
# into $work/pages-cloudspec, $work/pages-orgspec and $work/pages-agenticspec.
#
# The ref is the first entry of `refs` of the class architecture in packs/cloudspec.yaml, read
# with yq: `<name>[].<key>`, its `carries` and its `split`. An entry is a record of the part field
# <name> whose <key> names something as D200 reads it (a text that is not empty, a number or a
# boolean as its text, a marked place `{value, vary}` as its value), read with yq from
# cloudspec's files (each document of the two lists); its holder is the part, its target the
# text before the first `split`, not empty. Every want is read at run time.
#
#   fields:via-links              links with `added_by` (the ref's field) over the pages of both
#                                 classes, against the entries of both lists.
#   fields:via-ends               on the example pages, the entries that have a link with
#                                 `added_by` whose from, to, carries and fields.<key> are the
#                                 holder, the target, the record's <carries> and the <key> text,
#                                 against the entries of the examples.
#   fields:via-drawn              edges with `added_by` in the default scene (`.scenes[0]`) of
#                                 the example pages, against the entries of the examples.
#   fields:focus-neighbour        for each holder of an entry in architectures/model-gateway.yaml,
#                                 the parts and links of its focus page, against the holder, every
#                                 part one link of the file or one entry away, and the links of the
#                                 file and the entries among them.
#   fields:tables-rows            per part field provides, routes and devices (named here, not
#                                 read from the manifest, so a table the manifest drops turns it
#                                 red): the rows of the focus-page tables of the example pages
#                                 whose `at` is the field, against the records of that field over
#                                 the parts whose field holds a non-empty list of records.
#   fields:other-links-unchanged  the links with `added_by` on the pages of orgspec and
#                                 agenticspec, and the rows examples:parts-links and
#                                 broken:parts-links (which count the links without `added_by`,
#                                 D202), against 0 and both rows equal.

pf_out=$work/part-fields
mkdir -p "$pf_out"
yq -o=json -I=0 '.documents[] | select(.class == "architecture") | .refs[0] // {}' "$root/packs/cloudspec.yaml" > "$pf_out/ref.json"
pf_field=$(jq -r '.field // ""' "$pf_out/ref.json")

# name: a value as D200 reads a name: a marked place `{value, vary}` as its value, a text as it
# is, a number or a boolean as its text, anything else none; word: a name that is not empty
pf_word='def name: (if type == "object" and length == 2 and has("value") and has("vary") then .value else . end)
  | if type == "string" then . elif type == "number" or type == "boolean" then tostring else null end;
  def word: name | if . == "" then null else . end;'

# pf_entries <file>: the entries of one document of cloudspec, one JSON line each:
# {holder, target, carries, text}
pf_entries() {
  yq -o=json '.' "$cloud/$1" | jq -c --slurpfile ref "$pf_out/ref.json" "$pf_word"'
    $ref[0] as $r
    | ($r.field // "" | split("[].")) as $p
    | select(($p | length) == 2)
    | (.parts // {}) | objects | to_entries[] | select(.value | type == "object") | .key as $holder
    | (.value[$p[0]] // []) | arrays | .[] | objects
    | (.[$p[1]] | word) as $text | select($text != null)
    | (if $r.split then ($text | split($r.split))[0] else $text end) as $target
    | select($target != "")
    | {holder: $holder, target: $target,
       carries: (if $r.carries then (.[$r.carries] | name) else null end), text: $text}'
}

# pf_page <class> <file>: the page of a document of cloudspec
pf_page() {
  echo "$work/pages-cloudspec/$1/$(basename "$2" .yaml).html"
}

pf_links=0 pf_entries_all=0 pf_ends=0 pf_entries_ex=0 pf_drawn=0
for pf_class in architecture broken-architecture; do
  case "$pf_class" in architecture) pf_list=$work/cloud-architectures ;; *) pf_list=$work/cloud-broken ;; esac
  while IFS= read -r pf_f; do
    [ -n "$pf_f" ] || continue
    pf_entries "$pf_f" > "$pf_out/entries.jsonl"
    pf_n=$(wc -l < "$pf_out/entries.jsonl" | tr -d ' ')
    pf_entries_all=$((pf_entries_all + pf_n))
    pf_p=$(pf_page "$pf_class" "$pf_f")
    if [ ! -f "$pf_p" ]; then
      echo "acceptance: no page for $pf_f" >&2
      continue
    fi
    page_data "$pf_p" > "$pf_out/page.json"
    pf_links=$((pf_links + $(jq --arg by "$pf_field" '[.graph.links[] | select(.added_by == $by)] | length' "$pf_out/page.json")))
    [ "$pf_class" = architecture ] || continue
    pf_entries_ex=$((pf_entries_ex + pf_n))
    pf_key=$(jq -r '.field | split("[].")[1] // ""' "$pf_out/ref.json")
    pf_ends=$((pf_ends + $(jq -n --slurpfile page "$pf_out/page.json" --slurpfile want "$pf_out/entries.jsonl" --arg by "$pf_field" --arg key "$pf_key" "$pf_word"'
      [$page[0].graph.links[] | select(.added_by == $by) | {holder: .from, target: .to, carries: .carries, text: (.fields[$key] | word)}] as $got
      | [$want[] | select(. as $w | $got | index([$w]))] | length')))
    pf_drawn=$((pf_drawn + $(jq '[.scenes[0].edges[]? | select(.added_by)] | length' "$pf_out/page.json")))
  done < "$pf_list"
done
row cloudspec fields:via-links "$pf_links" "$pf_entries_all" "links added by $pf_field on the pages of both classes = its entries in cloudspec's files (yq)"
row cloudspec fields:via-ends "$pf_ends" "$pf_entries_ex" "added links of the examples whose from, to, carries and text are each entry's holder, target, carries and text"
row cloudspec fields:via-drawn "$pf_drawn" "$pf_entries_ex" "edges with added_by in the default scene of the examples = entries of the examples"

# fields:focus-neighbour, on architectures/model-gateway.yaml
pf_f=architectures/model-gateway.yaml
pf_mine= pf_own=
if grep -qx "$pf_f" "$work/cloud-architectures"; then
  pf_entries "$pf_f" > "$pf_out/entries.jsonl"
  yq -o=json '.' "$cloud/$pf_f" > "$pf_out/doc.json"
  for pf_holder in $(jq -r '.holder' "$pf_out/entries.jsonl" | sort -u); do
    pf_want=$(jq -r -n --slurpfile doc "$pf_out/doc.json" --slurpfile e "$pf_out/entries.jsonl" --arg h "$pf_holder" '
      ($doc[0].parts // {} | keys) as $parts
      | ([$doc[0].links[]? | {from, to}] + [$e[] | {from: .holder, to: .target}]) as $all
      | ([$h] + [$all[] | select(.from == $h) | .to] + [$all[] | select(.to == $h) | .from]
         | map(select(. as $x | $parts | index([$x]))) | unique) as $near
      | "\($near | length) \([$all[] | select((.from as $x | $near | index([$x])) and (.to as $x | $near | index([$x])))] | length)"')
    pf_fp=$(grep -l "<h1>Focus on <code>$pf_holder</code></h1>" "$(dirname "$(pf_page architecture "$pf_f")")/$(basename "$pf_f" .yaml)"/focus/*.html 2> /dev/null | head -n 1)
    if [ -n "$pf_fp" ]; then
      pf_got=$(page_data "$pf_fp" | jq -r '"\(.graph.parts | length) \(.graph.links | length)"')
    else
      echo "acceptance: no focus page of $pf_holder in $pf_f" >&2
      pf_got=-
    fi
    pf_mine="$pf_mine$pf_holder:$pf_got;" pf_own="$pf_own$pf_holder:$pf_want;"
  done
fi
[ -n "$pf_own" ] || pf_own="an entry in $pf_f"
row cloudspec fields:focus-neighbour "$(printf '%s' "${pf_mine:--}" | tr ' ' '/')" "$(printf '%s' "$pf_own" | tr ' ' '/')" "parts/links of the focus page of each holder in $pf_f = its neighbours through links and entries (yq)"

# fields:tables-rows over the examples, per part field cloudspec writes as a list of records:
# the rows of the focus-page tables whose `at` is the field, against its records
pf_ats="provides routes devices"
printf '%s\n' $pf_ats | jq -R . | jq -s -c . > "$pf_out/ats.json"
: > "$pf_out/rows.jsonl"
: > "$pf_out/records.jsonl"
while IFS= read -r pf_f; do
  [ -n "$pf_f" ] || continue
  pf_dir=$work/pages-cloudspec/architecture/$(basename "$pf_f" .yaml)/focus
  for pf_fp in "$pf_dir"/*.html; do
    [ -f "$pf_fp" ] || continue
    page_data "$pf_fp" | jq -c '[.tables[]? | {at, n: (.rows | length)}]' >> "$pf_out/rows.jsonl"
  done
  yq -o=json '.' "$cloud/$pf_f" | jq -c --slurpfile ats "$pf_out/ats.json" '
    [(.parts // {}) | objects | to_entries[] | select(.value | type == "object") | .value as $v
     | $ats[0][] | . as $at | $v[$at] | select(type == "array" and length > 0 and all(.[]; type == "object"))
     | {at: $at, n: length}]' >> "$pf_out/records.jsonl"
done < "$work/cloud-architectures"
# pf_per <file>: "<field> <n>, ..." for each of $pf_ats
pf_per() {
  jq -r -s --slurpfile ats "$pf_out/ats.json" '[.[][]] as $all | [$ats[0][] | . as $at | "\($at) \([$all[] | select(.at == $at) | .n] | add // 0)"] | join(", ")' "$1"
}
row cloudspec fields:tables-rows "$(pf_per "$pf_out/rows.jsonl")" "$(pf_per "$pf_out/records.jsonl")" "table rows on the focus pages of the examples, per field, = records of each part (yq)"

# fields:other-links-unchanged
pf_other=0
for pf_dir in "$work/pages-orgspec" "$work/pages-agenticspec"; do
  if [ ! -d "$pf_dir" ]; then
    echo "acceptance: no pages at $pf_dir" >&2
    pf_other=-
    break
  fi
  for pf_p in "$pf_dir"/*/*.html; do
    [ -f "$pf_p" ] || continue
    pf_other=$((pf_other + $(page_data "$pf_p" | jq '[.graph.links[] | select(.added_by)] | length')))
  done
done
pf_named() {
  awk -F '\t' -v c="$1" '$1 == "cloudspec" && $2 == c { print $3 "/" $4; exit }' "$rows"
}
pf_ex=$(pf_named examples:parts-links) pf_br=$(pf_named broken:parts-links)
row cloudspec fields:other-links-unchanged "$pf_other ${pf_ex:--} ${pf_br:--}" \
  "0 ${pf_ex#*/}/${pf_ex#*/} ${pf_br#*/}/${pf_br#*/}" "links with added_by on the orgspec and agenticspec pages; examples:parts-links and broken:parts-links equal (D202)"
