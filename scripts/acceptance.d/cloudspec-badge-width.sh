# cloudspec-badge-width: the rows of story:badge-width (D313, D314): a badge never widens its
# box, sourced by scripts/acceptance.sh after its wave rows (it uses row, page_data, $metaspec,
# $work, $root, $cloud and the lists $work/cloud-architectures and $work/cloud-broken).
# cloudspec main f0b606e or later.
#
# Two scratch copies of packs/cloudspec.yaml are rendered, each with its tool trusted in a state
# directory of this file: `hubs` gives the views `architecture` (layout nested) and `layers`
# (layout rows) of every class `hubs: { in_degree: $bw_degree }`; `plain` drops `hubs` from every
# view. Each want is read from the same document rendered by `plain`, never from `hubs`. The
# acceptance is per box, not per scene (D314): a scene's width also depends on the order of the
# boxes in the bands of `rows`, which the links left as edges decide.
#
#   badge:boxes      the boxes of the scenes `architecture` and `layers` of every page of both
#                    classes that are wider with hubs than the same box (document, view, id,
#                    parent, ghost) without, per layout, and the scenes of the documents
#                    $bw_docs that draw a badge in both views, against 0, 0 and two per
#                    document of that list.
#   badge:host-pool  the widths of the boxes $bw_boxes in both views of
#                    architectures/host-pool.yaml, against the same boxes without hubs.
#   badge:inside     the badges of those scenes outside every box of their caller's id, and the
#                    pairs of badges of one scene that overlap, against 0 and 0 (with a badge
#                    drawn at all).
#
# The files are under $work/badge-width/.

bw_degree=3
bw_docs="groups groups-host host-daemon host-pool host-services"
bw_boxes="node-refresh pool-daemon workstation"
bw_out=$work/badge-width
bw_state=$bw_out/state
rm -rf "$bw_out"
mkdir -p "$bw_out" "$bw_state"

yq '(.documents[] | select(has("views")) | .views[] | select(.id == "architecture" or .id == "layers")).hubs = {"in_degree": '"$bw_degree"'}' \
  "$root/packs/cloudspec.yaml" > "$bw_out/cloudspec-hubs.yaml"
yq 'del(.documents[].views[]?.hubs)' "$root/packs/cloudspec.yaml" > "$bw_out/cloudspec-plain.yaml"

# bw_render <side>: cloudspec rendered with $bw_out/cloudspec-<side>.yaml into $bw_out/pages-<side>
bw_render() {
  XDG_STATE_HOME=$bw_state "$metaspec" trust --manifest "$bw_out/cloudspec-$1.yaml" --pack "$cloud" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$bw_state "$metaspec" render --manifest "$bw_out/cloudspec-$1.yaml" --pack "$cloud" \
    --out "$bw_out/pages-$1" > "$bw_out/pages-$1.log" 2>&1 \
    || echo "acceptance: render of cloudspec with $bw_out/cloudspec-$1.yaml failed ($bw_out/pages-$1.log)" >&2
}
bw_render hubs
bw_render plain

# bw_boxes_jq: per box of the scenes `architecture` and `layers` of a page, the line
# `<document>|<view>|<id>|<parent>|<ghost> <layout> <width>`
bw_boxes_jq='
  .scenes[] | select(.view.id == "architecture" or .view.id == "layers") | . as $s
  | .boxes[] | "\($d)|\($s.view.id)|\(.id)|\(.parent // "-")|\(.ghost // false) \($s.view.layout) \(.w)"'
