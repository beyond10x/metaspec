# kpi-quality-grounding: the rows of grounding and coverage.lifecycles, sourced by
# scripts/acceptance.sh after kpi-quality-catalogue-shape.sh, whose reports it reads (it uses
# row, $work, $root, $org and $agentic).
#
# For harbor, orchard, orgspec and agenticspec, from $work/quality/<pack>/kpis.json. The wants
# are read from the pack: its catalogues (every kpis.path of the manifest, read with yq) and its
# compiled blocks (`ess specify compile --path . --format json`, run here in the manifest's
# blocks.path, as metaspec runs it). A reads that is null, empty or of blank names only is no
# reads; with none on any row both shares want "gap" (D404).
#
#   quality:grounding                     the reading of grounding is a value.
#   quality:coverage.lifecycles           the reading of coverage.lifecycles is a value.
#   quality:grounding-share               grounding, to 6 places, equal to the KPIs whose reads
#                                         name only events of the compiled `events`, over the
#                                         KPIs with a non-empty reads.
#   quality:grounding-undeclared          the events behind grounding equal the read events the
#                                         compiled `events` do not hold, in the order first read
#                                         by those KPIs ("none" when none).
#   quality:grounding-kpis                the KPIs behind grounding are those rows, in the order
#                                         of the catalogues (1 when equal).
#   quality:coverage.lifecycles-share     coverage.lifecycles, to 6 places, equal to the
#                                         entities with a lifecycle of two states or more, or a
#                                         transition (D405), that some KPI reads an event of,
#                                         over those entities; the events of an entity are the
#                                         `emits` of each outcome whose subject it is with
#                                         effect creates, updates or moves, or that names it in
#                                         `affects`.
#   quality:coverage.lifecycles-behind    the lifecycles behind it are the others (1 when equal).
#
# For orgspec and agenticspec, against the pack's own scripts/check-kpis.sh, which refuses a
# read event no block declares with the message "reads X, which is not a declared event"
# (orgspec's rule 6; agenticspec's rule 5, per catalogue, "... it may read"); D406:
#
#   quality:grounding-own                 the events behind grounding equal the events those
#                                         messages name, in the catalogues of kpis.path, as
#                                         sets ("none" when none). For agenticspec, the events
#                                         of its session IR (spec/domains/session.yaml), which
#                                         its script declares and its blocks do not (D403),
#                                         are taken from the events behind grounding first.
#                                         A message of another rule of the script is printed
#                                         and named in the row's text; it does not fail the row.
#                                         A script that stopped before its rules (no message
#                                         and no exit 0) fails it.
#   quality:grounding-own-exit            orgspec: grounding equals 1 when its check-kpis.sh
#                                         exits 0, or exits 1 with no such message (another
#                                         rule failed, named in the row's text), and "below 1"
#                                         when it names an event.

kg_out=$work/grounding
mkdir -p "$kg_out"

