# cloudspec-route: the rows of direct routes (story:rows-route-direct, D360 to D365), sourced by
# scripts/acceptance.sh after its wave rows (it uses row, page_data, $work, $root, $cloud,
# $metaspec, the pages of cloudspec under $work/pages-cloudspec and the lists
# $work/cloud-architectures and $work/cloud-broken). cloudspec main 812f2e8 or later.
#
# Four scratch copies of packs/cloudspec.yaml, each rendered or checked with its tool trusted in a
# state directory of this file. `plain` adds to every class with views a view `collapsed` of
# layout rows with `collapse: all`, and names no `route`; `direct` is `plain` with
# `route: direct` on every view of layout rows; `layered` is `plain` with `route: layered` on
# them; `every` gives every declared view `route: direct`. The wants are read from the render of
# `plain` and from packs/cloudspec.yaml, never from a copy under test.
#
#   route:layered         pages of `layered` equal to those of `plain`, byte for byte, against
#                         the pages of `plain`: `layered` is the default.
#   route:groups-edges    the checksum (cksum) of the edge ids, in order, of the scene `layers` of
#                         architectures/groups.yaml with `direct`, against that of `plain`.
#   route:groups-shape    edges of that scene with two points, and pills drawn on its edges
#                         without a finding, against its edges and 0.
#   route:groups-size     width and height of that scene with `direct`, each at most its bound
#                         (1 or 0), against 1 1: the width is bound by the widest row of `plain`
#                         by its boxes alone (the boxes of no host, their widths, 32 px between
#                         two and 16 px margins), the height by the height of `plain`.
#   route:groups-crossings  the crossings of that scene, counted on its lines as svg.rs draws
#                         them, arcs included (D368): pairs of edges whose lines, each sampled
#                         (an edge with a `bend` a cubic with both control points at that height,
#                         any other pair of points a vertical line or a cubic with its control
#                         points at the middle height), cross properly; with `direct` at most
#                         those of `plain` (1 or 0), against 1.
#   route:weight          edges of the scenes `collapsed` of every page of both classes whose
#                         `weight` with `direct` equals the `count` (else 1) of the same edge of
#                         `plain`, against the edges of `plain`; then whether a weight-4 edge's
#                         stroke is wider than a weight-1 edge's in the SVG of groups.yaml, 1.
#   route:findings        edges with a finding in the scenes `layers` of every page of both
#                         classes drawn with `direct` with a pill in the layer of the marks (over
#                         the boxes), a mark of each finding, and a pill (`label_at`) that
#                         overlaps no box but the edge's ends (a box it ends on, its host, or a
#                         box inside one of those), D366; against the edges with a finding of
#                         `plain`; then 1 when there is one.
#   route:ignored         `metaspec pack check` of `every`: view_route_ignored, against the
#                         declared views of another layout than rows.
#
# The files are under $work/route/.

rd_out=$work/route
rd_state=$rd_out/state
rm -rf "$rd_out"
mkdir -p "$rd_out" "$rd_state"

yq '(.documents[] | select(has("views")) | .views) += [{"id": "collapsed", "title": "Collapsed", "layout": "rows", "collapse": "all"}]' \
  "$root/packs/cloudspec.yaml" > "$rd_out/cloudspec-plain.yaml"
yq '(.documents[] | select(has("views")) | .views[] | select(.layout == "rows")).route = "direct"' \
  "$rd_out/cloudspec-plain.yaml" > "$rd_out/cloudspec-direct.yaml"
yq '(.documents[] | select(has("views")) | .views[] | select(.layout == "rows")).route = "layered"' \
  "$rd_out/cloudspec-plain.yaml" > "$rd_out/cloudspec-layered.yaml"
yq '(.documents[] | select(has("views")) | .views[]).route = "direct"' \
  "$root/packs/cloudspec.yaml" > "$rd_out/cloudspec-every.yaml"

# rd_render <side>: cloudspec rendered with $rd_out/cloudspec-<side>.yaml into $rd_out/pages-<side>
rd_render() {
  XDG_STATE_HOME=$rd_state "$metaspec" trust --manifest "$rd_out/cloudspec-$1.yaml" --pack "$cloud" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$rd_state "$metaspec" render --manifest "$rd_out/cloudspec-$1.yaml" --pack "$cloud" --out "$rd_out/pages-$1" \
    > "$rd_out/pages-$1.log" 2>&1 || echo "acceptance: render of cloudspec with $rd_out/cloudspec-$1.yaml failed ($rd_out/pages-$1.log)" >&2
}
for rd_side in plain direct layered; do
  rd_render "$rd_side"
done

