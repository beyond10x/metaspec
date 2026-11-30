# cloudspec-width: the rows of `wrap_width` (story:view-wrap-width, D265 to D267, D290 to D292),
# sourced by scripts/acceptance.sh after its wave rows (it uses row, page_data, $work, $root,
# $cloud, $metaspec, the pages of cloudspec under $work/pages-cloudspec and the lists
# $work/cloud-architectures and $work/cloud-broken). cloudspec main 7a52ba1 or later.
#
# Two scratch copies of packs/cloudspec.yaml are rendered, each with its tool trusted in a state
# directory of this file: `wide` gives every declared view of layout rows, cards and lanes
# `wrap_width: $ww_bound` (the frame of the docs site); `narrow` gives its cards and lanes views
# `wrap_width: $ww_narrow`, a bound cloudspec's cards and lanes scenes reach, and its rows views
# $ww_bound. The wants are read from the render without the key ($work/pages-cloudspec, of
# packs/cloudspec.yaml, which names no `wrap_width`) and from the bounds of this file, never from
# a copy under test.
#
# A scene wider than its bound is excused (D290) when what reaches past the bound is itself
# wider: each box past it (with the 16 px margin) is the one box of its row and wider than the
# bound less 40 px (the margins of a row), each edge label past it is wider than the bound less
# 40 px, and with no box or label past it the width is a row's title.
#
#   width:default      pages of a render of each fixture pack equal to
#                      fixtures/expected/<pack>/pages byte for byte (the quality page aside: no
#                      report is given) and `docs build --check` of both against
#                      fixtures/expected/site, against the committed pages and 1.
#   width:fit          scenes of layout rows, cards and lanes of `wide` wider than their bound
#                      and not excused, those of `narrow` the same, and the scenes of each
#                      render, against 0, 0 and the scenes of layout rows, cards and lanes
#                      without the key, twice.
#   width:fit-reach    whether the render without the key has a lanes scene and a cards scene
#                      wider than $ww_narrow px, against 1 and 1: the narrow bound cuts both
#                      layouts, so a layout that ignores `wrap_width` turns width:fit red.
#   width:no-box-lost  scenes of both renders whose boxes (every box id, sorted) equal those of
#                      the scene of the same view of the same page without the key, against the
#                      scenes without the key, twice.
#   width:labels       (story:rows-wrap-width-labels, D560 to D569) a third copy, `labels`, adds
#                      to every class with views four rows views: `lab400` (collapse: blocks
#                      [architecture], a group of block edge; wrap_width 400), `lab600`
#                      (wrap_width 600) and the same two without the key, `bare400` and
#                      `bare600`. Scenes of lab400 and lab600 (the views made of them included)
#                      wider than their bound and not excused, those whose boxes (id, width,
#                      height) differ from the scene of the twin without the key, and the scenes
#                      of architecture/groups within their bound, against 0, 0 and 2. Before the
#                      story groups was 487 px at 400 and 700 px at 600.
#
# The lists are under $work/width/.

ww_bound=1198
ww_narrow=400
ww_out=$work/width
ww_state=$ww_out/state
mkdir -p "$ww_out" "$ww_state"

# ww_render <manifest> <out>: cloudspec rendered with <manifest>, its tool trusted in $ww_state
ww_render() {
  rm -rf "$2"
  XDG_STATE_HOME=$ww_state "$metaspec" trust --manifest "$1" --pack "$cloud" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$ww_state "$metaspec" render --manifest "$1" --pack "$cloud" --out "$2" > "$2.log" 2>&1 \
    || echo "acceptance: render of cloudspec with $1 failed ($2.log)" >&2
}

