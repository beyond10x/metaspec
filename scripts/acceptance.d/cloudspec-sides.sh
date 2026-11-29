# cloudspec-sides: the rows of the focus pages in the layout `sides` (story:focus-sections, D223
# to D230, D253 to D256), sourced by scripts/acceptance.sh after its wave rows. It uses row, page_data,
# $metaspec, $work, $root, $cloud, the pages acceptance.sh rendered into $work/pages-cloudspec and
# the lists $work/cloud-architectures and $work/cloud-broken. cloudspec main 7a52ba1 or later.
#
# Both drawn classes of packs/cloudspec.yaml draw their focus pages in `sides`. The wants do not
# depend on the manifest under test: they are read here at run time, with yq and jq, from the
# documents in $cloud in cloudspec's own words (format cloudspec-architecture/2: the mapping
# `parts`, each part's `kind`, `in` and `replicas`, the list `links` of `{from, to, carries,
# protocol}`, and each part's `provides[].via`, `<part>.<port>`, whose `contract` names the link).
# A link is a link of `links` or a `via` entry, between two parts of the file, from a part to
# another; a caller of a part is a part with a link to it, a callee a part it links to. A manifest
# that names other fields turns these rows red.
#
#   sides:layout         focus pages whose scene has layout sides, against the parts of the
#                        files (one focus page per part).
#   sides:callers        boxes of parts in the callers sections and in the callees sections over
#                        all focus pages, and the pages whose two sets equal the file's, against
#                        the distinct callers and callees of each part and the pages.
#   sides:edges          edges over all focus pages, against the links with the part at one end.
#   sides:label          edges on pages whose sorted labels equal the file's, against the links:
#                        a link's label is its `protocol` when it has one, else its `carries`
#                        (the `contract` of a `via` entry).
#   sides:sections       sections over all focus pages, and the pages whose sections equal the
#                        distinct `kind` per side (`other` for a part without one), then the same
#                        pages of the render with `group_over: 2` (below), against the file's and
#                        the pages twice: a group never takes a kind's section away (D253).
#   sides:group-default  group boxes over all focus pages, against 0 (no side of cloudspec's
#                        files holds more than 8 parts).
#   sides:group-scratch  with a copy of packs/cloudspec.yaml whose `sides` say `group_over: 2`,
#                        rendered in a state directory of its own: the group boxes whose page,
#                        side, id and members are a group of the file, and the boxes of no such
#                        group, against the groups of the file and 0. A group of the file: on a
#                        side of more than 2 parts, the parts whose `in` names the same holder
#                        and whose `kind` is the same, two or more (D253). Its id (D257):
#                        `group:<holder>` when the holder has one group on the page, else
#                        `group:<holder>:<kind>`, and `group:<holder>:<side>:<kind>` for a kind
#                        the holder has a group of on both sides.
#   sides:card           pages whose card (the middle box's lines up to the callees) is one line
#                        `<field>: <value>` per field of kind, in, replicas the part holds, then
#                        `<n> callers`, `<m> callees`, against the pages.
#   sides:selector       selector links over all focus pages, the links whose page is not
#                        written, and the pages whose regions and members equal the file's,
#                        against the regions (parts some part is `in`) and the parts of each
#                        part's region (the part when it holds parts, else its `in`), 0, and the
#                        pages.
#
# The lists are under $work/sides/.

sd_out=$work/sides
mkdir -p "$sd_out"
# cloudspec's words, not the manifest's
sd_by=kind
sd_in=in
sd_label='["protocol", "carries"]'
sd_card='["kind", "in", "replicas"]'
sd_over=2

