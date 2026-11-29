# cloudspec-compare: the rows of a score's distance from a measured reference (`compare` of
# packs/cloudspec.yaml, `--reference`), sourced by scripts/acceptance.sh after its wave rows (it
# uses row, $metaspec, $work, $root and $cloud). cloudspec main 5e3fefd or later answers
# `compare --measured <snapshot> --simulated <simulate.json> --tolerance <file> --json`
# (cloudspec-compare/1). Every metaspec run here trusts its manifest in a state directory of its
# own. Every want is read from cloudspec's own `simulate --json --load
# architectures/journeys.load.yaml --seed 1` and `compare --json` with the committed snapshot and
# its tolerance file, run here apart from metaspec; nothing is read from metaspec's output but the
# candidates of a search (their edits) and what is compared, and nothing from the manifest.
#
#   compare:counts    `metaspec score cloudspec --simulate --reference <snapshot>` on
#                     architectures/journeys.yaml: the verdicts of its `distance` counted per
#                     word (within outside not_comparable no_kpi), against cloudspec's own
#                     /counts (no_kpi 0 when it has none).
#   compare:distance  that score: the comparable figures of cloudspec's own answer (subject, id,
#                     measured, simulated, difference) the score has once, with distance
#                     |difference|, against the number of comparable figures; " +<n>" when the
#                     score has n comparable figures beyond them.
#   compare:search    `metaspec search cloudspec --simulate --seed 1 --reference <snapshot>` of
#                     journeys.yaml: the points of the space (every combination of the vary values
#                     of its marked places, read here from the document, each written with the
#                     files beside the original) whose candidate in the result (the original with
#                     the variant's edits) has the distances of cloudspec's own compare of
#                     cloudspec's own simulation of the point, against the points cloudspec
#                     compared.
#   compare:failed    the same search in a pack directory of this run whose
#                     target/debug/cloudspec is a POSIX sh wrapper of the built binary that exits 2
#                     on `compare` when the simulated file has the saturation of part search of
#                     the last point: the points (`<path>=<value>` of each marked place) of the
#                     candidates in state failed, against the points whose own simulation has
#                     that saturation; " +<n>" when n other candidates did not run or have no
#                     distance.
#   compare:no-kpi    a copy of the snapshot in that pack directory with two `no_field` figures
#                     with a value (cloudspec lists such figures apart, under /no_kpi, and counts
#                     them in /counts/no_kpi): the score of journeys.yaml against it, its counts
#                     and its distances with verdict no_kpi (subject, figure, unit, reason), against
#                     cloudspec's own compare of its own simulation against the copy.
#   compare:none      without --reference: `score --simulate --json` and `search --simulate --seed 1`
#                     of journeys.yaml with packs/cloudspec.yaml, byte for byte against the same
#                     with a copy of it without `compare` (1 when both are equal, as 2 of 2).
#   compare:schema    the score and the search result against schema/metaspec-score-1.schema.json
#                     and schema/metaspec-result-1.schema.json, with ajv (draft 2020-12) of web/
#                     ("-" without `task web:install`).
#   compare:front, compare:front-without, compare:read-back
#                     the order of a search with and without a reference (story
#                     reference-ranking), described with their section below.
#
# A row whose metaspec run failed or did not run keeps the got it starts with, a text no want
# equals ("metaspec ... failed or not run"), so it is red on its own (D311).
#
# The files are under $work/cloudspec-compare/.

cc_manifest=$root/packs/cloudspec.yaml
cc_out=$work/cloudspec-compare
rm -rf "$cc_out"
mkdir -p "$cc_out"
cc_doc=architectures/journeys.yaml
cc_snapshot=fixtures/measured/journeys.measured/2026-11-20T1700Z.yaml
cc_tolerance=fixtures/measured/journeys.tolerance.yaml
cc_state=$cc_out/state
XDG_STATE_HOME=$cc_state "$metaspec" trust --manifest "$cc_manifest" --pack "$cloud" > /dev/null 2>&1 || true

# cc_own <file> <dir>: cloudspec's own simulate and compare of <file> (a path from $cloud), in
# <dir>/simulate.json and <dir>/compare.json, with the exit of compare in <dir>/compare.exit
cc_own() {
  mkdir -p "$2"
  (cd "$cloud" && target/debug/cloudspec simulate --json --load architectures/journeys.load.yaml --seed 1 "$1" < /dev/null) \
    > "$2/simulate.json" 2> "$2/simulate.log" || true
  cc_code=0
  (cd "$cloud" && target/debug/cloudspec compare --measured "$cc_snapshot" --simulated "$2/simulate.json" \
    --tolerance "$cc_tolerance" --json < /dev/null) > "$2/compare.json" 2> "$2/compare.log" || cc_code=$?
  echo "$cc_code" > "$2/compare.exit"
}