# route:layered: every page of `layered` against the same page of `plain`.
rd_pages=$(cd "$rd_out/pages-plain" && find . -name '*.html' | sort)
rd_pages_n=$(printf '%s\n' "$rd_pages" | grep -c . || true)
rd_same=0
for rd_p in $rd_pages; do
  if cmp -s "$rd_out/pages-plain/$rd_p" "$rd_out/pages-layered/$rd_p"; then
    rd_same=$((rd_same + 1))
  else
    echo "acceptance: route: $rd_p differs with route: layered" >&2
  fi
done

# rd_scene <page> <view>: the scene of the view on a page, as JSON
rd_scene() {
  page_data "$1" | jq -c --arg v "$2" '[.. | objects | select(has("format") and .view.id? == $v)][0]'
}
# rd_esc <text>: the text as an attribute of the SVG writes it
rd_esc() {
  printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g' -e 's/"/\&quot;/g'
}
# rd_svg <page> <view>: the SVG of the view on a page, one line
rd_svg() {
  tr -d '\n' < "$1" | grep -o "<svg [^>]*aria-labelledby=\"v-$2-t v-$2-d\">.*" | sed 's|</svg>.*|</svg>|'
}

# jq: the crossings of a scene, counted on its lines as drawn; the widest row by its boxes alone
rd_jq='
  def bez($p0; $p1; $p2; $p3):
    [range(0; 24) | . / 23 | . as $t | (1 - $t) as $u
     | [($u*$u*$u*$p0[0] + 3*$u*$u*$t*$p1[0] + 3*$u*$t*$t*$p2[0] + $t*$t*$t*$p3[0]),
        ($u*$u*$u*$p0[1] + 3*$u*$u*$t*$p1[1] + 3*$u*$t*$t*$p2[1] + $t*$t*$t*$p3[1])]];
  def seg($a; $b):
    if (($a[0] - $b[0]) | fabs) < 0.05 then [$a, $b]
    else (($a[1] + $b[1]) / 2) as $my | bez($a; [$a[0], $my]; [$b[0], $my]; $b) end;
  def drawn:
    .points as $p
    | if .bend != null and ($p | length) == 2
      then bez($p[0]; [$p[0][0], .bend]; [$p[1][0], .bend]; $p[1])
      else [range(0; ($p | length) - 1) as $i | seg($p[$i]; $p[$i + 1]) | if $i > 0 then .[1:] else . end] | add
      end;
  def orient($a; $b; $c): (($b[0] - $a[0]) * ($c[1] - $a[1]) - ($b[1] - $a[1]) * ($c[0] - $a[0]))
    | if . > 1e-9 then 1 elif . < -1e-9 then -1 else 0 end;
  def bbox: [(map(.[0]) | min), (map(.[1]) | min), (map(.[0]) | max), (map(.[1]) | max)];
  def crossings: [.edges[] | drawn] as $l | [$l[] | bbox] as $b
    | [range(0; $l | length) as $i | range($i + 1; $l | length) as $j
      | select($b[$i][0] <= $b[$j][2] and $b[$j][0] <= $b[$i][2] and $b[$i][1] <= $b[$j][3] and $b[$j][1] <= $b[$i][3])
      | select(any(range(0; ($l[$i] | length) - 1) as $m | range(0; ($l[$j] | length) - 1) as $n
          | [$l[$i][$m], $l[$i][$m + 1], $l[$j][$n], $l[$j][$n + 1]]
          | orient(.[0]; .[1]; .[2]) * orient(.[0]; .[1]; .[3]) < 0
            and orient(.[2]; .[3]; .[0]) * orient(.[2]; .[3]; .[1]) < 0; .))] | length;
  def boxes_w: . as $s | [.rows[] | . as $r
    | [$s.boxes[] | select(has("parent") | not) | select(.y >= $r.y and .y < $r.y + $r.h) | .w]
    | select(length > 0) | 32 + add + 32 * (length - 1)] | max;'

rd_groups=architecture/groups.html
rd_scene "$rd_out/pages-plain/$rd_groups" layers > "$rd_out/groups-plain.json"
rd_scene "$rd_out/pages-direct/$rd_groups" layers > "$rd_out/groups-direct.json"
rd_svg "$rd_out/pages-direct/$rd_groups" layers > "$rd_out/groups-direct.svg"
rd_ids_want=$(jq -r '[.edges[].id] | join(" ")' "$rd_out/groups-plain.json" | cksum | cut -d " " -f 1)
rd_ids_got=$(jq -r '[.edges[].id] | join(" ")' "$rd_out/groups-direct.json" | cksum | cut -d " " -f 1)
rd_edges=$(jq '.edges | length' "$rd_out/groups-plain.json")
rd_two=$(jq '[.edges[] | select((.points | length) == 2)] | length' "$rd_out/groups-direct.json")
# a pill of an edge without a finding: `<g class="edge"` (not marked) holding `class="pill"`
rd_pills=$(sed 's|<g class="edge|\n<g class="edge|g' "$rd_out/groups-direct.svg" | grep '^<g class="edge"' \
  | sed 's|</g>.*||' | grep -c 'class="pill"' || true)
