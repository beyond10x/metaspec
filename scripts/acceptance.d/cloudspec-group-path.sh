# cloudspec-group-path: the rows of a group's `by` read as a path (story:group-by-path, D350 to
# D359a), sourced by scripts/acceptance.sh after its wave rows (it uses row, page_data,
# $metaspec, $work, $root, $cloud and the lists $work/cloud-architectures and $work/cloud-broken).
#
# A scratch pack holds cloudspec's blocks, contracts and KPIs and two architectures made here
# from $cloud/fixtures/render/shop.yaml: `shop` without `in` on its needs (the parts with
# `engines`) and with three more needs of key_value_store, `engines.required` [valkey] twice and
# [memcached] once; `shop-both` is `shop` with a need of [valkey, memcached], one of [memcached,
# valkey, valkey], two of the one text ["valkey, memcached"] and two needs without
# `engines.required`. A scratch copy of packs/cloudspec.yaml adds to the class architecture the
# view `group-path`, `collapse: { groups: [{ block: key_value_store, by: engines.required }] }`;
# a second copy names `engines.nope` instead. The pack's tool is trusted in no state directory of
# this file: the pages carry no finding. The wants are read with yq from the scratch documents,
# never from a page under test.
#
#   group-path:valkey     the members of the box key_value_store=valkey of `shop`, against the
#                         needs of `shop` whose first required engine is valkey.
#   group-path:memcached  the boxes of `shop` that are the needs whose first required engine is
#                         memcached drawn as plain parts, and the boxes key_value_store=memcached,
#                         against those needs and 0.
#   group-path:two        the members of the box `key_value_store=memcached,valkey` of
#                         `shop-both` and whether its title starts with
#                         `key_value_store=memcached, valkey`, against its needs whose required
#                         engines are the set of those two (D358) and 1.
#   group-path:text       the members of the box `key_value_store=valkey, memcached` of
#                         `shop-both`, against its needs whose one required engine is that text:
#                         a list whose joined text equals another's is another box (D359).
#   group-path:none       the members of the box key_value_store= of `shop-both` and whether its
#                         title starts with `key_value_store (no engines.required)`, against its
#                         needs of key_value_store without required engines and 1.
#   group-path:warn       `view_unknown_group_field` on the view group-path in `metaspec pack
#                         check` of the scratch pack, with `engines.required` and with
#                         `engines.nope`, against 0 and 1.
#   group-path:scalar     cloudspec itself, rendered with a scratch copy of packs/cloudspec.yaml
#                         whose class architecture adds the view `group-scalar`, `collapse: {
#                         groups: [{ block: actors, by: external }, { block: resources, by: tier },
#                         { block: edge, by: protocol }, { block: infrastructure, by: min_size }]
#                         }` (plain keys of scalar values), `by` read from that manifest: the
#                         group boxes and plain parts of the grouped blocks of that view on every
#                         page that agree with the documents both ways (D359a, at gp_check),
#                         against all of them; for the reach, 1 when there is a box and 1 when
#                         there is such a plain part.
#
# The pages and lists are under $work/group-path/.

gp_out=$work/group-path
gp_pack=$gp_out/pack
gp_state=$gp_out/state
rm -rf "$gp_out"
mkdir -p "$gp_pack/architectures" "$gp_state"
for gp_dir in blocks contracts kpis; do
  [ -d "$cloud/$gp_dir" ] && cp -R "$cloud/$gp_dir" "$gp_pack/$gp_dir"
done

# the two architectures of the scratch pack
yq '.architecture = "shop"
    | del(.parts[] | select(has("engines")) | .in)
    | .parts.cache-two = {"kind": "key_value_store", "engines": {"required": ["valkey"]}}
    | .parts.cache-three = {"kind": "key_value_store", "engines": {"required": ["valkey"]}}
    | .parts.cache-memo = {"kind": "key_value_store", "engines": {"required": ["memcached"]}}' \
  "$cloud/fixtures/render/shop.yaml" < /dev/null > "$gp_pack/architectures/shop.yaml"
