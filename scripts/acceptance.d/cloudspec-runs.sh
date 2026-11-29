# cloudspec-runs: the rows of `metaspec search` over an architecture of cloudspec, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, $metaspec, $work, $root and $cloud, and
# the trust file of the run that acceptance.sh exports as XDG_STATE_HOME, where the tool of
# cloudspec is trusted and built). The architecture is architectures/journeys.yaml (cloudspec main
# e48329b or later), whose author marks places (`{value, vary}`); the search scores each candidate
# with the check of packs/cloudspec.yaml (`check --json --batch --binding-beside`) and, with
# --simulate, with its simulation (`simulate --load architectures/journeys.load.yaml --seed 1`).
#
# The search of journeys.yaml, `metaspec search cloudspec --pack <cloudspec-dir>
# architectures/journeys.yaml --seed 1 --out <result>`, with and without --simulate:
#
#   runs:search           the command exits 0 and writes the result (1 of 1).
#   runs:schema           the result is valid against schema/metaspec-result-1.schema.json, and the
#                         score of the baseline and of every variant against the score and
#                         findings schemas, with ajv (draft 2020-12) of web/ ("-" without `task
#                         web:install`); the results with and without --simulate and the result
#                         of the copy below (3 of 3).
#   runs:variants         the variants with state ran whose values (the edits over the original)
#                         are a point of the space, each another, none the original, against the
#                         points of the space less the original. The space is read here from the
#                         document with yq, not from metaspec: each `{value, vary}` mapping below a
#                         part, its values those of the list or of {min, max, step}, the original
#                         among them.
#   runs:variants-original  the variants of both plain searches (journeys.yaml and the copy) whose
#                         edits leave every marked place at its original value, against 0.
#   runs:kpis-check       the KPI entries of the baseline and every variant equal to the answer of
#                         `cloudspec check --json <candidate>` at /0/kpis, against the KPI values
#                         of those answers; the candidate is the architecture with the variant's
#                         edits, written here with the files beside it, and checked in the pack
#                         directory (the command is written here, not read from the manifest). A
#                         candidate without an answer with KPIs counts its score's KPI entries as
#                         expected and none as equal.
#   runs:kpis-simulate    `--simulate`: the KPI entries with source simulate of the baseline and
#                         every variant equal to the answer of `cloudspec simulate --load
#                         architectures/journeys.load.yaml --seed 1 <candidate>` at /kpis, against
#                         the KPI values of those answers (as runs:kpis-check without an answer).
#   runs:kpis-checked     in that result the entries with source check equal to the answer of
#                         `cloudspec check --json <candidate>`, against its KPI values whose ids
#                         the simulation does not answer.
#   runs:own-answered     the answers with KPIs of cloudspec that the KPI rows compare: check of
#                         every candidate of both plain searches, check and simulate of every
#                         candidate of the search with --simulate, against one per candidate and
#                         command, counted from the results.
#   runs:batch-declared   the check verb of packs/cloudspec.yaml declares `batch: {args: [check,
#                         --json, --batch, --binding-beside], limit: 256, at: /results}` (1 of 1).
#   runs:batch-same       the search equals, apart from `runs`, the same search with a manifest of
#                         this run made from packs/cloudspec.yaml without the check's batch (same
#                         pack name, trusted in a state directory of its own) (1 of 1).
#   runs:batch-fewer      the search with the batch used fewer tool runs than without it (1 of 1).
#   runs:simulate-same    `search --simulate` equals, apart from `runs`, the same search with a
#                         manifest of this run without both batch entries (1 of 1).
#
# On cloudspec e48329b `cloudspec check` answers the same for every candidate of journeys.yaml,
# whose marked places are replicas the check does not count: rows on it alone stay equal when a
# batch hands a result to the wrong candidate. So a second search runs over a copy of
# journeys.yaml written here, in a pack directory of this run ($cr_out/apart, the files beside
# journeys.yaml copied with it), with one more marked place, `parts.orders.spread.required:
# {value: false, vary: [false, true]}`, which the check reads (a spread that is required is no
# single point of failure). The copy is searched through a manifest of this run that extends
# cloudspec (`--base-pack` the checkout, blocks, KPIs and tool inherited), trusted in a state
# directory of its own; once with the base packs/cloudspec.yaml and once with the base without
# the check's batch (`--extends`).
#
#   runs:apart-search     the search of the copy exits 0 and writes the result (1 of 1).
#   runs:apart-variants   as runs:variants, on the copy.
#   runs:apart-kpis-check as runs:kpis-check, on the copy.
#   runs:check-tells-apart  the answers of `cloudspec check --json` at /0 (all but `file`) of the
#                         baseline and the variants of the copy take more than one value (1 of 1).
#   runs:apart-batch-same the search of the copy equals, apart from `runs`, the search of the copy
#                         without the check's batch (1 of 1).
#
# The results, answers and candidates are under $work/cloudspec-runs/.

