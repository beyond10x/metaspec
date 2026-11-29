# cloudspec-lanes: the rows of the lanes view of packs/cloudspec.yaml, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, page_data, $work, $root, $cloud, the
# pages of cloudspec under $work/pages-cloudspec and the lists $work/cloud-architectures and
# $work/cloud-broken). cloudspec main 7a52ba1 or later.
#
# A class of packs/cloudspec.yaml declares `sequences` and a view of layout `lanes`: one band per
# sequence, the boxes in the order of its path, each step an edge. The wants do not depend on the
# manifest under test (D245): they are read here at run time, with yq and jq, from the documents
# in $cloud in cloudspec's own words for them (format cloudspec-architecture/2: the key
# `journeys`, entries `{name, from, path}`, each step of `path` a link reference
# `<from>-><to>[:<carries>]`), and from cloudspec's own answer
# (`check --json --batch --binding-beside` of every architecture, as the adapter runs it: the
# members `journey` and `part` of a warning). A manifest that names another key or field turns
# these rows red.
#
#   lanes:scenes             pages of class architecture with a scene of layout lanes, and of
#                            them those whose document holds no entry of `journeys`, against the
#                            documents with one or more entries and 0.
#   lanes:sequences          sequences in the graphs of those pages and their steps, against the
#                            entries and their steps in the files.
#   lanes:one-band-per-journey  entries with exactly one band whose title starts with
#                            `<name> · <from> · ` (`<name> · ` and a count for an entry without
#                            `from`; the first row of a wrapped band: no `(k/m)` with k over 1),
#                            against the entries.
#   lanes:links              edges of the lanes scenes whose label, in scene order, equals the
#                            `carries` of the link its step names (D217, D244: the link whose id
#                            is the step, else the one link with the step's ends and its carries
#                            when it names one; `?` for none or several), against the steps; 0
#                            for a page whose edges are not as many as its steps.
#   lanes:findings           findings marked on a box of a lanes scene whose band is the band of
#                            the warning's `journey` and whose box is its `part`, and the marks
#                            of no such warning, against the warnings of cloudspec's answer with
#                            a `journey`, and 0.
#   lanes:fields             findings of the pages' check with a field `journey`, against the
#                            warnings of cloudspec's answer with that member.
#   lanes:within-bound       lanes scenes of both classes at most $la_bound px wide with at most
#                            $la_wrap boxes in each band, against the lanes scenes.
#   lanes:broken             pages of class broken-architecture with a lanes scene among the
#                            documents with entries of `journeys`, and of them those with as many
#                            edges as steps, against those documents twice.
#   lanes:key-documents      architecture pages with a scene of layout lanes, against the
#                            architectures whose `journeys` is a list of one entry or more.
#   lanes:key-journeys       sequences and their steps in the graphs of the architecture pages,
#                            against the entries of `journeys` and the entries of their `path`.
#                            Both count anew, apart from the loop of the rows above.
#
# The lists are under $work/lanes/.

la_bound=1600
la_wrap=8
la_out=$work/lanes
mkdir -p "$la_out"
# cloudspec's words (format cloudspec-architecture/2 and its check's warnings), not the manifest's
la_at=journeys
la_by=journey
la_part=part
la_spec='{"name": "name", "start": "from", "steps": "path"}'

