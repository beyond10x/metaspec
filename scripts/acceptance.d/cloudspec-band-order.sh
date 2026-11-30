# cloudspec-band-order: the rows of a band order (story:rows-band-order, D340 to D343), sourced
# by scripts/acceptance.sh after its wave rows (it uses row, page_data, $work, $root, $cloud,
# $metaspec, the pages of cloudspec under $work/pages-cloudspec and the lists
# $work/cloud-architectures and $work/cloud-broken). cloudspec main 812f2e8 or later.
#
# Two scratch copies of packs/cloudspec.yaml: `ordered` gives every declared view
# `order: $bo_list` (the views of layout rows take it, the others ignore it); `strange` gives its
# views of layout rows `order: [$bo_first, $bo_strange]`, a word no band has. `ordered` is
# rendered with its tool trusted in a state directory of this file; both are checked. The wants
# are read from the render without the key ($work/pages-cloudspec, of packs/cloudspec.yaml, which
# names no `order`), from packs/cloudspec.yaml and from the list of this file, never from a copy
# under test. A band's word is its title without a leading number and without ` (k/m)`; the
# titles moved by the list are those whose word it names first, in its order, the others after
# them in their order.
#
#   band-order:groups    the band titles of the scene `layers` of architectures/groups.yaml with
#                        the key, against those without it moved by the list.
#   band-order:moved     scenes of the views of layout rows (and of the views made of them) whose
#                        band titles equal those of the same scene without the key moved by the
#                        list, against those scenes without the key; then 1 when there is one.
#   band-order:kept      scenes of every view whose boxes (id, width and height, sorted), edge ids
#                        and badge ids equal those of the same scene without the key, against the
#                        scenes without the key; then 1 when there is one.
#   band-order:other     scenes of the views of layouts nested, matrix, lanes and cards (and of
#                        the views made of them, a cards view's drawn in rows) equal to the same
#                        scene without the key, byte for byte, against those scenes: those
#                        layouts ignore it; then 1 when there is one.
#
# A page the render with the key does not write counts each of its scenes as differing.
#   band-order:warnings  `metaspec pack check` of `ordered`: view_order_ignored and
#                        view_unknown_band; of `strange`: the same; against the declared views of
#                        another layout than rows and 0, then 0 and the declared views of layout
#                        rows (one word of no band each).
#
# The lists are under $work/band-order/.

bo_out=$work/band-order
bo_state=$bo_out/state
mkdir -p "$bo_out" "$bo_state"
bo_list='["scope", "actors"]'
bo_first=scope
bo_strange='zz no band'

yq '(.documents[] | select(has("views")) | .views[]).order = '"$bo_list" \
  "$root/packs/cloudspec.yaml" > "$bo_out/cloudspec-ordered.yaml"
yq '(.documents[] | select(has("views")) | .views[] | select(.layout == "rows")).order = ["'"$bo_first"'", "'"$bo_strange"'"]' \
  "$root/packs/cloudspec.yaml" > "$bo_out/cloudspec-strange.yaml"
rm -rf "$bo_out/pages"
XDG_STATE_HOME=$bo_state "$metaspec" trust --manifest "$bo_out/cloudspec-ordered.yaml" --pack "$cloud" > /dev/null 2>&1 || true
XDG_STATE_HOME=$bo_state "$metaspec" render --manifest "$bo_out/cloudspec-ordered.yaml" --pack "$cloud" --out "$bo_out/pages" \
  > "$bo_out/pages.log" 2>&1 || echo "acceptance: render of cloudspec with $bo_out/cloudspec-ordered.yaml failed ($bo_out/pages.log)" >&2