# cc_match <score> <compare>: the comparable figures of cloudspec's answer (each group, subject,
# id) the score has once with the same measured, simulated and difference and distance
# |difference|; with " +<n>" when the score has n comparable distances beyond them
cc_match() {
  jq -r --slurpfile c "$2" '
    [$c[0] | (.overall // {} | to_entries[] | {subject: null, id: .key, e: .value}),
       ((.journeys, .parts, .routes) // {} | to_entries[] | .key as $s | .value | to_entries[]
        | {subject: $s, id: .key, e: .value})
     | select(.e.difference != null)] as $want
    | [(.distance // [])[] | select(.difference != null)] as $got
    | ([$want[] | . as $w
        | select([$got[] | select(.subject == $w.subject and .id == $w.id
                  and .measured == $w.e.measured and .simulated == $w.e.simulated
                  and .difference == $w.e.difference
                  and .distance == ($w.e.difference | if . < 0 then -. else . end))] | length == 1)]
       | length) as $n
    | (($got | length) - $n) as $extra
    | if $extra > 0 then "\($n) +\($extra)" else "\($n)" end' "$1"
}

# cc_comparable <compare>: the number of comparable figures of cloudspec's answer
cc_comparable() {
  jq '[(.overall // {} | .[]), ((.journeys, .parts, .routes) // {} | .[] | .[]) | select(.difference != null)] | length' "$1"
}

# cc_total <compare>: the number of figures of cloudspec's answer, those listed under /no_kpi
# included
cc_total() {
  jq '[(.overall // {} | .[]), ((.journeys, .parts, .routes) // {} | .[] | .[]),
       (.no_kpi.overall // {} | .[]), ((.no_kpi.journeys, .no_kpi.parts, .no_kpi.routes) // {} | .[] | .[])] | length' "$1"
}

# cc_own_counts <compare>: cloudspec's /counts, `within outside not_comparable no_kpi` (no_kpi 0
# when the answer has none)
cc_own_counts() {
  jq -r '.counts | "\(.within) \(.outside) \(.not_comparable) \(.no_kpi // 0)"' "$1"
}

# cc_counts <score>: the verdicts of a score's distance counted the same way; " +<n>" for n other
# verdicts
cc_counts() {
  jq -r '[(.distance // [])[] | .verdict] as $v
    | def n($w): [$v[] | select(. == $w)] | length;
    "\(n("within")) \(n("outside")) \(n("not_comparable")) \(n("no_kpi"))"
    + (([$v[] | select(. != "within" and . != "outside" and . != "not_comparable" and . != "no_kpi")] | length) as $o
       | if $o > 0 then " +\($o)" else "" end)' "$1"
}

# cc_schema <schema> <file>: 1 when ajv of web/ finds the file valid, 0 when not, - without ajv
cc_schema() {
  if [ ! -f "$root/web/node_modules/ajv/dist/2020.js" ]; then
    echo -
    return 0
  fi
  if NODE_PATH=$root/web/node_modules node -e '
const Ajv = require("ajv/dist/2020").default;
const fs = require("fs");
const ajv = new Ajv({ strict: false, allErrors: true });
const validate = ajv.compile(JSON.parse(fs.readFileSync(process.argv[1], "utf8")));
if (!validate(JSON.parse(fs.readFileSync(process.argv[2], "utf8")))) {
  console.error(JSON.stringify(validate.errors));
  process.exit(1);
}' "$root/schema/$1" "$2" 2> "$2.schema.log"; then
    echo 1
  else
    echo 0
  fi
}

# cc_key: jq, the marked places of a document with their values, `<path>=<value>` joined by
# commas, which names a point of its space whatever wrote it
cc_key='[paths(type == "object" and has("vary") and has("value")) as $p
  | "\($p | map(tostring) | join("."))=\(getpath($p + ["value"]) | tojson)"] | join(",")'

# cc_points <dir>: every point of the space of journeys.yaml, read here from its marked places
# (each `{value, vary}`, every combination of their vary values), written under <dir>/<n>/ as
# journeys.yaml with the files beside the original, its key in key.txt and cloudspec's own
# answers for it (cc_own); the numbers in <dir>/points.txt
cc_points() {
  mkdir -p "$1"
  yq -o=json '.' "$cloud/$cc_doc" > "$1/original.json"
  jq -c '. as $doc | [paths(type == "object" and has("vary") and has("value"))] as $places
    | reduce $places[] as $p ([$doc]; [.[] as $d
        | ($doc | getpath($p + ["vary"]) | if type == "object" then [range(.min; .max + .step / 2; .step)] else . end)[] as $v
        | $d | setpath($p + ["value"]; $v)]) | .[]' "$1/original.json" > "$1/points.jsonl"
  : > "$1/points.txt"
  cc_n=0
  while IFS= read -r cc_line; do
    cc_n=$((cc_n + 1))
    cc_dir=$1/$cc_n
    mkdir -p "$cc_dir"
    printf '%s\n' "$cc_line" > "$cc_dir/candidate.json"
    jq -r "$cc_key" "$cc_dir/candidate.json" > "$cc_dir/key.txt"
    yq -p=json -o=yaml '.' "$cc_dir/candidate.json" > "$cc_dir/journeys.yaml"
    for cc_beside in "$cloud"/architectures/journeys.*; do
      [ "$(basename "$cc_beside")" = journeys.yaml ] || cp "$cc_beside" "$cc_dir/"
    done
    cc_own "$cc_dir/journeys.yaml" "$cc_dir"
    echo "$cc_n" >> "$1/points.txt"
  done < "$1/points.jsonl"
}

# cc_point_of <points dir> <key>: the number of the point with that key, empty when none has it
cc_point_of() {
  while IFS= read -r cc_p; do
    [ "$(cat "$1/$cc_p/key.txt")" = "$2" ] && { echo "$cc_p"; return 0; }
  done < "$1/points.txt"
  return 0
}

# cc_candidates <result> <dir>: each candidate of a search result (baseline and every variant)
# as <dir>/<name>.json, the original with the variant's set_field edits, its key in
# <dir>/<name>.key and its score in <dir>/<name>.score.json; the names in <dir>/names.txt
cc_candidates() {
  mkdir -p "$2"
  yq -o=json '.' "$cloud/$cc_doc" > "$2/original.json"
  jq -r '"baseline", (.variants[].id)' "$1" > "$2/names.txt"
  while IFS= read -r cc_name; do
    jq --slurpfile r "$1" --arg name "$cc_name" '
      reduce ([$r[0].variants[] | select(.id == $name) | .edits.edits[] | select(.op == "set_field")][]) as $e (.;
        setpath(["parts", ($e.subject | ltrimstr("part:"))] + ($e.path | split(".")) + ["value"]; $e.value))' \
      "$2/original.json" > "$2/$cc_name.json"
    jq -r "$cc_key" "$2/$cc_name.json" > "$2/$cc_name.key"
    jq --arg name "$cc_name" 'if $name == "baseline" then .baseline.score else (.variants[] | select(.id == $name) | .score) end' \
      "$1" > "$2/$cc_name.score.json"
  done < "$2/names.txt"
}


# --- the score of journeys.yaml ---
cc_counts_got="metaspec score failed or not run" cc_counts_want=none cc_dist_got="metaspec score failed or not run" cc_dist_want=none cc_schemas=0
if [ -f "$cloud/$cc_snapshot" ] && [ -f "$cloud/$cc_tolerance" ] && [ -f "$cloud/$cc_doc" ]; then
  cc_own "$cc_doc" "$cc_out/own"
  if [ "$(cat "$cc_out/own/compare.exit")" -le 1 ] && jq -e .counts "$cc_out/own/compare.json" > /dev/null 2>&1; then
    cc_counts_want=$(cc_own_counts "$cc_out/own/compare.json")
    cc_dist_want=$(cc_comparable "$cc_out/own/compare.json")
  else
    echo "acceptance: cloudspec compare of $cc_doc: exit $(cat "$cc_out/own/compare.exit")" >&2
    head -n 5 "$cc_out/own/compare.log" >&2
  fi
  cc_code=0
  XDG_STATE_HOME=$cc_state "$metaspec" score cloudspec --pack "$cloud" "$cc_doc" --simulate --reference "$cc_snapshot" --json \
    > "$cc_out/score.json" 2> "$cc_out/score.log" || cc_code=$?
  if [ "$cc_code" = 0 ] && [ "$(jq -r .state "$cc_out/score.json" 2> /dev/null)" = ran ]; then
    cc_counts_got=$(cc_counts "$cc_out/score.json")
    cc_dist_got=$(cc_match "$cc_out/score.json" "$cc_out/own/compare.json")
    [ "$cc_dist_got" = "$cc_dist_want" ] || echo "acceptance: distances of $cc_doc: $(jq -c '.distance' "$cc_out/score.json")" >&2
    case "$(cc_schema metaspec-score-1.schema.json "$cc_out/score.json")" in
      1) cc_schemas=1 ;;
      -) cc_schemas=- ;;
      *) echo "acceptance: the score with a reference does not follow its schema:" >&2; cat "$cc_out/score.json.schema.log" >&2 ;;
    esac
  else
    echo "acceptance: metaspec score --simulate --reference of $cc_doc: exit $cc_code, $(jq -c '{state, message}' "$cc_out/score.json" 2> /dev/null)" >&2
    head -n 5 "$cc_out/score.log" >&2
  fi
