# cloudspec-views: the rows of the views of packs/cloudspec.yaml, sourced by scripts/acceptance.sh
# after its wave rows (it uses row, page_data, $work, $cloud and the pages of cloudspec that
# acceptance.sh rendered into $work/pages-cloudspec).
#
# The default scene of a document is the first scene of its page (`.scenes[0]`), drawn in the
# first view of its class. For every page of the classes architecture and broken-architecture:
#
#   view:within-bound    the documents whose default scene is $cv_bound px wide at most, against
#                        the number of documents.
#   view:widest-px       the width of the widest default scene, in px; it wants the same number
#                        when that is $cv_bound or less, and $cv_bound when it is wider.
#   view:default-nested  the pages whose default scene has layout nested, against the pages.
#   view:nested-source   the parts drawn inside their container in the default scene (the
#                        `parent` of their box), against the parts whose container the
#                        architecture file names, read with yq from the file in $cloud and not
#                        from metaspec's graph: a part's container is its `in`, else its `per`
#                        (cloudspec's own field names). A part whose container is no part of the
#                        file, or that lies on a cycle of containers, is not counted (the broken
#                        architectures unknown_container and container_cycle hold such parts).
#   view:groups-nested   the same for architectures/groups.yaml alone: each group draws its
#                        members inside it. A file without such a part wants "1 or more".
#   view:layers-wrap     the pages with a scene of the view `layers`, laid out in rows, in which
#                        no row holds more than $cv_wrap boxes (boxes drawn inside another box not
#                        counted), against the pages; the most boxes in one row is named in the
#                        source column. At cloudspec 74a1185 no broken architecture has a row
#                        over $cv_wrap boxes even without `wrap`, so only the class architecture
#                        shows a missing wrap.
#
# The widths per document are $work/views/widths.tsv (class, name, width), the parts drawn
# outside their container $work/views/outside.tsv.