cr_manifest=$root/packs/cloudspec.yaml
cr_out=$work/cloudspec-runs
rm -rf "$cr_out"
mkdir -p "$cr_out"
cr_doc=architectures/journeys.yaml
cr_apart=$cr_out/apart

# cr_schema <result>: 1 when ajv of web/ finds the result valid, with the score and findings of
# its baseline and variants, 0 when not, - when ajv is not installed
cr_schema() {
  if [ ! -f "$root/web/node_modules/ajv/dist/2020.js" ]; then
    echo -
    return 0
  fi
  if NODE_PATH=$root/web/node_modules node -e '
const Ajv = require("ajv/dist/2020").default;
const fs = require("fs");
const path = require("path");
const read = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
const ajv = new Ajv({ strict: false, allErrors: true });
const [schemas, file] = process.argv.slice(1);
const value = read(file);
const errors = [];
const one = (name, v) => {
  const validate = ajv.getSchema(name) || ajv.addSchema(read(path.join(schemas, name)), name).getSchema(name);
  if (!validate(v)) errors.push(...validate.errors);
};
one("metaspec-result-1.schema.json", value);
const scores = [value.baseline && value.baseline.score, ...(value.variants || []).map((v) => v.score)].filter((s) => s);
for (const s of scores) {
  one("metaspec-score-1.schema.json", s);
  if (s.findings !== undefined) one("metaspec-findings-1.schema.json", s.findings);
}
if (errors.length > 0) {
  console.error(JSON.stringify(errors));
  process.exit(1);
}' "$root/schema" "$1" 2> "$1.schema.log"; then
    echo 1
  else
    echo 0
  fi
}

# cr_search <name> <state|-> <pack selection...>: `metaspec search <pack selection> $cr_doc
# --seed 1 $cr_flags --out $cr_out/<name>.json`. With a state directory the pack selection is
# trusted there first and the search runs there; with - in the run's state directory. Prints 1
# when it exited 0 and wrote a result.
cr_search() {
  cr_name=$1 cr_state=$2
  shift 2
  cr_code=0
  if [ "$cr_state" = - ]; then
    # shellcheck disable=SC2086
    "$metaspec" search "$@" "$cr_doc" --seed 1 $cr_flags --out "$cr_out/$cr_name.json" \
      > "$cr_out/$cr_name.log" 2>&1 || cr_code=$?
  else
    XDG_STATE_HOME=$cr_state "$metaspec" trust "$@" > /dev/null 2>&1 || true
    # shellcheck disable=SC2086
    XDG_STATE_HOME=$cr_state "$metaspec" search "$@" "$cr_doc" --seed 1 $cr_flags \
      --out "$cr_out/$cr_name.json" > "$cr_out/$cr_name.log" 2>&1 || cr_code=$?
  fi
  if [ "$cr_code" = 0 ] && jq -e '.format' "$cr_out/$cr_name.json" > /dev/null 2>&1; then
    echo 1
  else
    echo "acceptance: metaspec search of $cr_doc ($cr_name): exit $cr_code" >&2
    head -n 20 "$cr_out/$cr_name.log" >&2
    echo 0
  fi
}

