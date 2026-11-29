# cloudspec-focus-width: the rows of the focus view's `wrap_width` in the layout `sides`
# (story:focus-wrap-width, D317, D318, D323, D324, D378), sourced by scripts/acceptance.sh after
# its wave rows (it uses row, page_data, $work, $root, $cloud, $metaspec and the pages of
# cloudspec under $work/pages-cloudspec). cloudspec main f0b606e or later.
#
# Three scratch copies of packs/cloudspec.yaml are rendered, each with its tool trusted in a state
# directory of this file. Each gives the first view that draws focus (D248: the first view whose
# layout is neither lanes nor cards) of the classes architecture and broken-architecture a
# `wrap_width`: `wide` $fw_wide (D318: the 1198 px frame of the static page less 4 px of figure
# padding on each side; the docs site gives a drawing 823 px, D379), `narrow` $fw_narrow, and
# `floor` $fw_least, a bound every focus scene passes. The wants are read from the render
# without the key ($work/pages-cloudspec, of packs/cloudspec.yaml, which names no `wrap_width`),
# from packs/cloudspec.yaml, from the bounds of this file and, for the floor of each card, from
# `floor`; never from `wide` or `narrow`.
#
# A focus scene (layout sides) wider than its bound is excused (D323, D378) when its columns alone
# are wider: its width less its card's width plus its card's floor over the bound. The floor is
# the layout's own (D378: the larger of the card's width without findings and the width its
# finding marks need), read as the width of the same page's card in `floor`, where every card
# stands at its floor; no constant of the layout is copied here. The card is the scene's one box
# outside every section that is no container.
#
#   focus-width:default    focus pages of `wide` equal to those without the key byte for byte,
#                          the focus pages of `narrow` that differ from those without the key,
#                          and the other files of each render equal to those without the key,
#                          against the focus pages without the key, the scenes without the key
#                          wider than $fw_narrow and not excused, and the other files twice.
#   focus-width:fit        focus scenes wider than their bound and not excused in `wide` and in
#                          `narrow`, and the excused ones of `narrow`, against 0, 0 and the
#                          scenes without the key wider than $fw_narrow and excused.
#   focus-width:fit-reach  whether a scene without the key wider than $fw_narrow has a card wider
#                          than 300 px, against 1: a layout that ignores `wrap_width` turns
#                          focus-width:fit red.
#   focus-width:no-box-lost  focus scenes of both renders whose box ids, parents and heights,
#                          edges (id, ends, label), card line count and height equal the scene
#                          of the same page without the key, against the focus scenes without
#                          the key, twice.
#   focus-width:marks      focus scenes without the key, of `wide`, `narrow` and `floor` with a
#                          mark of a finding about the card (D255) that starts left of the card
#                          or of x 0, against 0 four times (D378).
#   focus-width:warning    views `metaspec pack check --json` names `view_wrap_width_ignored` for
#                          with the `wide` copy, and with a copy that gives every view of layout
#                          matrix `wrap_width: $fw_wide`, against 0 and the views of layout matrix
#                          in packs/cloudspec.yaml that are not the first view that draws focus.
#
# The lists are under $work/focus-width/.

fw_wide=1190
fw_narrow=750
fw_least=1
fw_out=$work/focus-width
fw_state=$fw_out/state
mkdir -p "$fw_out" "$fw_state"

# fw_render <manifest> <out>: cloudspec rendered with <manifest>, its tool trusted in $fw_state
fw_render() {
  rm -rf "$2"
  XDG_STATE_HOME=$fw_state "$metaspec" trust --manifest "$1" --pack "$cloud" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$fw_state "$metaspec" render --manifest "$1" --pack "$cloud" --out "$2" > "$2.log" 2>&1 \
    || echo "acceptance: render of cloudspec with $1 failed ($2.log)" >&2
}

# fw_first <class>: the index of the class's first view whose layout is neither lanes nor cards
fw_first() {
  yq '.documents[] | select(.class == "'"$1"'") | [.views[] | .layout] | to_entries
      | map(select(.value != "lanes" and .value != "cards")) | .[0].key' "$root/packs/cloudspec.yaml"
}