# la_steps: jq that writes, per entry of a document's journeys, its name, its start, its steps as
# text and the label each step wants (D217, D244); prints a JSON list
la_steps='
  def text: if type == "string" then . else tojson end;
  def id: .from + "->" + .to + ":" + ((.carries // "?") | text);
  (.links // []) as $links
  | [.[$at] // [] | .[] | objects
     | {name: ((.[$spec.name] // "?") | text), start: (.[$spec.start] // null | if . == null then null else text end),
        steps: [(.[$spec.steps] // []) | .[] | text]}
     | .wants = [.steps[] | . as $s
         | (($links | map(select(id == $s)) | first)
            // (($s | index("->")) as $i
                | if $i == null then null
                  else ($s[:$i]) as $f | ($s[$i + 2:]) as $r | ($r | split(":")[0]) as $t
                    | ($r | index(":")) as $c
                    | [$links[] | select(.from == $f and .to == $t)
                       | select($c == null or ((.carries // null) == $r[$c + 1:]))]
                    | if length == 1 then .[0] else null end end))
         | if . == null then "?" else ((.carries // "?") | text) end]]'

# la_answer <list> <file>: cloudspec's answer for the files of <list>, as the adapter runs it
la_answer() {
  (cd "$cloud" && { target/debug/cloudspec check --json --batch --binding-beside $(cat "$1") 2> /dev/null || true; }) > "$2"
}
la_answer "$work/cloud-architectures" "$la_out/answer-architecture.json"
la_answer "$work/cloud-broken" "$la_out/answer-broken.json"

# la_bands: jq on a page's data that writes the marks and edges of its lanes scene: each box with
# its band's sequence name (the band holding the box's top), as a list
la_bands='
  [.scenes[] | select(.view.layout == "lanes")] | first // null
  | if . == null then null else
      . as $s
      | {width: .width,
         rows: [.rows[] | {title, y, h, name: (.title | split(" · ")[0]),
                 first: ((.title | test("\\([0-9]+/[0-9]+\\)$") | not) or (.title | test("\\(1/[0-9]+\\)$")))}],
         edges: [.edges[] | .label],
         boxes: [.boxes[] | . as $b | {id, findings,
                 band: ([$s.rows[] | select($b.y >= .y and $b.y < .y + .h)] | first | .title // null)}]}
    end'

: > "$la_out/marks-mine.txt"
: > "$la_out/marks-own.txt"
la_docs=0 la_scenes=0 la_stray=0 la_seq=0 la_seq_steps=0 la_seq_own=0 la_steps_own=0
la_bands_ok=0 la_links=0 la_fields=0 la_fields_own=0 la_lanes=0 la_within=0
la_broken_docs=0 la_broken_scenes=0 la_broken_edges=0
for la_class in architecture broken-architecture; do
  case "$la_class" in
    architecture) la_list=$work/cloud-architectures la_answer_file=$la_out/answer-architecture.json ;;
    *) la_list=$work/cloud-broken la_answer_file=$la_out/answer-broken.json ;;
  esac
  la_i=0
  while IFS= read -r la_f; do
    [ -n "$la_f" ] || continue
    la_page=$work/pages-cloudspec/$la_class/$(basename "$la_f" .yaml).html
    yq -o=json '.' "$cloud/$la_f" | jq --arg at "$la_at" --argjson spec "$la_spec" "$la_steps" > "$la_out/own.json"
    la_n=$(jq length "$la_out/own.json")
    la_answer_one=$(jq -c --argjson i "$la_i" '.results[$i] // {}' "$la_answer_file")
    la_i=$((la_i + 1))
    if [ -f "$la_page" ]; then
      page_data "$la_page" > "$la_out/page.json"
    else
      echo "acceptance: no page for $la_f" >&2
      echo '{}' > "$la_out/page.json"
    fi
    jq "$la_bands" "$la_out/page.json" > "$la_out/lane.json"
    la_has=$(jq 'if . == null then 0 else 1 end' "$la_out/lane.json")
    if [ "$la_has" = 1 ]; then
      la_lanes=$((la_lanes + 1))
      if jq -e --argjson bound "$la_bound" --argjson wrap "$la_wrap" \
        '.width <= $bound and ([.boxes | group_by(.band)[] | length] | all(. <= $wrap))' "$la_out/lane.json" > /dev/null; then
        la_within=$((la_within + 1))
      else
        echo "acceptance: $la_f: the lanes scene is wider than $la_bound px or holds a band of over $la_wrap boxes" >&2
      fi
    fi
    la_edges=$(jq '.edges // [] | length' "$la_out/lane.json")
    la_steps_n=$(jq '[.[].steps[]] | length' "$la_out/own.json")
    if [ "$la_class" = broken-architecture ]; then
      if [ "$la_n" -gt 0 ]; then
        la_broken_docs=$((la_broken_docs + 1))
        if [ "$la_has" = 1 ]; then
          la_broken_scenes=$((la_broken_scenes + 1))
          if [ "$la_edges" = "$la_steps_n" ]; then la_broken_edges=$((la_broken_edges + 1)); else
            echo "acceptance: $la_f: $la_edges edges in the lanes scene, $la_steps_n steps" >&2
          fi
        else
          echo "acceptance: $la_f holds $la_at but its page has no lanes scene" >&2
        fi
      fi
      continue
    fi
    if [ "$la_n" -gt 0 ]; then
      la_docs=$((la_docs + 1))
      [ "$la_has" = 1 ] && la_scenes=$((la_scenes + 1))
      [ "$la_has" = 1 ] || echo "acceptance: $la_f holds $la_at but its page has no lanes scene" >&2
    elif [ "$la_has" = 1 ]; then
      la_stray=$((la_stray + 1))
      echo "acceptance: $la_f holds no $la_at but its page has a lanes scene" >&2
    fi
    la_seq_own=$((la_seq_own + la_n))
    la_steps_own=$((la_steps_own + la_steps_n))
    la_seq=$((la_seq + $(jq '.graph.sequences // [] | length' "$la_out/page.json")))
    la_seq_steps=$((la_seq_steps + $(jq '[.graph.sequences // [] | .[].steps[]] | length' "$la_out/page.json")))
    if [ "$la_has" = 1 ]; then
      la_bands_ok=$((la_bands_ok + $(jq --slurpfile lane "$la_out/lane.json" '
        [.[] | (.name + " · " + (if .start == null then "" else .start + " · " end)) as $p
         | select([$lane[0].rows[] | select(.first) | select(.title | startswith($p))] | length == 1)] | length' "$la_out/own.json")))
      la_same=$(jq --slurpfile lane "$la_out/lane.json" '[.[].wants[]] as $w | $lane[0].edges as $e
        | if ($w | length) == ($e | length) then [range($w | length) | select($w[.] == $e[.])] | length else 0 end' "$la_out/own.json")
      [ "$la_same" = "$la_steps_n" ] || echo "acceptance: $la_f: lane edge labels $(jq -c .edges "$la_out/lane.json"), the links of the steps $(jq -c '[.[].wants[]]' "$la_out/own.json")" >&2
      la_links=$((la_links + la_same))
      jq -r --arg f "$la_f" --slurpfile page "$la_out/page.json" '
        ($page[0].findings // []) as $fs
        | .boxes[] | . as $b | .findings[] | . as $k | ([$fs[] | select(.n == $k)] | first // {}) as $x
        | "\($f) \(($b.band // "?") | split(" · ")[0]) \($b.id) \($x.rule // "?")"' "$la_out/lane.json" >> "$la_out/marks-mine.txt"
    fi
    printf '%s' "$la_answer_one" | jq -r --arg f "$la_f" --arg by "$la_by" --arg part "$la_part" '
      .warnings // [] | .[] | select(has($by)) | "\($f) \(.[$by]) \(.[$part] // "?") \(.rule // "?")"' >> "$la_out/marks-own.txt"
    la_fields=$((la_fields + $(jq --arg by "$la_by" '[.check.result.findings // [] | .[] | select(.fields[$by]? != null)] | length' "$la_out/page.json")))
    la_fields_own=$((la_fields_own + $(printf '%s' "$la_answer_one" | jq --arg by "$la_by" '[.warnings // [] | .[] | select(has($by))] | length')))
  done < "$la_list"
done
sort -o "$la_out/marks-mine.txt" "$la_out/marks-mine.txt"
sort -o "$la_out/marks-own.txt" "$la_out/marks-own.txt"
la_marked=$(comm -12 "$la_out/marks-mine.txt" "$la_out/marks-own.txt" | wc -l | tr -d ' ')
la_extra=$(comm -23 "$la_out/marks-mine.txt" "$la_out/marks-own.txt" | wc -l | tr -d ' ')
[ "$la_extra" = 0 ] || { echo "acceptance: marks in lanes scenes of no warning with $la_by:" >&2; comm -23 "$la_out/marks-mine.txt" "$la_out/marks-own.txt" | sed 's/^/  /' >&2; }
la_marked_own=$(wc -l < "$la_out/marks-own.txt" | tr -d ' ')
[ "$la_marked" = "$la_marked_own" ] || { echo "acceptance: warnings with $la_by not marked in their lane:" >&2; comm -13 "$la_out/marks-mine.txt" "$la_out/marks-own.txt" | sed 's/^/  /' >&2; }

row cloudspec lanes:scenes "$la_scenes $la_stray" "$la_docs 0" \
  "architecture pages with a lanes scene, and of them without $la_at = documents with entries at $la_at (yq), and 0"
row cloudspec lanes:sequences "$la_seq $la_seq_steps" "$la_seq_own $la_steps_own" \
  "sequences and steps in the graphs of the pages = entries at $la_at and their steps (yq)"
row cloudspec lanes:one-band-per-journey "$la_bands_ok" "$la_seq_own" \
  "entries with exactly one band titled <name> · <from> · in the lanes scene = entries at $la_at (yq)"
row cloudspec lanes:links "$la_links" "$la_steps_own" \
  "lane edges whose label = the carries of the link the step names, in path order = steps (yq)"
row cloudspec lanes:findings "$la_marked $la_extra" "$la_marked_own 0" \
  "marks on the box of the part in the band of the sequence, and marks of no such warning = warnings with $la_by of cloudspec check --json --batch --binding-beside, and 0"
row cloudspec lanes:fields "$la_fields" "$la_fields_own" \
  "findings of the pages' check with fields.$la_by = warnings with $la_by of cloudspec check --json --batch --binding-beside"
row cloudspec lanes:within-bound "$la_within" "$la_lanes" \
  "lanes scenes at most $la_bound px wide with at most $la_wrap boxes in a band"
row cloudspec lanes:broken "$la_broken_scenes $la_broken_edges" "$la_broken_docs $la_broken_docs" \
  "broken-architecture pages with a lanes scene, and of them with as many edges as steps = documents with entries at $la_at (yq)"

# --- the key rows, counted apart from the loop above ---

lk_docs=0 lk_scenes=0 lk_entries=0 lk_steps=0 lk_seq=0 lk_seq_steps=0
while IFS= read -r lk_f; do
  [ -n "$lk_f" ] || continue
  lk_page=$work/pages-cloudspec/architecture/$(basename "$lk_f" .yaml).html
  lk_n=$(yq -o=json '.' "$cloud/$lk_f" | jq '.journeys | if type == "array" then length else 0 end')
  if [ "$lk_n" -gt 0 ]; then
    lk_docs=$((lk_docs + 1))
    lk_entries=$((lk_entries + lk_n))
    lk_steps=$((lk_steps + $(yq -o=json '.' "$cloud/$lk_f" | jq '[.journeys[] | .path // [] | .[]] | length')))
  fi
  if [ -f "$lk_page" ]; then
    page_data "$lk_page" > "$work/lanes-key-page.json"
    lk_scenes=$((lk_scenes + $(jq '[.scenes[] | select(.view.layout == "lanes")] | if length > 0 then 1 else 0 end' "$work/lanes-key-page.json")))
    lk_seq=$((lk_seq + $(jq '.graph.sequences // [] | length' "$work/lanes-key-page.json")))
    lk_seq_steps=$((lk_seq_steps + $(jq '[.graph.sequences // [] | .[].steps[]] | length' "$work/lanes-key-page.json")))
  fi
done < "$work/cloud-architectures"

row cloudspec lanes:key-documents "$lk_scenes" "$lk_docs" \
  "architecture pages with a lanes scene = architectures with entries at journeys (yq, cloudspec's key)"
row cloudspec lanes:key-journeys "$lk_seq $lk_seq_steps" "$lk_entries $lk_steps" \
  "sequences and steps in the graphs of the pages = entries of journeys and of their path (yq, cloudspec's key)"