# cr_same <a> <b>: 1 when the results $cr_out/<a>.json and $cr_out/<b>.json are equal apart from
# runs, else 0 with the first lines of the difference on stderr
cr_same() {
  if [ -s "$cr_out/$1.json" ] && [ -s "$cr_out/$2.json" ] \
    && jq -S 'del(.runs)' "$cr_out/$1.json" > "$cr_out/$1.cmp" 2> /dev/null \
    && jq -S 'del(.runs)' "$cr_out/$2.json" > "$cr_out/$2.cmp" 2> /dev/null \
    && cmp -s "$cr_out/$1.cmp" "$cr_out/$2.cmp"; then
    echo 1
  else
    echo "acceptance: the search results $1 and $2 differ apart from runs:" >&2
    diff "$cr_out/$1.cmp" "$cr_out/$2.cmp" 2> /dev/null | head -n 10 >&2
    echo 0
  fi
}

# cr_space <document> <places>: the marked places of the document (a file), as JSON
# [{key: "part:<name>.<path>", path: [...], value, range: [...]}], each `{value, vary}` mapping
# below a part, its range the values of vary with the original among them, written to <places>
# and the document as JSON beside it (<places>.doc). Prints the number of points, none without a
# place or a readable document.
cr_space() {
  if ! yq -o=json '.' "$1" > "$2.doc" 2> "$2.log"; then
    echo "acceptance: $1 cannot be read: $(head -n 1 "$2.log")" >&2
    echo none
    return 0
  fi
  jq '[.parts // {} | to_entries[] | .key as $p | .value
       | paths(type == "object" and (keys | sort) == ["value", "vary"]) as $at
       | getpath($at) as $m | {
           key: ("part:" + $p + "." + ($at | map(tostring) | join("."))),
           path: (["parts", $p] + $at),
           value: $m.value,
           range: ((if ($m.vary | type) == "array" then $m.vary
                    else [range(0; (($m.vary.max - $m.vary.min) / $m.vary.step + 0.000001 | floor) + 1)
                          | $m.vary.min + . * $m.vary.step] end)
                   | (. + [$m.value]) | unique_by(tostring))
         }]' "$2.doc" > "$2"
  if [ "$(jq length "$2")" = 0 ]; then
    echo "acceptance: $1 marks no place" >&2
    echo none
    return 0
  fi
  echo "acceptance: $1 marks $(jq length "$2") places, $(jq 'reduce .[].range as $r (1; . * ($r | length))' "$2") points: $(jq -c 'map({(.key): .range}) | add' "$2")" >&2
  jq 'reduce .[].range as $r (1; . * ($r | length))' "$2"
}