else
  echo "acceptance: cloudspec has no $cc_snapshot, $cc_tolerance or $cc_doc" >&2
fi
row cloudspec compare:counts "$cc_counts_got" "$cc_counts_want" "score --simulate --reference $cc_snapshot on $cc_doc: verdicts of distance (within outside not_comparable no_kpi) = cloudspec compare --json /counts"
row cloudspec compare:distance "$cc_dist_got" "$cc_dist_want" "that score: comparable figures with cloudspec's measured, simulated, difference and distance |difference|"

# --- the search of journeys.yaml ---
# The wants come from the points of the space, read here from the document; metaspec's result
# gives only which point each of its candidates is (its edits).
cc_points_dir=$cc_out/points
cc_search_got=0 cc_search_want=none
if [ -f "$cloud/$cc_snapshot" ] && [ -f "$cloud/$cc_doc" ]; then
  cc_points "$cc_points_dir"
  cc_search_want=0
  while IFS= read -r cc_p; do
    if [ "$(cat "$cc_points_dir/$cc_p/compare.exit")" -le 1 ]; then
      cc_search_want=$((cc_search_want + 1))
    else
      echo "acceptance: cloudspec compare of point $(cat "$cc_points_dir/$cc_p/key.txt"): exit $(cat "$cc_points_dir/$cc_p/compare.exit")" >&2
    fi
  done < "$cc_points_dir/points.txt"
  cc_code=0
  XDG_STATE_HOME=$cc_state "$metaspec" search cloudspec --pack "$cloud" "$cc_doc" --seed 1 --simulate --reference "$cc_snapshot" \
    --out "$cc_out/search.json" > "$cc_out/search.log" 2>&1 || cc_code=$?
  if [ "$cc_code" = 0 ] && jq -e .format "$cc_out/search.json" > /dev/null 2>&1; then
    cc_candidates "$cc_out/search.json" "$cc_out/candidates"
    : > "$cc_out/matched.txt"
    while IFS= read -r cc_name; do
      cc_c=$cc_out/candidates/$cc_name
      cc_p=$(cc_point_of "$cc_points_dir" "$(cat "$cc_c.key")")
      if [ -z "$cc_p" ]; then
        echo "acceptance: search candidate $cc_name is no point of the space: $(cat "$cc_c.key")" >&2
        continue
      fi
      cc_own_compare=$cc_points_dir/$cc_p/compare.json
      cc_n=$(cc_match "$cc_c.score.json" "$cc_own_compare")
      cc_all=$(cc_comparable "$cc_own_compare")
      cc_counted=$(jq '[(.distance // [])[]] | length' "$cc_c.score.json")
      cc_total=$(cc_total "$cc_own_compare")
      if [ "$cc_n" = "$cc_all" ] && [ "$cc_counted" = "$cc_total" ]; then
        echo "$cc_p" >> "$cc_out/matched.txt"
      else
        echo "acceptance: search candidate $cc_name: $cc_n of $cc_all comparable figures, $cc_counted of $cc_total figures equal cloudspec's" >&2
      fi
    done < "$cc_out/candidates/names.txt"
    cc_search_got=$(sort -u "$cc_out/matched.txt" | grep -c . || true)
    case "$(cc_schema metaspec-result-1.schema.json "$cc_out/search.json")" in
      1) [ "$cc_schemas" = - ] || cc_schemas=$((cc_schemas + 1)) ;;
      -) cc_schemas=- ;;
      *) echo "acceptance: the search result with a reference does not follow its schema:" >&2; cat "$cc_out/search.json.schema.log" >&2 ;;
    esac
  else
    echo "acceptance: metaspec search --simulate --reference of $cc_doc: exit $cc_code" >&2
    head -n 10 "$cc_out/search.log" >&2
  fi