# fw_copy <bound> <out>: packs/cloudspec.yaml, the first view that draws focus of each drawn
# class with `wrap_width: <bound>`
fw_copy() {
  cp "$root/packs/cloudspec.yaml" "$2"
  for fw_class in architecture broken-architecture; do
    fw_i=$(fw_first "$fw_class")
    yq -i '(.documents[] | select(.class == "'"$fw_class"'") | .views['"$fw_i"']).wrap_width = '"$1" "$2"
  done
}
fw_copy "$fw_wide" "$fw_out/cloudspec-wide.yaml"
fw_copy "$fw_narrow" "$fw_out/cloudspec-narrow.yaml"
fw_copy "$fw_least" "$fw_out/cloudspec-floor.yaml"
fw_render "$fw_out/cloudspec-wide.yaml" "$fw_out/pages-wide"
fw_render "$fw_out/cloudspec-narrow.yaml" "$fw_out/pages-narrow"
fw_render "$fw_out/cloudspec-floor.yaml" "$fw_out/pages-floor"

# fw_scenes: jq on a focus page's data, per scene of layout sides: the line `<page> <width>
# <card width> <key>`, the key `<scene height>|<card lines>|<card height>|<boxes>|<edges>`
fw_scenes='
  .scenes[] | select(.view.layout == "sides")
  | ([.boxes[] | select(.parent == null and ((.container // false) | not))][0]) as $card
  | "\($p) \(.width) \($card.w) \(.height)|\($card.lines | length)|\($card.h)|\([.boxes[] | "\(.id)<\(.parent // "")>\(.h)"] | sort | join(","))|\([.edges[] | "\(.id)=\(.from)>\(.to):\(.label)"] | sort | join(","))"'
# fw_marks: per scene of layout sides, `<page> <n>`: the marks of findings about the card that
# start left of the card or of x 0
fw_marks='
  .scenes[] | select(.view.layout == "sides")
  | ([.boxes[] | select(.parent == null and ((.container // false) | not))][0]) as $card
  | [.marks[] | select(.subject == "part:\($card.id)") | select(.x - .w / 2 < $card.x or .x - .w / 2 < 0)]
  | "\($p) \(length)"'

fw_plain=$work/pages-cloudspec
(cd "$fw_plain" && find . -path '*/focus/*.html' -type f | sort) > "$fw_out/focus.txt"
(cd "$fw_plain" && find . -type f ! -path '*/focus/*' | sort) > "$fw_out/other.txt"
for fw_side in plain wide narrow floor; do
  : > "$fw_out/scenes-$fw_side.txt"
  : > "$fw_out/marks-$fw_side.txt"
  case "$fw_side" in
    plain) fw_dir=$fw_plain ;;
    *) fw_dir=$fw_out/pages-$fw_side ;;
  esac
  while IFS= read -r fw_p; do
    if [ -f "$fw_dir/$fw_p" ]; then
      page_data "$fw_dir/$fw_p" > "$fw_out/page.json"
      jq -r --arg p "$fw_p" "$fw_scenes" "$fw_out/page.json" >> "$fw_out/scenes-$fw_side.txt"
      jq -r --arg p "$fw_p" "$fw_marks" "$fw_out/page.json" >> "$fw_out/marks-$fw_side.txt"
    else
      echo "acceptance: no focus page $fw_dir/$fw_p" >&2
    fi
  done < "$fw_out/focus.txt"
done

fw_lines() { wc -l < "$1" | tr -d ' '; }
fw_pages=$(fw_lines "$fw_out/focus.txt")
fw_scenes_plain=$(fw_lines "$fw_out/scenes-plain.txt")
fw_others=$(fw_lines "$fw_out/other.txt")
# fw_over <bound> <side> <cut|excused>: the scenes of <side> wider than <bound> whose columns
# alone (width - card + the card's floor in `floor`, D378) are within it (cut) or over it
# (excused), one line each
fw_over() {
  awk -v b="$1" -v m="$3" -v s="$2" '
    NR == FNR { if ($1 in f) print "acceptance: floor: two focus scenes on " $1 > "/dev/stderr"; f[$1] = $3; next }
    !($1 in f) { print "acceptance: " s ": no floor for " $1 > "/dev/stderr"; next }
    $2 > b && (m == "excused") == ($2 - $3 + f[$1] > b)' "$fw_out/scenes-floor.txt" "$fw_out/scenes-$2.txt"
}
fw_count() { fw_over "$@" | wc -l | tr -d ' '; }
# without the key: wider than the narrow bound and not excused, and excused
fw_cut_plain=$(fw_count "$fw_narrow" plain cut)
fw_excused_plain=$(fw_count "$fw_narrow" plain excused)
fw_reach=$(awk -v b="$fw_narrow" '$2 > b && $3 > 300' "$fw_out/scenes-plain.txt" | wc -l | tr -d ' ')
fw_widest_plain=$(awk '$2 > w { w = $2 } END { print w + 0 }' "$fw_out/scenes-plain.txt")

# focus-width:default
fw_same_wide=0 fw_differ_narrow=0
while IFS= read -r fw_p; do
  if cmp -s "$fw_plain/$fw_p" "$fw_out/pages-wide/$fw_p"; then
    fw_same_wide=$((fw_same_wide + 1))
  else
    echo "acceptance: wide: focus page $fw_p differs from the one without the key" >&2
  fi
  cmp -s "$fw_plain/$fw_p" "$fw_out/pages-narrow/$fw_p" || fw_differ_narrow=$((fw_differ_narrow + 1))
done < "$fw_out/focus.txt"
fw_other_same=
for fw_side in wide narrow; do
  fw_n=0
  while IFS= read -r fw_p; do
    if cmp -s "$fw_plain/$fw_p" "$fw_out/pages-$fw_side/$fw_p"; then
      fw_n=$((fw_n + 1))
    else
      echo "acceptance: $fw_side: $fw_p differs from the render without the key" >&2
    fi
  done < "$fw_out/other.txt"
  fw_more=$(cd "$fw_out/pages-$fw_side" && find . -type f | sort | comm -13 - "$fw_out/focus.txt" | wc -l | tr -d ' ')
  fw_extra=$(cd "$fw_out/pages-$fw_side" && find . -type f | sort | comm -23 - "$fw_out/focus.txt" | comm -23 - "$fw_out/other.txt" | wc -l | tr -d ' ')
  [ "$fw_extra" = 0 ] || { echo "acceptance: $fw_side writes $fw_extra file(s) the render without the key does not" >&2; fw_n=$((fw_n - fw_extra)); }
  [ "$fw_more" = 0 ] || echo "acceptance: $fw_side lacks $fw_more focus page(s)" >&2
  fw_other_same="$fw_other_same $fw_n"
done
fw_other_same=${fw_other_same# }

# focus-width:fit
fw_over_wide=$(fw_count "$fw_wide" wide cut)
fw_over_narrow=$(fw_count "$fw_narrow" narrow cut)
fw_excused_narrow=$(fw_count "$fw_narrow" narrow excused)
fw_widest_narrow=$(awk '$2 > w { w = $2 } END { print w + 0 }' "$fw_out/scenes-narrow.txt")
fw_over "$fw_wide" wide cut | sed "s/^/acceptance: wide: focus scene wider than $fw_wide px: /" | cut -d' ' -f1-10 >&2
fw_over "$fw_narrow" narrow cut | sed "s/^/acceptance: narrow: focus scene wider than $fw_narrow px: /" | cut -d' ' -f1-10 >&2

# focus-width:marks
fw_off=
for fw_side in plain wide narrow floor; do
  awk -v s="$fw_side" '$2 > 0 { print "acceptance: " s ": a mark starts left of the card: " $1 }' "$fw_out/marks-$fw_side.txt" >&2
  fw_off="$fw_off $(awk '$2 > 0' "$fw_out/marks-$fw_side.txt" | wc -l | tr -d ' ')"
done
fw_off=${fw_off# }

# focus-width:no-box-lost
cut -d' ' -f1,4- "$fw_out/scenes-plain.txt" | sort > "$fw_out/keys-plain.txt"
fw_kept=
for fw_side in wide narrow; do
  cut -d' ' -f1,4- "$fw_out/scenes-$fw_side.txt" | sort > "$fw_out/keys-$fw_side.txt"
  fw_k=$(comm -12 "$fw_out/keys-plain.txt" "$fw_out/keys-$fw_side.txt" | wc -l | tr -d ' ')
  [ "$fw_k" = "$fw_scenes_plain" ] || {
    echo "acceptance: $fw_side: focus scenes whose boxes, edges or card lines differ (< without, > with):" >&2
    diff "$fw_out/keys-plain.txt" "$fw_out/keys-$fw_side.txt" | grep '^[<>]' | cut -c1-200 | sed 's/^/  /' >&2
  }
  fw_kept="$fw_kept $fw_k"
done
fw_kept=${fw_kept# }

# focus-width:warning
yq '(.documents[] | select(has("views")) | .views[] | select(.layout == "matrix")).wrap_width = '"$fw_wide" \
  "$root/packs/cloudspec.yaml" > "$fw_out/cloudspec-matrix.yaml"
fw_named() {
  XDG_STATE_HOME=$fw_state "$metaspec" pack check --manifest "$1" --pack "$cloud" --json > "$1.json" 2>/dev/null || true
  jq '[.warnings[] | select(.code == "view_wrap_width_ignored")] | length' "$1.json"
}
fw_named_wide=$(fw_named "$fw_out/cloudspec-wide.yaml")
fw_named_matrix=$(fw_named "$fw_out/cloudspec-matrix.yaml")
fw_matrix=0
for fw_class in $(yq '.documents[] | select(has("views")) | .class' "$root/packs/cloudspec.yaml"); do
  fw_i=$(fw_first "$fw_class")
  fw_m=$(yq '[.documents[] | select(.class == "'"$fw_class"'") | .views | to_entries | .[]
      | select(.value.layout == "matrix" and .key != '"$fw_i"')] | length' "$root/packs/cloudspec.yaml")
  fw_matrix=$((fw_matrix + fw_m))
done

row cloudspec focus-width:default "$fw_same_wide $fw_differ_narrow $fw_other_same" "$fw_pages $fw_cut_plain $fw_others $fw_others" \
  "focus pages with wrap_width: $fw_wide on the first focus view = those without the key byte for byte; focus pages with $fw_narrow that differ = scenes without the key wider than $fw_narrow and not excused; the other files of both renders = those without the key"
row cloudspec focus-width:fit "$fw_over_wide $fw_over_narrow $fw_excused_narrow" "0 0 $fw_excused_plain" \
  "focus scenes wider than their bound ($fw_wide; $fw_narrow) and not excused (width - card + the card's floor over the bound, D378), and the excused ones with $fw_narrow = 0, 0 and the excused ones without the key ($fw_scenes_plain scenes; widest $fw_widest_plain px without, $fw_widest_narrow with $fw_narrow)"
row cloudspec focus-width:fit-reach "$([ "$fw_reach" -gt 0 ] && echo 1 || echo 0)" 1 \
  "a focus scene without the key wider than $fw_narrow px whose card is wider than 300 px ($fw_reach)"
row cloudspec focus-width:no-box-lost "$fw_kept" "$fw_scenes_plain $fw_scenes_plain" \
  "focus scenes with wrap_width ($fw_wide; $fw_narrow) whose box ids, parents and heights, edges, card line count and height and scene height = those of the same page without the key"
row cloudspec focus-width:marks "$fw_off" "0 0 0 0" \
  "focus scenes with a mark of the card's findings that starts left of the card or of x 0, without the key and with wrap_width $fw_wide, $fw_narrow and $fw_least (every card at its floor) = 0 each"
row cloudspec focus-width:warning "$fw_named_wide $fw_named_matrix" "0 $fw_matrix" \
  "views named view_wrap_width_ignored by pack check with wrap_width on the first focus view, and on every matrix view = 0 and the matrix views that are not the first focus view of packs/cloudspec.yaml"