rd_bound=$(jq "$rd_jq"' boxes_w' "$rd_out/groups-plain.json")
rd_plain_h=$(jq '.height' "$rd_out/groups-plain.json")
rd_w=$(jq '.width' "$rd_out/groups-direct.json")
rd_h=$(jq '.height' "$rd_out/groups-direct.json")
rd_size=$(jq -n --argjson w "$rd_w" --argjson h "$rd_h" --argjson bw "$rd_bound" --argjson bh "$rd_plain_h" \
  '"\(if $w <= $bw then 1 else 0 end) \(if $h <= $bh then 1 else 0 end)"' -r)
rd_cross_plain=$(jq "$rd_jq"' crossings' "$rd_out/groups-plain.json")
rd_cross_direct=$(jq "$rd_jq"' crossings' "$rd_out/groups-direct.json")
rd_cross=$([ "$rd_cross_direct" -le "$rd_cross_plain" ] && echo 1 || echo 0)

# route:weight and route:findings over every page of both classes
: > "$rd_out/weights.txt"
: > "$rd_out/findings.txt"
for rd_class in architecture broken-architecture; do
  case "$rd_class" in
    architecture) rd_docs=$work/cloud-architectures ;;
    *) rd_docs=$work/cloud-broken ;;
  esac
  while IFS= read -r rd_f; do
    [ -n "$rd_f" ] || continue
    rd_rel=$rd_class/$(basename "$rd_f" .yaml).html
    [ -f "$rd_out/pages-plain/$rd_rel" ] || { echo "acceptance: no page $rd_rel of plain" >&2; continue; }
    rd_scene "$rd_out/pages-plain/$rd_rel" collapsed > "$rd_out/a.json"
    if [ -f "$rd_out/pages-direct/$rd_rel" ]; then
      rd_scene "$rd_out/pages-direct/$rd_rel" collapsed > "$rd_out/b.json"
    else
      echo null > "$rd_out/b.json"
    fi
    # per edge of plain: 1 when the direct edge of the same id weighs its count (else 1)
    jq -r -n --slurpfile a "$rd_out/a.json" --slurpfile b "$rd_out/b.json" --arg d "$rd_rel" '
      ($b[0].edges // [] | map({key: .id, value: .weight}) | from_entries) as $w
      | $a[0].edges[]? | "\($d) \(.id) \(.count // 1) \($w[.id] // "none") \(if $w[.id] == (.count // 1) then 1 else 0 end)"' \
      >> "$rd_out/weights.txt"
    # per edge of `layers` with a finding in plain: 1 when direct draws it with a pill and a mark
    # of each of its findings; its pill in the layer of the marks; 1 when that pill overlaps no
    # box but the edge's ends
    rd_scene "$rd_out/pages-plain/$rd_rel" layers > "$rd_out/a.json"
    if [ -f "$rd_out/pages-direct/$rd_rel" ]; then
      rd_scene "$rd_out/pages-direct/$rd_rel" layers > "$rd_out/b.json"
      rd_svg "$rd_out/pages-direct/$rd_rel" layers > "$rd_out/b.svg"
    else
      echo null > "$rd_out/b.json"
      : > "$rd_out/b.svg"
    fi
    jq -r '.edges[]? | select(.findings | length > 0) | .id' "$rd_out/a.json" | while IFS= read -r rd_id; do
      rd_marks=$(jq -r --arg id "$rd_id" '
        (.edges[]? | select(.id == $id) | .findings) as $f
        | if $f == null or ($f | length) == 0 then 0
          else ([$f[] as $n | .marks[] | select(.finding == $n and .subject == "link:\($id)")] | length) == ($f | length) | if . then 1 else 0 end
          end' "$rd_out/b.json")
      rd_pill=$(sed -e 's|^.*<g class="marks">||' -e 's|<g class="edge|\n<g class="edge|g' "$rd_out/b.svg" \
        | grep -F "data-id=\"$(rd_esc "$rd_id")\"" | sed 's|</g>.*||' | grep -c 'class="pill"' || true)
      # the boxes its pill overlaps, but those it ends on, their hosts and the boxes inside those
      rd_clear=$(jq -r --arg id "$rd_id" '
        . as $s | [.edges[]? | select(.id == $id)][0] as $e
        | if $e == null then 0 else
          ([$s.boxes[] | select(.id == $e.from or .id == $e.to) | .id, (.parent // empty)]) as $ends
          | $e.label_at as $r
          | [$s.boxes[] | select((.id as $b | $ends | index($b)) == null)
              | select(((.parent // "") as $p | $ends | index($p)) == null)
              | select(.x < $r.x + $r.w and .x + .w > $r.x and .y < $r.y + $r.h and .y + .h > $r.y)]
          | if length == 0 then 1 else 0 end end' "$rd_out/b.json")
      echo "$rd_rel $rd_id ${rd_marks:-0} $rd_pill ${rd_clear:-0}" >> "$rd_out/findings.txt"
    done
  done < "$rd_docs"
done
rd_weight_n=$(wc -l < "$rd_out/weights.txt" | tr -d ' ')
rd_weight_ok=$(awk '$5 == 1' "$rd_out/weights.txt" | wc -l | tr -d ' ')
awk '$5 != 1 { print "acceptance: route: weight of " $1 " " $2 ": " $4 ", want " $3 }' "$rd_out/weights.txt" >&2
rd_scene "$rd_out/pages-direct/$rd_groups" collapsed > "$rd_out/groups-collapsed.json"
rd_svg "$rd_out/pages-direct/$rd_groups" collapsed > "$rd_out/groups-collapsed.svg"
# rd_stroke <weight>: the stroke width of the first edge of that weight in the collapsed SVG of groups.yaml
rd_stroke() {
  rd_id=$(jq -r --argjson w "$1" '[.edges[] | select(.weight == $w)][0].id // empty' "$rd_out/groups-collapsed.json")
  [ -n "$rd_id" ] || { echo none; return; }
  rd_s=$(sed 's|<g class="edge|\n<g class="edge|g' "$rd_out/groups-collapsed.svg" | grep -F "data-id=\"$(rd_esc "$rd_id")\"" \
    | sed 's|</g>.*||' | grep -o 'stroke-width:[0-9.]*' | head -n 1 | cut -d: -f2)
  echo "${rd_s:-1.4}"
}
rd_heavy=$(rd_stroke 4)
rd_light=$(rd_stroke 1)
rd_wider=$(awk -v a="$rd_heavy" -v b="$rd_light" 'BEGIN { print (a != "none" && b != "none" && a + 0 > b + 0) ? 1 : 0 }')
rd_find_n=$(wc -l < "$rd_out/findings.txt" | tr -d ' ')
rd_find_ok=$(awk '$3 == 1 && $4 == 1 && $5 == 1' "$rd_out/findings.txt" | wc -l | tr -d ' ')
awk '$3 != 1 || $4 != 1 || $5 != 1 { print "acceptance: route: finding on " $1 " " $2 ": marks " $3 ", pill " $4 ", clear of other boxes " $5 }' "$rd_out/findings.txt" >&2

# route:ignored
"$metaspec" pack check --manifest "$rd_out/cloudspec-every.yaml" --pack "$cloud" --json > "$rd_out/check-every.json" 2>/dev/null || true
rd_ignored=$(jq '[.warnings[] | select(.code == "view_route_ignored")] | length' "$rd_out/check-every.json")
rd_other=$(yq '[.documents[] | select(has("views")) | .views[] | select(.layout != "rows")] | length' "$root/packs/cloudspec.yaml")

row cloudspec route:layered "$rd_same" "$rd_pages_n" \
  "pages with route: layered on every rows view = those without route, byte for byte"
row cloudspec route:groups-edges "$rd_ids_got" "$rd_ids_want" \
  "cksum of the edge ids, in order, of the scene layers of architectures/groups.yaml with route: direct = without it ($rd_edges edges)"
row cloudspec route:groups-shape "$rd_two $rd_pills" "$rd_edges 0" \
  "edges of groups.yaml layers with route: direct of two points, and pills on edges without a finding"
row cloudspec route:groups-size "$rd_size" "1 1" \
  "groups.yaml layers with route: direct: width $rd_w within the widest row by its boxes without route ($rd_bound), height $rd_h within $rd_plain_h"
row cloudspec route:groups-crossings "$rd_cross" 1 \
  "groups.yaml layers: pairs of edges whose drawn lines cross, arcs included, with route: direct $rd_cross_direct, at most those without it ($rd_cross_plain)"
row cloudspec route:weight "$rd_weight_ok $rd_wider" "$rd_weight_n 1" \
  "edges of the collapsed rows views whose weight with route: direct = count without it (else 1); weight-4 stroke $rd_heavy wider than weight-1 stroke $rd_light"
rd_some() { [ "$1" -gt 0 ] && echo 1 || echo 0; }
row cloudspec route:findings "$rd_find_ok $(rd_some "$rd_find_n")" "$rd_find_n 1" \
  "edges of the layers views with a finding drawn with route: direct with a pill over the boxes, a mark per finding and the pill on no box but its ends, against those without it, and 1 when there is one"
row cloudspec route:ignored "$rd_ignored" "$rd_other" \
  "pack check with route: direct on every view: view_route_ignored = the declared views not of layout rows"