# bw_badges_jq: per scene `architecture` and `layers` of a page, the line
# `<document> <view> <badges> <outside> <overlapping pairs>`
bw_badges_jq='
  .scenes[] | select(.view.id == "architecture" or .view.id == "layers") | . as $s
  | (.badges // []) as $bs
  | [$bs[] | .at as $a | .from as $f
     | select(any($s.boxes[]; .id == $f and $a.x >= .x - 0.05 and $a.y >= .y - 0.05
         and $a.x + $a.w <= .x + .w + 0.05 and $a.y + $a.h <= .y + .h + 0.05) | not)] as $out
  | [$bs | to_entries[] | .key as $i | .value.at as $a | $bs[$i + 1:][] | .at
     | select($a.x + $a.w > .x + 0.05 and .x + .w > $a.x + 0.05
         and $a.y + $a.h > .y + 0.05 and .y + .h > $a.y + 0.05)] as $over
  | "\($d) \($s.view.id) \($bs | length) \($out | length) \($over | length)"'

for bw_side in hubs plain; do
  : > "$bw_out/boxes-$bw_side.txt"
done
: > "$bw_out/badges.txt"
for bw_class in architecture broken-architecture; do
  case "$bw_class" in
    architecture) bw_list=$work/cloud-architectures ;;
    *) bw_list=$work/cloud-broken ;;
  esac
  while IFS= read -r bw_f; do
    [ -n "$bw_f" ] || continue
    bw_doc=$bw_class/$(basename "$bw_f" .yaml)
    for bw_side in hubs plain; do
      if [ -f "$bw_out/pages-$bw_side/$bw_doc.html" ]; then
        page_data "$bw_out/pages-$bw_side/$bw_doc.html" | jq -r --arg d "$bw_doc" "$bw_boxes_jq" \
          >> "$bw_out/boxes-$bw_side.txt" || echo "acceptance: badge-width: the boxes of $bw_doc ($bw_side) cannot be read" >&2
      else
        echo "acceptance: no page $bw_out/pages-$bw_side/$bw_doc.html" >&2
      fi
    done
    if [ -f "$bw_out/pages-hubs/$bw_doc.html" ]; then
      page_data "$bw_out/pages-hubs/$bw_doc.html" | jq -r --arg d "$bw_doc" "$bw_badges_jq" >> "$bw_out/badges.txt" \
        || echo "acceptance: badge-width: the badges of $bw_doc cannot be read" >&2
    fi
  done < "$bw_list"
done

# badge:boxes: each box with hubs against the same box without; a key both renders lack is no box
# of the comparison
awk 'NR == FNR { w[$1] = $3; next } ($1 in w) && $3 > w[$1] + 0.05 { print $2, $1, $3, w[$1] }' \
  "$bw_out/boxes-plain.txt" "$bw_out/boxes-hubs.txt" > "$bw_out/wider.txt"
sed 's/^/acceptance: badge:boxes: wider with hubs (layout, box, with, without): /' "$bw_out/wider.txt" >&2
bw_wider_nested=$(awk '$1 == "nested"' "$bw_out/wider.txt" | wc -l | tr -d ' ')
bw_wider_rows=$(awk '$1 == "rows"' "$bw_out/wider.txt" | wc -l | tr -d ' ')
bw_compared=$(awk 'NR == FNR { w[$1] = 1; next } ($1 in w)' "$bw_out/boxes-plain.txt" "$bw_out/boxes-hubs.txt" | wc -l | tr -d ' ')
bw_drawn=0 bw_want=0
for bw_d in $bw_docs; do
  bw_want=$((bw_want + 2))
  bw_n=$(awk -v d="architecture/$bw_d" '$1 == d && $3 > 0' "$bw_out/badges.txt" | wc -l | tr -d ' ')
  bw_drawn=$((bw_drawn + bw_n))
done

# badge:host-pool: the boxes of $bw_boxes in architectures/host-pool.yaml, `<view>:<id>=<width>`
bw_named() {
  for bw_id in $bw_boxes; do
    awk -v id="$bw_id" '{ split($1, k, "|") } k[1] == "architecture/host-pool" && k[3] == id { print k[2] ":" id "=" $3 }' "$1"
  done | sort | tr '\n' ' ' | sed 's/ $//'
}
bw_named_hubs=$(bw_named "$bw_out/boxes-hubs.txt")
bw_named_plain=$(bw_named "$bw_out/boxes-plain.txt")

bw_badges=$(awk '{ n += $3 } END { print n + 0 }' "$bw_out/badges.txt")
bw_outside=$(awk '{ n += $4 } END { print n + 0 }' "$bw_out/badges.txt")
bw_overlap=$(awk '{ n += $5 } END { print n + 0 }' "$bw_out/badges.txt")
awk '$4 > 0 || $5 > 0 { print "acceptance: badge:inside: " $1 " " $2 ": " $4 " outside, " $5 " overlapping" }' "$bw_out/badges.txt" >&2

row cloudspec badge:boxes "$bw_wider_nested $bw_wider_rows $bw_drawn" "0 0 $bw_want" \
  "boxes of the views architecture (nested) and layers (rows) wider with hubs: { in_degree: $bw_degree } than without ($bw_compared boxes compared), and the scenes of $bw_docs with a badge, both views each"
row cloudspec badge:host-pool "${bw_named_hubs:-none}" "${bw_named_plain:-none}" \
  "widths of $bw_boxes in architectures/host-pool.yaml with hubs = without"
row cloudspec badge:inside "$bw_outside $bw_overlap $([ "$bw_badges" -gt 0 ] && echo 1 || echo 0)" "0 0 1" \
  "badges outside their caller's box and pairs of badges overlapping in the views with hubs, and a badge drawn ($bw_badges badges)"
