# cloudspec-simulate: the rows of the simulate adapter of packs/cloudspec.yaml, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, of, $metaspec, $work, $root and $cloud,
# $work/cloudspec.json of `metaspec pack check`, $work/cloud-broken, and the trust file of the run
# that acceptance.sh exports as XDG_STATE_HOME, where the tool of cloudspec is trusted and built).
# The adapter runs `cloudspec simulate --load architectures/journeys.load.yaml --seed 1`
# (cloudspec main 74a1185 or later); the architecture of the rows is architectures/journeys.yaml,
# the one the pack's load profile names.
#
#   simulate:level       `metaspec pack check` of packs/cloudspec.yaml reports level L4.
#   simulate:kpis        its count of KPIs, against the rows of every catalogue kpis.path names
#                        (read with yq).
#   simulate:score       `metaspec score cloudspec --pack <cloudspec-dir>
#                        architectures/journeys.yaml --simulate --json` exits 0 with state ran, and
#                        each KPI id of the answer of `cloudspec simulate --load
#                        architectures/journeys.load.yaml --seed 1 architectures/journeys.yaml`
#                        (written here, not read from the manifest, run apart from metaspec) has
#                        an entry with source simulate and the same number; against those ids,
#                        `counts` left out.
#   simulate:per_part    each of those entries has per_part with the part names of that answer's
#                        /per_part and, per part, its number there.
#   simulate:schema      that score is valid against schema/metaspec-score-1.schema.json and its
#                        findings against schema/metaspec-findings-1.schema.json, with ajv
#                        (draft 2020-12) of web/ ("-" without `task web:install`).
#   simulate:directions  in that score cloud.throughput_rps reads higher and cloud.latency_p50_ms,
#                        cloud.latency_p95_ms, cloud.latency_p99_ms, cloud.failure_rate and
#                        cloud.saturation read lower (6 of 6).
#   simulate:checked     the entries of that score with source check, each with the direction its
#                        catalogue row's word maps to through kpis.directions, against the ids of
#                        `cloudspec check --json` at /0/kpis that `counts` does not list.
#   simulate:batch       the manifest's batch (tool.run, then batch.args) of journeys.yaml twice and
#                        the first broken architecture, its entries read at the manifest's
#                        batch.at: 3 entries, entries 1 and 2 equal to the answer of simulate:score
#                        (byte for byte in the batch's output, and at batch.at), entry 3 an error,
#                        and batch.limit 144 (5 of 5).
#   simulate:refused     `metaspec score ... architectures/minimal.yaml --simulate --json`, an
#                        architecture the profile names no journey of: state refused, and the
#                        message holds cloudspec's rule load_unknown_journey.
#   simulate:usage-failed  a manifest of this run made from packs/cloudspec.yaml, its simulate
#                        args without `--seed` and its value (cloudspec answers bad usage: exit 2,
#                        no JSON), trusted in a state directory of its own: `metaspec score
#                        --manifest <it> ... --simulate --json` has state failed and cloudspec's
#                        own complaint about --seed as its message: exit 2 is read as no answer.
#
# The files are under $work/cloudspec-simulate/.

csim_manifest=$root/packs/cloudspec.yaml
csim_out=$work/cloudspec-simulate
mkdir -p "$csim_out"
csim_doc=architectures/journeys.yaml

# csim_schema <score>: 1 when ajv of web/ finds the score (and its findings) valid, 0 when not, -
# when ajv is not installed
csim_schema() {
  if [ ! -f "$root/web/node_modules/ajv/dist/2020.js" ]; then
    echo -
    return 0
  fi
  if NODE_PATH=$root/web/node_modules node -e '
const Ajv = require("ajv/dist/2020").default;
const fs = require("fs");
const read = (file) => JSON.parse(fs.readFileSync(file, "utf8"));
const ajv = new Ajv({ strict: false, allErrors: true });
const score = read(process.argv[3]);
const errors = [];
const one = (schema, value) => {
  const validate = ajv.compile(read(schema));
  if (!validate(value)) errors.push(...validate.errors);
};
one(process.argv[1], score);
if (score.findings !== undefined) one(process.argv[2], score.findings);
if (errors.length > 0) {
  console.error(JSON.stringify(errors));
  process.exit(1);
}' "$root/schema/metaspec-score-1.schema.json" "$root/schema/metaspec-findings-1.schema.json" "$1" 2> "$1.schema.log"; then
    echo 1
  else
    echo 0
  fi
}

