# cloudspec-figures: the rows of the figures of a simulation per subject (`subjects` of the
# simulate adapter of packs/cloudspec.yaml: `route` at /per_route, `session` at /per_session),
# sourced by scripts/acceptance.sh after its wave rows (it uses row, $metaspec, $work, $root and
# $cloud, and the trust file of the run that acceptance.sh exports as XDG_STATE_HOME, where the
# tool of cloudspec is trusted and built). cloudspec main 5e3fefd or later answers per_route and
# per_session when a load profile declares requests or sessions; the shipped `--load` of the
# manifest (architectures/journeys.load.yaml) declares neither, so the rows over routes and
# sessions run through manifests of this run, each a copy of packs/cloudspec.yaml with only the
# `--load` of simulate (and of its batch) replaced, the same pack name, trusted in a state
# directory of its own. Every want is read from cloudspec's own `simulate --json` with the same
# profile and seed, run here apart from metaspec, and from the catalogues with yq.
#
#   simulate:figures-routes      `metaspec score --manifest <copy, --load
#                                fixtures/simulate/routes.load.yaml> --pack <cloudspec-dir>
#                                fixtures/simulate/routes.yaml --simulate --json`: its figures of
#                                axis route, against the entries of cloudspec's /per_route (subject,
#                                KPI id, number), each with the direction of its catalogue row,
#                                source simulate, and no other figure.
#   simulate:figures-sessions    the same on fixtures/simulate/sessions.yaml with its
#                                sessions.load.yaml: axis session against /per_session.
#   simulate:figures-directions  in that score cloud.sessions_refused_share reads lower and
#                                cloud.sessions_held_mean, _p95 and _max read higher (4 of 4).
#   simulate:figures-schema      both scores valid against schema/metaspec-score-1.schema.json,
#                                with ajv (draft 2020-12) of web/ ("-" without `task web:install`).
#   simulate:figures-search      a pack directory of this run ($cf_out/apart: the cloudspec binary,
#                                blocks/, contracts/, kpis/, and in architectures/ a copy of
#                                fixtures/simulate/sessions.yaml whose media replicas are marked
#                                `{value: 1, vary: [1, 2, 3]}` with sessions.load.yaml beside it):
#                                `metaspec search --simulate` of the copy; the candidates (baseline
#                                and variants) whose session figures equal cloudspec's own
#                                /per_session of the candidate written here, one per value of the
#                                vary list, against the length of that list (read with yq).
#   simulate:figures-none        architectures/journeys.yaml, whose profile answers no route and no
#                                session: the front of `search --simulate --seed 1` with
#                                packs/cloudspec.yaml, against the front recomputed here from
#                                cloudspec's own check and simulate answers per candidate and the
#                                catalogues (see the section below); a score of the search or of
#                                `score --simulate` with figures is written beside the front.
#
# The files are under $work/cloudspec-figures/.

cf_manifest=$root/packs/cloudspec.yaml
cf_out=$work/cloudspec-figures
rm -rf "$cf_out"
mkdir -p "$cf_out"
cf_shipped=architectures/journeys.load.yaml

# The direction of each KPI id, from the rows of every catalogue kpis.path names and the
# manifest's kpis.directions: higher, lower or none.
yq -r '[.kpis.path // []] | flatten | .[]' "$cf_manifest" > "$cf_out/catalogues.txt"
echo '[]' > "$cf_out/rows.json"
while IFS= read -r cf_catalogue; do
  if yq -o=json '.' "$cloud/$cf_catalogue" > "$cf_out/one.json" 2> /dev/null \
    && jq -e 'type == "object"' "$cf_out/one.json" > /dev/null 2>&1; then
    jq -s '.[0] + [.[1].kpis[]?]' "$cf_out/rows.json" "$cf_out/one.json" > "$cf_out/rows.tmp"
    mv "$cf_out/rows.tmp" "$cf_out/rows.json"
  else
    echo "acceptance: the KPI catalogue $cf_catalogue of cloudspec cannot be read" >&2
  fi
