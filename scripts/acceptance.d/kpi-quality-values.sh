# kpi-quality-values: the rows of the measures alive, discrimination and redundancy of
# `metaspec quality kpis`, and of the broken examples of `metaspec pack check`, sourced by
# scripts/acceptance.sh after kpi-quality-catalogue-shape.sh (name order; it uses row, of,
# $metaspec, $work, $root, $org and $agentic, and the reports $work/quality/<pack>/kpis.json,
# measured with the tools trusted under $work/state).
#
#   values:broken-documents   per pack with a class of `expect: invalid` (harbor, orgspec):
#                             `counts.broken_documents` of `metaspec pack check --json`, against
#                             the files of the class's paths in the pack, listed with ls.
#   values:broken-class       the same pack: the class its manifest marks `expect: invalid` and
#                             the documents `pack check` counts for it, against the class and the
#                             files of its paths.
#   quality:alive             per pack whose check reads values (harbor, orgspec, agenticspec):
#                             the value, against the KPI ids of the pack's catalogues (yq) for
#                             which its own tool prints a value on at least one document, over
#                             the KPI ids. A value (D415) is the KPI's entry in the KPI values
#                             the tool prints or, where those have none, in its counts; 0 is a
#                             value. The tool runs by hand in the pack's directory, as each pack
#                             ships it: harbor `tool/harbor-tool.sh inspect --json`
#                             (`.[0].gauges`, `.[0].tally`), orgspec `orgspec check --json`
#                             (`.[0].kpis` for both), agenticspec `agenticspec sim check --json`
#                             (`.kpis`, `.counts`); one run per document of every parts-links/1
#                             class of the manifest that is not marked `expect: invalid` (D416);
#                             a document whose answer holds `error`, or no JSON, is left out.
#   quality:alive-behind      the KPIs behind alive equal the ids without a value (1 = equal).
#   quality:discrimination    the value, against the alive ids with two values at least, over
#                             the alive ids;
#   quality:discrimination-behind  and the flat ids behind it.
#   quality:redundancy        the value, against the pairs of ids with two values at least whose
#                             values (none counted as a value of its own) are equal on every
#                             document;
#   quality:redundancy-behind and the ids of each pair behind it.
#   quality:values-gaps       orchard, whose check adapter reads no counts and no KPI values: the
#                             three readings are gaps naming `counts`. agenticspec-no-check, a manifest of this run
#                             made from packs/agenticspec.yaml without `tool`: gaps naming the
#                             check adapter. harbor with a state directory of this row in which
#                             nothing is trusted: gaps naming `metaspec trust`.

kv_out=$work/values
mkdir -p "$kv_out"

# kv_broken <name> <dir> <manifest>: the two rows of the broken examples of a pack
kv_broken() {
  kv_class=$(yq -r '[.documents[] | select(.expect == "invalid") | .class] | join(" ")' "$3")
  [ -n "$kv_class" ] || return 0
  kv_own=0
  kv_files=
  for kv_c in $kv_class; do
    kv_n=$(yq -r ".documents[] | select(.class == \"$kv_c\") | .paths[]" "$3" | (cd "$2" && while IFS= read -r kv_glob; do
      for kv_f in $kv_glob; do [ -f "$kv_f" ] && printf '%s\n' "$kv_f"; done
    done) | sort -u | wc -l | tr -d ' ')
    kv_own=$((kv_own + kv_n))
    kv_files="$kv_files$kv_c:$kv_n "
  done
  row "$1" values:broken-documents "$(of "$1" .counts.broken_documents)" "$kv_own" "files of the paths of the classes with expect: invalid (ls)"
  kv_mine=$(for kv_c in $kv_class; do printf '%s:%s ' "$kv_c" "$(jq -r --arg c "$kv_c" '.documents[] | select(.class == $c) | .documents' "$work/$1.json")"; done)
  row "$1" values:broken-class "$kv_mine" "$kv_files" "the class marked expect: invalid and its documents in metaspec pack check"
}