cv_bound=1600
cv_wrap=8
cv_out=$work/views
mkdir -p "$cv_out"
: > "$cv_out/widths.tsv"
: > "$cv_out/outside.tsv"
cv_n=0 cv_within=0 cv_widest=0 cv_widest_name=none cv_nested=0
cv_contained=0 cv_inside=0 cv_groups_contained=0 cv_groups_inside=0
cv_wrapped=0 cv_row_most=0 cv_row_most_name=none
for cv_class in architecture broken-architecture; do
  case "$cv_class" in
    architecture) cv_dir=architectures ;;
    *) cv_dir=architectures/broken ;;
  esac
  for cv_page in "$work/pages-cloudspec/$cv_class"/*.html; do
    [ -f "$cv_page" ] || continue
    cv_name=$(basename "$cv_page" .html)
    cv_n=$((cv_n + 1))
    page_data "$cv_page" > "$cv_out/page.json"

    cv_width=$(jq -r '.scenes[0].width // empty | floor' "$cv_out/page.json" 2> /dev/null || true)
    if [ -z "$cv_width" ]; then
      echo "acceptance: the page of cloudspec $cv_class/$cv_name has no default scene" >&2
      cv_width=999999
    fi
    printf '%s\t%s\t%s\n' "$cv_class" "$cv_name" "$cv_width" >> "$cv_out/widths.tsv"
    if [ "$cv_width" -le "$cv_bound" ]; then
      cv_within=$((cv_within + 1))
    else
      echo "acceptance: the default scene of cloudspec $cv_class/$cv_name is $cv_width px wide, over $cv_bound" >&2
    fi
    if [ "$cv_width" -gt "$cv_widest" ]; then
      cv_widest=$cv_width cv_widest_name=$cv_class/$cv_name
    fi

    if [ "$(jq -r '.scenes[0].view.layout // ""' "$cv_out/page.json")" = nested ]; then
      cv_nested=$((cv_nested + 1))
    else
      echo "acceptance: the default scene of cloudspec $cv_class/$cv_name is not nested" >&2
    fi

    # the most boxes in one row of the scene of the view layers, -1 without such a scene, -2
    # when it is not laid out in rows
    cv_most=$(jq '[.scenes[] | select(.view.id == "layers")] as $s
      | if ($s | length) == 0 then -1
        elif any($s[]; .view.layout != "rows") then -2 else
          [$s[] | .boxes as $b | .rows[] | . as $r
           | [$b[] | select(.parent == null and .y >= $r.y and .y < $r.y + $r.h)] | length] | max // 0
        end' "$cv_out/page.json")
    if [ "$cv_most" = -1 ]; then
      echo "acceptance: the page of cloudspec $cv_class/$cv_name has no scene of the view layers" >&2
    elif [ "$cv_most" = -2 ]; then
      echo "acceptance: the view layers of cloudspec $cv_class/$cv_name is not laid out in rows" >&2
    elif [ "$cv_most" -le "$cv_wrap" ]; then
      cv_wrapped=$((cv_wrapped + 1))
    else
      echo "acceptance: a row of the view layers of cloudspec $cv_class/$cv_name holds $cv_most boxes, over $cv_wrap" >&2
    fi
    if [ "$cv_most" -gt "$cv_row_most" ]; then
      cv_row_most=$cv_most cv_row_most_name=$cv_class/$cv_name
    fi

    # The parts of the file with a container ($up: part -> its in, else its per), without a
    # container that is no part and without a part on a cycle of containers, each with the box
    # its default scene draws it in.
    yq -o=json '.' "$cloud/$cv_dir/$cv_name.yaml" < /dev/null 2> "$cv_out/source.log" > "$cv_out/source.json" || true
    jq -r --arg n "$cv_class/$cv_name" --slurpfile page "$cv_out/page.json" '
      ((.parts? // {}) | if type == "object" then . else {} end) as $parts
      | ($parts | with_entries(select(.value | type == "object")
          | .value = (.value.in // .value.per) | select(.value | type == "string"))) as $up
      # on a cycle: following the containers from the part comes back to it
      | def cycle($p): [limit(($up | length) + 1; $p | recurse($up[.] // empty))] | .[1:] | index([$p]) != null;
      ($page[0].scenes[0].boxes // [] | map({key: .id, value: (.parent // "")}) | from_entries) as $parent
      | [$up | to_entries[] | select(.value as $v | $parts | has($v)) | select(cycle(.key) | not)
         | {id: .key, want: .value, got: ($parent[.key] // "")}] as $c
      | ($c[] | select(.want != .got) | "\($n)\t\(.id)\tin \(.want)\tdrawn in \(if .got == "" then "none" else .got end)"),
        "#\t\($c | length)\t\([$c[] | select(.want == .got)] | length)"' "$cv_out/source.json" > "$cv_out/nest.tmp" 2> "$cv_out/nest.log" \
      || { echo "acceptance: the parts of cloudspec $cv_dir/$cv_name.yaml cannot be read:" >&2; head -n 3 "$cv_out/source.log" "$cv_out/nest.log" >&2; }
    grep -v '^#' "$cv_out/nest.tmp" >> "$cv_out/outside.tsv" || true
    cv_c=$(grep '^#' "$cv_out/nest.tmp" | cut -f 2)
    cv_i=$(grep '^#' "$cv_out/nest.tmp" | cut -f 3)
    cv_contained=$((cv_contained + ${cv_c:-0}))
    cv_inside=$((cv_inside + ${cv_i:-0}))
    if [ "$cv_class/$cv_name" = architecture/groups ]; then
      cv_groups_contained=${cv_c:-0} cv_groups_inside=${cv_i:-0}
    fi
  done
done
if [ -s "$cv_out/outside.tsv" ]; then
  echo "acceptance: parts of cloudspec architectures drawn outside their container ($(wc -l < "$cv_out/outside.tsv" | tr -d ' ')):" >&2
  head -n 10 "$cv_out/outside.tsv" >&2
fi

row cloudspec view:within-bound "$cv_within" "$cv_n" "documents whose default scene is $cv_bound px wide at most"
if [ "$cv_widest" -le "$cv_bound" ]; then cv_want=$cv_widest; else cv_want=$cv_bound; fi
row cloudspec view:widest-px "$cv_widest" "$cv_want" "width of the widest default scene ($cv_widest_name), $cv_bound at most"
row cloudspec view:default-nested "$cv_nested" "$cv_n" "pages whose default scene has layout nested"
if [ "$cv_contained" = 0 ]; then cv_contained="1 or more"; fi
row cloudspec view:nested-source "$cv_inside" "$cv_contained" "parts drawn inside their container in the default scene, against the parts of the files with in or per (yq)"
if [ "$cv_groups_contained" = 0 ]; then cv_groups_contained="1 or more"; fi
row cloudspec view:groups-nested "$cv_groups_inside" "$cv_groups_contained" "parts of groups.yaml drawn inside their group in the default scene, against the file (yq)"
row cloudspec view:layers-wrap "$cv_wrapped" "$cv_n" "pages with a layers scene of $cv_wrap boxes a row at most (most: $cv_row_most, $cv_row_most_name)"