done < "$cf_out/catalogues.txt"
yq -o=json '.kpis.directions // {"higher": ["higher_is_better"], "lower": ["lower_is_better"]}' "$cf_manifest" > "$cf_out/words.json"
jq --slurpfile w "$cf_out/words.json" '
  [.[] | .direction as $d | {
    key: (.id | tostring),
    value: (if any($w[0].higher[]; . == $d) then "higher"
            elif any($w[0].lower[]; . == $d) then "lower"
            else "none" end)
  }] | from_entries' "$cf_out/rows.json" > "$cf_out/directions.json"

# cf_copy <name> <load>: a manifest of this run, $cf_out/<name>.yaml, packs/cloudspec.yaml with the
# shipped --load of simulate and of its batch replaced by <load>. Prints 1 when the copy names
# <load> and no longer the shipped profile.
cf_copy() {
  CF_LOAD=$2 CF_SHIPPED=$cf_shipped yq '
    (.tool.verbs.simulate.args[] | select(. == strenv(CF_SHIPPED))) = strenv(CF_LOAD)
    | (.tool.verbs.simulate.batch.args[] | select(. == strenv(CF_SHIPPED))) = strenv(CF_LOAD)' \
    "$cf_manifest" > "$cf_out/$1.yaml" 2> "$cf_out/$1.yaml.log"
  if grep -q -- "$2" "$cf_out/$1.yaml" && ! grep -q -- "$cf_shipped" "$cf_out/$1.yaml"; then
    echo 1
  else
    echo "acceptance: cannot replace the --load of a copy of packs/cloudspec.yaml with $2" >&2
    echo 0
  fi
}

# cf_own <dir> <load> <document> <out>: cloudspec's own answer, run here in <dir>
cf_own() {
  (cd "$1" && target/debug/cloudspec simulate --json --load "$2" --seed 1 "$3" < /dev/null) \
    > "$4" 2> "$4.log" || true
}