# ww_copy <rows bound> <cards and lanes bound> <out>: packs/cloudspec.yaml with those bounds
ww_copy() {
  yq '(.documents[] | select(has("views")) | .views[] | select(.layout == "rows")).wrap_width = '"$1"' |
      (.documents[] | select(has("views")) | .views[] | select(.layout == "cards" or .layout == "lanes")).wrap_width = '"$2" \
    "$root/packs/cloudspec.yaml" > "$3"
}
ww_copy "$ww_bound" "$ww_bound" "$ww_out/cloudspec-wide.yaml"
ww_copy "$ww_bound" "$ww_narrow" "$ww_out/cloudspec-narrow.yaml"
ww_render "$ww_out/cloudspec-wide.yaml" "$ww_out/pages-wide"
ww_render "$ww_out/cloudspec-narrow.yaml" "$ww_out/pages-narrow"

# ww_scenes: jq on a page's data, per scene of layout rows, cards or lanes, with $bounds the bound
# of each layout: the line `<document> <view> <layout> <width> <bound> <excused> <box ids>`,
# excused one of box, label, title or 0
ww_scenes='
  .scenes[] | select(.view.layout == "rows" or .view.layout == "cards" or .view.layout == "lanes")
  | . as $s
  | $bounds[.view.layout] as $bound
  | [.boxes[] | select(.parent == null)] as $top
  | [$s.rows[] | . as $r | [$top[] | select(.y >= $r.y and .y < $r.y + $r.h) | .id]] as $bands
  | [$bands[] | select(length == 1) | .[0]] as $alone
  | [$top[] | select(.x + .w + 16 > $bound)] as $boxes
  | [.edges[] | .label_at | select(.x + .w + 16 > $bound)] as $labels
  | (($boxes | all(. as $b | ($alone | index([$b.id])) != null and $b.w + 40 > $bound))
     and ($labels | all(.w + 40 > $bound))) as $itself
  | (if .width <= $bound or ($itself | not) then "0"
     elif ($boxes | length) > 0 then "box" elif ($labels | length) > 0 then "label" else "title" end) as $why
  | "\($d) \(.view.id) \(.view.layout) \(.width) \($bound) \($why) \([.boxes[].id] | sort | join(","))"'

ww_all="{\"rows\": $ww_bound, \"cards\": $ww_bound, \"lanes\": $ww_bound}"
ww_part="{\"rows\": $ww_bound, \"cards\": $ww_narrow, \"lanes\": $ww_narrow}"
for ww_side in plain wide narrow; do
  : > "$ww_out/scenes-$ww_side.txt"
done
for ww_class in architecture broken-architecture; do
  case "$ww_class" in
    architecture) ww_list=$work/cloud-architectures ;;
    *) ww_list=$work/cloud-broken ;;
  esac
  while IFS= read -r ww_f; do
    [ -n "$ww_f" ] || continue
    ww_rel=$ww_class/$(basename "$ww_f" .yaml).html
    for ww_side in plain wide narrow; do
      case "$ww_side" in
        plain) ww_page=$work/pages-cloudspec/$ww_rel ww_bounds=$ww_all ;;
        wide) ww_page=$ww_out/pages-wide/$ww_rel ww_bounds=$ww_all ;;
        *) ww_page=$ww_out/pages-narrow/$ww_rel ww_bounds=$ww_part ;;
      esac
      if [ -f "$ww_page" ]; then
        page_data "$ww_page" | jq -r --arg d "$ww_class/$(basename "$ww_f" .yaml)" --argjson bounds "$ww_bounds" "$ww_scenes" \
          >> "$ww_out/scenes-$ww_side.txt"
      else
        echo "acceptance: no page $ww_page" >&2
      fi
    done
  done < "$ww_list"
