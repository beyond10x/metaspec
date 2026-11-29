# search-score: the rows of `metaspec score`, sourced by scripts/acceptance.sh after its wave rows
# (it uses row, $metaspec, $work, $root and $agentic, and the trust file of the run that
# acceptance.sh exports as XDG_STATE_HOME, where the tool of agenticspec is trusted and built).
#
# For every architecture of agenticspec (architectures/*.yaml), `metaspec score agenticspec
# --pack <agenticspec-dir> architectures/<name>.yaml --json`; each row counts the architectures
# that hold it, against the number of architectures:
#
#   score:exit        the command exits 0 with state ran.
#   score:schema      the score is valid against schema/metaspec-score-1.schema.json and its
#                     findings against schema/metaspec-findings-1.schema.json, checked apart from
#                     metaspec with ajv (draft 2020-12) of web/ (needs `task web:install`; "-"
#                     without it).
#   score:valid       its valid equals the valid of `agenticspec sim check --json`.
#   score:gated       its gated equals the number of violations of that answer with gate true.
#   score:directions  every KPI value carries higher or lower, and it is the direction of its row
#                     in a catalogue of agenticspec (every kpis.path of packs/agenticspec.yaml,
#                     read with yq), the row's word mapped through kpis.directions of that manifest.
#
# And one row of the KPI values: score:kpis, the KPI entries of all scores against the KPI
# values of all answers of `agenticspec sim check --json` whose ids `counts` of the manifest does
# not list.
#
# The scores are $work/score/<name>.json, the answers of agenticspec $work/score/<name>.own.json.