yq '.architecture = "shop-both"
    | .parts.cache-both = {"kind": "key_value_store", "engines": {"required": ["valkey", "memcached"]}}
    | .parts.cache-either = {"kind": "key_value_store", "engines": {"required": ["memcached", "valkey", "valkey"]}}
    | .parts.cache-text-a = {"kind": "key_value_store", "engines": {"required": ["valkey, memcached"]}}
    | .parts.cache-text-b = {"kind": "key_value_store", "engines": {"required": ["valkey, memcached"]}}
    | .parts.cache-any = {"kind": "key_value_store"}
    | .parts.cache-open = {"kind": "key_value_store", "engines": {"refused": ["memcached"]}}' \
  "$gp_pack/architectures/shop.yaml" < /dev/null > "$gp_pack/architectures/shop-both.yaml"

# gp_manifest <out> <view as YAML>: packs/cloudspec.yaml with the view added to the class
# architecture
gp_manifest() {
  gp_view=$2 yq '(.documents[] | select(.class == "architecture") | .views) += [env(gp_view)]' \
    "$root/packs/cloudspec.yaml" < /dev/null > "$1"
}
gp_manifest "$gp_out/path.yaml" '{id: group-path, title: Group path, layout: rows, collapse: {groups: [{block: key_value_store, by: engines.required}]}}'
gp_manifest "$gp_out/nope.yaml" '{id: group-path, title: Group path, layout: rows, collapse: {groups: [{block: key_value_store, by: engines.nope}]}}'
gp_manifest "$gp_out/scalar.yaml" '{id: group-scalar, title: Group scalar, layout: rows, collapse: {groups: [{block: actors, by: external}, {block: resources, by: tier}, {block: edge, by: protocol}, {block: infrastructure, by: min_size}]}}'

# gp_render <manifest> <pack> <out>: the pages, the tool not trusted
gp_render() {
  rm -rf "$3"
  XDG_STATE_HOME=$gp_state "$metaspec" render --manifest "$1" --pack "$2" --out "$3" > "$3.log" 2>&1 \
    || echo "acceptance: render of $2 with $1 failed ($3.log)" >&2
}
gp_render "$gp_out/path.yaml" "$gp_pack" "$gp_out/pages-path"
gp_render "$gp_out/scalar.yaml" "$cloud" "$gp_out/pages-scalar"

# gp_members <stem> <box id>: the sorted members of a box of the view group-path, one line (none
# for no member)
gp_members() {
  gp_page=$gp_out/pages-path/architecture/$1.html
  [ -f "$gp_page" ] || { echo "acceptance: no page $gp_page" >&2; echo none; return; }
  page_data "$gp_page" | jq -r --arg id "$2" \
    '[.scenes[] | select(.view.id == "group-path") | .boxes[] | select(.id == $id and .collapsed != null)
      | .collapsed.members[]] | sort | join(" ") | if . == "" then "none" else . end'
}
# gp_want <stem> <jq filter on a part>: the sorted ids of the parts of the scratch document (read
# with yq) the filter selects, one line (none for no part)
gp_want() {
  yq -o=json -I=0 '.' "$gp_pack/architectures/$1.yaml" < /dev/null \
    | jq -r '[.parts | to_entries[] | select(.value | '"$2"') | .key] | sort | join(" ") | if . == "" then "none" else . end'
}

row cloudspec group-path:valkey "$(gp_members shop key_value_store=valkey)" \
  "$(gp_want shop '.kind == "key_value_store" and .engines.required[0] == "valkey"')" \
  "yq: needs of shop whose first required engine is valkey"

gp_memo=$(gp_want shop '.kind == "key_value_store" and .engines.required[0] == "memcached"')
gp_page=$gp_out/pages-path/architecture/shop.html
gp_plain=$(page_data "$gp_page" | jq -r --arg ids "$gp_memo" \
  '[.scenes[] | select(.view.id == "group-path") | .boxes[]
     | select(.ghost != true and .collapsed == null and (.id as $i | $ids | split(" ") | index([$i]) != null)) | .id]
   | sort | join(" ") | if . == "" then "none" else . end')
