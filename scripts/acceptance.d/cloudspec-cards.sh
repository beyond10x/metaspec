# cloudspec-cards: the rows of the cards view `overview` of packs/cloudspec.yaml, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, page_data, $work, $root, $cloud,
# $metaspec, the pages of cloudspec under $work/pages-cloudspec and the lists
# $work/cloud-architectures and $work/cloud-broken). cloudspec main 7a52ba1 or later.
#
# The view `overview` of both drawn classes has layout cards and `collapse: all`: one card per
# outermost region, no edge and no badge. The wants do not depend on the manifest under test:
# they are read here at run time, with yq and jq, from the documents in $cloud in cloudspec's
# own words (format cloudspec-architecture/2: a part's container is its `in`, a document's
# sequences its `journeys`, entries `{name, path}`, each step of `path` `<from>-><to>[:<carries>]`)
# and from cloudspec's own answer (`check --json --batch --binding-beside` of every
# architecture, as the adapter runs it: the `subject` of each violation and warning, a link when
# it holds `->`). A region is a part that another part sits `in`; it is outermost when its own
# chain of `in` names no other part of the file but roots. A root (D284) is a part in no part
# but the roots before it that holds every other part of the file that is no root, at any
# depth; it is no region card but a plain card. A part is inside the outermost region its chain
# of `in` reaches (a chain is cut where it closes a cycle; a part on a cycle is in no region).
#
#   overview:cards      region cards of the overview scenes (boxes with `collapsed` and no
#                       members) whose id is an outermost region of their file, and cards of no
#                       such region, against the outermost regions of the files and 0.
#   overview:inside     (document, region, parts inside) of the region cards equal to the files',
#                       against the regions; the source names both totals.
#   overview:findings   (document, region, findings inside) of the region cards with one or
#                       more, equal to the findings of cloudspec's answer about a part inside the
#                       region or a link whose two ends are the region or inside it, against
#                       the regions with one or more; the source names both totals.
#   overview:sequences  region cards of the architectures with entries of `journeys` whose
#                       sequences are the entries with a step from or to the region or a part
#                       inside it (each name once, in the file's order), and those documents,
#                       against their regions and the architectures with journeys.
#   overview:no-edges   edges and badges of the overview scenes, and the pages with one, against
#                       0, 0 and the pages of both classes.
#   overview:findings-extra  region cards with findings inside whose (document, region,
#                       findings) the answer does not give, against 0.
#   overview:every-card (document, cards) of the overview scenes, every card counted, equal to
#                       the file's parts less the parts inside an outermost region, against the
#                       documents.
#   overview:fixtures   pages of a render of each fixture pack (its tool trusted in a state
#                       directory of this file) equal to fixtures/expected/<pack>/pages byte for
#                       byte (the quality page aside: no report is given), and `docs build
#                       --check` of both against fixtures/expected/site, against the committed
#                       pages and 1.
#
# The lists are under $work/overview-cards/.

oc_out=$work/overview-cards
mkdir -p "$oc_out"
# cloudspec's words (format cloudspec-architecture/2), not the manifest's
oc_in=in
oc_at=journeys
oc_view=overview