done
ww_count() { wc -l < "$1" | tr -d ' '; }
ww_scenes_plain=$(ww_count "$ww_out/scenes-plain.txt")
ww_scenes_wide=$(ww_count "$ww_out/scenes-wide.txt")
ww_scenes_narrow=$(ww_count "$ww_out/scenes-narrow.txt")
ww_over_plain=$(awk -v b="$ww_bound" '$4 > b' "$ww_out/scenes-plain.txt" | wc -l | tr -d ' ')
ww_reach_lanes=$(awk -v b="$ww_narrow" '$3 == "lanes" && $4 > b' "$ww_out/scenes-plain.txt" | wc -l | tr -d ' ')
ww_reach_cards=$(awk -v b="$ww_narrow" '$3 == "cards" && $4 > b' "$ww_out/scenes-plain.txt" | wc -l | tr -d ' ')
ww_over=$(awk '$4 > $5 && $6 == "0"' "$ww_out/scenes-wide.txt" | wc -l | tr -d ' ')
ww_over_narrow=$(awk '$4 > $5 && $6 == "0"' "$ww_out/scenes-narrow.txt" | wc -l | tr -d ' ')
ww_excused=$(awk '$6 != "0" { n[$6]++ } END { s = ""; for (k in n) s = s k " " n[k] " "; print (s == "" ? "none" : s) }' "$ww_out/scenes-wide.txt")
ww_excused_narrow=$(awk '$6 != "0" { n[$6]++ } END { s = ""; for (k in n) s = s k " " n[k] " "; print (s == "" ? "none" : s) }' "$ww_out/scenes-narrow.txt")
ww_widest_plain=$(awk '$4 > w { w = $4 } END { print w + 0 }' "$ww_out/scenes-plain.txt")
ww_widest=$(awk '$4 > w { w = $4 } END { print w + 0 }' "$ww_out/scenes-wide.txt")
for ww_side in wide narrow; do
  awk -v side="$ww_side" '$4 > $5 && $6 == "0" { print "acceptance: " side ": wider than " $5 " px with wrap_width: " $1 " " $2 " (" $3 ") " $4 }' \
    "$ww_out/scenes-$ww_side.txt" >&2
done
ww_kept=0
cut -d' ' -f1,2,7 "$ww_out/scenes-plain.txt" | sort > "$ww_out/boxes-plain.txt"
for ww_side in wide narrow; do
  cut -d' ' -f1,2,7 "$ww_out/scenes-$ww_side.txt" | sort > "$ww_out/boxes-$ww_side.txt"
  ww_k=$(comm -12 "$ww_out/boxes-plain.txt" "$ww_out/boxes-$ww_side.txt" | wc -l | tr -d ' ')
  [ "$ww_k" = "$ww_scenes_plain" ] || {
    echo "acceptance: $ww_side: scenes whose boxes differ with wrap_width (< without, > with):" >&2
    diff "$ww_out/boxes-plain.txt" "$ww_out/boxes-$ww_side.txt" | grep '^[<>]' | cut -c1-200 | sed 's/^/  /' >&2
  }
  ww_kept="$ww_kept $ww_k"