kv_broken harbor "$root/fixtures/packs/harbor" "$root/fixtures/manifests/harbor.yaml"
kv_broken orgspec "$org" "$root/packs/orgspec.yaml"

# kv_answers <name> <dir> <manifest> <jq of the counts> <jq of the KPI values> <argv...>: one
# JSON line per document of every parts-links/1 class not marked `expect: invalid` whose answer
# holds no error: {"document": <path>, "counts": <map or null>, "kpis": <map or null>}, the
# pack's tool run by hand in <dir> with the document appended
kv_answers() {
  kv_name=$1 kv_dir=$2 kv_manifest=$3 kv_at=$4 kv_kpis=$5
  shift 5
  : > "$kv_out/$kv_name.answers"
  yq -r '.documents[] | select(.shape == "parts-links/1" and .expect != "invalid") | .paths[]' "$kv_manifest" > "$kv_out/globs.tmp"
  while IFS= read -r kv_glob; do
    (cd "$kv_dir" && for kv_f in $kv_glob; do
      [ -f "$kv_f" ] || continue
      { "$@" "$kv_f" 2> /dev/null || true; } > "$kv_out/answer.tmp"
      jq -c --arg d "$kv_f" "if (.[0]? // . | type) == \"object\" and ((.[0]? // .) | has(\"error\") | not)
        then {document: \$d, counts: ($kv_at // null), kpis: ($kv_kpis // null)} else empty end" "$kv_out/answer.tmp" 2> /dev/null || true
    done) >> "$kv_out/$kv_name.answers"
  done < "$kv_out/globs.tmp"
}

# kv_ids <dir> <manifest>: the KPI ids of every catalogue of the manifest, as a JSON list in the
# order of the catalogues
kv_ids() {
  yq -r '[.kpis.path // []] | flatten | .[]' "$2" | while IFS= read -r kv_cat; do
    yq -o=json -I=0 '[.kpis[].id]' "$1/$kv_cat"
  done | jq -s -c 'add // []'
}

# kv_want <name>: the three values and their behind lists, from the answers and the ids
kv_want() {
  jq -s -c --argjson ids "$(cat "$kv_out/$1.ids")" '
    . as $docs
    | [$ids[] as $id | {id: $id, values: [$docs[] | ((.kpis // {})[$id] // (.counts // {})[$id])]}] as $k
    | [$k[] | select([.values[] | select(. != null)] | length > 0)] as $alive
    | [$alive[] | select([.values[] | select(. != null)] | unique | length >= 2)] as $varied
    | [range(0; $varied | length) as $i | range($i + 1; $varied | length) as $j
       | select($varied[$i].values == $varied[$j].values) | [$varied[$i].id, $varied[$j].id]] as $pairs
    | { alive: (if ($ids | length) > 0 then ($alive | length) / ($ids | length) else null end),
        alive_behind: [$k[] | select([.values[] | select(. != null)] | length == 0) | .id],
        discrimination: (if ($alive | length) > 0 then ($varied | length) / ($alive | length) else null end),
        discrimination_behind: [$alive[] | select([.values[] | select(. != null)] | unique | length < 2) | .id],
        redundancy: ($pairs | length),
        redundancy_behind: [$pairs[][]] }' "$kv_out/$1.answers"
}

# kv_rows <name> <dir> <manifest> <jq of the counts> <jq of the KPI values> <argv...>
kv_rows() {
  kv_name=$1
  kv_report=$work/quality/$kv_name/kpis.json
  kv_answers "$@"
  kv_ids "$2" "$3" > "$kv_out/$kv_name.ids"
  kv_want "$kv_name" > "$kv_out/$kv_name.want"
  for kv_m in alive discrimination redundancy; do
    kv_got=$(jq -r --arg m "$kv_m" '.measurements[] | select(.measure == $m) | if .reading.kind == "value" then .reading.value + 0 else "gap: " + .reading.gap end' "$kv_report" 2> /dev/null || echo -)
    kv_own=$(jq -r --arg m "$kv_m" '.[$m] // "no value"' "$kv_out/$kv_name.want")
    row "$kv_name" "quality:$kv_m" "$kv_got" "$kv_own" "$(jq -s length "$kv_out/$kv_name.answers") documents of the pack's own check, $(jq length "$kv_out/$kv_name.ids") KPI ids"
    kv_mine=$(jq -c --arg m "$kv_m" '[.measurements[] | select(.measure == $m) | .behind[].name]' "$kv_report" 2> /dev/null || echo -)
    kv_theirs=$(jq -c --arg m "${kv_m}_behind" '.[$m]' "$kv_out/$kv_name.want")
    if [ "$kv_mine" = "$kv_theirs" ]; then kv_same=1; else
      kv_same=0
      echo "acceptance: behind $kv_m of $kv_name: metaspec $kv_mine, the pack's own check $kv_theirs" >&2
    fi
    row "$kv_name" "quality:$kv_m-behind" "$kv_same" 1 "the KPIs behind $kv_m = those of the pack's own check"
  done
}

kv_rows harbor "$root/fixtures/packs/harbor" "$root/fixtures/manifests/harbor.yaml" '(.[0].tally)' '(.[0].gauges)' ./tool/harbor-tool.sh inspect --json
kv_rows orgspec "$org" "$root/packs/orgspec.yaml" '(.[0].kpis)' '(.[0].kpis)' target/debug/orgspec check --json
kv_rows agenticspec "$agentic" "$root/packs/agenticspec.yaml" '(.counts)' '(.kpis)' target/debug/agenticspec sim check --json

# kv_gaps <name> <report> <word>: the three readings are gaps, each naming <word>
kv_gaps() {
  kv_got=$(jq -r --arg w "$3" '[.measurements[] | select(.measure == "alive" or .measure == "discrimination" or .measure == "redundancy")
    | if .reading.kind == "gap" and (.reading.gap | contains($w)) then "gap" else .reading.kind end] | join(" ")' "$2" 2> /dev/null || echo -)
  row "$1" quality:values-gaps "$kv_got" "gap gap gap" "alive, discrimination and redundancy: gaps naming $3"
}

if [ "$(yq -r '.tool.verbs.check.counts // .tool.verbs.check.kpis // "none"' "$root/fixtures/manifests/orchard.yaml")" = none ]; then
  kv_gaps orchard "$work/quality/orchard/kpis.json" counts
else
  row orchard quality:values-gaps "counts or kpis" "none" "fixtures/manifests/orchard.yaml reads no counts and no kpis"
fi

yq 'del(.tool)' "$root/packs/agenticspec.yaml" > "$kv_out/agenticspec-no-check.yaml"
"$metaspec" quality kpis --manifest "$kv_out/agenticspec-no-check.yaml" --pack "$agentic" --json \
  > "$kv_out/agenticspec-no-check.json" 2> "$kv_out/agenticspec-no-check.log" || cat "$kv_out/agenticspec-no-check.log" >&2
kv_gaps agenticspec-no-check "$kv_out/agenticspec-no-check.json" "check adapter"

rm -rf "$kv_out/untrusted"
mkdir -p "$kv_out/untrusted"
XDG_STATE_HOME=$kv_out/untrusted "$metaspec" quality kpis --manifest "$root/fixtures/manifests/harbor.yaml" --pack "$root/fixtures/packs/harbor" --json \
  > "$kv_out/harbor-untrusted.json" 2> "$kv_out/harbor-untrusted.log" || cat "$kv_out/harbor-untrusted.log" >&2
kv_gaps harbor-untrusted "$kv_out/harbor-untrusted.json" "metaspec trust"