# oc_regions: jq on a document (yq -o=json) and its answer ($answer): per outermost region its
# id, the number of parts inside it, the findings inside it and the names of the journeys that
# touch it; a JSON list
oc_regions='
  (.parts // {}) as $p
  | ($p | keys) as $ids
  | def parent: . as $x | ($p[$x][$in] // null)
      | . as $y | select(($y | type) == "string" and $y != $x and ($p | has($y)));
    # the parts a part sits in through `in`, nearest first, cut where the chain closes
    def ancestors: . as $x
      | def up($seen): parent as $y
          | if $y == $x or ($seen | index([$y])) != null then empty else $y, ($y | up($seen + [$y])) end;
        [up([])];
    def within($r): all(.[]; . as $a | $r | index([$a]) != null);
    # the roots, outermost first: a part in no part but the roots before it that holds every
    # other part that is no root
    def roots: def step($r): [$ids[] | select(. as $k | $r | index([$k]) == null)] as $rest
        | ([$rest[] | . as $c
            | select((ancestors | within($r)) and ($rest | length) > 1
                and ($rest | all(.[]; . == $c or ((ancestors | index([$c])) != null))))] | first) as $n
        | if $n == null then $r else step($r + [$n]) end;
      step([]);
    roots as $roots
    | ([$ids[] | parent] | unique) as $holders
    | [$holders[] | select(. as $h | ($roots | index([$h])) == null and (ancestors | within($roots)))] as $outer
    | def box: . as $x | if $x == null then null
               elif ($outer | index([$x])) != null then $x
               else [ancestors[] | select(. as $a | $outer | index([$a]) != null)] | first end;
      def inside_of($r): [$ids[] | select(. != $r and (box == $r))];
      def ends: if type != "string" then [null, null]
                else (index("->")) as $i
                | if $i == null then [null, null]
                  else [.[:$i], (.[$i + 2:] | split(":")[0])] end end;
      [$answer | (.violations // []), (.warnings // []) | .[] | .subject | select(type == "string")] as $subjects
      | [.[$at] // [] | .[] | objects | {name: ((.name // "?") | tostring), steps: [(.path // []) | .[] | tostring]}] as $journeys
      | [$outer[] | . as $r
         | inside_of($r) as $in_r
         | ([$r] + $in_r) as $members
         | {id: $r, inside: ($in_r | length),
            findings: ([$subjects[] | . as $s
                        | if test("->") then (ends) as $e
                            | select(($e[0] | box) == $r and ($e[1] | box) == $r)
                          else select(($in_r | index([$s])) != null) end] | length),
            sequences: ([$journeys[] | select(any(.steps[]; (ends) as $e
                          | ($members | index([$e[0]])) != null or ($members | index([$e[1]])) != null)) | .name]
                        | reduce .[] as $n ([]; if index([$n]) == null then . + [$n] else . end))}]'

# oc_cards: jq on a page's data: the region cards of its overview scene, null without one
oc_cards='
  [.scenes[] | select(.view.id == $view)] | first // null
  | if . == null then null else
      {edges: (.edges | length), badges: ((.badges // []) | length),
       cards: [.boxes[] | select(.collapsed != null and ((.collapsed.members // []) | length) == 0)
               | {id, inside: .collapsed.parts, findings: (.collapsed.findings | length),
                  sequences: (.collapsed.sequences // [])}]}
    end'

# oc_answer <list> <file>: cloudspec's answer for the files of <list>, as the adapter runs it
oc_answer() {
  (cd "$cloud" && { target/debug/cloudspec check --json --batch --binding-beside $(cat "$1") 2> /dev/null || true; }) > "$2"
}
oc_answer "$work/cloud-architectures" "$oc_out/answer-architecture.json"
oc_answer "$work/cloud-broken" "$oc_out/answer-broken.json"

for oc_side in own mine; do
  for oc_kind in cards inside findings sequences; do
    : > "$oc_out/$oc_kind-$oc_side.txt"
  done
done
oc_pages=0 oc_scenes=0 oc_edges=0 oc_badges=0 oc_arch=0 oc_broken=0 oc_journey_docs=0 oc_named_docs=0
oc_inside_own=0 oc_inside_mine=0 oc_found_own=0 oc_found_mine=0
for oc_class in architecture broken-architecture; do
  case "$oc_class" in
    architecture) oc_list=$work/cloud-architectures oc_answer_file=$oc_out/answer-architecture.json ;;
    *) oc_list=$work/cloud-broken oc_answer_file=$oc_out/answer-broken.json ;;
  esac
  oc_i=0
  while IFS= read -r oc_f; do
    [ -n "$oc_f" ] || continue
    oc_stem=$(basename "$oc_f" .yaml)
    oc_page=$work/pages-cloudspec/$oc_class/$oc_stem.html
    jq -c --argjson i "$oc_i" '.results[$i] // {}' "$oc_answer_file" > "$oc_out/answer.json"
    oc_i=$((oc_i + 1))
    yq -o=json '.' "$cloud/$oc_f" \
      | jq --arg in "$oc_in" --arg at "$oc_at" --slurpfile answer "$oc_out/answer.json" \
        '$answer[0] as $answer | '"$oc_regions" > "$oc_out/own.json"
    oc_pages=$((oc_pages + 1))
    if [ -f "$oc_page" ]; then
      page_data "$oc_page" > "$oc_out/page.json"
    else
      echo "acceptance: no page for $oc_f" >&2
      echo '{"scenes": []}' > "$oc_out/page.json"
    fi
    jq --arg view "$oc_view" "$oc_cards" "$oc_out/page.json" > "$oc_out/mine.json"
    if [ "$(jq 'if . == null then 0 else 1 end' "$oc_out/mine.json")" = 1 ]; then
      oc_scenes=$((oc_scenes + 1))
      oc_edges=$((oc_edges + $(jq .edges "$oc_out/mine.json")))
      oc_badges=$((oc_badges + $(jq .badges "$oc_out/mine.json")))
    else
      echo "acceptance: the page of $oc_f has no scene of the view $oc_view" >&2
      echo '{"cards": []}' > "$oc_out/mine.json"
    fi
    oc_n=$(jq length "$oc_out/own.json")
    case "$oc_class" in
      architecture) oc_arch=$((oc_arch + oc_n)) ;;
      *) oc_broken=$((oc_broken + oc_n)) ;;
    esac
    jq -r --arg d "$oc_class/$oc_stem" '.[] | "\($d) \(.id)"' "$oc_out/own.json" >> "$oc_out/cards-own.txt"
    jq -r --arg d "$oc_class/$oc_stem" '.cards[] | "\($d) \(.id)"' "$oc_out/mine.json" >> "$oc_out/cards-mine.txt"
    jq -r --arg d "$oc_class/$oc_stem" '.[] | "\($d) \(.id) \(.inside)"' "$oc_out/own.json" >> "$oc_out/inside-own.txt"
    jq -r --arg d "$oc_class/$oc_stem" '.cards[] | "\($d) \(.id) \(.inside)"' "$oc_out/mine.json" >> "$oc_out/inside-mine.txt"
    jq -r --arg d "$oc_class/$oc_stem" '.[] | select(.findings > 0) | "\($d) \(.id) \(.findings)"' "$oc_out/own.json" >> "$oc_out/findings-own.txt"
    jq -r --arg d "$oc_class/$oc_stem" '.cards[] | select(.findings > 0) | "\($d) \(.id) \(.findings)"' "$oc_out/mine.json" >> "$oc_out/findings-mine.txt"
    oc_inside_own=$((oc_inside_own + $(jq '[.[].inside] | add // 0' "$oc_out/own.json")))
    oc_inside_mine=$((oc_inside_mine + $(jq '[.cards[].inside] | add // 0' "$oc_out/mine.json")))
    oc_found_own=$((oc_found_own + $(jq '[.[].findings] | add // 0' "$oc_out/own.json")))
    oc_found_mine=$((oc_found_mine + $(jq '[.cards[].findings] | add // 0' "$oc_out/mine.json")))
    oc_journeys=$(yq -o=json '.' "$cloud/$oc_f" | jq --arg at "$oc_at" '.[$at] | if type == "array" then length else 0 end')
    if [ "$oc_class" = architecture ] && [ "$oc_journeys" -gt 0 ]; then
      oc_journey_docs=$((oc_journey_docs + 1))
      jq -r --arg d "$oc_class/$oc_stem" '.[] | "\($d) \(.id) \(.sequences | join(","))"' "$oc_out/own.json" >> "$oc_out/sequences-own.txt"
      jq -r --arg d "$oc_class/$oc_stem" '.cards[] | "\($d) \(.id) \(.sequences | join(","))"' "$oc_out/mine.json" >> "$oc_out/sequences-mine.txt"
      if jq -e '[.cards[] | .sequences | length] | add // 0 | . > 0' "$oc_out/mine.json" > /dev/null; then
        oc_named_docs=$((oc_named_docs + 1))
      else
        echo "acceptance: no card of $oc_f names a sequence" >&2
      fi
    fi
  done < "$oc_list"
done

# oc_compare <kind>: the lines of $oc_out/<kind>-mine.txt that are also in <kind>-own.txt, and
# the differences on stderr
oc_compare() {
  sort -o "$oc_out/$1-mine.txt" "$oc_out/$1-mine.txt"
  sort -o "$oc_out/$1-own.txt" "$oc_out/$1-own.txt"
  if ! cmp -s "$oc_out/$1-mine.txt" "$oc_out/$1-own.txt"; then
    echo "acceptance: overview $1, the page (<) against the files (>):" >&2
    diff "$oc_out/$1-mine.txt" "$oc_out/$1-own.txt" | grep '^[<>]' | sed 's/^/  /' >&2
  fi
  comm -12 "$oc_out/$1-mine.txt" "$oc_out/$1-own.txt" | wc -l | tr -d ' '
}
oc_cards_equal=$(oc_compare cards)
oc_cards_extra=$(comm -23 "$oc_out/cards-mine.txt" "$oc_out/cards-own.txt" | wc -l | tr -d ' ')
oc_cards_own=$(wc -l < "$oc_out/cards-own.txt" | tr -d ' ')
oc_inside_equal=$(oc_compare inside)
oc_findings_equal=$(oc_compare findings)
oc_findings_own=$(wc -l < "$oc_out/findings-own.txt" | tr -d ' ')
oc_sequences_equal=$(oc_compare sequences)
oc_sequences_own=$(wc -l < "$oc_out/sequences-own.txt" | tr -d ' ')

row cloudspec overview:cards "$oc_cards_equal $oc_cards_extra" "$oc_cards_own 0" \
  "region cards of the scenes of $oc_view = outermost parts another part sits $oc_in, through a root (yq; $oc_arch architecture, $oc_broken broken), and cards of none"
row cloudspec overview:inside "$oc_inside_equal" "$oc_cards_own" \
  "(document, region, parts inside) of the cards = the files' (yq: parts whose chain of $oc_in reaches the region); parts inside $oc_inside_mine, files $oc_inside_own"
row cloudspec overview:findings "$oc_findings_equal" "$oc_findings_own" \
  "(document, region, findings inside) of the cards with one or more = findings of cloudspec check --json --batch --binding-beside about a part inside or a link inside; findings inside $oc_found_mine, answer $oc_found_own"
row cloudspec overview:sequences "$oc_sequences_equal $oc_named_docs" "$oc_sequences_own $oc_journey_docs" \
  "region cards of the architectures with $oc_at whose sequences = the entries with a step from or to the region or a part inside (yq), and those documents with a card that names one"
row cloudspec overview:no-edges "$oc_edges $oc_badges $oc_scenes" "0 0 $oc_pages" \
  "edges and badges of the scenes of $oc_view, and the pages with one = 0, 0 and the pages of both classes"

# --- rows folded in from the adversary's pass (D250) ---

# overview:findings counts the files' lines found among the cards; a card that shows findings
# cloudspec's answer does not give is named here.
oc_findings_extra=$(comm -23 "$oc_out/findings-mine.txt" "$oc_out/findings-own.txt" | wc -l | tr -d ' ')
row cloudspec overview:findings-extra "$oc_findings_extra" "0" \
  "region cards with findings inside whose (document, region, findings) cloudspec's answer does not give"

# Every card, not only the region cards: a part card dropped, added or drawn twice.
: > "$oc_out/every-own.txt"
: > "$oc_out/every-mine.txt"
oc_docs=0
for oc_class in architecture broken-architecture; do
  case "$oc_class" in
    architecture) oc_list=$work/cloud-architectures ;;
    *) oc_list=$work/cloud-broken ;;
  esac
  while IFS= read -r oc_f; do
    [ -n "$oc_f" ] || continue
    oc_docs=$((oc_docs + 1))
    oc_stem=$(basename "$oc_f" .yaml)
    oc_page=$work/pages-cloudspec/$oc_class/$oc_stem.html
    yq -o=json '.' "$cloud/$oc_f" > "$oc_out/doc.json"
    oc_parts=$(jq '(.parts // {}) | length' "$oc_out/doc.json")
    oc_inside=$(jq --arg in "$oc_in" --arg at "$oc_at" --argjson answer '{}' "$oc_regions" "$oc_out/doc.json" \
      | jq '[.[].inside] | add // 0')
    echo "$oc_class/$oc_stem $((oc_parts - oc_inside))" >> "$oc_out/every-own.txt"
    if [ -f "$oc_page" ]; then
      page_data "$oc_page" \
        | jq -r --arg d "$oc_class/$oc_stem" --arg view "$oc_view" '[.scenes[] | select(.view.id == $view)] | first // null
            | if . == null then "\($d) none" else "\($d) \(.boxes | length)" end' >> "$oc_out/every-mine.txt"
    else
      echo "$oc_class/$oc_stem none" >> "$oc_out/every-mine.txt"
    fi
  done < "$oc_list"
done
oc_every_equal=$(oc_compare every)
row cloudspec overview:every-card "$oc_every_equal" "$oc_docs" \
  "(document, cards) of the scenes of $oc_view = the files' parts less the parts inside an outermost region, through a root (yq)"

# --- the fixture packs keep their committed pages and site ---

oc_state=$oc_out/state
mkdir -p "$oc_state"
oc_equal=0 oc_committed=0
set --
for oc_manifest in "$root"/fixtures/manifests/*.yaml; do
  oc_name=$(basename "$oc_manifest" .yaml)
  oc_dir=$root/fixtures/packs/$oc_name
  oc_pages_out=$oc_out/fixture-$oc_name
  rm -rf "$oc_pages_out"
  XDG_STATE_HOME=$oc_state "$metaspec" trust --manifest "$oc_manifest" --pack "$oc_dir" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$oc_state "$metaspec" render --manifest "$oc_manifest" --pack "$oc_dir" --out "$oc_pages_out" > "$oc_pages_out.log" 2>&1 \
    || echo "acceptance: render of the fixture pack $oc_name failed" >&2
  oc_expected=$root/fixtures/expected/$oc_name/pages
  for oc_file in $(cd "$oc_expected" && find . -type f ! -name quality.html | sort); do
    oc_committed=$((oc_committed + 1))
    if cmp -s "$oc_expected/$oc_file" "$oc_pages_out/$oc_file"; then
      oc_equal=$((oc_equal + 1))
    else
      echo "acceptance: fixture page $oc_name/$oc_file differs from the committed one" >&2
    fi
  done
  oc_more=$(cd "$oc_pages_out" && find . -type f | while IFS= read -r oc_file; do
    [ -f "$oc_expected/$oc_file" ] || echo "$oc_file"; done | wc -l | tr -d ' ')
  [ "$oc_more" = 0 ] || echo "acceptance: the render of $oc_name writes $oc_more page(s) not committed" >&2
  oc_committed=$((oc_committed + oc_more))
  set -- "$@" --pack "$oc_manifest=$oc_dir"
  if [ -f "$root/fixtures/expected/search/$oc_name.json" ]; then
    set -- "$@" --result "$root/fixtures/expected/search/$oc_name.json"
  fi
done
if XDG_STATE_HOME=$oc_state "$metaspec" docs build "$@" --out "$root/fixtures/expected/site" --check > "$oc_out/site-check.log" 2>&1; then
  oc_site=1
else
  oc_site=0
  echo "acceptance: docs build --check of the fixture packs ($oc_out/site-check.log)" >&2
fi
set --
row fixtures overview:fixtures "$oc_equal $oc_site" "$oc_committed 1" \
  "pages of a render of each fixture pack = fixtures/expected/<pack>/pages byte for byte (quality page aside), and docs build --check of both against fixtures/expected/site"