# kg_pack <name> <dir> <manifest-file>
kg_pack() {
  kg_name=$1 kg_dir=$2 kg_manifest=$3
  kg_report=$work/quality/$kg_name/kpis.json
  kg_case=$kg_out/$kg_name
  mkdir -p "$kg_case"
  if [ ! -f "$kg_report" ]; then
    row "$kg_name" quality:grounding none value "no report of metaspec quality kpis"
    return 0
  fi
  for kg_measure in grounding coverage.lifecycles; do
    kg_kind=$(jq -r --arg m "$kg_measure" '[.measurements[] | select(.measure == $m) | .reading.kind] | join(" ")' "$kg_report")
    row "$kg_name" "quality:$kg_measure" "$kg_kind" value "the reading of $kg_measure"
  done

  # the pack's own: its catalogues and its compiled blocks
  kg_blocks=$(yq -r '.blocks.path' "$kg_manifest")
  if ! (cd "$kg_dir/$kg_blocks" && ess specify compile --path . --format json) > "$kg_case/model.json" 2> "$kg_case/model.log"; then
    cat "$kg_case/model.log" >&2
    row "$kg_name" quality:grounding-share compile ok "ess specify compile of $kg_blocks"
    return 0
  fi
  : > "$kg_case/rows.jsonl"
  yq -r '[.kpis.path // []] | flatten | .[]' "$kg_manifest" > "$kg_case/catalogues.txt"
  while IFS= read -r kg_catalogue; do
    yq -o=json -I=0 '.kpis[]' "$kg_dir/$kg_catalogue" >> "$kg_case/rows.jsonl"
  done < "$kg_case/catalogues.txt"
  jq -s --slurpfile m "$kg_case/model.json" '
    def once: reduce .[] as $e ([]; if any(.[]; . == $e) then . else . + [$e] end);
    ($m[0].events | keys) as $declared
    | [to_entries[] | {
        id: (if (.value.id | type) == "string" and (.value.id | test("\\S")) then .value.id else "#\(.key)" end),
        reads: ([(.value.reads // []) | if type == "string" then [.] elif type == "array" then . else [] end
                 | .[] | strings | gsub("^\\s+|\\s+$"; "") | select(. != "")] | once)
      }] as $rows
    | ($rows | map(select(.reads | length > 0))) as $reading
    | ($reading | map(select(any(.reads[]; . as $e | $declared | index($e) | not)))) as $stray
    | ([$rows[].reads[]] | unique) as $read
    | ($m[0].entities | to_entries | map(select(.value.lifecycle | type == "object"))) as $mapped
    | ([$mapped[] | select(.value.lifecycle | ((.states // [] | length) > 1 or (.transitions // [] | length) > 0)) | .key]) as $lifecycles
    | ([$m[0].commands[] | .outcomes[]? | . as $o
        | ((.subject | select(. != null and (.effect == "creates" or .effect == "updates" or .effect == "moves")) | .entity),
           (.affects // [] | .[] | .entity))
        | {entity: ., emits: ($o.emits // [])}]) as $changes
    | ($lifecycles | map(. as $l | select([$changes[] | select(.entity == $l) | .emits[]] | any(. as $e | $read | index($e)) | not))) as $unread
    | {
        reading: ($reading | length),
        grounded: (($reading | length) - ($stray | length)),
        kpis: ($stray | map(.id)),
        undeclared: ([$stray[].reads[] | select(. as $e | $declared | index($e) | not)] | once),
        lifecycles: ($lifecycles | length),
        still: (($mapped | length) - ($lifecycles | length)),
        unread: ($unread | sort)
      }' "$kg_case/rows.jsonl" > "$kg_case/own.json"

  kg_got_share=$(jq -r '.measurements[] | select(.measure == "grounding") | if .reading.kind == "value" then .reading.value else "gap" end' "$kg_report")
  kg_want_share=$(jq -r 'if .reading > 0 then .grounded / .reading else "gap" end' "$kg_case/own.json")
  row "$kg_name" quality:grounding-share "$(kg_places "$kg_got_share")" "$(kg_places "$kg_want_share")" \
    "$(jq -r '"\(.grounded) of \(.reading) KPIs with reads name only compiled events"' "$kg_case/own.json")"

  kg_got=$(jq -r '[.measurements[] | select(.measure == "grounding") | .behind[] | select(.kind == "event") | .name] | if length == 0 then "none" else join(",") end' "$kg_report")
  kg_want=$(jq -r '.undeclared | if length == 0 then "none" else join(",") end' "$kg_case/own.json")
  row "$kg_name" quality:grounding-undeclared "$kg_got" "$kg_want" "read events the compiled blocks do not declare, in the order first read"

  jq -r '[.measurements[] | select(.measure == "grounding") | .behind[] | select(.kind == "kpi") | .name] | .[]' "$kg_report" > "$kg_case/kpis.mine"
  jq -r '.kpis[]' "$kg_case/own.json" > "$kg_case/kpis.own"
  kg_same=0
  cmp -s "$kg_case/kpis.mine" "$kg_case/kpis.own" && kg_same=1
  [ "$kg_same" = 1 ] || echo "acceptance: KPIs behind grounding of $kg_name: metaspec [$(tr '\n' ' ' < "$kg_case/kpis.mine")], catalogue [$(tr '\n' ' ' < "$kg_case/kpis.own")]" >&2
  row "$kg_name" quality:grounding-kpis "$kg_same" 1 "$(wc -l < "$kg_case/kpis.own" | tr -d ' ') KPI(s) read an undeclared event, in the order of the catalogues"

  kg_got_share=$(jq -r '.measurements[] | select(.measure == "coverage.lifecycles") | if .reading.kind == "value" then .reading.value else "gap" end' "$kg_report")
  kg_want_share=$(jq -r 'if .reading > 0 and .lifecycles > 0 then (.lifecycles - (.unread | length)) / .lifecycles else "gap" end' "$kg_case/own.json")
  row "$kg_name" quality:coverage.lifecycles-share "$(kg_places "$kg_got_share")" "$(kg_places "$kg_want_share")" \
    "$(jq -r '"\(.lifecycles - (.unread | length)) of \(.lifecycles) lifecycles with an event a KPI reads; \(.still) of one state and no transition left out"' "$kg_case/own.json")"

  jq -r '[.measurements[] | select(.measure == "coverage.lifecycles") | .behind[] | select(.kind == "lifecycle") | .name] | sort | .[]' "$kg_report" > "$kg_case/unread.mine"
  jq -r '.unread[]' "$kg_case/own.json" > "$kg_case/unread.own"
  kg_same=0
  cmp -s "$kg_case/unread.mine" "$kg_case/unread.own" && kg_same=1
  [ "$kg_same" = 1 ] || echo "acceptance: lifecycles behind coverage.lifecycles of $kg_name: metaspec [$(tr '\n' ' ' < "$kg_case/unread.mine")], blocks [$(tr '\n' ' ' < "$kg_case/unread.own")]" >&2
  row "$kg_name" quality:coverage.lifecycles-behind "$kg_same" 1 "$(wc -l < "$kg_case/unread.own" | tr -d ' ') lifecycle(s) no KPI reads"
}

# kg_places <value>: a number to 6 places; anything else as it is
kg_places() {
  case "$1" in
    gap | "") printf '%s' "${1:-none}" ;;
    *) awk -v v="$1" 'BEGIN { printf "%.6f", v }' ;;
  esac
}

# kg_list <file>: its lines joined with ",", "none" when it has none
kg_list() {
  if [ -s "$1" ]; then paste -sd, "$1"; else printf none; fi
}

# kg_own <name> <dir> [<file whose events the script also declares>]: the pack's own
# scripts/check-kpis.sh against grounding (D406); kg_pack <name> ran before it.
kg_own() {
  kg_name=$1 kg_dir=$2 kg_extra=${3:-}
  kg_case=$kg_out/$kg_name
  kg_report=$work/quality/$kg_name/kpis.json
  if [ ! -f "$kg_report" ] || [ ! -f "$kg_case/catalogues.txt" ]; then
    row "$kg_name" quality:grounding-own none value "no report of metaspec quality kpis, or no catalogue read"
    return 0
  fi
  kg_code=0
  "$kg_dir/scripts/check-kpis.sh" > "$kg_case/check-kpis.out" 2> "$kg_case/check-kpis.log" || kg_code=$?

  # "check-kpis: [<catalogue>: ]<id>: reads <event>, which is not a declared event[ it may read]"
  sed -n 's/^check-kpis: \(.*\): reads \([^ ,]*\), which is not a declared event\( it may read\)\{0,1\}$/\1|\2/p' \
    "$kg_case/check-kpis.log" > "$kg_case/refused.all"
  # a message without a catalogue is of the one catalogue the script reads
  awk -F'|' -v cats="$kg_case/catalogues.txt" '
    BEGIN { while ((getline c < cats) > 0) read[c] = 1 }
    { n = index($1, ": "); print ((n == 0 || (substr($1, 1, n - 1) in read)) ? "in" : "out") "|" $2 }' \
    "$kg_case/refused.all" > "$kg_case/refused.tagged"
  grep '^in|' "$kg_case/refused.tagged" | cut -d'|' -f2- | sort -u > "$kg_case/refused.events" || true
  kg_outside=$(grep -c '^out|' "$kg_case/refused.tagged" || true)
  grep '^check-kpis: ' "$kg_case/check-kpis.log" | grep -v ', which is not a declared event' > "$kg_case/check-kpis.other" || true
  kg_other=$(wc -l < "$kg_case/check-kpis.other" | tr -d ' ')
  kg_ran=0
  if [ "$kg_code" = 0 ] || { [ "$kg_code" = 1 ] && grep -q '^check-kpis: ' "$kg_case/check-kpis.log"; }; then kg_ran=1; fi

  if [ -n "$kg_extra" ] && [ -f "$kg_extra" ]; then
    awk '/^events:/ {e=1; next} /^[a-z]/ {e=0} e && /^  - name: / {print $3}' "$kg_extra" | sort -u > "$kg_case/extra.events"
  else
    : > "$kg_case/extra.events"
  fi
  jq -r '.measurements[] | select(.measure == "grounding") | .behind[]? | select(.kind == "event") | .name' "$kg_report" |
    sort -u | comm -23 - "$kg_case/extra.events" > "$kg_case/grounding.events"

  kg_note="scripts/check-kpis.sh of $kg_name exits $kg_code; its messages 'reads X, which is not a declared event' name $(wc -l < "$kg_case/refused.events" | tr -d ' ') event(s)"
  [ -s "$kg_case/extra.events" ] && kg_note="$kg_note; the $(wc -l < "$kg_case/extra.events" | tr -d ' ') event(s) of $(basename "$kg_extra") it also declares taken from grounding's (D403)"
  [ "$kg_outside" = 0 ] || kg_note="$kg_note; $kg_outside such message(s) of catalogues the manifest does not read left out"
  if [ "$kg_other" != 0 ]; then
    kg_note="$kg_note; $kg_other message(s) of its other rules, not grounding's"
    echo "acceptance: scripts/check-kpis.sh of $kg_name: $kg_other message(s) of rules other than the declared events, not a fault of grounding:" >&2
    cat "$kg_case/check-kpis.other" >&2
  fi
  if [ "$kg_ran" = 1 ]; then
    row "$kg_name" quality:grounding-own "$(kg_list "$kg_case/grounding.events")" "$(kg_list "$kg_case/refused.events")" "$kg_note"
  else
    cat "$kg_case/check-kpis.log" >&2
    row "$kg_name" quality:grounding-own "exit $kg_code" "its rules ran" "scripts/check-kpis.sh of $kg_name stopped before its rules (exit $kg_code, no message)"
  fi

  [ -z "$kg_extra" ] || return 0
  kg_got=$(jq -r '.measurements[] | select(.measure == "grounding") | if .reading.kind == "value" then (if .reading.value == 1 then "1" else "below 1" end) else "gap" end' "$kg_report")
  if [ "$kg_ran" != 1 ]; then
    kg_want="its rules ran"
  elif [ -s "$kg_case/refused.events" ]; then
    kg_want="below 1"
  else
    kg_want=1
  fi
  row "$kg_name" quality:grounding-own-exit "$kg_got" "$kg_want" "$kg_note"
}

for kg_file in "$root"/fixtures/manifests/*.yaml; do
  kg_pack "$(basename "$kg_file" .yaml)" "$root/fixtures/packs/$(basename "$kg_file" .yaml)" "$kg_file"
done
kg_pack orgspec "$org" "$root/packs/orgspec.yaml"
kg_pack agenticspec "$agentic" "$root/packs/agenticspec.yaml"

kg_own orgspec "$org"
kg_own agenticspec "$agentic" "$agentic/spec/domains/session.yaml"