# bo_compare: jq on the scenes of one page without the key ($a) and with it ($b), with $rows the
# ids of the declared views of layout rows: per scene of $a the line
# `<document> <view> <rows> <moved> <kept> <same>`, each of the last four 1 or 0
bo_compare='
  def word: sub(" \\([0-9]+/[0-9]+\\)$"; "") | sub("^[0-9]+ "; "");
  def moved($l): to_entries
    | sort_by([((.value | word) as $w | ($l | index($w)) // ($l | length)), .key])
    | map(.value);
  def kept: [([.boxes[] | "\(.id) \(.w) \(.h)"] | sort), ([.edges[].id] | sort), ([(.badges // [])[].id] | sort)];
  ($b[0].scenes | map({key: .view.id, value: .}) | from_entries) as $with
  | $a[0].scenes[]
  | . as $s
  | $with[$s.view.id] as $t
  | (($rows | index($s.view.id | split("/")[0])) != null) as $isrows
  | [$d, $s.view.id,
     (if $isrows then 1 else 0 end),
     (if $t != null and ([$t.rows[]?.title] == ([$s.rows[]?.title] | moved($list))) then 1 else 0 end),
     (if $t != null and ($t | kept) == ($s | kept) then 1 else 0 end),
     (if $t != null and ($t | tojson) == ($s | tojson) then 1 else 0 end)]
  | map(tostring) | join(" ")'

: > "$bo_out/scenes.txt"
for bo_class in architecture broken-architecture; do
  case "$bo_class" in
    architecture) bo_docs=$work/cloud-architectures ;;
    *) bo_docs=$work/cloud-broken ;;
  esac
  bo_rows=$(yq -o=json '[.documents[] | select(.class == "'"$bo_class"'") | .views[] | select(.layout == "rows") | .id]' \
    "$root/packs/cloudspec.yaml")
  while IFS= read -r bo_f; do
    [ -n "$bo_f" ] || continue
    bo_rel=$bo_class/$(basename "$bo_f" .yaml).html
    if [ -f "$work/pages-cloudspec/$bo_rel" ]; then
      page_data "$work/pages-cloudspec/$bo_rel" > "$bo_out/plain.json"
      # A page missing with the key counts each scene of the page without it as differing.
      if [ -f "$bo_out/pages/$bo_rel" ]; then
        page_data "$bo_out/pages/$bo_rel" > "$bo_out/with.json"
      else
        echo "acceptance: no page $bo_rel with order" >&2
        echo '{"scenes": []}' > "$bo_out/with.json"
      fi
      jq -r -n --slurpfile a "$bo_out/plain.json" --slurpfile b "$bo_out/with.json" \
        --argjson rows "$bo_rows" --argjson list "$bo_list" --arg d "$bo_class/$(basename "$bo_f" .yaml)" \
        "$bo_compare" >> "$bo_out/scenes.txt"
    else
      echo "acceptance: no page $bo_rel without order" >&2
    fi
  done < "$bo_docs"
done
bo_rows_n=$(awk '$3 == 1' "$bo_out/scenes.txt" | wc -l | tr -d ' ')
bo_moved=$(awk '$3 == 1 && $4 == 1' "$bo_out/scenes.txt" | wc -l | tr -d ' ')
bo_changed=$(awk '$3 == 1 && $6 == 0' "$bo_out/scenes.txt" | wc -l | tr -d ' ')
bo_all=$(wc -l < "$bo_out/scenes.txt" | tr -d ' ')
bo_kept=$(awk '$5 == 1' "$bo_out/scenes.txt" | wc -l | tr -d ' ')
bo_other_n=$(awk '$3 == 0' "$bo_out/scenes.txt" | wc -l | tr -d ' ')
bo_other=$(awk '$3 == 0 && $6 == 1' "$bo_out/scenes.txt" | wc -l | tr -d ' ')
awk '($3 == 1 && $4 == 0) || $5 == 0 || ($3 == 0 && $6 == 0) { print "acceptance: band order: " $1 " " $2 " (rows " $3 ", moved " $4 ", kept " $5 ", same " $6 ")" }' \
  "$bo_out/scenes.txt" >&2

# The scene `layers` of groups.yaml: its titles with the key, and those without moved by the list.
bo_titles() {
  page_data "$1" | jq -r '[.scenes[] | select(.view.id == "layers") | .rows[].title] | join(" | ")'
}
bo_groups=$work/pages-cloudspec/architecture/groups.html
bo_got=$(bo_titles "$bo_out/pages/architecture/groups.html")
bo_want=$(page_data "$bo_groups" | jq -r --argjson list "$bo_list" '
  def word: sub(" \\([0-9]+/[0-9]+\\)$"; "") | sub("^[0-9]+ "; "");
  [.scenes[] | select(.view.id == "layers") | .rows[].title]
  | to_entries | sort_by([((.value | word) as $w | ($list | index($w)) // ($list | length)), .key])
  | map(.value) | join(" | ")')

# The warnings of both copies.
bo_check() {
  "$metaspec" pack check --manifest "$1" --pack "$cloud" --json > "$2" 2>/dev/null || true
  jq -r '[.warnings[] | select(.code == "view_order_ignored")] | length' "$2"
  jq -r '[.warnings[] | select(.code == "view_unknown_band")] | length' "$2"
}
bo_warn_ordered=$(bo_check "$bo_out/cloudspec-ordered.yaml" "$bo_out/check-ordered.json" | tr '\n' ' ')
bo_warn_strange=$(bo_check "$bo_out/cloudspec-strange.yaml" "$bo_out/check-strange.json" | tr '\n' ' ')
bo_views_other=$(yq '[.documents[] | select(has("views")) | .views[] | select(.layout != "rows")] | length' "$root/packs/cloudspec.yaml")
bo_views_rows=$(yq '[.documents[] | select(has("views")) | .views[] | select(.layout == "rows")] | length' "$root/packs/cloudspec.yaml")
jq -r '.warnings[] | select(.code == "view_unknown_band" or .code == "view_order_ignored") | "acceptance: band order: \(.code) \(.subject): \(.message)"' \
  "$bo_out/check-strange.json" >&2 2>/dev/null || true

row cloudspec band-order:groups "$bo_got" "$bo_want" \
  "band titles of the scene layers of architectures/groups.yaml with order: $bo_list = those without it moved by the list"
bo_some() { [ "$1" -gt 0 ] && echo 1 || echo 0; }
row cloudspec band-order:moved "$bo_moved $(bo_some "$bo_rows_n")" "$bo_rows_n 1" \
  "scenes of rows views whose band titles = those without order moved by $bo_list, and 1 when there are such scenes ($bo_changed of them drawn otherwise)"
row cloudspec band-order:kept "$bo_kept $(bo_some "$bo_all")" "$bo_all 1" \
  "scenes whose boxes (id, width, height), edge ids and badge ids with order = those without it, and 1 when there are scenes"
row cloudspec band-order:other "$bo_other $(bo_some "$bo_other_n")" "$bo_other_n 1" \
  "scenes of nested, matrix, lanes and cards views (and the views made of them) with order = those without it, byte for byte, and 1 when there are such scenes"
row cloudspec band-order:warnings "${bo_warn_ordered}${bo_warn_strange% }" "$bo_views_other 0 0 $bo_views_rows" \
  "pack check: view_order_ignored and view_unknown_band with order on every view, then with [$bo_first, $bo_strange] on the rows views"