fi
row cloudspec compare:search "$cc_search_got" "$cc_search_want" "search --simulate --seed 1 --reference of $cc_doc: points of the space whose candidate's distances = cloudspec compare --json of cloudspec simulate --json of the point"

# --- the order by distance ---
# The front and best of the search with a reference, and of the same search without it,
# recomputed here from cloudspec's own answers for the point of each candidate (cc_points): `check
# --json --batch --binding-beside` (validity at /results/0/valid, KPI values at /results/0/kpis),
# `simulate --json` (KPI values at /kpis, which take an id both answer; journeys.yaml answers no
# route and no session) and `compare --json`; directions and gates from the rows of cloudspec's
# KPI catalogues. A candidate is feasible when its check and its simulation answered, the check
# found it valid and, for a variant, no gated KPI is worse than the original's or missing. By
# distance it is feasible only when its compare answered too (exit 0 or 1), and it dominates
# another when, over the figures both compared (group, subject, id; a difference), its
# |difference| is nowhere higher and somewhere lower. By the KPIs it dominates another when every
# KPI with a direction is at least as good, one better, and every KPI the other answers with a
# direction answered. The front is the feasible candidates no feasible candidate dominates, in
# the order of the result (baseline, v1, ...); best is the one variant of a front of one variant
# that dominates a feasible original or stands beside an infeasible one, else null.
#
#   compare:front          the front of `search --simulate --seed 1 --reference <snapshot>`,
#                          against the front by distance recomputed here.
#   compare:front-without  the front of `search --simulate --seed 1` without --reference, against
#                          the front by the KPIs recomputed here.
#   compare:read-back      that result with a reference: valid against
#                          schema/metaspec-result-1.schema.json (ajv, "-" without `task
#                          web:install`); its order and reference (path, and the sha256 of the
#                          snapshot computed here); the front and best the page of journeys.yaml
#                          draws after `metaspec docs build cloudspec --result` read it back; and
#                          a copy without order and reference refused by that build at /front
#                          (1), against the front and best by distance recomputed here.
cc_rank=$cc_out/rank
mkdir -p "$cc_rank"
yq -r '[.kpis.path // []] | flatten | .[]' "$cc_manifest" > "$cc_rank/catalogues.txt"
echo '[]' > "$cc_rank/rows.json"
while IFS= read -r cc_catalogue; do
  if yq -o=json '.' "$cloud/$cc_catalogue" > "$cc_rank/one.json" 2> /dev/null \
    && jq -e 'type == "object"' "$cc_rank/one.json" > /dev/null 2>&1; then
    jq -s '.[0] + [.[1].kpis[]?]' "$cc_rank/rows.json" "$cc_rank/one.json" > "$cc_rank/rows.tmp"
    mv "$cc_rank/rows.tmp" "$cc_rank/rows.json"
  else
    echo "acceptance: the KPI catalogue $cc_catalogue of cloudspec cannot be read" >&2
  fi