gp_boxes=$(page_data "$gp_page" | jq '[.scenes[] | select(.view.id == "group-path") | .boxes[]
  | select(.id == "key_value_store=memcached")] | length')
row cloudspec group-path:memcached "$gp_plain $gp_boxes" "$gp_memo 0" \
  "yq: needs of shop whose first required engine is memcached, plain; no box of them"

gp_title=$(page_data "$gp_out/pages-path/architecture/shop-both.html" | jq -r \
  '[.scenes[] | select(.view.id == "group-path") | .boxes[] | select(.id == "key_value_store=memcached,valkey")
    | .title | startswith("key_value_store=memcached, valkey\n")] | if . == [true] then 1 else 0 end')
row cloudspec group-path:two "$(gp_members shop-both 'key_value_store=memcached,valkey') $gp_title" \
  "$(gp_want shop-both '.kind == "key_value_store" and ((.engines.required // []) | unique) == ["memcached", "valkey"]') 1" \
  "yq: needs of shop-both whose required engines are the set memcached, valkey; the box's title"

row cloudspec group-path:text "$(gp_members shop-both 'key_value_store=valkey, memcached')" \
  "$(gp_want shop-both '.kind == "key_value_store" and (.engines.required // []) == ["valkey, memcached"]')" \
  "yq: needs of shop-both whose one required engine is the text 'valkey, memcached'"

gp_title=$(page_data "$gp_out/pages-path/architecture/shop-both.html" | jq -r \
  '[.scenes[] | select(.view.id == "group-path") | .boxes[] | select(.id == "key_value_store=")
    | .title | startswith("key_value_store (no engines.required)")] | if . == [true] then 1 else 0 end')
row cloudspec group-path:none "$(gp_members shop-both key_value_store=) $gp_title" \
  "$(gp_want shop-both '.kind == "key_value_store" and ((.engines.required // []) | length) == 0') 1" \
  "yq: needs of shop-both without required engines; the box's title"

# gp_warned <manifest>: the warnings view_unknown_group_field of the view group-path
gp_warned() {
  XDG_STATE_HOME=$gp_state "$metaspec" pack check --manifest "$1" --pack "$gp_pack" --json 2> /dev/null \
    | jq '[.warnings[] | select(.code == "view_unknown_group_field" and .subject == "view:architecture/group-path")] | length'
}
row cloudspec group-path:warn "$(gp_warned "$gp_out/path.yaml") $(gp_warned "$gp_out/nope.yaml")" "0 1" \
  "pack check of the scratch pack: by engines.required, by engines.nope"

