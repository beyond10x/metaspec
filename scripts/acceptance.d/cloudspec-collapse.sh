# cloudspec-collapse: the rows of a root under `collapse: all` (D284) and of
# `view_collapse_one_region` (D268; story:collapse-one-region), sourced by scripts/acceptance.sh
# after its wave rows (it uses row, page_data, $metaspec, $work, $root, $cloud,
# $work/cloudspec.json of `metaspec pack check`, the pages of cloudspec under
# $work/pages-cloudspec and the lists $work/cloud-architectures and $work/cloud-broken).
#
# The wants are read here, with yq and jq, from the documents in $cloud in cloudspec's own words
# (a part's container is its `in`, a document's links its `links` and the `provides[].via` of a
# part, the part named before the first "."), never from the manifest under test. A root is a
# part in no part but the roots before it that holds every other part of the file that is no
# root, at any depth through `in` (a chain is cut where it closes a cycle). A head is a part in
# no region: a region is a holder in no part but roots, and a part inside one counts as it.
#
#   collapse:root     the documents with a root whose overview scene draws more than one card,
#                     and those of them with a link between two heads whose `regions` matrix has
#                     a cell off its diagonal (before D284 such a document drew one head, the
#                     root, with its links on the diagonal), against the documents with a root and those with such a link.
#   collapse:warned   pack check of a scratch copy of packs/cloudspec.yaml whose views `regions`
#                     and `overview` of the class architecture collapse the list of the
#                     outermost roots of the architectures (a list of ids passes through no
#                     root): the (view, document) pairs the warning names that the files give,
#                     and the pairs it names that they do not, against the pairs and 0. The
#                     files give a document when one listed region (in no listed region; the
#                     region and the parts inside it) holds more than 90 % of its two parts or
#                     more.
#   collapse:none     the warnings `view_collapse_one_region` of `metaspec pack check cloudspec`,
#                     and the overview scenes of a document with two parts or more that draw
#                     one box, against 0 and 0.
#
# The lists are under $work/collapse/.

cw_out=$work/collapse
mkdir -p "$cw_out"
cw_code=view_collapse_one_region

