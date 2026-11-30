# spec-quality-tunability: the rows of how much a pack offers to optimize, sourced by
# scripts/acceptance.sh after spec-quality-static.sh (name order), whose reports
# $work/quality/<pack>/spec.json it reads (it uses row, $metaspec, $work, $root, $org, $agentic,
# $cloud and sq_schema of spec-quality-static.sh).
#
# For harbor, orchard, orgspec, agenticspec and cloudspec. cloudspec's report is written here,
# to $work/tunability/cloudspec/spec.json, outside $work/quality/, so the ratchet of
# zz-quality-ratchet.sh does not hold it (no baselines of cloudspec are committed). It runs
# with METASPEC_ESS_DEADLINE=1: ess specify validate of cloudspec's blocks ran over the 600 s
# deadline (2026-11-30), a run that gives no answer is never cached, and no row here reads the
# five measures of ess, which are gaps then. The wants
# are read from the pack files with yq and jq, never from metaspec:
#
#   quality:tunability-report      (cloudspec only) `metaspec quality spec --json` exits 0 and
#                                  its report is valid against schema/metaspec-quality-1 (ajv);
#                                  the other packs have quality:spec-report and spec-schema.
#   quality:tunability-listed      the documents of the classes of shape parts-links/1 but those
#                                  of `expect: invalid`, broken examples (D620), resolved here from
#                                  the manifest's paths, exclude and formats, are as many as
#                                  `metaspec pack check --json` lists for those classes.
#   quality:tunability.dimensions  the marks (a mapping of exactly value and vary, yq) of those
#                                  documents whose value is a mapping, less the ones a search
#                                  passes over: a vary that is neither a non-empty list nor
#                                  {min, max, step} the reader counts; a mark inside a mark's
#                                  value or vary (D432); one in a link's from, to or carries, or
#                                  inside a part's field block when that is a block field and the
#                                  field is no mark; a part, a link, parts, links or the document
#                                  that is a mark itself, and one under a parts, a part, a links
#                                  or a link the graph does not read; a second place at the
#                                  subject and path of an earlier one; and every place of a
#                                  document whose points reach u64::MAX (D433).
#   quality:tunability.documents   the documents with a place over the documents, to 6 places.
#   quality:tunability.space       the sum over the documents with a place of the product of the
#                                  range lengths of its places, counted exactly (D434): a list,
#                                  its distinct values with value; {min, max, step}, min, max and
#                                  step scaled to whole numbers by the most decimals any of them
#                                  writes, floor((max-min)/step)+1 (step 1 when absent), and one
#                                  more when value is off the steps. Above 2^53 points jq's
#                                  numbers are not exact.
#   quality:tunability.ignored     the marks passed over, as above.
#   quality:tunability-marks       dimensions + ignored of the report = the yq count of marks.
#                                  A manifest with no class of shape parts-links/1 but those of
#                                  `expect: invalid` (or none at all) wants the gap for
#                                  dimensions, documents, space and ignored (D634).
#   quality:tunability-per-document  `<document> <points>` behind tunability.space = the same
#                                  read here, sorted.
#   quality:tunability-page        (not cloudspec) the specification section of quality.html of
#                                  spec-quality-page.sh has a row of each of the four measures.

st_measures="tunability.dimensions tunability.documents tunability.space tunability.ignored"