done < "$cc_rank/catalogues.txt"
yq -o=json '.kpis.directions // {"higher": ["higher_is_better"], "lower": ["lower_is_better"]}' "$cc_manifest" > "$cc_rank/words.json"
jq --slurpfile w "$cc_rank/words.json" '
  [.[] | .direction as $d | {
    key: (.id | tostring),
    value: (if any($w[0].higher[]; . == $d) then "higher"
            elif any($w[0].lower[]; . == $d) then "lower"
            else "none" end)
  }] | from_entries' "$cc_rank/rows.json" > "$cc_rank/directions.json"
jq '[.[] | {key: (.id | tostring), value: (.gate == true)}] | from_entries' "$cc_rank/rows.json" > "$cc_rank/gates.json"
yq -o=json '.counts // []' "$cc_manifest" > "$cc_rank/counts.json"

# cc_answers <candidates dir> <out>: for each candidate of a result (cc_candidates), cloudspec's
# own answers for its point (cc_points; the check run here once per point) as one JSON object
# {name, ran, valid, kpis, compared, distance}, all in a list in <out>
cc_answers() {
  : > "$2.jsonl"
  while IFS= read -r cc_name; do
    cc_p=$(cc_point_of "$cc_points_dir" "$(cat "$1/$cc_name.key")")
    if [ -z "$cc_p" ]; then
      echo "acceptance: candidate $cc_name is no point of the space" >&2
      continue
    fi
    cc_pd=$cc_points_dir/$cc_p
    [ -f "$cc_pd/check.json" ] || (cd "$cloud" && target/debug/cloudspec check --json --batch --binding-beside "$cc_pd/journeys.yaml" < /dev/null) \
      > "$cc_pd/check.json" 2> "$cc_pd/check.log" || true
    jq -n -c --arg name "$cc_name" --argjson exit "$(cat "$cc_pd/compare.exit")" --slurpfile n "$cc_rank/counts.json" \
      --slurpfile c "$cc_pd/check.json" --slurpfile s "$cc_pd/simulate.json" --slurpfile m "$cc_pd/compare.json" '
      ($c[0].results[0] // {}) as $check | ($s[0] // {}) as $sim | ($m[0] // {}) as $cmp
      | (($check.kpis | type) == "object" and ($sim.kpis | type) == "object" and ($check.error == null) and ($sim.error == null)) as $ran
      | {name: $name, ran: $ran, valid: ($check.valid == true),
         kpis: (if $ran then ($check.kpis | with_entries(select(.key as $k | $n[0] | index([$k]) | not))) + $sim.kpis
                else {} end),
         compared: ($ran and $exit <= 1 and (($cmp.counts | type) == "object")),
         distance: ([($cmp.overall // {} | to_entries[] | {key: "overall||\(.key)", e: .value}),
                     ($cmp | to_entries[] | select(.key == "journeys" or .key == "parts" or .key == "routes")
                      | .key as $g | .value | to_entries[] | .key as $s | .value | to_entries[]
                      | {key: "\($g)|\($s)|\(.key)", e: .value})]
                    | map(select(.e.difference != null)
                          | {key, value: (.e.difference | if . < 0 then -. else . end)})
                    | from_entries)}' >> "$2.jsonl" 2> "$2.log" \
      || echo "acceptance: cloudspec's answers for candidate $cc_name cannot be read" >&2
  done < "$1/names.txt"
  jq -s '.' "$2.jsonl" > "$2"
}

# cc_ranked <answers> <order>: the front and best of the answers in <order> (distance or kpis),
# {front, best}
cc_ranked() {
  jq -c --arg order "$2" --slurpfile d "$cc_rank/directions.json" --slurpfile g "$cc_rank/gates.json" '
    def dir($id): ($d[0][$id] // "none");
    def verdict($id; $before; $after):
      if dir($id) == "none" then "not_ordered"
      elif $after == $before then "same"
      elif (($after > $before) == (dir($id) == "higher")) then "better" else "worse" end;
    def verdicts($ref; $cand):
      [(($ref.kpis | keys) + ($cand.kpis | keys) | unique)[] as $id
       | if ($ref.kpis | has($id)) and ($cand.kpis | has($id))
         then {id: $id, v: verdict($id; $ref.kpis[$id]; $cand.kpis[$id])}
         else {id: $id, v: "not_ordered"} end];
    def dominates($a; $b):
      ([$b.kpis | keys[] as $id | select(dir($id) != "none" and ($a.kpis | has($id) | not))] | length == 0)
      and (verdicts($b; $a) | all(.v != "worse") and any(.v == "better"));
    def closer($a; $b):
      [$a.distance | keys[] as $k | select($b.distance | has($k)) | {a: $a.distance[$k], b: $b.distance[$k]}] as $both
      | ($both | all(.a <= .b)) and ($both | any(.a < .b));
    def better($a; $b): if $order == "distance" then closer($a; $b) else dominates($a; $b) end;
    def gate_failed($base; $c):
      [verdicts($base; $c)[] | .id as $id | select($g[0][$id] == true)
       | select(.v == "worse" or (($base.kpis | has($id)) and dir($id) != "none" and ($c.kpis | has($id) | not)))]
      | length > 0;
    .[0] as $base
    | [.[] | select(.ran and .valid and ($order != "distance" or .compared)
                    and (.name == "baseline" or (gate_failed($base; .) | not)))] as $feasible
    | [$feasible[] | . as $c | select([$feasible[] | select(better(.; $c))] | length == 0)] as $front
    | {front: [$front[].name],
       best: (if ($front | length) == 1 and $front[0].name != "baseline"
                and (([$feasible[] | select(.name == "baseline")] | length) == 0 or better($front[0]; $base))
              then $front[0].name else null end)}' "$1"
}

cc_front_got="metaspec search --reference failed or no points" cc_front_want=none
cc_without_got="metaspec search failed or no points" cc_without_want=none
cc_read_got="metaspec search --reference failed or no points" cc_read_want=none
if jq -e .format "$cc_out/search.json" > /dev/null 2>&1 && [ -s "$cc_points_dir/points.txt" ]; then
  cc_answers "$cc_out/candidates" "$cc_rank/answers.json"
  cc_ranked "$cc_rank/answers.json" distance > "$cc_rank/distance.json" 2> "$cc_rank/distance.log" || true
  cc_front_got=$(jq -c '.front // []' "$cc_out/search.json")
  cc_front_want=$(jq -c '.front' "$cc_rank/distance.json" 2> /dev/null || echo unreadable)
  [ "$cc_front_got" = "$cc_front_want" ] || echo "acceptance: front of search --reference of $cc_doc: metaspec $cc_front_got, by distance from cloudspec's answers $cc_front_want" >&2

  # read back
  cc_snapshot_digest="sha256:$(sha256sum "$cloud/$cc_snapshot" | cut -d' ' -f1)"
  cc_schema_read=$(cc_schema metaspec-result-1.schema.json "$cc_out/search.json")
  cc_page_ranked=none
  cc_code=0
  XDG_STATE_HOME=$cc_state "$metaspec" docs build cloudspec --pack "$cloud" --out "$cc_rank/site" --result "$cc_out/search.json" \
    > "$cc_rank/site.log" 2>&1 || cc_code=$?
  cc_page=$(find "$cc_rank/site" -path '*/pages/*' -name journeys.json 2> /dev/null | head -n 1)
  if [ "$cc_code" = 0 ] && [ -n "$cc_page" ]; then
    cc_page_ranked=$(jq -c '[.. | objects | select(.format? == "metaspec-result/1")][0] | {front, best: (.best // null)}' "$cc_page")
  else
    echo "acceptance: metaspec docs build cloudspec --result of the search with a reference: exit $cc_code" >&2
    tail -n 5 "$cc_rank/site.log" >&2
  fi
  jq 'del(.order, .reference)' "$cc_out/search.json" > "$cc_rank/without-order.json"
  cc_refused=0
  cc_code=0
  XDG_STATE_HOME=$cc_state "$metaspec" docs build cloudspec --pack "$cloud" --out "$cc_rank/site-without-order" \
    --result "$cc_rank/without-order.json" > "$cc_rank/site-without-order.log" 2>&1 || cc_code=$?
  [ "$cc_code" = 1 ] && grep -q 'at /front' "$cc_rank/site-without-order.log" && cc_refused=1
  cc_read_got="schema $cc_schema_read; $(jq -c '{order, reference}' "$cc_out/search.json"); page $cc_page_ranked; without order refused $cc_refused"
  cc_schema_want=1
  [ "$cc_schema_read" != - ] || cc_schema_want=-
  cc_read_want="schema $cc_schema_want; $(jq -n -c --arg path "$cc_snapshot" --arg digest "$cc_snapshot_digest" '{order: "distance", reference: {path: $path, digest: $digest}}'); page $(cat "$cc_rank/distance.json" 2> /dev/null || echo unreadable); without order refused 1"
fi
row cloudspec compare:front "$cc_front_got" "$cc_front_want" "search --simulate --seed 1 --reference of $cc_doc: front = candidates no feasible one dominates on |difference| over the figures both compared, from cloudspec check, simulate and compare --json of each candidate"

cc_code=0
XDG_STATE_HOME=$cc_state "$metaspec" search cloudspec --pack "$cloud" "$cc_doc" --seed 1 --simulate \
  --out "$cc_rank/without.json" > "$cc_rank/without.log" 2>&1 || cc_code=$?
if [ "$cc_code" = 0 ] && jq -e .format "$cc_rank/without.json" > /dev/null 2>&1 && [ -s "$cc_points_dir/points.txt" ]; then
  cc_candidates "$cc_rank/without.json" "$cc_rank/candidates-without"
  cc_answers "$cc_rank/candidates-without" "$cc_rank/answers-without.json"
  cc_without_got=$(jq -c '.front // []' "$cc_rank/without.json")
  cc_without_want=$(cc_ranked "$cc_rank/answers-without.json" kpis 2> "$cc_rank/kpis.log" | jq -c '.front' 2> /dev/null || echo unreadable)
  [ "$cc_without_got" = "$cc_without_want" ] || echo "acceptance: front of search without --reference of $cc_doc: metaspec $cc_without_got, by the KPIs from cloudspec's answers $cc_without_want" >&2
elif [ "$cc_code" != 0 ]; then
  cc_without_got="metaspec exit $cc_code"
  head -n 10 "$cc_rank/without.log" >&2
fi
row cloudspec compare:front-without "$cc_without_got" "$cc_without_want" "search --simulate --seed 1 without --reference of $cc_doc: front = candidates no feasible one dominates on the KPIs, from cloudspec check and simulate --json of each candidate and the catalogue"

[ "$cc_read_got" = "$cc_read_want" ] || echo "acceptance: the result with a reference read back: $cc_read_got; want $cc_read_want" >&2
row cloudspec compare:read-back "$cc_read_got" "$cc_read_want" "the search result with a reference: ajv valid, order distance and the snapshot's path and sha256, front and best drawn after docs build read it back = by distance from cloudspec's answers; a copy without order refused at /front"

# --- a compare that exits 2 ---
# A pack directory of this run whose target/debug/cloudspec wraps the built binary: compare exits
# 2 when the simulated file has the saturation of part search that cloudspec's own simulation of
# the last point of the space answers. The want: the keys of the points whose own simulation has
# it; the got: the keys of the candidates metaspec lists failed.
cc_failed_got="metaspec search failed or not run" cc_failed_want=none
cc_apart=$cc_out/apart
cc_last=$(tail -n 1 "$cc_points_dir/points.txt" 2> /dev/null || true)
if [ -n "$cc_last" ] && [ -x "$cloud/target/debug/cloudspec" ]; then
  cc_mark=$(jq -c '.per_part.search["cloud.saturation"]' "$cc_points_dir/$cc_last/simulate.json")
  cc_failed_want=$(while IFS= read -r cc_p; do
      if jq -e --argjson m "$cc_mark" '.per_part.search["cloud.saturation"] == $m' \
        "$cc_points_dir/$cc_p/simulate.json" > /dev/null 2>&1; then
        cat "$cc_points_dir/$cc_p/key.txt"
      fi
    done < "$cc_points_dir/points.txt" | sort | paste -sd' ' -)
  mkdir -p "$cc_apart/target/debug" "$cc_apart/fixtures"
  for cc_d in architectures blocks contracts kpis; do
    [ -d "$cloud/$cc_d" ] && cp -R "$cloud/$cc_d" "$cc_apart/"
  done
  cp -R "$cloud/fixtures/measured" "$cc_apart/fixtures/"
  cc_real=$(cd "$cloud" && pwd)/target/debug/cloudspec
  {
    echo '#!/bin/sh'
    echo "# A wrapper of this acceptance run: compare exits 2 when the simulated file has the saturation $cc_mark of part search."
    echo 'if [ "${1:-}" = compare ]; then'
    echo '  cc_prev= cc_file='
    echo '  for cc_a in "$@"; do [ "$cc_prev" = --simulated ] && cc_file=$cc_a; cc_prev=$cc_a; done'
    echo "  if jq -e --argjson m '$cc_mark' '.per_part.search[\"cloud.saturation\"] == \$m' \"\$cc_file\" > /dev/null 2>&1; then"
    echo '    echo "the wrapper refuses this simulation" >&2'
    echo '    exit 2'
    echo '  fi'
    echo 'fi'
    echo "exec '$cc_real' \"\$@\""
  } > "$cc_apart/target/debug/cloudspec"
  chmod +x "$cc_apart/target/debug/cloudspec"
  XDG_STATE_HOME=$cc_out/state-apart "$metaspec" trust --manifest "$cc_manifest" --pack "$cc_apart" > /dev/null 2>&1 || true
  cc_code=0
  XDG_STATE_HOME=$cc_out/state-apart "$metaspec" search --manifest "$cc_manifest" --pack "$cc_apart" "$cc_doc" --seed 1 --simulate \
    --reference "$cc_snapshot" --out "$cc_out/apart.json" > "$cc_out/apart.log" 2>&1 || cc_code=$?
  if [ "$cc_code" = 0 ] && jq -e .format "$cc_out/apart.json" > /dev/null 2>&1; then
    cc_candidates "$cc_out/apart.json" "$cc_out/apart-candidates"
    cc_failed_got=$(while IFS= read -r cc_name; do
        [ "$(jq -r .state "$cc_out/apart-candidates/$cc_name.score.json")" = failed ] \
          && cat "$cc_out/apart-candidates/$cc_name.key"
      done < "$cc_out/apart-candidates/names.txt" | sort | paste -sd' ' -)
    cc_kept=$(jq '[.baseline.score, (.variants[].score)] | [.[] | select(.state != "failed")
      | select(.state != "ran" or ((.distance // []) | length) == 0)] | length' "$cc_out/apart.json")
    [ "$cc_kept" = 0 ] || cc_failed_got="$cc_failed_got +$cc_kept"
  else
    cc_failed_got="metaspec exit $cc_code"
    echo "acceptance: metaspec search with the compare wrapper: exit $cc_code" >&2
    head -n 10 "$cc_out/apart.log" >&2
  fi
fi
row cloudspec compare:failed "$cc_failed_got" "$cc_failed_want" "search --reference where compare exits 2 for one saturation of part search: the points failed = those whose cloudspec simulation has it; the others ran with distances"

# --- figures listed apart, with no KPI yet ---
# The committed snapshot has no `no_field` figure with a value, so cloudspec lists none under
# /no_kpi. A copy of it in the pack directory of this run adds two, one of the whole architecture
# and one of the journey browse; the baseline of journeys.yaml is scored against the copy. The
# want: cloudspec's own compare of its own simulation against the copy, its /counts and the
# figures under /no_kpi (subject, figure, unit, reason); the got: the score's counts and its
# distances with verdict no_kpi.
cc_nokpi_got="metaspec score failed or not run" cc_nokpi_want=none
cc_nokpi=fixtures/measured/journeys.measured/zz-no-kpi.yaml
if [ -f "$cc_apart/$cc_snapshot" ]; then
  yq '.overall.no_field["busy channels"] = {"reason": "no KPI counts the busy channels yet", "value": 12, "unit": "channels"}
    | .journeys.browse.no_field["open carts"] = {"reason": "no KPI counts the open carts yet", "value": 40, "unit": "carts"}' \
    "$cc_apart/$cc_snapshot" > "$cc_apart/$cc_nokpi"
  cc_code=0
  (cd "$cc_apart" && "$cc_real" compare --measured "$cc_nokpi" --simulated "$cc_out/own/simulate.json" \
    --tolerance "$cc_tolerance" --json < /dev/null) > "$cc_out/no-kpi.own.json" 2> "$cc_out/no-kpi.own.log" || cc_code=$?
  if [ "$cc_code" -le 1 ] && jq -e '.counts.no_kpi' "$cc_out/no-kpi.own.json" > /dev/null 2>&1; then
    cc_nokpi_want="$(cc_own_counts "$cc_out/no-kpi.own.json"); $(jq -c '[(.no_kpi.overall // {} | to_entries[] | [null, .key, .value.unit, .value.reason]),
        ((.no_kpi.journeys, .no_kpi.parts, .no_kpi.routes) // {} | to_entries[] | .key as $s | .value | to_entries[]
         | [$s, .key, .value.unit, .value.reason])] | sort' "$cc_out/no-kpi.own.json")"
  else
    echo "acceptance: cloudspec compare against a snapshot with no_field values: exit $cc_code, no counts.no_kpi" >&2
    head -n 5 "$cc_out/no-kpi.own.log" >&2
  fi
  cc_code=0
  XDG_STATE_HOME=$cc_out/state-apart "$metaspec" score --manifest "$cc_manifest" --pack "$cc_apart" "$cc_doc" --simulate \
    --reference "$cc_nokpi" --json > "$cc_out/no-kpi.json" 2> "$cc_out/no-kpi.log" || cc_code=$?
  if [ "$cc_code" = 0 ] && [ "$(jq -r .state "$cc_out/no-kpi.json" 2> /dev/null)" = ran ]; then
    cc_nokpi_got="$(cc_counts "$cc_out/no-kpi.json"); $(jq -c '[(.distance // [])[] | select(.verdict == "no_kpi")
        | [.subject, .id, .unit, .reason]] | sort' "$cc_out/no-kpi.json")"
  else
    cc_nokpi_got="metaspec exit $cc_code"
    echo "acceptance: metaspec score against a snapshot with no_field values: exit $cc_code" >&2
    head -n 5 "$cc_out/no-kpi.log" >&2
  fi
fi
row cloudspec compare:no-kpi "$cc_nokpi_got" "$cc_nokpi_want" "score --reference of a snapshot copy with 2 no_field values: counts with no_kpi, and the figures under /no_kpi (subject, figure, unit, reason) = cloudspec compare --json"

# --- without a reference ---
cc_none=0
yq 'del(.tool.verbs.compare)' "$cc_manifest" > "$cc_out/without.yaml"
XDG_STATE_HOME=$cc_out/state-without "$metaspec" trust --manifest "$cc_out/without.yaml" --pack "$cloud" > /dev/null 2>&1 || true
if ! grep -q 'compare:' "$cc_out/without.yaml"; then
  XDG_STATE_HOME=$cc_state "$metaspec" score cloudspec --pack "$cloud" "$cc_doc" --simulate --json > "$cc_out/none-with.json" 2> /dev/null || true
  XDG_STATE_HOME=$cc_out/state-without "$metaspec" score --manifest "$cc_out/without.yaml" --pack "$cloud" "$cc_doc" --simulate --json \
    > "$cc_out/none-without.json" 2> /dev/null || true
  if [ -s "$cc_out/none-with.json" ] && cmp -s "$cc_out/none-with.json" "$cc_out/none-without.json"; then
    cc_none=$((cc_none + 1))
  else
    echo "acceptance: score --simulate of $cc_doc differs with and without compare" >&2
  fi
  XDG_STATE_HOME=$cc_state "$metaspec" search cloudspec --pack "$cloud" "$cc_doc" --seed 1 --simulate --out "$cc_out/none-with-search.json" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$cc_out/state-without "$metaspec" search --manifest "$cc_out/without.yaml" --pack "$cloud" "$cc_doc" --seed 1 --simulate \
    --out "$cc_out/none-without-search.json" > /dev/null 2>&1 || true
  if [ -s "$cc_out/none-with-search.json" ] && cmp -s "$cc_out/none-with-search.json" "$cc_out/none-without-search.json"; then
    cc_none=$((cc_none + 1))
  else
    echo "acceptance: search --simulate of $cc_doc differs with and without compare" >&2
  fi
else
  echo "acceptance: cannot remove compare from a copy of packs/cloudspec.yaml" >&2
fi
row cloudspec compare:none "$cc_none" 2 "without --reference: score --simulate --json and search --simulate of $cc_doc byte for byte equal with and without the compare verb"

cc_schema_want=2
[ "$cc_schemas" != - ] || cc_schema_want=-
row cloudspec compare:schema "$cc_schemas" "$cc_schema_want" "ajv: the score and the search result with a reference against their schemas"