# csim_run <argv.json> <output> <path...>: the argv of a JSON list, then the paths, run as metaspec
# runs a tool: in the pack directory, stdin closed. Prints the exit code.
csim_run() {
  csim_argv=$1 csim_to=$2
  shift 2
  jq -r '.[]' "$csim_argv" > "$csim_out/argv.txt"
  csim_code=0
  (
    cd "$cloud" || exit 2
    csim_paths=$*
    set --
    while IFS= read -r csim_arg; do set -- "$@" "$csim_arg"; done < "$csim_out/argv.txt"
    # shellcheck disable=SC2086
    "$@" $csim_paths < /dev/null
  ) > "$csim_to" 2> "$csim_to.log" || csim_code=$?
  echo "$csim_code"
}

# The rows of every catalogue kpis.path names, one JSON list; one that cannot be read gives none.
yq -r '[.kpis.path // []] | flatten | .[]' "$csim_manifest" > "$csim_out/catalogues.txt"
echo '[]' > "$csim_out/rows.json"
while IFS= read -r csim_catalogue; do
  if yq -o=json '.' "$cloud/$csim_catalogue" > "$csim_out/one.json" 2> "$csim_out/catalogue.log" \
    && jq -e 'type == "object"' "$csim_out/one.json" > /dev/null 2>&1; then
    jq -s '.[0] + [.[1].kpis[]?]' "$csim_out/rows.json" "$csim_out/one.json" > "$csim_out/rows.tmp"
    mv "$csim_out/rows.tmp" "$csim_out/rows.json"
  else
    echo "acceptance: the KPI catalogue $csim_catalogue of cloudspec cannot be read; its KPIs have no row:" >&2
    head -n 5 "$csim_out/catalogue.log" >&2
  fi
done < "$csim_out/catalogues.txt"
yq -o=json '.counts // []' "$csim_manifest" > "$csim_out/counts.json"
yq -o=json '.kpis.directions // {"higher": ["higher_is_better"], "lower": ["lower_is_better"]}' "$csim_manifest" > "$csim_out/words.json"
# KPI id -> higher, lower or none: the row's direction word in the lists of the manifest
jq --slurpfile w "$csim_out/words.json" '
  [.[] | .direction as $d | {
    key: (.id | tostring),
    value: (if any($w[0].higher[]; . == $d) then "higher"
            elif any($w[0].lower[]; . == $d) then "lower"
            else "none" end)
  }] | from_entries' "$csim_out/rows.json" > "$csim_out/directions.json"

# --- level and KPIs of pack check ---
row cloudspec simulate:level "$(of cloudspec .level)" L4 "metaspec pack check: blocks, documents, check and simulate"
csim_rows=$(jq length "$csim_out/rows.json")
# no catalogue read is no count to compare with: the row cannot hold
[ "$csim_rows" != 0 ] || csim_rows=none
row cloudspec simulate:kpis "$(of cloudspec .counts.kpis)" "$csim_rows" "rows of the catalogues at kpis.path"