# ss_schema <score>: 1 when ajv of web/ finds the score (and its findings) valid, 0 when not, -
# when ajv is not installed
ss_schema() {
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

ss_manifest=$root/packs/agenticspec.yaml
ss_out=$work/score
mkdir -p "$ss_out"
yq -o=json '.kpis.directions // {"higher": [], "lower": []}' "$ss_manifest" > "$ss_out/words.json"
# The rows of every catalogue kpis.path names (one path or a list) as one JSON catalogue; one that
# cannot be read gives no row: its KPIs then have no row and score:directions fails, with this
# message.
yq -r '[.kpis.path // []] | flatten | .[]' "$ss_manifest" > "$ss_out/catalogues.txt"
echo '[]' > "$ss_out/rows.json"
while IFS= read -r ss_catalogue; do
  if yq -o=json '.' "$agentic/$ss_catalogue" > "$ss_out/one.json" 2> "$ss_out/catalogue.log" \
    && jq -e 'type == "object"' "$ss_out/one.json" > /dev/null 2>&1; then
    jq -s '.[0] + [.[1].kpis[]?]' "$ss_out/rows.json" "$ss_out/one.json" > "$ss_out/rows.tmp"
    mv "$ss_out/rows.tmp" "$ss_out/rows.json"
  else
    echo "acceptance: the KPI catalogue $ss_catalogue of agenticspec cannot be read; its KPIs have no row:" >&2
    head -n 5 "$ss_out/catalogue.log" >&2
  fi
done < "$ss_out/catalogues.txt"
jq '{kpis: .}' "$ss_out/rows.json" > "$ss_out/catalogue.json"
# The ids the tools answer that are no KPI (`counts`): no score holds them.
yq -o=json '.counts // []' "$ss_manifest" > "$ss_out/counts.json"
# KPI id -> higher, lower or none: the row's direction word in the lists of the manifest
jq --slurpfile w "$ss_out/words.json" '
  [.kpis[]? | .direction as $d | {
    key: (.id | tostring),
    value: (if any($w[0].higher[]; . == $d) then "higher"
            elif any($w[0].lower[]; . == $d) then "lower"
            else "none" end)
  }] | from_entries' "$ss_out/catalogue.json" > "$ss_out/directions.json"

ss_n=0 ss_exit=0 ss_schema_ok=0 ss_no_ajv=0 ss_valid=0 ss_gated=0 ss_dirs=0 ss_mine=0 ss_own=0
for ss_file in "$agentic"/architectures/*.yaml; do
  [ -f "$ss_file" ] || continue
  ss_name=$(basename "$ss_file" .yaml)
  ss_doc=architectures/$ss_name.yaml
  ss_score=$ss_out/$ss_name.json
  ss_theirs=$ss_out/$ss_name.own.json
  ss_n=$((ss_n + 1))
  (cd "$agentic" && target/debug/agenticspec sim check --json "$ss_doc") > "$ss_theirs" 2> "$ss_theirs.log" || true
  # An answer that is no JSON object (an empty one, an export without `sim`) counts 0 KPI values
  # and holds no row of this architecture: the rows fail, with this message.
  if jq -e 'type == "object"' "$ss_theirs" > /dev/null 2>&1; then
    ss_answered=1
    ss_own=$((ss_own + $(jq --slurpfile c "$ss_out/counts.json" \
      '(.kpis // {}) | if type == "object" then [keys[] | select(. as $id | $c[0] | index([$id]) | not)] | length else 0 end' "$ss_theirs")))
  else
    ss_answered=0
    echo "acceptance: agenticspec sim check --json $ss_doc printed no JSON object; 0 KPI values:" >&2
    head -n 5 "$ss_theirs.log" >&2
  fi
  ss_code=0
  "$metaspec" score agenticspec --pack "$agentic" "$ss_doc" --json > "$ss_score" 2> "$ss_out/$ss_name.log" || ss_code=$?
  if [ "$ss_code" != 0 ] || [ "$(jq -r .state "$ss_score" 2> /dev/null)" != ran ]; then
    echo "acceptance: metaspec score agenticspec $ss_doc: exit $ss_code" >&2
    cat "$ss_score" "$ss_out/$ss_name.log" >&2
    continue
  fi
  ss_exit=$((ss_exit + 1))
  case "$(ss_schema "$ss_score")" in
    1) ss_schema_ok=$((ss_schema_ok + 1)) ;;
    -) ss_no_ajv=1 ;;
    *) echo "acceptance: the score of $ss_doc does not follow its schema:" >&2; cat "$ss_score.schema.log" >&2 ;;
  esac
  if [ "$ss_answered" = 1 ]; then
    if [ "$(jq .valid "$ss_score")" = "$(jq .valid "$ss_theirs")" ]; then
      ss_valid=$((ss_valid + 1))
    else
      echo "acceptance: valid of $ss_doc: score $(jq .valid "$ss_score"), agenticspec $(jq .valid "$ss_theirs")" >&2
    fi
    ss_want=$(jq '[.violations[]? | select(.gate == true)] | length' "$ss_theirs")
    if [ "$(jq .gated "$ss_score")" = "$ss_want" ]; then
      ss_gated=$((ss_gated + 1))
    else
      echo "acceptance: gated findings of $ss_doc: score $(jq .gated "$ss_score"), agenticspec $ss_want" >&2
    fi
  fi
  ss_mine=$((ss_mine + $(jq '.kpis | length' "$ss_score")))
  ss_bad=$(jq -r --slurpfile d "$ss_out/directions.json" \
    '[.kpis[] | select(((.direction == "higher" or .direction == "lower") and .direction == $d[0][.id]) | not)
     | "\(.id)=\(.direction) (catalogue: \($d[0][.id] // "no row"))"] | join(", ")' "$ss_score")
  if [ -z "$ss_bad" ]; then
    ss_dirs=$((ss_dirs + 1))
  else
    echo "acceptance: directions of $ss_doc: $ss_bad" >&2
  fi
done

row agenticspec score:exit "$ss_exit" "$ss_n" "metaspec score --json: exit 0, state ran"
if [ "$ss_no_ajv" = 1 ]; then ss_schema_ok=-; fi
row agenticspec score:schema "$ss_schema_ok" "$ss_n" "ajv: schema/metaspec-score-1.schema.json"
row agenticspec score:valid "$ss_valid" "$ss_n" "valid of agenticspec sim check --json"
row agenticspec score:gated "$ss_gated" "$ss_n" "violations with gate true of agenticspec sim check --json"
row agenticspec score:directions "$ss_dirs" "$ss_n" "higher or lower, the catalogue row's word through kpis.directions"
row agenticspec score:kpis "$ss_mine" "$ss_own" "kpis of agenticspec sim check --json"