# cr_variants <result> <places>: the variants with state ran whose values over the original are a
# point of the space, each another, none the original
cr_variants() {
  jq --slurpfile places "$2" '
    [.variants[] | select(.score.state == "ran") | .edits.edits as $e
     | [$places[0][] | .key as $k | .range as $r
        | ([$e[] | select(.subject + "." + .path == $k) | .value] | .[0] // null) as $v
        | if $v == null then {in: true, edited: false, v: null}
          else {in: any($r[]; tostring == ($v | tostring)), edited: true, v: $v} end]
     | select(all(.[]; .in) and any(.[]; .edited) and ($e | length) == ([.[] | select(.edited)] | length))
     | map(.v | tostring)] | unique | length' "$1"
}

# cr_original <result> <places>: the variants whose edits leave every marked place at its
# original value
cr_original() {
  jq --slurpfile places "$2" '
    [.variants[] | .edits.edits as $e
     | select(($e | length) > 0 and all($e[]; (.subject + "." + .path) as $k
         | .value as $v | any($places[0][]; .key == $k and (.value | tostring) == ($v | tostring))))]
    | length' "$1"
}

# cr_candidate <result> <variant index> <dir> <places> <original>: writes the original document
# (a file) with the edits of that variant into <dir> under its own name, with the files beside
# the original (its stem and a dot) copied beside it; prints the path, or nothing when an edit is
# no place of <places>
cr_candidate() {
  mkdir -p "$3"
  jq --slurpfile places "$4" --argjson i "$2" '
    .variants[$i].edits.edits as $edits
    | if all($edits[]; (.subject + "." + .path) as $k | any($places[0][]; .key == $k)) then $edits
      else empty end' "$1" > "$3/edits.json"
  if [ ! -s "$3/edits.json" ]; then
    echo "acceptance: variant $2 of $1 edits a place that is no marked place of $5" >&2
    return 0
  fi
  jq --slurpfile places "$4" --slurpfile edits "$3/edits.json" '
    reduce $edits[0][] as $e (.;
      ($e.subject + "." + $e.path) as $k
      | ($places[0][] | select(.key == $k) | .path) as $p
      | setpath($p + ["value"]; $e.value))' "$4.doc" > "$3/candidate.json"
  cr_name=$(basename "$5")
  yq -p=json -o=yaml '.' "$3/candidate.json" > "$3/$cr_name"
  cr_stem=${cr_name%.yaml}
  for cr_beside in "$(dirname "$5")/$cr_stem".*; do
    [ -f "$cr_beside" ] && [ "$(basename "$cr_beside")" != "$cr_name" ] && cp "$cr_beside" "$3/"
  done
  echo "$3/$cr_name"
}

# cr_own <file|-> <dir>: cloudspec's own answers for one candidate, run in the pack directory:
# <dir>/check.json of `check --json` and <dir>/simulate.json of `simulate --load
# architectures/journeys.load.yaml --seed 1`; - (a candidate that could not be written) answers
# nothing. An answer without a KPI mapping is written as no file, and counted so by the rows.
cr_own() {
  mkdir -p "$2"
  [ "$1" != - ] || return 0
  (cd "$cloud" && target/debug/cloudspec check --json "$1" < /dev/null) > "$2/check.out" 2> "$2/check.log" || true
  (cd "$cloud" && target/debug/cloudspec simulate --load architectures/journeys.load.yaml --seed 1 "$1" < /dev/null) \
    > "$2/simulate.out" 2> "$2/simulate.log" || true
  if jq -e '(.[0].kpis // null) | type == "object" and length > 0' "$2/check.out" > /dev/null 2>&1; then
    mv "$2/check.out" "$2/check.json"
  else
    echo "acceptance: cloudspec check --json $1 printed no KPI values at /0/kpis" >&2
  fi
  if jq -e '(.kpis // null) | type == "object" and length > 0' "$2/simulate.out" > /dev/null 2>&1; then
    mv "$2/simulate.out" "$2/simulate.json"
  else
    echo "acceptance: cloudspec simulate on $1 printed no KPI values at /kpis" >&2
  fi
}

# cr_answers <result> <prefix> <places> <original>: writes each variant of the result as a
# candidate and cloudspec's own answers for it ($cr_out/own/<prefix>-<i>), and for the baseline
# ($cr_out/own/<prefix>-baseline, the original itself); then lists the score files and answer
# directories, baseline first, one "<score> <dir>" a line, in $cr_out/<prefix>.pairs
cr_answers() {
  cr_n=$(jq '.variants | length' "$1")
  cr_own "$4" "$cr_out/own/$2-baseline"
  jq '.baseline.score' "$1" > "$cr_out/own/$2-baseline/score.json"
  echo "$cr_out/own/$2-baseline/score.json $cr_out/own/$2-baseline" > "$cr_out/$2.pairs"
  cr_i=0
  while [ "$cr_i" -lt "$cr_n" ]; do
    cr_dir=$cr_out/own/$2-$cr_i
    cr_file=$(cr_candidate "$1" "$cr_i" "$cr_out/candidates/$2-$cr_i" "$3" "$4")
    cr_own "${cr_file:--}" "$cr_dir"
    jq ".variants[$cr_i].score" "$1" > "$cr_dir/score.json"
    echo "$cr_dir/score.json $cr_dir" >> "$cr_out/$2.pairs"
    cr_i=$((cr_i + 1))
  done
}

# cr_compare <pairs> <check|simulate|checked>: over the pairs, "<equal> <expected> <answered>
# <answers>": the KPI entries equal to cloudspec's own answer, the KPI values of those answers,
# the answers with KPIs and the answers looked for. check: every entry against check --json;
# simulate: the entries with source simulate against simulate; checked: the entries with source
# check against check --json, its ids the simulation answers left out. A missing answer counts
# the score's entries of that kind as expected and none as equal.
cr_compare() {
  cr_eq=0 cr_want=0 cr_got=0 cr_asked=0
  while read -r cr_score cr_dir; do
    case "$2" in
      simulate) cr_answer=$cr_dir/simulate.json cr_pick='select(.source == "simulate")' cr_own_at='.kpis' ;;
      checked) cr_answer=$cr_dir/check.json cr_pick='select(.source == "check")' cr_own_at='.[0].kpis' ;;
      *) cr_answer=$cr_dir/check.json cr_pick='.' cr_own_at='.[0].kpis' ;;
    esac
    cr_asked=$((cr_asked + 1))
    if [ "$2" = checked ] && [ -f "$cr_dir/simulate.json" ]; then
      jq '.kpis | keys' "$cr_dir/simulate.json" > "$cr_dir/drop.json"
    else
      echo '[]' > "$cr_dir/drop.json"
    fi
    if [ ! -f "$cr_answer" ]; then
      cr_want=$((cr_want + $(jq --slurpfile d "$cr_dir/drop.json" "[.kpis[]? | $cr_pick | select(.id as \$id | \$d[0] | index([\$id]) | not)] | length | if . == 0 then 1 else . end" "$cr_score")))
      continue
    fi
    cr_got=$((cr_got + 1))
    jq "$cr_own_at" "$cr_answer" > "$cr_dir/own-kpis.json"
    cr_want=$((cr_want + $(jq --slurpfile c "$cr_out/counts.json" --slurpfile d "$cr_dir/drop.json" \
      '[keys[] | select(. as $id | ($c[0] | index([$id]) | not) and ($d[0] | index([$id]) | not))] | length' "$cr_dir/own-kpis.json")))
    cr_eq=$((cr_eq + $(jq --slurpfile o "$cr_dir/own-kpis.json" --slurpfile c "$cr_out/counts.json" --slurpfile d "$cr_dir/drop.json" "
      \$o[0] as \$own
      | [.kpis[]? | $cr_pick | .id as \$id | select((\$c[0] | index([\$id]) | not) and (\$d[0] | index([\$id]) | not)
          and (.value | type) == \"number\" and \$own[\$id] == .value)] | length" "$cr_score")))
    cr_bad=$(jq -r --slurpfile s "$cr_score" --slurpfile d "$cr_dir/drop.json" "
      [to_entries[] | .key as \$id | .value as \$v | select(\$d[0] | index([\$id]) | not)
       | select([\$s[0].kpis[]? | $cr_pick | select(.id == \$id and .value == \$v)] | length == 0) | \"\(\$id)=\(\$v)\"] | join(\", \")" \
      "$cr_dir/own-kpis.json")
    [ -z "$cr_bad" ] || echo "acceptance: $2 KPI values of $cr_score missing or different: $cr_bad" >&2
  done < "$1"
  echo "$cr_eq $cr_want $cr_got $cr_asked"
}

yq -o=json '.counts // []' "$cr_manifest" > "$cr_out/counts.json"
cr_with_check=$cr_out/without-check-batch.yaml
cr_with_none=$cr_out/without-batches.yaml
yq 'del(.tool.verbs.check.batch)' "$cr_manifest" > "$cr_with_check"
yq 'del(.tool.verbs.check.batch) | del(.tool.verbs.simulate.batch)' "$cr_manifest" > "$cr_with_none"

cr_ok=0 cr_sim_ok=0 cr_schema_ok=0 cr_variants=0 cr_originals=0 cr_same_check=0 cr_fewer=0 cr_same_sim=0
cr_check="0 none 0 0" cr_sim="0 none 0 0" cr_chk="0 none 0 0" cr_apart_check="0 none 0 0"
cr_apart_ok=0 cr_apart_variants=0 cr_apart_same=0 cr_distinct=0 cr_tells=0

# --- the search of journeys.yaml ---
cr_points=none
if [ -f "$cloud/$cr_doc" ]; then
  cr_points=$(cr_space "$cloud/$cr_doc" "$cr_out/places.json")
else
  echo "acceptance: cloudspec has no $cr_doc to search" >&2
fi
if [ "$cr_points" != none ]; then
  cr_flags=
  cr_ok=$(cr_search plain - cloudspec --pack "$cloud")
  [ "$(cr_search plain-unbatched "$cr_out/state-check" --manifest "$cr_with_check" --pack "$cloud")" = 1 ] \
    && cr_same_check=$(cr_same plain plain-unbatched)
  cr_flags=--simulate
  cr_sim_ok=$(cr_search simulate - cloudspec --pack "$cloud")
  [ "$(cr_search simulate-unbatched "$cr_out/state-none" --manifest "$cr_with_none" --pack "$cloud")" = 1 ] \
    && cr_same_sim=$(cr_same simulate simulate-unbatched)
  if [ "$cr_ok" = 1 ] && [ -s "$cr_out/plain-unbatched.json" ]; then
    cr_runs=$(jq .runs "$cr_out/plain.json")
    cr_runs_without=$(jq .runs "$cr_out/plain-unbatched.json")
    echo "acceptance: search of $cr_doc: $cr_runs tool runs with the batches of packs/cloudspec.yaml, $cr_runs_without without the check's; --simulate: $(jq .runs "$cr_out/simulate.json" 2> /dev/null) with, $(jq .runs "$cr_out/simulate-unbatched.json" 2> /dev/null) without both" >&2
    [ "$cr_runs" -lt "$cr_runs_without" ] && cr_fewer=1
  fi
  if [ "$cr_ok" = 1 ]; then
    cr_variants=$(cr_variants "$cr_out/plain.json" "$cr_out/places.json")
    cr_originals=$((cr_originals + $(cr_original "$cr_out/plain.json" "$cr_out/places.json")))
    cr_answers "$cr_out/plain.json" plain "$cr_out/places.json" "$cloud/$cr_doc"
    cr_check=$(cr_compare "$cr_out/plain.pairs" check)
  fi
  if [ "$cr_sim_ok" = 1 ]; then
    cr_answers "$cr_out/simulate.json" simulate "$cr_out/places.json" "$cloud/$cr_doc"
    cr_sim=$(cr_compare "$cr_out/simulate.pairs" simulate)
    cr_chk=$(cr_compare "$cr_out/simulate.pairs" checked)
  fi
fi

# --- the search of a copy whose marked places change cloudspec's check ---
cr_apart_points=none
if [ -f "$cloud/$cr_doc" ]; then
  mkdir -p "$cr_apart/$(dirname "$cr_doc")"
  cr_stem=$(basename "$cr_doc" .yaml)
  for cr_beside in "$cloud/$(dirname "$cr_doc")/$cr_stem".*; do
    [ -f "$cr_beside" ] && cp "$cr_beside" "$cr_apart/$(dirname "$cr_doc")/"
  done
  if yq '.parts.orders.spread.required = {"value": false, "vary": [false, true]}' "$cloud/$cr_doc" \
    > "$cr_apart/$cr_doc" 2> "$cr_out/apart.log"; then
    cr_apart_points=$(cr_space "$cr_apart/$cr_doc" "$cr_out/apart-places.json")
  else
    echo "acceptance: cannot mark parts.orders.spread.required in a copy of $cr_doc: $(head -n 1 "$cr_out/apart.log")" >&2
  fi
fi
if [ "$cr_apart_points" != none ]; then
  yq '{"format": .format, "pack": "acceptance-cloudspec-apart", "title": "A copy of an architecture of " + .pack,
       "visibility": "private", "extends": .pack, "documents": [.documents[] | select(.class == "architecture")]}' \
    "$cr_manifest" > "$cr_out/apart.yaml"
  cr_flags=
  cr_apart_ok=$(cr_search apart "$cr_out/state-apart" --manifest "$cr_out/apart.yaml" --pack "$cr_apart" --base-pack "$cloud")
  [ "$(cr_search apart-unbatched "$cr_out/state-apart-unbatched" --manifest "$cr_out/apart.yaml" --pack "$cr_apart" \
    --base-pack "$cloud" --extends "$cr_with_check")" = 1 ] && cr_apart_same=$(cr_same apart apart-unbatched)
  if [ "$cr_apart_ok" = 1 ]; then
    echo "acceptance: search of the copy of $cr_doc: $(jq .runs "$cr_out/apart.json") tool runs with the check's batch, $(jq .runs "$cr_out/apart-unbatched.json" 2> /dev/null) without" >&2
    cr_apart_variants=$(cr_variants "$cr_out/apart.json" "$cr_out/apart-places.json")
    cr_originals=$((cr_originals + $(cr_original "$cr_out/apart.json" "$cr_out/apart-places.json")))
    cr_answers "$cr_out/apart.json" apart "$cr_out/apart-places.json" "$cr_apart/$cr_doc"
    cr_apart_check=$(cr_compare "$cr_out/apart.pairs" check)
    # the answers of the check at /0, all but `file`, one line each; no answer is a line of its own
    while read -r cr_score cr_dir; do
      if [ -f "$cr_dir/check.json" ]; then jq -c '.[0] | del(.file)' "$cr_dir/check.json"; else echo "no answer: $cr_dir"; fi
    done < "$cr_out/apart.pairs" > "$cr_out/apart-answers.txt"
    cr_distinct=$(sort -u "$cr_out/apart-answers.txt" | wc -l | tr -d ' ')
    echo "acceptance: cloudspec check --json answers $cr_distinct distinct value(s) for the $(wc -l < "$cr_out/apart-answers.txt" | tr -d ' ') candidates of the copy" >&2
    [ "$cr_distinct" -ge 2 ] && ! grep -q '^no answer' "$cr_out/apart-answers.txt" && cr_tells=1
  fi
fi

for cr_which in plain simulate apart; do
  [ -s "$cr_out/$cr_which.json" ] || continue
  case "$(cr_schema "$cr_out/$cr_which.json")" in
    1) [ "$cr_schema_ok" = - ] || cr_schema_ok=$((cr_schema_ok + 1)) ;;
    -) cr_schema_ok=- ;;
    *) echo "acceptance: the search result $cr_which does not follow its schema:" >&2; cat "$cr_out/$cr_which.json.schema.log" >&2 ;;
  esac