done
ww_kept=${ww_kept#0 }

# --- the fixture packs keep their committed pages and site ---

ww_equal=0 ww_committed=0
set --
for ww_manifest in "$root"/fixtures/manifests/*.yaml; do
  ww_name=$(basename "$ww_manifest" .yaml)
  ww_dir=$root/fixtures/packs/$ww_name
  ww_fixture=$ww_out/fixture-$ww_name
  rm -rf "$ww_fixture"
  XDG_STATE_HOME=$ww_state "$metaspec" trust --manifest "$ww_manifest" --pack "$ww_dir" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$ww_state "$metaspec" render --manifest "$ww_manifest" --pack "$ww_dir" --out "$ww_fixture" > "$ww_fixture.log" 2>&1 \
    || echo "acceptance: render of the fixture pack $ww_name failed" >&2
  ww_expected=$root/fixtures/expected/$ww_name/pages
  for ww_file in $(cd "$ww_expected" && find . -type f ! -name quality.html | sort); do
    ww_committed=$((ww_committed + 1))
    if cmp -s "$ww_expected/$ww_file" "$ww_fixture/$ww_file"; then
      ww_equal=$((ww_equal + 1))
    else
      echo "acceptance: fixture page $ww_name/$ww_file differs from the committed one" >&2
    fi
  done
  ww_more=$(cd "$ww_fixture" && find . -type f | while IFS= read -r ww_file; do
    [ -f "$ww_expected/$ww_file" ] || echo "$ww_file"; done | wc -l | tr -d ' ')
  [ "$ww_more" = 0 ] || echo "acceptance: the render of $ww_name writes $ww_more page(s) not committed" >&2
  ww_committed=$((ww_committed + ww_more))
  set -- "$@" --pack "$ww_manifest=$ww_dir"
  if [ -f "$root/fixtures/expected/search/$ww_name.json" ]; then
    set -- "$@" --result "$root/fixtures/expected/search/$ww_name.json"
  fi
done
if XDG_STATE_HOME=$ww_state "$metaspec" docs build "$@" --out "$root/fixtures/expected/site" --check > "$ww_out/site-check.log" 2>&1; then
  ww_site=1
else
  ww_site=0
  echo "acceptance: docs build --check of the fixture packs ($ww_out/site-check.log)" >&2
fi
set --

row fixtures width:default "$ww_equal $ww_site" "$ww_committed 1" \
  "pages of a render of each fixture pack = fixtures/expected/<pack>/pages byte for byte (quality page aside), and docs build --check of both against fixtures/expected/site"
row cloudspec width:fit "$ww_over $ww_over_narrow $ww_scenes_wide $ww_scenes_narrow" "0 0 $ww_scenes_plain $ww_scenes_plain" \
  "scenes of rows, cards and lanes wider than their bound and not excused with wrap_width: $ww_bound, and with $ww_narrow on cards and lanes, and the scenes = 0, 0 and the scenes without the key twice (excused: $ww_excused/ $ww_excused_narrow; $ww_over_plain wider than $ww_bound without; widest $ww_widest_plain px without, $ww_widest with)"
row cloudspec width:fit-reach "$([ "$ww_reach_lanes" -gt 0 ] && echo 1 || echo 0) $([ "$ww_reach_cards" -gt 0 ] && echo 1 || echo 0)" "1 1" \
  "a lanes scene and a cards scene wider than $ww_narrow px without the key ($ww_reach_lanes lanes, $ww_reach_cards cards)"
row cloudspec width:no-box-lost "$ww_kept" "$ww_scenes_plain $ww_scenes_plain" \
  "scenes of rows, cards and lanes whose box ids with wrap_width ($ww_bound; $ww_narrow on cards and lanes) = those of the same view of the page without the key"

# --- width:labels: the rows of labels and the gaps of a rows view count (D560 to D569) ---

yq '(.documents[] | select(has("views")) | .views) += [
  {"id": "lab400", "title": "Collapsed within 400", "layout": "rows", "collapse": {"blocks": ["architecture"], "groups": [{"block": "edge"}]}, "wrap_width": 400},
  {"id": "bare400", "title": "Collapsed", "layout": "rows", "collapse": {"blocks": ["architecture"], "groups": [{"block": "edge"}]}},
  {"id": "lab600", "title": "Rows within 600", "layout": "rows", "wrap_width": 600},
  {"id": "bare600", "title": "Rows", "layout": "rows"}]' \
  "$root/packs/cloudspec.yaml" > "$ww_out/cloudspec-labels.yaml"
ww_render "$ww_out/cloudspec-labels.yaml" "$ww_out/pages-labels"

# per scene of the four views: `<document> <lab|bare> <bound[/region]> <width> <fit|excused|over>
# <box id:w:h, sorted>`; excused as above, but only by a box or a label past the bound
wl_scenes='
  .scenes[] | select(.view.id | test("^(lab|bare)(400|600)(/|$)"))
  | . as $s
  | (.view.id | capture("^(?<kind>lab|bare)(?<b>400|600)")) as $m
  | ($m.b | tonumber) as $bound
  | [.boxes[] | select(.parent == null)] as $top
  | [$s.rows[] | . as $r | [$top[] | select(.y >= $r.y and .y < $r.y + $r.h) | .id]] as $bands
  | [$bands[] | select(length == 1) | .[0]] as $alone
  | [$top[] | select(.x + .w + 16 > $bound)] as $boxes
  | [.edges[] | .label_at | select(.x + .w + 16 > $bound)] as $labels
  | (($boxes | length) + ($labels | length) > 0
     and ($boxes | all(. as $b | ($alone | index([$b.id])) != null and $b.w + 40 > $bound))
     and ($labels | all(.w + 40 > $bound))) as $itself
  | (if .width <= $bound then "fit" elif $itself then "excused" else "over" end) as $why
  | "\($d) \($m.kind) \(.view.id | sub("^(lab|bare)"; "")) \(.width) \($why) \([.boxes[] | "\(.id):\(.w):\(.h)"] | sort | join(","))"'
: > "$ww_out/scenes-labels.txt"
for ww_class in architecture broken-architecture; do
  case "$ww_class" in
    architecture) ww_list=$work/cloud-architectures ;;
    *) ww_list=$work/cloud-broken ;;
  esac
  while IFS= read -r ww_f; do
    [ -n "$ww_f" ] || continue
    ww_page=$ww_out/pages-labels/$ww_class/$(basename "$ww_f" .yaml).html
    if [ -f "$ww_page" ]; then
      page_data "$ww_page" | jq -r --arg d "$ww_class/$(basename "$ww_f" .yaml)" "$wl_scenes" \
        >> "$ww_out/scenes-labels.txt"
    else
      echo "acceptance: no page $ww_page" >&2
    fi
  done < "$ww_list"
done
wl_over=$(awk '$2 == "lab" && $5 == "over"' "$ww_out/scenes-labels.txt" | wc -l | tr -d ' ')
awk '$2 == "lab" && $5 == "over" { print "acceptance: labels: wider than its bound: " $1 " lab" $3 " " $4 }' \
  "$ww_out/scenes-labels.txt" >&2
awk '$2 == "lab" { print $1, $3, $6 }' "$ww_out/scenes-labels.txt" | sort > "$ww_out/boxes-lab.txt"
awk '$2 == "bare" { print $1, $3, $6 }' "$ww_out/scenes-labels.txt" | sort > "$ww_out/boxes-bare.txt"
wl_lab=$(ww_count "$ww_out/boxes-lab.txt")
wl_lost=$(( wl_lab - $(comm -12 "$ww_out/boxes-lab.txt" "$ww_out/boxes-bare.txt" | wc -l | tr -d ' ') ))
[ "$wl_lost" = 0 ] || {
  echo "acceptance: labels: scenes whose boxes differ with wrap_width (< with, > without):" >&2
  diff "$ww_out/boxes-lab.txt" "$ww_out/boxes-bare.txt" | grep '^[<>]' | cut -c1-200 | sed 's/^/  /' >&2
}
wl_groups=$(awk '$1 == "architecture/groups" && $2 == "lab" && ($3 == "400" || $3 == "600") && $5 == "fit"' \
  "$ww_out/scenes-labels.txt" | wc -l | tr -d ' ')
wl_widths=$(awk '$1 == "architecture/groups" && ($3 == "400" || $3 == "600") { s = s $2 $3 " " $4 "; " } END { print s }' \
  "$ww_out/scenes-labels.txt")
row cloudspec width:labels "$wl_over $wl_lost $wl_groups" "0 0 2" \
  "scenes of the rows views lab400 (collapsed, wrap_width 400) and lab600 (wrap_width 600) wider than their bound and not excused, scenes whose boxes differ from the view without the key, and architecture/groups within 400 and 600 = 0, 0 and 2 ($wl_lab scenes; groups: $wl_widths)"