# sd_want: jq on a document that writes, per part, what its focus page must hold
sd_want='
  def unmark: if type == "object" and (keys | sort) == ["value", "vary"] then .value else . end;
  def scalar: unmark | if type == "string" and length > 0 then . elif type == "number" or type == "boolean" then tostring else null end;
  def text: unmark | if type == "string" then . elif type == "array" then "[" + (map(text) | join(", ")) + "]" elif type == "object" then tojson else tostring end;
  def cut: if length <= 72 then . else .[:71] + "…" end;
  def plural($n; $one): if $n == 1 then "1 \($one)" else "\($n) \($one)s" end;
  (.parts // {} | if type == "object" then . else {} end) as $parts
  | ([$parts | keys[]]) as $ids
  | def holder($x): ($parts[$x] | if type == "object" then .[$in] else null end) | if type == "string" then . else null end;
    def value($x): ($parts[$x] | if type == "object" then .[$by] | scalar else null end) // "other";
  ([.links // [] | if type == "array" then .[] else empty end | objects
      | select((.from | type) == "string" and (.to | type) == "string")
      | select($parts[.from] != null and $parts[.to] != null and .from != .to)
      | . as $l
      | {from, to, label: (([$label[] as $f | $l[$f] | scalar | select(. != null)] | first)
                           // (if (.carries | type) == "string" then .carries else "?" end))}]
   + [$parts | to_entries[] | .key as $h | (.value | objects | .provides // [])
      | if type == "array" then .[] else empty end | objects
      | select((.via | type) == "string")
      | {from: $h, to: (.via | split(".")[0]), label: (if (.contract | type) == "string" then .contract else "?" end)}
      | select($parts[.to] != null and .from != .to)]) as $links
  | [$ids[] | . as $r | select(any($ids[]; holder(.) == $r))] as $regions
  | [$ids[] | . as $x
     | ([$links[] | select(.to == $x) | .from] | unique) as $callers
     | ([$links[] | select(.from == $x) | .to] | unique) as $callees
     | (if any($ids[]; holder(.) == $x) then $x else holder($x) end) as $region
     | def groups($side; $near): if ($near | length) > $over
         then [$near[] | {h: holder(.), v: value(.), p: .} | select(.h != null)] | group_by([.h, .v]) | map(select(length >= 2))
              | map({s: $side, h: .[0].h, v: .[0].v, m: (map(.p) | sort | join(","))})
         else [] end;
       def named($all): $all | map(. as $g
         | ([$all[] | select(.h == $g.h)] | length) as $n
         | ([$all[] | select(.h == $g.h and .v == $g.v)] | length) as $nv
         | (if $n == 1 then "group:\(.h)" elif $nv > 1 then "group:\(.h):\(.s):\(.v)" else "group:\(.h):\(.v)" end) as $id
         | "\($x) \(.s) \($id) \(.m)");
     {key: $x, value: {
       callers: $callers, callees: $callees,
       edges: ([$links[] | select(.to == $x or .from == $x)] | length),
       labels: ([$links[] | select(.to == $x or .from == $x) | .label] | sort),
       sections: {callers: ([$callers[] | value(.)] | unique), callees: ([$callees[] | value(.)] | unique)},
       card: ([$parts[$x] | objects | . as $p | $card[] | . as $f | select($p | has($f)) | "\($f): \($p[$f] | text)" | cut]
              + [plural($callers | length; "caller"), plural($callees | length; "callee")]),
       regions: $regions,
       members: (if $region == null then [] else [$ids[] | select(holder(.) == $region)] end),
       groups: named(groups("callers"; $callers) + groups("callees"; $callees))}}]
  | from_entries'

# sd_mine: jq on the data of the focus pages of one document (slurped) that writes, per page,
# what it holds
sd_mine='
  map(.scenes[0] as $s
    | ([$s.boxes[] | select(.parent == null and (.container | not))] | first) as $mid
    | def on($side): [$s.boxes[] | select((.parent // "") | startswith("side:\($side):"))];
      def parts($side): [on($side)[] | if (.members // []) | length > 0 then .members[] else .id end] | unique;
    {part: ($mid.id // "?"), layout: $s.view.layout,
     boxes: {callers: (on("callers") | length), callees: (on("callees") | length)},
     callers: parts("callers"), callees: parts("callees"),
     edges: ($s.edges | length), labels: ([$s.edges[].label] | sort),
     sections: {callers: ([$s.boxes[] | select(.id | startswith("side:callers:")) | .id | ltrimstr("side:callers:")] | sort),
                callees: ([$s.boxes[] | select(.id | startswith("side:callees:")) | .id | ltrimstr("side:callees:")] | sort)},
     card: (($mid.lines // []) as $l | ([range($l | length) | select($l[.] | test("^[0-9]+ callees?$"))] | last) as $k
            | if $k == null then $l else $l[: $k + 1] end),
     groups: [$s.boxes[] | select((.members // []) | length > 0)
              | "\($mid.id) \(.parent | split(":")[1]) \(.id) \(.members | sort | join(","))"],
     regions: (.selector.regions // null), members: (.selector.members // null)})'

# sd_pages <pages dir> <class> <file> <out>: the focus pages of the document's page, as sd_mine
# reads them
sd_pages() {
  sd_dir=$1/$2/$(basename "$3" .yaml)/focus
  if [ -d "$sd_dir" ]; then
    for sd_page in "$sd_dir"/*.html; do
      [ -f "$sd_page" ] && page_data "$sd_page"
    done | jq -s "$sd_mine" > "$4"
  else
    echo '[]' > "$4"
  fi
}

# sd_dangling <pages dir> <class> <file>: the selector links of the document's focus pages, one
# line each, `ok` or `dangling` before it
sd_dangling() {
  sd_dir=$1/$2/$(basename "$3" .yaml)/focus
  [ -d "$sd_dir" ] || return 0
  for sd_page in "$sd_dir"/*.html; do
    [ -f "$sd_page" ] || continue
    awk '/<section id="selector"/ { on = 1 } on { print } on && /<\/section>/ { exit }' "$sd_page" \
      | grep -o 'href="[^"]*"' | sed 's/^href="//; s/"$//' | while IFS= read -r sd_href; do
        if [ -f "$sd_dir/$sd_href" ]; then echo "ok $sd_href"; else echo "dangling $sd_page $sd_href"; fi
      done
  done
}

# The manifest copy with `group_over: 2`, trusted and rendered in a state directory of its own,
# so the run's trust of packs/cloudspec.yaml stays.
sd_state=$sd_out/state
mkdir -p "$sd_state"
yq "(.documents[] | select(.focus.sides != null) | .focus.sides.group_over) = $sd_over" \
  "$root/packs/cloudspec.yaml" > "$sd_out/cloudspec-group.yaml"
XDG_STATE_HOME=$sd_state "$metaspec" trust --manifest "$sd_out/cloudspec-group.yaml" --pack "$cloud" > /dev/null 2>&1 || true
sd_group_ok=1
if ! XDG_STATE_HOME=$sd_state "$metaspec" render --manifest "$sd_out/cloudspec-group.yaml" --pack "$cloud" \
  --out "$sd_out/pages-group" > "$sd_out/pages-group.log" 2>&1; then
  echo "acceptance: render with group_over: $sd_over failed ($sd_out/pages-group.log)" >&2
  sd_group_ok=0
fi

: > "$sd_out/groups-mine.txt"
: > "$sd_out/groups-own.txt"
: > "$sd_out/links.txt"
sd_parts=0 sd_sides=0
sd_cb=0 sd_eb=0 sd_cw=0 sd_ew=0 sd_near_eq=0
sd_edges=0 sd_edges_own=0 sd_labels=0
sd_sec=0 sd_sec_own=0 sd_sec_eq=0 sd_gsec_eq=0
sd_card_eq=0 sd_default_groups=0
sd_sel_eq=0 sd_sel_own=0
for sd_class in architecture broken-architecture; do
  case "$sd_class" in
    architecture) sd_list=$work/cloud-architectures ;;
    *) sd_list=$work/cloud-broken ;;
  esac
  while IFS= read -r sd_f; do
    [ -n "$sd_f" ] || continue
    yq -o=json '.' "$cloud/$sd_f" | jq --arg by "$sd_by" --arg in "$sd_in" --argjson label "$sd_label" \
      --argjson card "$sd_card" --argjson over "$sd_over" "$sd_want" > "$sd_out/want.json"
    sd_pages "$work/pages-cloudspec" "$sd_class" "$sd_f" "$sd_out/mine.json"
    sd_parts=$((sd_parts + $(jq 'length' "$sd_out/want.json")))
    jq -r --arg f "$sd_f" '.[] | .groups[] | "\($f) \(.)"' "$sd_out/want.json" >> "$sd_out/groups-own.txt"
    sd_dangling "$work/pages-cloudspec" "$sd_class" "$sd_f" >> "$sd_out/links.txt"
    # one line of numbers per document, summed below
    jq -r --slurpfile want "$sd_out/want.json" '
      $want[0] as $w
      | [.[] | select(.layout == "sides")] as $s
      | ($s | map(. as $m | $w[$m.part] as $o | select($o != null)
          | {cb: $m.boxes.callers, eb: $m.boxes.callees,
             near: (if $m.callers == $o.callers and $m.callees == $o.callees then 1 else 0 end),
             edges: $m.edges, labels: (if $m.labels == $o.labels then $m.edges else 0 end),
             sec: (($m.sections.callers | length) + ($m.sections.callees | length)),
             seceq: (if $m.sections == $o.sections then 1 else 0 end),
             card: (if $m.card == $o.card then 1 else 0 end),
             groups: ($m.groups | length),
             sel: (if ($m.regions // [] | sort) == ($o.regions | sort) and ($m.members // [] | sort) == ($o.members | sort) then 1 else 0 end)})) as $r
      | [($s | length), ($r | map(.cb) | add // 0), ($r | map(.eb) | add // 0), ($r | map(.near) | add // 0),
         ($r | map(.edges) | add // 0), ($r | map(.labels) | add // 0), ($r | map(.sec) | add // 0),
         ($r | map(.seceq) | add // 0), ($r | map(.card) | add // 0), ($r | map(.groups) | add // 0),
         ($r | map(.sel) | add // 0),
         ([$w[] | .callers | length] | add // 0), ([$w[] | .callees | length] | add // 0),
         ([$w[] | .edges] | add // 0),
         ([$w[] | (.sections.callers | length) + (.sections.callees | length)] | add // 0),
         ([$w[] | (.regions | length) + (.members | length)] | add // 0)]
      | map(tostring) | join(" ")' "$sd_out/mine.json" > "$sd_out/numbers.txt"
    read -r sd_n1 sd_n2 sd_n3 sd_n4 sd_n5 sd_n6 sd_n7 sd_n8 sd_n9 sd_n10 sd_n11 sd_n12 sd_n13 sd_n14 sd_n15 sd_n16 \
      < "$sd_out/numbers.txt"
    sd_sides=$((sd_sides + sd_n1)) sd_cb=$((sd_cb + sd_n2)) sd_eb=$((sd_eb + sd_n3)) sd_near_eq=$((sd_near_eq + sd_n4))
    sd_edges=$((sd_edges + sd_n5)) sd_labels=$((sd_labels + sd_n6)) sd_sec=$((sd_sec + sd_n7)) sd_sec_eq=$((sd_sec_eq + sd_n8))
    sd_card_eq=$((sd_card_eq + sd_n9)) sd_default_groups=$((sd_default_groups + sd_n10)) sd_sel_eq=$((sd_sel_eq + sd_n11))
    sd_cw=$((sd_cw + sd_n12)) sd_ew=$((sd_ew + sd_n13)) sd_edges_own=$((sd_edges_own + sd_n14))
    sd_sec_own=$((sd_sec_own + sd_n15)) sd_sel_own=$((sd_sel_own + sd_n16))
    if [ "$sd_group_ok" = 1 ]; then
      sd_pages "$sd_out/pages-group" "$sd_class" "$sd_f" "$sd_out/mine-group.json"
      jq -r --arg f "$sd_f" '.[] | .groups[] | "\($f) \(.)"' "$sd_out/mine-group.json" >> "$sd_out/groups-mine.txt"
      sd_n=$(jq -r --slurpfile want "$sd_out/want.json" '
        $want[0] as $w | [.[] | . as $m | $w[$m.part] as $o
          | select($o != null and $m.sections == $o.sections)] | length' "$sd_out/mine-group.json")
      sd_gsec_eq=$((sd_gsec_eq + sd_n))
      jq -r --slurpfile want "$sd_out/want.json" --arg f "$sd_f" '
        $want[0] as $w | .[] | . as $m | $w[$m.part] as $o
        | select($o != null and $m.sections != $o.sections)
        | "acceptance: \($f) \($m.part) (group_over: 2): sections \($m.sections), the file \($o.sections)"' \
        "$sd_out/mine-group.json" >&2
    fi
    jq -r --slurpfile want "$sd_out/want.json" --arg f "$sd_f" '
      $want[0] as $w | .[] | . as $m | $w[$m.part] as $o
      | if $o == null then "acceptance: \($f): a focus page of \($m.part), no part of the file"
        elif $m.layout != "sides" then "acceptance: \($f) \($m.part): layout \($m.layout)"
        else
          (if $m.callers != $o.callers or $m.callees != $o.callees then "acceptance: \($f) \($m.part): callers \($m.callers) callees \($m.callees), the file \($o.callers) \($o.callees)" else empty end),
          (if $m.labels != $o.labels then "acceptance: \($f) \($m.part): labels \($m.labels), the file \($o.labels)" else empty end),
          (if $m.sections != $o.sections then "acceptance: \($f) \($m.part): sections \($m.sections), the file \($o.sections)" else empty end),
          (if $m.card != $o.card then "acceptance: \($f) \($m.part): card \($m.card), the file \($o.card)" else empty end)
        end' "$sd_out/mine.json" >&2
  done < "$sd_list"
done
sort -o "$sd_out/groups-mine.txt" "$sd_out/groups-mine.txt"
sort -o "$sd_out/groups-own.txt" "$sd_out/groups-own.txt"
sd_g_match=$(comm -12 "$sd_out/groups-mine.txt" "$sd_out/groups-own.txt" | wc -l | tr -d ' ')
sd_g_extra=$(comm -23 "$sd_out/groups-mine.txt" "$sd_out/groups-own.txt" | wc -l | tr -d ' ')
sd_g_own=$(wc -l < "$sd_out/groups-own.txt" | tr -d ' ')
sd_g_pages=$(cut -d' ' -f1,2 "$sd_out/groups-own.txt" | sort -u | wc -l | tr -d ' ')
[ "$sd_g_extra" = 0 ] || { echo "acceptance: group boxes of no group of the file:" >&2; comm -23 "$sd_out/groups-mine.txt" "$sd_out/groups-own.txt" | sed 's/^/  /' >&2; }
[ "$sd_g_match" = "$sd_g_own" ] || { echo "acceptance: groups of the file without their box:" >&2; comm -13 "$sd_out/groups-mine.txt" "$sd_out/groups-own.txt" | sed 's/^/  /' >&2; }
sd_links=$(grep -c . "$sd_out/links.txt" || true)
sd_dang=$(grep -c '^dangling ' "$sd_out/links.txt" || true)
[ "$sd_dang" = 0 ] || { echo "acceptance: selector links to no written page:" >&2; grep '^dangling ' "$sd_out/links.txt" | sed 's/^/  /' >&2; }

row cloudspec sides:layout "$sd_sides" "$sd_parts" \
  "focus pages whose scene has layout sides = parts of the files (yq)"
row cloudspec sides:callers "$sd_cb $sd_eb $sd_near_eq" "$sd_cw $sd_ew $sd_parts" \
  "caller and callee boxes, pages whose sets equal = distinct callers and callees through links and provides[].via (yq), pages"
row cloudspec sides:edges "$sd_edges" "$sd_edges_own" \
  "edges of the focus pages = links with the part at one end, no self link (yq)"
row cloudspec sides:label "$sd_labels" "$sd_edges_own" \
  "edges on pages whose sorted labels equal the file's = links, each labelled protocol, else carries (yq)"
row cloudspec sides:sections "$sd_sec $sd_sec_eq $sd_gsec_eq" "$sd_sec_own $sd_parts $sd_parts" \
  "sections, pages whose sections equal, the same with group_over: $sd_over = distinct kind per side, other for none (yq), pages, pages"
row cloudspec sides:group-default "$sd_default_groups" 0 \
  "group boxes with the default group_over (8)"
row cloudspec sides:group-scratch "$sd_g_match $sd_g_extra" "$sd_g_own 0" \
  "group boxes with group_over: $sd_over (manifest copy, own state directory) = groups of the file by in and kind on sides of more than $sd_over parts (yq; on $sd_g_pages pages), and 0"
row cloudspec sides:card "$sd_card_eq" "$sd_parts" \
  "pages whose card lines are kind, in, replicas held by the part, then the callers and callees = the file's (yq)"
row cloudspec sides:selector "$sd_links $sd_dang $sd_sel_eq" "$sd_sel_own 0 $sd_parts" \
  "selector links, links to no written page, pages whose regions and members equal = regions and the parts of each part's region (yq), 0, pages"
