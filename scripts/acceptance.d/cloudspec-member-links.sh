# cloudspec-member-links: the rows of story:container-member-links (D315), sourced by
# scripts/acceptance.sh after its wave rows. It uses row, page_data, $root, $work, $cloud, the
# lists $work/cloud-architectures and $work/cloud-broken and the pages acceptance.sh rendered into
# $work/pages-cloudspec. cloudspec main f0b606e or later.
#
# The ref is the first entry of `refs` of the class architecture in packs/cloudspec.yaml, read
# with yq: `<name>[].<key>`, its `carries` and its `split`. A link to a member is an entry of
# that ref (as scripts/acceptance.d/cloudspec-part-fields.sh reads it, a text or a marked place
# `{value, vary}`) whose target is a part drawn directly inside its holder: the target's `in`
# when it names a part of the file, else its `per`. Each is read with yq from cloudspec's files
# (each document of both lists), never from a page.
#
#   member-links:count   edges in the nested scenes of the pages of both classes between a box
#                        and a box directly inside it, against the links to a member.
#   member-links:stub    links to a member drawn in the nested scene of their page (from the
#                        holder to the target, carrying the record's carries) as a line at least
#                        as long as its label is high, against the links to a member.
#   member-links:labels  of those labels, the ones that cross the border of a box, lie over a
#                        box their container is not inside, overlap their container's head text
#                        or a badge, or cross the stub of any link to a member, their own
#                        included (D333); and the ones inside their container; against 0 and
#                        the links to a member.
#
# A container's head text is its box text as the layout sizes it (`card` in metaspec-layout):
# from its top, 10 px, the 18 px name, 15 px per line of `lines`, and 6 px. A stub is the line of
# an edge between a box and a box directly inside it in the same scene.
#
#   member-links:others  on the pages of the documents with a link to a member, the labels of
#                        the other links in the nested scenes that cross the border of a box, and
#                        the crossings (label and box) that the render of metaspec at the story's
#                        base 33af574 does not have, against the same count at the base and 0
#                        (D370). The base binary is $METASPEC_BASE when set, else built from
#                        `git archive 33af574` under $work/member-links/base.
#
# With no link to a member in cloudspec's files, member-links:stub shows `-` and is red: the
# rows would measure nothing.
#
# The links and their measures are under $work/member-links/.

ml_out=$work/member-links
mkdir -p "$ml_out"
yq -o=json -I=0 '.documents[] | select(.class == "architecture") | .refs[0] // {}' "$root/packs/cloudspec.yaml" > "$ml_out/ref.json"