# group-path:scalar: one line per group box and per plain part of a grouped block of the view
# group-scalar, `ok box`, `ok part` or `bad <page> box|part <id>`. `by` of each block comes from
# the scratch manifest ($gp_groups), each value from the document, as D351, D358 and D359 say:
# the items (a scalar's text; a list of scalars deduplicated and sorted; else none) and the id
# (one item as it is; else each with `\` and `,` escaped, joined with `,`). A box: its members
# share one value, its id is `<block>=<id of that value>` (a `#n` after it aside), its `parts`
# its number of members. A plain part of a grouped block in no region, holding none and hosted
# by none (`per`): no box of its block has the id of its value, and no other such part has its
# value; else it would be a member.
gp_groups=$(yq -o=json -I=0 '.documents[] | select(.class == "architecture") | .views[]
  | select(.id == "group-scalar") | .collapse.groups' "$gp_out/scalar.yaml" < /dev/null)
gp_contain=$(yq -o=json -I=0 '.documents[] | select(.class == "architecture") | .contain' \
  "$gp_out/scalar.yaml" < /dev/null)
gp_check='
  def items:
    if type == "array" then
      (if length > 0 and all(.[]; (type == "string" or type == "number" or type == "boolean") and tostring != "")
       then map(tostring) | unique else [] end)
    elif type == "string" or type == "number" or type == "boolean" then [tostring] | map(select(. != ""))
    else [] end;
  def idtext: if length == 1 then .[0] else map(gsub("\\\\"; "\\\\") | gsub(","; "\\,")) | join(",") end;
  def val($p; $f): ($doc.parts[$p] // {})[$f] | items;
  def bare: sub("#[0-9]+$"; "");
  ($groups | map({key: .block, value: .by}) | from_entries) as $by
  | [.scenes[] | select(.view.id == "group-scalar") | .boxes[] | select(.ghost != true)] as $bs
  | [$bs[] | select(((.collapsed.members // []) | length) > 0)] as $boxes
  | [$doc.parts | to_entries[] | .value[$contain.in] // empty | strings] as $holders
  | def free($id): ($doc.parts[$id][$contain.in] // null) as $in
      | ($doc.parts[$id][$contain.per] // null) as $per
      | (($in | type) != "string" or $doc.parts[$in] == null) and ($holders | index([$id]) == null)
        and (($per | type) != "string" or $per == $id or $doc.parts[$per] == null);
    [$bs[] | select(.collapsed == null and (.block as $k | $by | has($k))
      and $doc.parts[.id] != null and free(.id))] as $plain
  | ($boxes[] | . as $b | $by[$b.block] as $f
     | [$b.collapsed.members[] | val(.; $f)] as $vs
     | if $f != null and ($vs | unique | length) == 1
          and ($b.id | bare) == "\($b.block)=\($vs[0] | idtext)"
          and $b.collapsed.parts == ($b.collapsed.members | length)
       then "ok box" else "bad \($d) box \($b.id)" end),
    ($plain[] | . as $p | $by[$p.block] as $f | val($p.id; $f) as $v
     | if ([$boxes[] | select(.block == $p.block and (.id | bare) == "\($p.block)=\($v | idtext)")] | length) == 0
          and ([$plain[] | select(.block == $p.block and val(.id; $f) == $v)] | length) == 1
       then "ok part" else "bad \($d) part \($p.id)" end)'
: > "$gp_out/scalar.txt"
for gp_class in architecture broken-architecture; do
  case "$gp_class" in
    architecture) gp_list=$work/cloud-architectures ;;
    *) gp_list=$work/cloud-broken ;;
  esac
  while IFS= read -r gp_f; do
    [ -n "$gp_f" ] || continue
    gp_page=$gp_out/pages-scalar/$gp_class/$(basename "$gp_f" .yaml).html
    [ -f "$gp_page" ] || { echo "acceptance: no page $gp_page" >&2; echo "bad $gp_f no page" >> "$gp_out/scalar.txt"; continue; }
    gp_doc=$(yq -o=json -I=0 '.' "$cloud/$gp_f" < /dev/null)
    page_data "$gp_page" | jq -r --argjson doc "$gp_doc" --argjson groups "$gp_groups" --argjson contain "$gp_contain" --arg d "$gp_f" \
      "$gp_check" >> "$gp_out/scalar.txt" || echo "bad $gp_f jq" >> "$gp_out/scalar.txt"
  done < "$gp_list"
done
grep '^bad ' "$gp_out/scalar.txt" | sed 's/^/acceptance: group-path:scalar: /' >&2
gp_all=$(wc -l < "$gp_out/scalar.txt" | tr -d ' ')
gp_ok=$(grep -c '^ok ' "$gp_out/scalar.txt")
row cloudspec group-path:scalar "$gp_ok" "$gp_all" \
  "yq: group boxes and plain parts of grouped blocks of group-scalar; members and values agree with the documents both ways"
gp_reach() { grep -q "^ok $1\$" "$gp_out/scalar.txt" && echo 1 || echo 0; }
row cloudspec group-path:scalar-reach "$(gp_reach box) $(gp_reach part)" "1 1" \
  "a group box and a plain part of a grouped block of group-scalar on a page of cloudspec"