# cw_doc: jq on a document (yq -o=json) with $list (ids): its parts, its roots, whether a link
# joins two heads, and whether one region of $list holds more than 90 % of its parts
cw_doc='
  (.parts // {}) as $p
  | ($p | if type == "object" then keys else [] end) as $ids
  | def parent: . as $x | ($p[$x] | if type == "object" then .in else null end)
      | . as $y | select(($y | type) == "string" and $y != $x and ($p | has($y)));
    def ancestors: . as $x
      | def up($seen): parent as $y
          | if $y == $x or ($seen | index([$y])) != null then empty else $y, ($y | up($seen + [$y])) end;
        [up([])];
    def within($r): all(.[]; . as $a | $r | index([$a]) != null);
    def roots: def step($r): [$ids[] | select(. as $k | $r | index([$k]) == null)] as $rest
        | ([$rest[] | . as $c
            | select((ancestors | within($r)) and ($rest | length) > 1
                and ($rest | all(.[]; . == $c or ((ancestors | index([$c])) != null))))] | first) as $n
        | if $n == null then $r else step($r + [$n]) end;
      step([]);
    def word: if type == "string" then . elif type == "number" or type == "boolean" then tostring else null end;
    roots as $roots
    | ([$ids[] | parent] | unique) as $holders
    | [$holders[] | select(. as $h | ($roots | index([$h])) == null and (ancestors | within($roots)))] as $outer
    | def head: . as $x | if ($outer | index([$x])) != null then $x
        else ([ancestors[] | select(. as $a | $outer | index([$a]) != null)] | first) // $x end;
      ([(.links // []) | if type == "array" then .[] else empty end | objects | [(.from | word), (.to | word)]]
       + [$p | to_entries[] | .key as $k | .value | objects | (.provides // []) | if type == "array" then .[] else empty end
          | objects | (.via | word) | select(. != null) | split(".")[0] | select(. != "") | [$k, .]]) as $links
      | [$holders[] | select(. as $h | ($list | index([$h])) != null and $h != "edges")] as $named
      | [$named[] | select([ancestors[] | select(. as $a | $named | index([$a]) != null)] | length == 0)] as $listed
      | ([$listed[] | . as $r | 1 + ([$ids[] | select((ancestors | index([$r])) != null)] | length)] | max // 0) as $largest
      | {parts: ($ids | length), roots: $roots,
         linked: any($links[]; (.[0] as $f | .[1] as $t | ($p | has($f // "")) and ($p | has($t // ""))
                   and (($f | head) != ($t | head)))),
         warned: (($ids | length) >= 2 and $largest * 10 > ($ids | length) * 9)}'

# one summary per document of both classes, as JSON lines
: > "$cw_out/docs.jsonl"
for cw_class in architecture broken-architecture; do
  case "$cw_class" in
    architecture) cw_list=$work/cloud-architectures ;;
    *) cw_list=$work/cloud-broken ;;
  esac
  while IFS= read -r cw_f; do
    [ -n "$cw_f" ] || continue
    yq -o=json '.' "$cloud/$cw_f" < /dev/null | jq -c --arg c "$cw_class" --arg f "$cw_f" --argjson list '[]' \
      "{class: \$c, file: \$f} + ($cw_doc)" >> "$cw_out/docs.jsonl"
  done < "$cw_list"
done

# --- collapse:root ---
cw_rooted=0 cw_cards=0 cw_linked=0 cw_targets=0
: > "$cw_out/root.txt"
while IFS= read -r cw_line; do
  cw_class=$(echo "$cw_line" | jq -r .class)
  cw_f=$(echo "$cw_line" | jq -r .file)
  echo "$cw_line" | jq -e '(.roots | length) > 0' > /dev/null || continue
  cw_rooted=$((cw_rooted + 1))
  cw_page=$work/pages-cloudspec/$cw_class/$(basename "$cw_f" .yaml).html
  if [ -f "$cw_page" ]; then
    page_data "$cw_page" > "$cw_out/page.json"
  else
    echo '{"scenes": []}' > "$cw_out/page.json"
  fi
  cw_boxes=$(jq '[.scenes[] | select(.view.id == "overview")] | first // null | if . == null then 0 else (.boxes | length) end' "$cw_out/page.json")
  cw_heads=$(jq '[.scenes[] | select(.view.id == "regions")] | first // null | [.matrix.cells // [] | .[] | select(.caller != .target)] | length' "$cw_out/page.json")
  if [ "$cw_boxes" -gt 1 ]; then cw_cards=$((cw_cards + 1)); fi
  cw_link=$(echo "$cw_line" | jq .linked)
  if [ "$cw_link" = true ]; then
    cw_linked=$((cw_linked + 1))
    if [ "$cw_heads" -gt 0 ]; then cw_targets=$((cw_targets + 1)); fi
  fi
  echo "$cw_class $cw_f roots=$(echo "$cw_line" | jq -c .roots) cards=$cw_boxes linked=$cw_link off-diagonal=$cw_heads" >> "$cw_out/root.txt"
done < "$cw_out/docs.jsonl"
row cloudspec collapse:root "$cw_cards $cw_targets" "$cw_rooted $cw_linked" \
  "documents with a root (yq; a part that holds every other part) whose overview draws more than one card, and those with a link between two heads whose regions matrix has a cell off the diagonal (collapse/root.txt)"

# --- collapse:warned ---
# the outermost root of each architecture with one, a list of ids
cw_list_json=$(jq -s -c '[.[] | select(.class == "architecture") | .roots[0] // empty] | unique' "$cw_out/docs.jsonl")
: > "$cw_out/want.txt"
cw_n_want=0
while IFS= read -r cw_f; do
  [ -n "$cw_f" ] || continue
  if [ "$(yq -o=json '.' "$cloud/$cw_f" < /dev/null | jq --argjson list "$cw_list_json" "$cw_doc | .warned")" = true ]; then
    cw_n_want=$((cw_n_want + 1))
    for cw_view in regions overview; do
      echo "view:architecture/$cw_view $cw_f" >> "$cw_out/want.txt"
    done
  fi
done < "$work/cloud-architectures"
sort -o "$cw_out/want.txt" "$cw_out/want.txt"
yq "(.documents[] | select(.class == \"architecture\") | .views[] | select(.id == \"regions\" or .id == \"overview\") | .collapse) = $cw_list_json" \
  "$root/packs/cloudspec.yaml" > "$cw_out/cloudspec-listed.yaml" < /dev/null
"$metaspec" pack check --manifest "$cw_out/cloudspec-listed.yaml" --pack "$cloud" --json > "$cw_out/listed.json" || true
if [ "$(jq -r .valid "$cw_out/listed.json")" != true ]; then
  echo "acceptance: metaspec refused the copy $cw_out/cloudspec-listed.yaml:" >&2
  jq -r '.errors[]? | "  \(.code) \(.subject): \(.message)"' "$cw_out/listed.json" >&2
fi
# (view, document) per document the warning names: the list after "shown parts of " up to ";"
jq -r --arg code "$cw_code" '.warnings[]? | select(.code == $code) | .subject as $s
  | .message | capture("shown parts of (?<docs>[^;]*);").docs | split(", ")[] | "\($s) \(.)"' \
  "$cw_out/listed.json" | sort > "$cw_out/got.txt"
cw_equal=$(comm -12 "$cw_out/got.txt" "$cw_out/want.txt" | wc -l | tr -d ' ')
cw_extra=$(comm -23 "$cw_out/got.txt" "$cw_out/want.txt" | wc -l | tr -d ' ')
cw_want=$(wc -l < "$cw_out/want.txt" | tr -d ' ')
if ! cmp -s "$cw_out/got.txt" "$cw_out/want.txt"; then
  echo "acceptance: collapse:warned, the warning (<) against the files (>):" >&2
  diff "$cw_out/got.txt" "$cw_out/want.txt" | grep '^[<>]' | head -n 20 | sed 's/^/  /' >&2
fi
if [ "$cw_want" = 0 ]; then cw_want="1 or more"; fi
row cloudspec collapse:warned "$cw_equal $cw_extra" "$cw_want 0" \
  "(view, document) of $cw_code with collapse: <the roots> = documents in which one listed region holds more than 90 % of the parts (yq; $cw_n_want architectures, list $cw_list_json)"

# --- collapse:none ---
cw_warned=$(jq --arg code "$cw_code" '[.warnings[]? | select(.code == $code)] | length' "$work/cloudspec.json")
: > "$cw_out/one-box.txt"
cw_read=0
while IFS= read -r cw_line; do
  echo "$cw_line" | jq -e '.parts >= 2' > /dev/null || continue
  cw_class=$(echo "$cw_line" | jq -r .class)
  cw_f=$(echo "$cw_line" | jq -r .file)
  cw_page=$work/pages-cloudspec/$cw_class/$(basename "$cw_f" .yaml).html
  cw_read=$((cw_read + 1))
  if [ ! -f "$cw_page" ]; then
    echo "$cw_class $cw_f no-page" >> "$cw_out/one-box.txt"
    continue
  fi
  cw_boxes=$(page_data "$cw_page" | jq '[.scenes[] | select(.view.id == "overview")] | first // null | if . == null then -1 else (.boxes | length) end')
  if [ "$cw_boxes" -le 1 ]; then
    echo "$cw_class $cw_f $cw_boxes" >> "$cw_out/one-box.txt"
  fi
done < "$cw_out/docs.jsonl"
cw_one=$(wc -l < "$cw_out/one-box.txt" | tr -d ' ')
if [ "$cw_one" != 0 ]; then
  echo "acceptance: overview scenes of one box or none ($cw_out/one-box.txt):" >&2
  head -n 10 "$cw_out/one-box.txt" >&2
fi
row cloudspec collapse:none "$cw_warned $cw_one" "0 0" \
  "$cw_code of pack check cloudspec, and overview scenes of one box of a document of two parts or more ($cw_read read)"