# ml_links <file>: the links to a member of one document of cloudspec, one JSON line each:
# {holder, target, carries}
ml_links() {
  yq -o=json '.' "$cloud/$1" | jq -c --slurpfile ref "$ml_out/ref.json" '
    def name: (if type == "object" and length == 2 and has("value") and has("vary") then .value else . end)
      | if type == "string" then . elif type == "number" or type == "boolean" then tostring else null end;
    def word: name | if . == "" then null else . end;
    $ref[0] as $r
    | ($r.field // "" | split("[].")) as $p
    | select(($p | length) == 2)
    | ((.parts // {}) | objects) as $parts
    | ($parts | to_entries[] | select(.value | type == "object")) as $e
    | ($parts[$e.key][$p[0]] // []) | arrays | .[] | objects
    | (.[$p[1]] | word) as $text | select($text != null)
    | (if $r.split then ($text | split($r.split))[0] else $text end) as $target
    | ($parts[$target] | if type == "object" then . else null end) as $t
    | select($t != null)
    | (($t.in | word) as $in | if $in != null and ($parts[$in] | type) == "object" then $in else ($t.per | word) end) as $holder
    | select($holder == $e.key)
    | {holder: $e.key, target: $target, carries: (if $r.carries then (.[$r.carries] | name) else null end)}'
}

# ml_measure: jq on a page's data with $want the links to a member of its document: per link,
# {id, long, h, inside, bad} from the nested scene, or {missing} when no edge draws it
ml_measure='
  def apart($r; $b): $r.x + $r.w <= $b.x or $b.x + $b.w <= $r.x or $r.y + $r.h <= $b.y or $b.y + $b.h <= $r.y;
  def within($r; $b): $r.x >= $b.x and $r.x + $r.w <= $b.x + $b.w and $r.y >= $b.y and $r.y + $r.h <= $b.y + $b.h;
  .scenes[] | select(.view.layout == "nested") | . as $s
  | ([$s.boxes[] | select(.ghost | not) | {key: .id, value: .}] | from_entries) as $box
  | [$s.edges[] | select($box[.to].parent == .from or $box[.from].parent == .to)
     | {x: .points[0][0], y0: ([.points[][1]] | min), y1: ([.points[][1]] | max)}] as $stubs
  | def chain($id): if $id == null or $box[$id] == null then [] else [$id] + chain($box[$id].parent) end;
    $want[] as $l
  | ([$s.edges[] | select(.from == $l.holder and .to == $l.target and .carries == $l.carries)][0]) as $e
  | if $e == null then {missing: "\($l.holder)->\($l.target):\($l.carries)"} else
      $e.label_at as $r
      | chain($l.holder) as $holders
      | $box[$l.holder] as $c
      | ([$s.boxes[] | select(.ghost | not)
          | if (.id as $id | $holders | index([$id])) != null then (within($r; .) | not) else (apart($r; .) | not) end]
         | any) as $border
      | ($r.y < $c.y + 34 + 15 * ($c.lines | length)
         or ([$s.badges[]? | .at | apart($r; .) | not] | any)) as $head
      | ([$stubs[] | select(.x > $r.x and .x < $r.x + $r.w and .y0 < $r.y + $r.h and .y1 > $r.y)] | length > 0) as $crossed
      | {id: $e.id,
         long: ([range(1; $e.points | length) as $i
                 | (($e.points[$i][0] - $e.points[$i - 1][0]) as $dx | ($e.points[$i][1] - $e.points[$i - 1][1]) as $dy
                    | ($dx * $dx + $dy * $dy) | sqrt)] | add // 0),
         h: $r.h,
         inside: within($r; $c),
         border: $border, head: $head, stub: $crossed,
         bad: ($border or $head or $crossed)}
    end'

# ml_drawn: jq on a page's data: the edges of its nested scenes between a box and a box directly
# inside it
ml_drawn='
  [.scenes[] | select(.view.layout == "nested") | . as $s
   | ([$s.boxes[] | select(.ghost | not) | {key: .id, value: .}] | from_entries) as $box
   | $s.edges[] | select($box[.to].parent == .from or $box[.from].parent == .to)] | length'

: > "$ml_out/measures.jsonl"
: > "$ml_out/pages"
ml_want=0 ml_drawn_n=0
for ml_class in architecture broken-architecture; do
  case "$ml_class" in architecture) ml_list=$work/cloud-architectures ;; *) ml_list=$work/cloud-broken ;; esac
  while IFS= read -r ml_f; do
    [ -n "$ml_f" ] || continue
    ml_links "$ml_f" > "$ml_out/links.jsonl"
    ml_n=$(wc -l < "$ml_out/links.jsonl" | tr -d ' ')
    ml_want=$((ml_want + ml_n))
    ml_p=$work/pages-cloudspec/$ml_class/$(basename "$ml_f" .yaml).html
    if [ ! -f "$ml_p" ]; then
      echo "acceptance: no page for $ml_f" >&2
      continue
    fi
    [ "$ml_n" = 0 ] || echo "$ml_class/$(basename "$ml_f" .yaml).html" >> "$ml_out/pages"
    page_data "$ml_p" > "$ml_out/page.json"
    ml_drawn_n=$((ml_drawn_n + $(jq "$ml_drawn" "$ml_out/page.json")))
    jq -c --slurpfile want "$ml_out/links.jsonl" --arg f "$ml_f" "$ml_measure"' | {file: $f} + .' "$ml_out/page.json" >> "$ml_out/measures.jsonl"
  done < "$ml_list"
done
ml_stub=$(jq -s '[.[] | select(.long != null and .long >= .h)] | length' "$ml_out/measures.jsonl")
ml_bad=$(jq -s '[.[] | select(.bad != false)] | length' "$ml_out/measures.jsonl")
ml_inside=$(jq -s '[.[] | select(.inside == true)] | length' "$ml_out/measures.jsonl")
# no link to a member in cloudspec's files measures nothing: the stub row says so and is red
[ "$ml_want" -gt 0 ] || ml_stub=-
row cloudspec member-links:count "$ml_drawn_n" "$ml_want" "edges of the nested scenes between a box and a box directly inside it = links to a member in cloudspec's files (yq)"
row cloudspec member-links:stub "$ml_stub" "$ml_want" "links to a member drawn at least as long as their label is high ($ml_out/measures.jsonl)"
row cloudspec member-links:labels "$ml_bad $ml_inside" "0 $ml_want" "labels of links to a member over a box border, a box, their head or a stub (D333); labels inside their container"

# member-links:others: cloudspec rendered by metaspec at the story's base, $ml_base_rev ($METASPEC_BASE,
# a metaspec binary built from it, or a build of `git archive` of it under $ml_out/base), its
# tool trusted in the run's state directory
ml_base_rev=33af574
if [ -n "${METASPEC_BASE:-}" ]; then
  ml_base_bin=$METASPEC_BASE
else
  rm -rf "$ml_out/base"
  mkdir -p "$ml_out/base"
  git -C "$root" archive "$ml_base_rev" | tar -x -C "$ml_out/base"
  (cd "$ml_out/base" && SLOT_TIMEOUT=${SLOT_TIMEOUT:-30m} cargo build --quiet --locked -p metaspec) \
    || echo "acceptance: build of metaspec at $ml_base_rev failed" >&2
  ml_base_bin=$ml_out/base/target/debug/metaspec
fi
rm -rf "$ml_out/pages-base"
"$ml_base_bin" trust cloudspec --pack "$cloud" > /dev/null 2>&1 || true
"$ml_base_bin" render cloudspec --pack "$cloud" --out "$ml_out/pages-base" > "$ml_out/pages-base.log" 2>&1 \
  || echo "acceptance: render of cloudspec at $ml_base_rev failed ($ml_out/pages-base.log)" >&2

# ml_crossing: jq on a page's data: per label of a link that is not one to a member in a nested
# scene, each box whose border it crosses (it meets the box and does not lie inside it), one
# JSON line {page, id, box}
ml_crossing='
  def apart($r; $b): $r.x + $r.w <= $b.x or $b.x + $b.w <= $r.x or $r.y + $r.h <= $b.y or $b.y + $b.h <= $r.y;
  def within($r; $b): $r.x >= $b.x and $r.x + $r.w <= $b.x + $b.w and $r.y >= $b.y and $r.y + $r.h <= $b.y + $b.h;
  .scenes[] | select(.view.layout == "nested") | . as $s
  | [$s.boxes[] | select(.ghost | not)] as $boxes
  | ($boxes | map({key: .id, value: .}) | from_entries) as $box
  | $s.edges[] | select(($box[.to].parent == .from or $box[.from].parent == .to) | not)
  | .label_at as $r | .id as $id
  | $boxes[] | select((apart($r; .) | not) and (within($r; .) | not))
  | {page: $page, id: $id, box: .id}'
: > "$ml_out/crossing-now.jsonl"
: > "$ml_out/crossing-base.jsonl"
while IFS= read -r ml_p; do
  for ml_side in now base; do
    case "$ml_side" in now) ml_dir=$work/pages-cloudspec ;; *) ml_dir=$ml_out/pages-base ;; esac
    if [ -f "$ml_dir/$ml_p" ]; then
      page_data "$ml_dir/$ml_p" | jq -c --arg page "$ml_p" "$ml_crossing" >> "$ml_out/crossing-$ml_side.jsonl"
    else
      echo "acceptance: no page $ml_p in $ml_dir" >&2
      echo '{"page": "-", "id": "-", "box": "-"}' >> "$ml_out/crossing-$ml_side.jsonl"
    fi
  done
done < "$ml_out/pages"
ml_labels='[.[] | "\(.page) \(.id)"] | unique | length'
ml_now=$(jq -s "$ml_labels" "$ml_out/crossing-now.jsonl")
ml_base_n=$(jq -s "$ml_labels" "$ml_out/crossing-base.jsonl")
ml_new=$(jq -n --slurpfile now "$ml_out/crossing-now.jsonl" --slurpfile base "$ml_out/crossing-base.jsonl" \
  '[$now[] | select(. as $c | $base | index([$c]) | not)] | length')
row cloudspec member-links:others "$ml_now $ml_new" "$ml_base_n 0" "labels of other links over a box border on the pages with a link to a member, and crossings not on $ml_base_rev, = the count at $ml_base_rev (D370)"