# st_reading <document.json> <true|false>: "<places> <ignored> <marks> <points>" of one
# document's marks; the second argument says whether a part's field block is a block field
st_reading() {
  jq -r --argjson block "$2" '
def mark: type == "object" and length == 2 and has("value") and has("vary");
def lead: if type == "string" then capture("^(?<n>-?[0-9]+(\\.[0-9]+)?)(?<u>[A-Za-z%]*)$")? else empty end;
def decimals: tostring | (capture("^-?[0-9]*(\\.(?<f>[0-9]+))?([eE](?<e>[-+]?[0-9]+))?$") // {})
  | (((.f // "") | length) - ((.e // "0") | ltrimstr("+") | tonumber)) | if . < 0 then 0 else . end;
def bound: if type == "number" then {n: ., d: decimals, u: null}
  elif type == "string" then ((lead | {n: (.n | tonumber), d: (.n | decimals), u: .u}) // null)
  else null end;
def key: if type == "number" then "n\(. + 0)"
  elif type == "string" then ((lead | "u\(.n | tonumber)|\(.u)") // "s\(.)")
  else "j\(tojson)" end;
def scaled($s): . * pow(10; $s) | round;
def steps: .vary as $v | .value as $value
  | ($v.min | bound) as $lo | ($v.max | bound) as $hi
  | (if $v | has("step") then $v.step | bound else {n: 1, d: 0, u: $lo.u} end) as $by
  | if ($v | keys - ["min", "max", "step"]) != [] or $lo == null or $hi == null or $by == null
       or ([$lo.u, $hi.u, $by.u] | unique | length) != 1 then null
    else ([$lo.d, $hi.d, $by.d] | max) as $s
    | ($lo.n | scaled($s)) as $a | ($hi.n | scaled($s)) as $b | ($by.n | scaled($s)) as $c
    | if $c <= 0 or $a > $b then null
      else ((($b - $a) - (($b - $a) % $c)) / $c + 1) as $count
      | ($value | bound) as $x
      | ($x != null and $x.u == $lo.u
         and ($value | type) == (if $lo.u == null then "number" else "string" end)
         and (($x.n * pow(10; $s)) as $y | ($y | round) as $z
              | (($y - $z) | fabs) < 1e-6 and $z >= $a and $z <= $b and (($z - $a) % $c) == 0)) as $on
      | ($count + (if $on then 0 else 1 end)) as $n
      | if $count > 100000 or $n > 100000 then null else $n end end end;
def points: if (.vary | type) == "array" then
    (if (.vary | length) == 0 then null else (.vary + [.value] | map(key) | unique | length) end)
  elif (.vary | type) == "object" then steps
  else null end;
. as $doc
| (($doc.parts | type) == "object") as $parts
| (($doc.links | type) == "array") as $links
| def read($q): ($q | length) as $n
    | $n == 0
      or ($n == 1 and $q[0] == "parts" and $parts)
      or ($n == 2 and $q[0] == "parts" and $parts and ($doc.parts[$q[1]] | type) == "object")
      or ($n == 2 and $q[0] == "links" and $links and ($doc.links[$q[1]] | type) == "object");
  ((if mark then [[]] else [] end) + [paths(mark)]) as $at
| [ $at[] as $p
    | ($p | length) as $l
    | (any($at[]; length < $l and . == $p[0:length] and (read(.) | not))) as $nested
    | (if $l >= 3 and $p[0] == "parts" and $parts and ($doc.parts[$p[1]] | type) == "object"
       then {s: "part:\($p[1])", r: $p[2:], ok: ((($block and $p[2] == "block") | not) or $l == 3)}
       elif $l >= 3 and $p[0] == "links" and $links and ($doc.links[$p[1]] | type) == "object"
       then {s: "link:\($p[1])", r: $p[2:], ok: ($p[2] | IN("from", "to", "carries") | not)}
       elif $l >= 1 and ($p[0] | IN("parts", "links") | not)
       then {s: "document", r: $p, ok: true}
       else {s: null, r: $p, ok: false} end) as $where
    | ($doc | getpath($p) | points) as $n
    | {s: $where.s, r: ($where.r | map(tostring) | join(".")), n: $n,
       ok: ($where.ok and ($nested | not) and $n != null)} ]
| reduce .[] as $m ({places: [], ignored: 0};
    if $m.ok and ([.places[] | select(.s == $m.s and .r == $m.r)] | length) == 0
    then .places += [$m] else .ignored += 1 end)
| (reduce .places[].n as $x (1; . * $x)) as $size
| if $size >= 18446744073709551615
  then "0 \(.ignored + (.places | length)) \($at | length) 1"
  else "\(.places | length) \(.ignored) \($at | length) \($size)" end' "$1"
}

# st_documents <dir> <manifest>: the documents of the classes of shape parts-links/1 but those
# of expect: invalid (D620), one path relative to the pack per line, in the order of the classes
st_documents() {
  st_n=$(yq '[.documents[] | select(.shape == "parts-links/1" and .expect != "invalid")] | length' "$2")
  st_i=0
  while [ "$st_i" -lt "$st_n" ]; do
    st_class="[.documents[] | select(.shape == \"parts-links/1\" and .expect != \"invalid\")][$st_i]"
    st_paths=$(yq -r "$st_class.paths[]" "$2")
    st_exclude=$(yq -r "($st_class.exclude // [])[]" "$2")
    st_formats=$(yq -r "($st_class.formats // [])[]" "$2")
    (
      cd "$1" || exit 0
      for st_glob in $st_paths; do
        for st_file in $st_glob; do
          [ -f "$st_file" ] || continue
          st_out=
          for st_x in $st_exclude; do
            # shellcheck disable=SC2254
            case "$st_file" in $st_x) st_out=1 ;; esac
          done
          [ -z "$st_out" ] || continue
          st_format=$(yq -r 'select(.format | tag == "!!str") | .format' "$st_file" 2> /dev/null || true)
          if [ -n "$st_formats" ] && [ -n "$st_format" ]; then
            printf '%s\n' "$st_formats" | grep -qxF "$st_format" || continue
          fi
          printf '%s\n' "$st_file"
        done
      done
    )
    st_i=$((st_i + 1))
  done
}

# st_value <report> <measure>: the value of a measure, or "gap"
st_value() {
  jq -r --arg m "$2" '.measurements[] | select(.measure == $m) | if .reading.kind == "value" then .reading.value else "gap" end' "$1"
}

# tunability <name> <dir> <name|manifest-file> <report> <check.json>
tunability() {
  st_name=$1 st_dir=$2 st_report=$4 st_check=$5
  case "$3" in
    */*) st_manifest=$3 ;;
    *) st_manifest=$root/packs/$3.yaml ;;
  esac
  st_out=$work/tunability/$st_name
  mkdir -p "$st_out"
  st_documents "$st_dir" "$st_manifest" > "$st_out/documents"
  # the classes the measures read: shape parts-links/1, but those of expect: invalid (D620)
  st_classes=$(yq -o=json -I0 '[.documents[] | select(.shape == "parts-links/1" and .expect != "invalid") | .class]' "$st_manifest")
  row "$st_name" quality:tunability-listed "$(wc -l < "$st_out/documents" | tr -d ' ')" \
    "$(jq --argjson c "$st_classes" '[.documents[] | select(.class as $n | any($c[]; . == $n)) | .documents] | add // 0' "$st_check")" \
    "metaspec pack check --json: documents of the classes of shape parts-links/1 but those of expect: invalid"

  # whether a part's field block is a block field: blocks.field names it, or names none
  st_block=$(yq -o=json '([.blocks.field // []] | flatten) as $f | ($f | length) == 0 or ([$f[] | select(. == "block")] | length) > 0' "$st_manifest")
  st_places=0 st_ignored=0 st_marks=0 st_points=0 st_with=0 st_docs=0
  : > "$st_out/per-document"
  while IFS= read -r st_doc; do
    [ "$(yq 'tag' "$st_dir/$st_doc" 2> /dev/null)" = '!!map' ] || continue
    st_docs=$((st_docs + 1))
    yq -o=json -I0 '.' "$st_dir/$st_doc" > "$st_out/document.json"
    # "0 0 0 1" after the reading: what a document no tool could read counts
    set -- $(st_reading "$st_out/document.json" "$st_block") 0 0 0 1
    st_places=$((st_places + $1)) st_ignored=$((st_ignored + $2)) st_marks=$((st_marks + $3))
    if [ "$1" -gt 0 ]; then
      st_with=$((st_with + 1)) st_points=$((st_points + $4))
      printf '%s %s\n' "$st_doc" "$4" >> "$st_out/per-document"
    fi
  done < "$st_out/documents"

  # no class of shape parts-links/1 left once those of expect: invalid are out: the four
  # measures are the L2 gap (P5, D621, D634)
  if [ "$st_classes" = "[]" ]; then
    st_places=gap st_points=gap st_ignored=gap
  fi
  row "$st_name" quality:tunability.dimensions "$(st_value "$st_report" tunability.dimensions)" "$st_places" \
    "yq: marks {value, vary} that are places"
  st_got=$(st_value "$st_report" tunability.documents)
  case "$st_got" in gap | "") ;; *) st_got=$(printf "%.6f" "$st_got") ;; esac
  if [ "$st_docs" -gt 0 ]; then
    st_want=$(awk -v a="$st_with" -v b="$st_docs" 'BEGIN { printf "%.6f", a / b }')
  else
    st_want=gap
  fi
  row "$st_name" quality:tunability.documents "$st_got" "$st_want" "documents with a place over $st_docs documents"
  row "$st_name" quality:tunability.space "$(st_value "$st_report" tunability.space)" "$st_points" \
    "the product of the range lengths per document, summed"
  row "$st_name" quality:tunability.ignored "$(st_value "$st_report" tunability.ignored)" "$st_ignored" \
    "yq: marks in a link's from, to or carries, or with a vary in neither form"
  row "$st_name" quality:tunability-marks \
    "$(jq '[.measurements[] | select(.measure == "tunability.dimensions" or .measure == "tunability.ignored") | .reading.value // 0] | add' "$st_report")" \
    "$st_marks" "dimensions + ignored = the yq count of marks"
  sort "$st_out/per-document" > "$st_out/per-document.want"
  jq -r '.measurements[] | select(.measure == "tunability.space") | .behind[].name' "$st_report" | sort > "$st_out/per-document.got"
  if diff "$st_out/per-document.got" "$st_out/per-document.want" > "$st_out/per-document.diff"; then st_same=1; else
    st_same=0
    echo "acceptance: points per document of $st_name:" >&2
    cat "$st_out/per-document.diff" >&2
  fi
  row "$st_name" quality:tunability-per-document "$st_same" 1 "<document> <points> behind tunability.space = read with yq"

  st_page=$work/quality/$st_name/spec-pages/quality.html
  if [ -f "$st_page" ]; then
    st_rows=0
    for st_m in $st_measures; do
      grep -q "^<tr id=\"measure-$st_m\">" "$st_page" && st_rows=$((st_rows + 1))
    done
    row "$st_name" quality:tunability-page "$st_rows" 4 "rows of the four measures in quality.html"
  fi
}

for st_file in "$root"/fixtures/manifests/*.yaml; do
  st_pack=$(basename "$st_file" .yaml)
  tunability "$st_pack" "$root/fixtures/packs/$st_pack" "$st_file" "$work/quality/$st_pack/spec.json" "$work/$st_pack.json"
done
tunability orgspec "$org" orgspec "$work/quality/orgspec/spec.json" "$work/orgspec.json"
tunability agenticspec "$agentic" agenticspec "$work/quality/agenticspec/spec.json" "$work/agenticspec.json"

mkdir -p "$work/tunability/cloudspec"
st_cloud=$work/tunability/cloudspec/spec.json
if METASPEC_ESS_DEADLINE=1 "$metaspec" quality spec cloudspec --pack "$cloud" --json > "$st_cloud" 2> "$st_cloud.log"; then
  row cloudspec quality:tunability-report "$(sq_schema "$st_cloud")" 1 "metaspec quality spec --json: exit 0, ajv: schema/metaspec-quality-1.schema.json"
  tunability cloudspec "$cloud" cloudspec "$st_cloud" "$work/cloudspec.json"
else
  echo "acceptance: metaspec quality spec cloudspec failed:" >&2
  cat "$st_cloud.log" >&2
  row cloudspec quality:tunability-report 0 1 "metaspec quality spec --json: exit 0"
fi