# cf_match <score> <own> <axis> <key>: the entries of the answer's /<key> (subject, KPI id,
# number) that the score has as a figure of <axis> with that number, source simulate and the
# direction of the catalogue; with " +<n>" when the score has n figures of <axis> beyond them.
cf_match() {
  jq -r --slurpfile o "$2" --slurpfile d "$cf_out/directions.json" --arg axis "$3" --arg key "$4" '
    [($o[0][$key] // {}) | to_entries[] | .key as $s | .value | to_entries[]
     | {subject: $s, id: .key, value: .value}] as $want
    | [(.figures // [])[] | select(.axis == $axis)] as $got
    | ([$want[] | . as $w
        | select([$got[] | select(.subject == $w.subject and .id == $w.id and .value == $w.value
                  and .source == "simulate" and .direction == ($d[0][$w.id] // "none"))] | length == 1)]
       | length) as $n
    | (($got | length) - $n) as $extra
    | if $extra > 0 then "\($n) +\($extra)" else "\($n)" end' "$1"
}

# cf_count <own> <key>: the number of entries of the answer's /<key>; none when it has none
cf_count() {
  cf_n=$(jq '[(.[$k] // {}) | .[] | keys[]] | length' --arg k "$2" "$1" 2> /dev/null || echo 0)
  [ "$cf_n" != 0 ] || cf_n=none
  echo "$cf_n"
}

# cf_schema <score>: 1 when ajv of web/ finds the score valid, 0 when not, - without ajv
cf_schema() {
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
}' "$root/schema/metaspec-score-1.schema.json" "$1" 2> "$1.schema.log"; then
    echo 1
  else
    echo 0
  fi
}

# --- the scores over routes and sessions ---
# cf_score <name> <document> <load> <axis> <key>: the score of <document> of cloudspec through the
# copy <name>, trusted in its own state directory, and cloudspec's own answer; sets cf_got and
# cf_want.
cf_score() {
  cf_got=0 cf_want=none
  if [ ! -f "$cloud/$2" ] || [ ! -f "$cloud/$3" ]; then
    echo "acceptance: cloudspec has no $2 or $3" >&2
    return 0
  fi
  [ "$(cf_copy "$1" "$3")" = 1 ] || return 0
  cf_own "$cloud" "$3" "$2" "$cf_out/$1.own.json"
  cf_want=$(cf_count "$cf_out/$1.own.json" "$5")
  [ "$cf_want" != none ] || echo "acceptance: cloudspec simulate of $2 answers nothing at /$5" >&2
  XDG_STATE_HOME=$cf_out/state-$1 "$metaspec" trust --manifest "$cf_out/$1.yaml" --pack "$cloud" > /dev/null 2>&1 || true
  cf_code=0
  XDG_STATE_HOME=$cf_out/state-$1 "$metaspec" score --manifest "$cf_out/$1.yaml" --pack "$cloud" "$2" --simulate --json \
    > "$cf_out/$1.json" 2> "$cf_out/$1.log" || cf_code=$?
  if [ "$cf_code" = 0 ] && [ "$(jq -r .state "$cf_out/$1.json" 2> /dev/null)" = ran ]; then
    cf_got=$(cf_match "$cf_out/$1.json" "$cf_out/$1.own.json" "$4" "$5")
    [ "$cf_got" = "$cf_want" ] || echo "acceptance: figures of $2: $(jq -c '[(.figures // [])[] | {axis, subject, id, value, direction}]' "$cf_out/$1.json"), cloudspec: $(jq -c ".$5" "$cf_out/$1.own.json")" >&2
  else
    echo "acceptance: metaspec score of $2 with $3: exit $cf_code, $(jq -c '{state, message}' "$cf_out/$1.json" 2> /dev/null)" >&2
    head -n 5 "$cf_out/$1.log" >&2
  fi
}

cf_score routes fixtures/simulate/routes.yaml fixtures/simulate/routes.load.yaml route per_route
row cloudspec simulate:figures-routes "$cf_got" "$cf_want" "figures of axis route of score --simulate on fixtures/simulate/routes.yaml = cloudspec simulate --json /per_route (subject, id, number, catalogue direction)"
cf_score sessions fixtures/simulate/sessions.yaml fixtures/simulate/sessions.load.yaml session per_session
row cloudspec simulate:figures-sessions "$cf_got" "$cf_want" "figures of axis session of score --simulate on fixtures/simulate/sessions.yaml = cloudspec simulate --json /per_session (subject, id, number, catalogue direction)"

cf_directed=0
if [ -s "$cf_out/sessions.json" ]; then
  cf_directed=$(jq '[(.figures // [])[] | select(.axis == "session")
    | select((.id == "cloud.sessions_refused_share" and .direction == "lower")
      or ((.id == "cloud.sessions_held_mean" or .id == "cloud.sessions_held_p95"
           or .id == "cloud.sessions_held_max") and .direction == "higher"))] | length' "$cf_out/sessions.json" 2> /dev/null || echo 0)
fi
row cloudspec simulate:figures-directions "$cf_directed" 4 "cloud.sessions_refused_share lower, cloud.sessions_held_mean/p95/max higher"

cf_schemas=0
for cf_which in routes sessions; do
  [ -s "$cf_out/$cf_which.json" ] || continue
  case "$(cf_schema "$cf_out/$cf_which.json")" in
    1) [ "$cf_schemas" = - ] || cf_schemas=$((cf_schemas + 1)) ;;
    -) cf_schemas=- ;;
    *) echo "acceptance: the score of $cf_which does not follow its schema:" >&2; cat "$cf_out/$cf_which.json.schema.log" >&2 ;;
  esac
done
cf_schema_want=2
[ "$cf_schemas" != - ] || cf_schema_want=1
row cloudspec simulate:figures-schema "$cf_schemas" "$cf_schema_want" "ajv: the scores over routes and sessions against schema/metaspec-score-1.schema.json"

# --- the search of a marked copy of sessions.yaml ---
cf_apart=$cf_out/apart
cf_found=0 cf_points=none
if [ -f "$cloud/fixtures/simulate/sessions.yaml" ] && [ -x "$cloud/target/debug/cloudspec" ]; then
  mkdir -p "$cf_apart/target/debug" "$cf_apart/architectures"
  cp "$cloud/target/debug/cloudspec" "$cf_apart/target/debug/"
  for cf_dir in blocks contracts kpis; do
    [ -d "$cloud/$cf_dir" ] && cp -R "$cloud/$cf_dir" "$cf_apart/"
  done
  cp "$cloud/fixtures/simulate/sessions.load.yaml" "$cf_apart/architectures/"
  yq '.parts.media.replicas = {"value": .parts.media.replicas, "vary": [1, 2, 3]}' \
    "$cloud/fixtures/simulate/sessions.yaml" > "$cf_apart/architectures/sessions.yaml"
  cf_points=$(yq '.parts.media.replicas.vary | length' "$cf_apart/architectures/sessions.yaml")
  [ "$(yq '.parts.media.replicas.value' "$cf_apart/architectures/sessions.yaml")" = 1 ] \
    || echo "acceptance: the media replicas of fixtures/simulate/sessions.yaml are not 1" >&2
  if [ "$(cf_copy search architectures/sessions.load.yaml)" = 1 ]; then
    XDG_STATE_HOME=$cf_out/state-search "$metaspec" trust --manifest "$cf_out/search.yaml" --pack "$cf_apart" > /dev/null 2>&1 || true
    cf_code=0
    XDG_STATE_HOME=$cf_out/state-search "$metaspec" search --manifest "$cf_out/search.yaml" --pack "$cf_apart" \
      architectures/sessions.yaml --seed 1 --simulate --out "$cf_out/search.json" > "$cf_out/search.log" 2>&1 || cf_code=$?
    if [ "$cf_code" = 0 ] && jq -e '.format' "$cf_out/search.json" > /dev/null 2>&1; then
      # each candidate: its replicas (the original's for the baseline, the set_field of the variant)
      # and its score
      jq -c --argjson r0 "$(yq '.parts.media.replicas.value' "$cf_apart/architectures/sessions.yaml")" \
        '{n: 0, replicas: $r0, score: .baseline.score},
        (.variants | to_entries[] | {n: (.key + 1),
          replicas: ([.value.edits.edits[] | select(.op == "set_field" and .subject == "part:media" and .path == "replicas") | .value] | last),
          score: .value.score})' "$cf_out/search.json" > "$cf_out/candidates.jsonl"
      : > "$cf_out/matched.txt"
      while IFS= read -r cf_line; do
        cf_n=$(printf '%s' "$cf_line" | jq -r .n)
        cf_r=$(printf '%s' "$cf_line" | jq -r .replicas)
        printf '%s' "$cf_line" | jq .score > "$cf_out/score-$cf_n.json"
        CF_R=$cf_r yq '.parts.media.replicas.value = env(CF_R)' \
          "$cf_apart/architectures/sessions.yaml" > "$cf_apart/candidate-$cf_n.yaml"
        cf_own "$cf_apart" architectures/sessions.load.yaml "candidate-$cf_n.yaml" "$cf_out/own-$cf_n.json"
        cf_want_n=$(cf_count "$cf_out/own-$cf_n.json" per_session)
        cf_got_n=$(cf_match "$cf_out/score-$cf_n.json" "$cf_out/own-$cf_n.json" session per_session)
        if [ "$cf_want_n" != none ] && [ "$cf_got_n" = "$cf_want_n" ]; then
          echo "$cf_r" >> "$cf_out/matched.txt"
        else
          echo "acceptance: search candidate $cf_n (media replicas $cf_r): $cf_got_n of $cf_want_n session figures equal cloudspec's" >&2
        fi
      done < "$cf_out/candidates.jsonl"
      cf_found=$(sort -u "$cf_out/matched.txt" | grep -c . || true)
    else
      echo "acceptance: metaspec search of the marked copy of sessions.yaml: exit $cf_code" >&2
      head -n 20 "$cf_out/search.log" >&2
    fi
  fi
else
  echo "acceptance: cloudspec has no fixtures/simulate/sessions.yaml or no built binary" >&2
fi
row cloudspec simulate:figures-search "$cf_found" "$cf_points" "search --simulate of a copy of sessions.yaml, media replicas marked: candidates whose session figures = cloudspec simulate --json /per_session of the candidate, one per value"

# --- the front where the profile answers no figure ---
# The front of `search --simulate` of journeys.yaml, recomputed here from cloudspec's own answers:
# each candidate (the original, and the original with each variant's edits, written with the
# files beside it) checked with `check --json --batch --binding-beside` (validity at
# /results/0/valid, KPI values at /results/0/kpis) and simulated with `simulate --json --load
# architectures/journeys.load.yaml --seed 1` (KPI values at /kpis, which take an id both answer);
# directions and gates from the catalogues. A candidate is feasible when both answered, the check
# found it valid and, for a variant, no gated KPI is worse than the original's or missing; the
# front is the feasible candidates no feasible candidate dominates (every KPI with a direction at
# least as good, one better, every KPI the other answers with a direction answered).
cf_doc=architectures/journeys.yaml
cf_front_got=none cf_front_want=none
jq '[.[] | {key: (.id | tostring), value: (.gate == true)}] | from_entries' "$cf_out/rows.json" > "$cf_out/gates.json"
yq -o=json '.counts // []' "$cf_manifest" > "$cf_out/counts.json"

# cf_answers <file> <name> <dir>: cloudspec's own answers for one candidate, as one JSON object
# {name, ran, valid, kpis} in <dir>/candidate.json
cf_answers() {
  mkdir -p "$3"
  (cd "$cloud" && target/debug/cloudspec check --json --batch --binding-beside "$1" < /dev/null) \
    > "$3/check.json" 2> "$3/check.log" || true
  (cd "$cloud" && target/debug/cloudspec simulate --json --load architectures/journeys.load.yaml --seed 1 "$1" < /dev/null) \
    > "$3/simulate.json" 2> "$3/simulate.log" || true
  jq -n --arg name "$2" --slurpfile c "$3/check.json" --slurpfile s "$3/simulate.json" --slurpfile n "$cf_out/counts.json" '
    ($c[0].results[0] // {}) as $check | ($s[0] // {}) as $sim
    | (($check.kpis | type) == "object" and ($sim.kpis | type) == "object" and ($check.error == null) and ($sim.error == null)) as $ran
    | {name: $name, ran: $ran, valid: ($check.valid == true),
       kpis: (if $ran then ($check.kpis | with_entries(select(.key as $k | $n[0] | index([$k]) | not))) + $sim.kpis
              else {} end)}' > "$3/candidate.json" 2> "$3/candidate.log" \
    || echo "acceptance: cloudspec's answers for $1 cannot be read" >&2
}

if [ -f "$cloud/$cf_doc" ]; then
  "$metaspec" search cloudspec --pack "$cloud" "$cf_doc" --seed 1 --simulate --out "$cf_out/journeys-search.json" \
    > "$cf_out/journeys-search.log" 2>&1 || true
  "$metaspec" score cloudspec --pack "$cloud" "$cf_doc" --simulate --json > "$cf_out/journeys.json" 2> "$cf_out/journeys.log" || true
  if jq -e .format "$cf_out/journeys-search.json" > /dev/null 2>&1; then
    cf_front_got=$(jq -c '.front // []' "$cf_out/journeys-search.json")
    # a figure in a score where the profile answers none is a defect the row shows
    cf_figured=$(jq -s '[.[] | .. | objects | select(has("figures"))] | length' "$cf_out/journeys-search.json" "$cf_out/journeys.json" 2> /dev/null || echo unreadable)
    [ "$cf_figured" = 0 ] || cf_front_got="$cf_front_got +$cf_figured scores with figures"
    yq -o=json '.' "$cloud/$cf_doc" > "$cf_out/journeys.doc.json"
    cf_answers "$cloud/$cf_doc" baseline "$cf_out/front/baseline"
    cf_n=$(jq '.variants | length' "$cf_out/journeys-search.json")
    cf_i=0
    while [ "$cf_i" -lt "$cf_n" ]; do
      cf_dir=$cf_out/front/v$((cf_i + 1))
      mkdir -p "$cf_dir"
      jq --slurpfile r "$cf_out/journeys-search.json" --argjson i "$cf_i" '
        reduce ($r[0].variants[$i].edits.edits[] | select(.op == "set_field")) as $e (.;
          setpath(["parts", ($e.subject | ltrimstr("part:"))] + ($e.path | split(".")) + ["value"]; $e.value))' \
        "$cf_out/journeys.doc.json" > "$cf_dir/candidate.doc.json"
      yq -p=json -o=yaml '.' "$cf_dir/candidate.doc.json" > "$cf_dir/journeys.yaml"
      for cf_beside in "$cloud"/architectures/journeys.*; do
        [ "$(basename "$cf_beside")" = journeys.yaml ] || cp "$cf_beside" "$cf_dir/"
      done
      cf_answers "$cf_dir/journeys.yaml" "$(jq -r ".variants[$cf_i].id" "$cf_out/journeys-search.json")" "$cf_dir"
      cf_i=$((cf_i + 1))
    done
    jq -s '.' "$cf_out/front/baseline/candidate.json" $(cf_i=0; while [ "$cf_i" -lt "$cf_n" ]; do printf '%s ' "$cf_out/front/v$((cf_i + 1))/candidate.json"; cf_i=$((cf_i + 1)); done) \
      > "$cf_out/front/candidates.json"
    cf_front_want=$(jq -c --slurpfile d "$cf_out/directions.json" --slurpfile g "$cf_out/gates.json" '
      def dir($id): ($d[0][$id] // "none");
      def verdict($id; $before; $after):
        if dir($id) == "none" then "not_ordered"
        elif $after == $before then "same"
        elif (($after > $before) == (dir($id) == "higher")) then "better" else "worse" end;
      # the verdicts of $cand against $ref, one per KPI id of either
      def verdicts($ref; $cand):
        [(($ref.kpis | keys) + ($cand.kpis | keys) | unique)[] as $id
         | if ($ref.kpis | has($id)) and ($cand.kpis | has($id))
           then {id: $id, v: verdict($id; $ref.kpis[$id]; $cand.kpis[$id])}
           else {id: $id, v: "not_ordered"} end];
      def dominates($a; $b):
        ([$b.kpis | keys[] as $id | select(dir($id) != "none" and ($a.kpis | has($id) | not))] | length == 0)
        and (verdicts($b; $a) | all(.v != "worse") and any(.v == "better"));
      def gate_failed($base; $c):
        [verdicts($base; $c)[] | .id as $id | select($g[0][$id] == true)
         | select(.v == "worse" or (($base.kpis | has($id)) and dir($id) != "none" and ($c.kpis | has($id) | not)))]
        | length > 0;
      .[0] as $base
      | [.[] | select(.ran and .valid and (.name == "baseline" or (gate_failed($base; .) | not)))] as $feasible
      | [$feasible[] | . as $c | select([$feasible[] | select(dominates(.; $c))] | length == 0) | .name]' \
      "$cf_out/front/candidates.json" 2> "$cf_out/front/front.log" || echo unreadable)
  else
    echo "acceptance: metaspec search of $cf_doc --simulate wrote no result" >&2
    head -n 10 "$cf_out/journeys-search.log" >&2
  fi
else
  echo "acceptance: cloudspec has no $cf_doc" >&2
fi
[ "$cf_front_got" = "$cf_front_want" ] || echo "acceptance: front of search --simulate of $cf_doc: metaspec $cf_front_got, from cloudspec's answers $cf_front_want" >&2
row cloudspec simulate:figures-none "$cf_front_got" "$cf_front_want" "$cf_doc, no figure answered: front of search --simulate = the front recomputed from cloudspec check and simulate --json of each candidate, catalogue directions and gates; no score with figures"