done

# --- the batch entry of check ---
cr_declared=0
if [ "$(yq -o=json -I=0 '.tool.verbs.check.batch // null' "$cr_manifest")" = '{"args":["check","--json","--batch","--binding-beside"],"limit":256,"at":"/results"}' ]; then
  cr_declared=1
else
  echo "acceptance: the check batch of packs/cloudspec.yaml: $(yq -o=json -I=0 '.tool.verbs.check.batch // null' "$cr_manifest")" >&2
fi

# cr_field <n> <"eq want got asked">: one field of a comparison
cr_field() {
  echo "$2" | cut -d' ' -f"$1"
}
# answers with KPIs: check of both plain searches, check and simulate of the one with --simulate
cr_answered=$(($(cr_field 3 "$cr_check") + $(cr_field 3 "$cr_apart_check") + $(cr_field 3 "$cr_sim") + $(cr_field 3 "$cr_chk")))
cr_asked=$(($(cr_field 4 "$cr_check") + $(cr_field 4 "$cr_apart_check") + $(cr_field 4 "$cr_sim") + $(cr_field 4 "$cr_chk")))
# no candidate looked for, or no point, is nothing to compare: the row cannot hold
[ "$cr_asked" != 0 ] || cr_asked=none
cr_less=none
[ "$cr_points" = none ] || cr_less=$((cr_points - 1))
cr_apart_less=none
[ "$cr_apart_points" = none ] || cr_apart_less=$((cr_apart_points - 1))
row cloudspec runs:search "$cr_ok" 1 "metaspec search cloudspec $cr_doc --seed 1: exit 0, a result"
row cloudspec runs:schema "$cr_schema_ok" 3 "ajv: schema/metaspec-result-1.schema.json, its scores and findings; with and without --simulate, and the copy"
row cloudspec runs:variants "$cr_variants" "$cr_less" "variants ran, each another point of the space of $cr_doc (read with yq), the original left out"
row cloudspec runs:variants-original "$cr_originals" 0 "variants of both plain searches whose edits leave every marked place at its original value"
row cloudspec runs:kpis-check "$(cr_field 1 "$cr_check")" "$(cr_field 2 "$cr_check")" "KPI values of the baseline and each variant = cloudspec check --json of the candidate, /0/kpis"
row cloudspec runs:kpis-simulate "$(cr_field 1 "$cr_sim")" "$(cr_field 2 "$cr_sim")" "--simulate: source simulate = cloudspec simulate --load architectures/journeys.load.yaml --seed 1 of the candidate, /kpis"
row cloudspec runs:kpis-checked "$(cr_field 1 "$cr_chk")" "$(cr_field 2 "$cr_chk")" "--simulate: source check = cloudspec check --json of the candidate, ids the simulation does not answer"
row cloudspec runs:own-answered "$cr_answered" "$cr_asked" "cloudspec's answers with KPIs the KPI rows compare, one per candidate and command"
row cloudspec runs:batch-declared "$cr_declared" 1 "check batch: {args: [check, --json, --batch, --binding-beside], limit: 256, at: /results}"
row cloudspec runs:batch-same "$cr_same_check" 1 "the search equal, apart from runs, without the check batch"
row cloudspec runs:batch-fewer "$cr_fewer" 1 "the search with the check batch used fewer tool runs"
row cloudspec runs:simulate-same "$cr_same_sim" 1 "search --simulate equal, apart from runs, without both batch entries"
row cloudspec runs:apart-search "$cr_apart_ok" 1 "search of a copy of $cr_doc with parts.orders.spread.required marked: exit 0, a result"
row cloudspec runs:apart-variants "$cr_apart_variants" "$cr_apart_less" "variants of the copy ran, each another point of its space (read with yq), the original left out"
row cloudspec runs:apart-kpis-check "$(cr_field 1 "$cr_apart_check")" "$(cr_field 2 "$cr_apart_check")" "KPI values of the copy's baseline and each variant = cloudspec check --json of the candidate, /0/kpis"
row cloudspec runs:check-tells-apart "$cr_tells" 1 "cloudspec check --json of the copy's candidates: more than one answer ($cr_distinct distinct), each candidate answered"
row cloudspec runs:apart-batch-same "$cr_apart_same" 1 "the search of the copy equal, apart from runs, without the check batch"