# --- the score of journeys.yaml ---
csim_score=$csim_out/journeys.json
csim_theirs=$csim_out/journeys.own.json
csim_check=$csim_out/journeys.check.json
yq -o=json '(.tool.run + (.tool.verbs.simulate.batch.args // []))' "$csim_manifest" > "$csim_out/argv-batch.json"
csim_equal=0 csim_ids=0 csim_schema_ok=0 csim_directed=0 csim_checked=0 csim_check_ids=0 csim_parts=0
if [ -f "$cloud/$csim_doc" ]; then
  # cloudspec's own answer, by the command the story names, not by the manifest's args
  (cd "$cloud" && target/debug/cloudspec simulate --load architectures/journeys.load.yaml --seed 1 "$csim_doc" < /dev/null) \
    > "$csim_theirs" 2> "$csim_theirs.log" || true
  if jq -e '(.kpis // null) | type == "object"' "$csim_theirs" > /dev/null 2>&1; then
    csim_ids=$(jq --slurpfile c "$csim_out/counts.json" '[.kpis | keys[] | select(. as $id | $c[0] | index([$id]) | not)] | length' "$csim_theirs")
  else
    echo "acceptance: cloudspec simulate on $csim_doc printed no KPI mapping at /kpis:" >&2
    head -n 5 "$csim_theirs" "$csim_theirs.log" >&2
  fi
  (cd "$cloud" && target/debug/cloudspec check --json "$csim_doc" < /dev/null) > "$csim_check" 2> "$csim_check.log" || true
  if jq -e '(.[0].kpis // null) | type == "object"' "$csim_check" > /dev/null 2>&1; then
    csim_check_ids=$(jq --slurpfile c "$csim_out/counts.json" '[.[0].kpis | keys[] | select(. as $id | $c[0] | index([$id]) | not)] | length' "$csim_check")
  else
    echo "acceptance: cloudspec check --json $csim_doc printed no rule counts at /0/kpis" >&2
  fi
  csim_code=0
  "$metaspec" score cloudspec --pack "$cloud" "$csim_doc" --simulate --json > "$csim_score" 2> "$csim_out/journeys.log" || csim_code=$?
  if [ "$csim_code" = 0 ] && [ "$(jq -r .state "$csim_score" 2> /dev/null)" = ran ]; then
    if jq -e 'type == "object"' "$csim_theirs" > /dev/null 2>&1; then
      csim_equal=$(jq --slurpfile t "$csim_theirs" --slurpfile c "$csim_out/counts.json" '
        ($t[0].kpis // {}) as $own
        | [.kpis[] | .id as $id | select(.source == "simulate" and ($c[0] | index([$id]) | not)
            and (.value | type) == "number" and $own[$id] == .value)] | length' "$csim_score")
      csim_bad=$(jq -r --slurpfile s "$csim_score" '
        [(.kpis // {}) | to_entries[] | .key as $id | .value as $v
         | select([$s[0].kpis[] | select(.id == $id and .source == "simulate" and .value == $v)] | length == 0)
         | "\($id)=\($v)"] | join(", ")' "$csim_theirs")
      [ -z "$csim_bad" ] || echo "acceptance: simulated values of $csim_doc missing or different in the score: $csim_bad" >&2
      # per_part of an entry: the part names of cloudspec's /per_part, each with its number there
      csim_parts=$(jq --slurpfile t "$csim_theirs" '
        ($t[0].per_part // {}) as $own
        | [.kpis[] | select(.source == "simulate") | .id as $id
           | select(([$own | to_entries[] | select(.value | has($id)) | {key, value: .value[$id]}] | from_entries)
                    as $want | ($want | length) > 0 and (.per_part // {}) == $want)] | length' "$csim_score")
      [ "$csim_parts" = "$csim_ids" ] || echo "acceptance: per_part of the simulated KPIs of $csim_doc: $(jq -c '[.kpis[] | select(.source == "simulate") | {id, parts: ((.per_part // {}) | keys)}]' "$csim_score"), cloudspec: $(jq -c '.per_part // {} | keys' "$csim_theirs")" >&2
    fi
    case "$(csim_schema "$csim_score")" in
      1) csim_schema_ok=1 ;;
      -) csim_schema_ok=- ;;
      *) echo "acceptance: the score of $csim_doc does not follow its schema:" >&2; cat "$csim_score.schema.log" >&2 ;;
    esac
    csim_directed=$(jq '[.kpis[] | select(.source == "simulate")
      | select((.id == "cloud.throughput_rps" and .direction == "higher")
        or ((.id == "cloud.latency_p50_ms" or .id == "cloud.latency_p95_ms" or .id == "cloud.latency_p99_ms"
             or .id == "cloud.failure_rate" or .id == "cloud.saturation") and .direction == "lower"))] | length' "$csim_score")
    [ "$csim_directed" = 6 ] || echo "acceptance: directions of the simulated KPIs of $csim_doc: $(jq -c '[.kpis[] | select(.source == "simulate") | {id, direction}]' "$csim_score")" >&2
    csim_checked=$(jq --slurpfile d "$csim_out/directions.json" \
      '[.kpis[] | select(.source == "check" and (.direction == "higher" or .direction == "lower") and .direction == $d[0][.id])] | length' "$csim_score")
    [ "$csim_checked" = "$csim_check_ids" ] || echo "acceptance: KPI entries of $csim_doc with source check: $(jq -c '[.kpis[] | select(.source == "check") | {id, direction}]' "$csim_score")" >&2
  else
    echo "acceptance: metaspec score cloudspec $csim_doc --simulate: exit $csim_code" >&2
    cat "$csim_score" "$csim_out/journeys.log" >&2
  fi
else
  echo "acceptance: cloudspec has no $csim_doc to simulate" >&2
fi

# an answer with no KPI value is nothing to compare with: the row cannot hold
[ "$csim_ids" != 0 ] || csim_ids=none
[ "$csim_check_ids" != 0 ] || csim_check_ids=none
row cloudspec simulate:score "$csim_equal" "$csim_ids" "kpis of cloudspec simulate --load architectures/journeys.load.yaml --seed 1: source simulate, same number"
row cloudspec simulate:per_part "$csim_parts" "$csim_ids" "per_part of each simulated KPI: the parts and numbers of that answer's /per_part"
row cloudspec simulate:schema "$csim_schema_ok" 1 "ajv: schema/metaspec-score-1.schema.json"
row cloudspec simulate:directions "$csim_directed" 6 "cloud.throughput_rps higher, the five other simulated KPIs lower"
row cloudspec simulate:checked "$csim_checked" "$csim_check_ids" "rule counts of cloudspec check --json: source check, their row's direction"

# --- the batch ---
csim_batch=0
csim_broken=$(sed -n 1p "$work/cloud-broken")
if [ -f "$cloud/$csim_doc" ] && [ -n "$csim_broken" ] && [ -s "$csim_theirs" ]; then
  csim_run "$csim_out/argv-batch.json" "$csim_out/batch.json" "$csim_doc" "$csim_doc" "$csim_broken" > "$csim_out/batch.exit"
  csim_single=$(cat "$csim_theirs")
  csim_whole=$(cat "$csim_out/batch.json")
  # the entries at the manifest's batch.at, a JSON pointer, as a jq path
  yq -o=json '.tool.verbs.simulate.batch.at // ""' "$csim_manifest" > "$csim_out/batch-at.json"
  jq -c '. as $p | if $p == "" then [] else $p | ltrimstr("/") | split("/")
    | map(gsub("~1"; "/") | gsub("~0"; "~") | if test("^[0-9]+$") then tonumber else . end) end' \
    "$csim_out/batch-at.json" > "$csim_out/batch-path.json"
  jq --slurpfile p "$csim_out/batch-path.json" 'getpath($p[0]) // null' "$csim_out/batch.json" > "$csim_out/entries.json" 2> /dev/null \
    || echo null > "$csim_out/entries.json"
  [ "$(jq 'if type == "array" then length else -1 end' "$csim_out/entries.json")" = 3 ] && csim_batch=$((csim_batch + 1))
  # entries 1 and 2: the single answer twice in a row in the batch's output, byte for byte, and
  # equal to it at batch.at
  csim_same=$(jq --slurpfile s "$csim_theirs" \
    'if type == "array" then [.[0:2][] | select(. == $s[0])] | length else 0 end' "$csim_out/entries.json")
  case "$csim_whole" in
    *"$csim_single,$csim_single,"*) csim_batch=$((csim_batch + csim_same)) ;;
    *) echo "acceptance: the batch does not hold the single answer of $csim_doc twice, byte for byte" >&2 ;;
  esac
  [ "$csim_same" = 2 ] || echo "acceptance: $csim_same of entries 1 and 2 at batch.at equal the single answer of $csim_doc" >&2
  if jq -e '.[2] | type == "object" and (.error | type) == "string"' "$csim_out/entries.json" > /dev/null 2>&1; then
    csim_batch=$((csim_batch + 1))
  else
    echo "acceptance: entry 3 at batch.at of the batch ($csim_broken, exit $(cat "$csim_out/batch.exit")) is no error" >&2
  fi
else
  echo "acceptance: no batch of $csim_doc and a broken architecture of cloudspec" >&2
fi
[ "$(yq '.tool.verbs.simulate.batch.limit' "$csim_manifest")" = 144 ] && csim_batch=$((csim_batch + 1))
row cloudspec simulate:batch "$csim_batch" 5 "batch of journeys.yaml twice and $csim_broken at batch.at: 3 entries, 2 byte-equal, 1 error; limit 144"

# --- a refused simulation ---
csim_refused=0
csim_minimal=architectures/minimal.yaml
if [ -f "$cloud/$csim_minimal" ]; then
  "$metaspec" score cloudspec --pack "$cloud" "$csim_minimal" --simulate --json > "$csim_out/minimal.json" 2> "$csim_out/minimal.log" || true
  if jq -e '.state == "refused" and ((.message // "") | test("load_unknown_journey"))' "$csim_out/minimal.json" > /dev/null 2>&1; then
    csim_refused=1
  else
    echo "acceptance: metaspec score cloudspec $csim_minimal --simulate: $(jq -c '{state, message}' "$csim_out/minimal.json" 2> /dev/null)" >&2
    head -n 5 "$csim_out/minimal.log" >&2
  fi
else
  echo "acceptance: cloudspec has no $csim_minimal" >&2
fi
row cloudspec simulate:refused "$csim_refused" 1 "score of $csim_minimal --simulate: state refused, load_unknown_journey in the message"

# --- a simulation that answers bad usage ---
# A manifest of this run, made from packs/cloudspec.yaml: another name, private, and the simulate
# args without `--seed` and its value. It is trusted in a state directory of its own, so the
# trust of packs/cloudspec.yaml in the run's state directory stays as it was.
csim_usage=0
csim_usage_manifest=$work/cloudspec-usage.yaml
csim_usage_state=$csim_out/usage-state
if yq '.pack = "acceptance-cloudspec-usage" | .visibility = "private"
    | (.tool.verbs.simulate.args | to_entries | map(select(.value == "--seed")) | .[0].key) as $i
    | del(.tool.verbs.simulate.args[$i + 1]) | del(.tool.verbs.simulate.args[$i])' \
    "$csim_manifest" > "$csim_usage_manifest" 2> "$csim_out/usage-manifest.log" \
  && [ "$(yq '.tool.verbs.simulate.args | contains(["--seed"])' "$csim_usage_manifest")" = false ]; then
  if [ -f "$cloud/$csim_doc" ]; then
    XDG_STATE_HOME=$csim_usage_state "$metaspec" trust --manifest "$csim_usage_manifest" --pack "$cloud" > /dev/null 2>&1 || true
    XDG_STATE_HOME=$csim_usage_state "$metaspec" score --manifest "$csim_usage_manifest" --pack "$cloud" "$csim_doc" --simulate --json \
      > "$csim_out/usage.json" 2> "$csim_out/usage.log" || true
  fi
else
  echo "acceptance: cannot drop --seed from the simulate args of a copy of packs/cloudspec.yaml" >&2
  head -n 5 "$csim_out/usage-manifest.log" >&2
fi
if [ -f "$csim_out/usage.json" ]; then
  if jq -e '.state == "failed" and ((.message // "") | test("--seed"))' "$csim_out/usage.json" > /dev/null 2>&1; then
    csim_usage=1
  else
    echo "acceptance: score of $csim_doc with the simulate args without --seed: $(jq -c '{state, message}' "$csim_out/usage.json" 2> /dev/null)" >&2
    head -n 5 "$csim_out/usage.log" >&2
  fi
fi
row cloudspec simulate:usage-failed "$csim_usage" 1 "simulate args without --seed: state failed, cloudspec's complaint about --seed as the message"
