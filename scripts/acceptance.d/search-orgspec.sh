# search-orgspec: the rows of `metaspec score` and `metaspec search` for orgspec, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, $metaspec, $work, $root and $org, and
# the trust file of the run that acceptance.sh exports as XDG_STATE_HOME, where the tool of
# orgspec is trusted for $org and built).
#
# For every example design of orgspec (organizations/*.yaml), `metaspec score orgspec --pack
# <orgspec-dir> organizations/<name>.yaml --json`; each row counts the designs that hold it,
# against the number of designs:
#
#   score:exit        the command exits 0 with state ran.
#   score:schema      the score is valid against schema/metaspec-score-1.schema.json and its
#                     findings against schema/metaspec-findings-1.schema.json, checked apart from
#                     metaspec with ajv (draft 2020-12) of web/ ("-" without `task web:install`).
#   score:valid       its valid equals the valid of `orgspec check --json` (at /0/valid).
#   score:gated       its gated equals the refusals and the violations with gate true of that
#                     answer.
#   score:directions  a KPI with a row in a catalogue of orgspec (every kpis.path of
#                     packs/orgspec.yaml, read with yq) carries the row's direction word mapped
#                     through kpis.directions of that manifest; a KPI id with no row carries none.
#                     The ids with no row are named on stderr.
#   score:named       the KPI $so_kpi carries a number and the direction word its row in the
#                     catalogue of the checkout writes (higher or lower), read as it stands and
#                     not through kpis.directions, so words mapped the wrong way round fail: the
#                     acceptance of story:search-orgspec. Before it, packs/orgspec.yaml read no
#                     KPI value.
#
# And one row of the KPI values: score:kpis, the KPI entries of all scores against the KPI
# values of all answers of `orgspec check --json` (at /0/kpis) whose ids `counts` of the manifest
# does not list.
#
# Then the search, on a copy: a pack directory of this run ($work/score/orgspec/search/pack)
# with the pack's blocks, its KPI catalogues, its types/ (the tool reads the types of its working
# directory) and its tool (copied: a program that resolves outside the pack is not run), and of
# the organizations only one: the first example in name order that marks no place, with the
# first numeric field of its first part that has one marked `{ value: N, vary: [N, N + 1] }`.
# Nothing is written to the checkout. A copy that cannot be made (a path of the manifest that is
# not inside the pack, a missing types/ or tool, a failed cp) or no example to mark runs no
# search: the search rows fail, with a message on stderr, and acceptance.sh goes on.
# `metaspec search orgspec --pack <copy> organizations/<name>.yaml --seed 1 --out <result>`:
#
#   search:exit       the command exits 0 and writes the result (1 of 1).
#   search:schema     the result is valid against schema/metaspec-result-1.schema.json, and the
#                     score of the baseline and of every variant against the score and findings
#                     schemas, with ajv ("-" without it). metaspec validates the result itself
#                     before it writes it.
#   search:variants   the variants scored with state ran, against the points of the space after
#                     the original (1).
#   search:named      the scores of the result (baseline and variants) in which $so_kpi carries
#                     a number and the direction word of its catalogue row, as score:named,
#                     against the scores of the baseline and the variants the space has (2).
#
# The scores are $work/score/orgspec/<name>.json, the answers of orgspec
# $work/score/orgspec/<name>.own.json, the result $work/score/orgspec/search/result.json.

# The KPI the acceptance names: a KPI the check of orgspec answers, with a row in its catalogue.
so_kpi=reporting_cycle

# so_schema <file> <score|result>: 1 when ajv of web/ finds the file valid (a result: also the
# score and findings of its baseline and variants; a score: also its findings), 0 when not, -
# when ajv is not installed
so_schema() {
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
const [schemas, file, kind] = process.argv.slice(1);
const value = read(file);
const errors = [];
const one = (name, v) => {
  const validate = ajv.getSchema(name) || ajv.addSchema(read(path.join(schemas, name)), name).getSchema(name);
  if (!validate(v)) errors.push(...validate.errors);
};
let scores = [value];
if (kind === "result") {
  one("metaspec-result-1.schema.json", value);
  scores = [value.baseline && value.baseline.score, ...(value.variants || []).map((v) => v.score)].filter((s) => s);
}
for (const s of scores) {
  one("metaspec-score-1.schema.json", s);
  if (s.findings !== undefined) one("metaspec-findings-1.schema.json", s.findings);
}
if (errors.length > 0) {
  console.error(JSON.stringify(errors));
  process.exit(1);
}' "$root/schema" "$1" "$2" 2> "$1.schema.log"; then
    echo 1
  else
    echo 0
  fi
}

so_manifest=$root/packs/orgspec.yaml
so_out=$work/score/orgspec
mkdir -p "$so_out"
yq -o=json '.kpis.directions // {"higher": [], "lower": []}' "$so_manifest" > "$so_out/words.json"
# The rows of every catalogue kpis.path names (one path or a list) as one JSON catalogue; one that
# cannot be read gives no row: its KPIs then have no row and score:directions and score:named
# fail, with this message.
yq -r '[.kpis.path // []] | flatten | .[]' "$so_manifest" > "$so_out/catalogues.txt"
echo '[]' > "$so_out/rows.json"
while IFS= read -r so_catalogue; do
  if yq -o=json '.' "$org/$so_catalogue" > "$so_out/one.json" 2> "$so_out/catalogue.log" \
    && jq -e 'type == "object"' "$so_out/one.json" > /dev/null 2>&1; then
    jq -s '.[0] + [.[1].kpis[]?]' "$so_out/rows.json" "$so_out/one.json" > "$so_out/rows.tmp"
    mv "$so_out/rows.tmp" "$so_out/rows.json"
  else
    echo "acceptance: the KPI catalogue $so_catalogue of orgspec cannot be read; its KPIs have no row:" >&2
    head -n 5 "$so_out/catalogue.log" >&2
  fi
done < "$so_out/catalogues.txt"
jq '{kpis: .}' "$so_out/rows.json" > "$so_out/catalogue.json"
# The ids the tools answer that are no KPI (`counts`): no score holds them.
yq -o=json '.counts // []' "$so_manifest" > "$so_out/counts.json"
# KPI id -> higher, lower or none: the row's direction word in the lists of the manifest
jq --slurpfile w "$so_out/words.json" '
  [.kpis[]? | .direction as $d | {
    key: (.id | tostring),
    value: (if any($w[0].higher[]; . == $d) then "higher"
            elif any($w[0].lower[]; . == $d) then "lower"
            else "none" end)
  }] | from_entries' "$so_out/catalogue.json" > "$so_out/directions.json"

# The direction word the catalogue row of $so_kpi writes, read from the checkout as it stands,
# not through kpis.directions: words mapped the wrong way round in the manifest fail the named
# rows. Empty when the catalogue has no row of it, or a word that is neither higher nor lower.
so_word=$(jq -r --arg id "$so_kpi" \
  '[.kpis[]? | select(.id == $id) | .direction | select(. == "higher" or . == "lower")] | .[0] // ""' \
  "$so_out/catalogue.json" 2> /dev/null || true)
if [ -z "$so_word" ]; then
  echo "acceptance: the catalogue of orgspec has no row of $so_kpi with direction higher or lower" >&2
fi

# so_named <score>: 1 when the KPI $so_kpi of the score carries the direction its catalogue row
# writes ($so_word) and a number
so_named() {
  jq --arg id "$so_kpi" --arg word "$so_word" \
    '[.kpis[]? | select(.id == $id and $word != "" and .direction == $word and (.value | type) == "number")] | length' "$1"
}

so_n=0 so_exit=0 so_schema_ok=0 so_no_ajv=0 so_valid=0 so_gated=0 so_dirs=0 so_named_ok=0 so_mine=0 so_own=0
: > "$so_out/unlisted.txt"
for so_file in "$org"/organizations/*.yaml; do
  [ -f "$so_file" ] || continue
  so_name=$(basename "$so_file" .yaml)
  so_doc=organizations/$so_name.yaml
  so_score=$so_out/$so_name.json
  so_theirs=$so_out/$so_name.own.json
  so_n=$((so_n + 1))
  (cd "$org" && target/debug/orgspec check --json "$so_doc") > "$so_theirs" 2> "$so_theirs.log" || true
  # An answer that is no list holding an object counts 0 KPI values and holds no row of this
  # design: the rows fail, with this message.
  if jq -e 'type == "array" and (.[0] | type) == "object"' "$so_theirs" > /dev/null 2>&1; then
    so_answered=1
    so_own=$((so_own + $(jq --slurpfile c "$so_out/counts.json" \
      '(.[0].kpis // {}) | if type == "object" then [keys[] | select(. as $id | $c[0] | index([$id]) | not)] | length else 0 end' "$so_theirs")))
  else
    so_answered=0
    echo "acceptance: orgspec check --json $so_doc printed no list of one answer; 0 KPI values:" >&2
    head -n 5 "$so_theirs.log" >&2
  fi
  so_code=0
  "$metaspec" score orgspec --pack "$org" "$so_doc" --json > "$so_score" 2> "$so_out/$so_name.log" || so_code=$?
  if [ "$so_code" != 0 ] || [ "$(jq -r .state "$so_score" 2> /dev/null)" != ran ]; then
    echo "acceptance: metaspec score orgspec $so_doc: exit $so_code" >&2
    cat "$so_score" "$so_out/$so_name.log" >&2
    continue
  fi
  so_exit=$((so_exit + 1))
  case "$(so_schema "$so_score" score)" in
    1) so_schema_ok=$((so_schema_ok + 1)) ;;
    -) so_no_ajv=1 ;;
    *) echo "acceptance: the score of $so_doc does not follow its schema:" >&2; cat "$so_score.schema.log" >&2 ;;
  esac
  if [ "$so_answered" = 1 ]; then
    if [ "$(jq .valid "$so_score")" = "$(jq '.[0].valid' "$so_theirs")" ]; then
      so_valid=$((so_valid + 1))
    else
      echo "acceptance: valid of $so_doc: score $(jq .valid "$so_score"), orgspec $(jq '.[0].valid' "$so_theirs")" >&2
    fi
    so_want=$(jq '[(.[0].refusals[]?), (.[0].violations[]? | select(.gate == true))] | length' "$so_theirs")
    if [ "$(jq .gated "$so_score")" = "$so_want" ]; then
      so_gated=$((so_gated + 1))
    else
      echo "acceptance: gated findings of $so_doc: score $(jq .gated "$so_score"), orgspec $so_want" >&2
    fi
  fi
  so_mine=$((so_mine + $(jq '.kpis | length' "$so_score")))
  so_bad=$(jq -r --slurpfile d "$so_out/directions.json" \
    '[.kpis[] | select(.direction != ($d[0][.id] // "none"))
     | "\(.id)=\(.direction) (catalogue: \($d[0][.id] // "no row"))"] | join(", ")' "$so_score")
  if [ -z "$so_bad" ]; then
    so_dirs=$((so_dirs + 1))
  else
    echo "acceptance: directions of $so_doc: $so_bad" >&2
  fi
  jq -r --slurpfile d "$so_out/directions.json" '.kpis[] | select($d[0][.id] == null) | .id' "$so_score" >> "$so_out/unlisted.txt"
  if [ "$(so_named "$so_score")" = 1 ]; then
    so_named_ok=$((so_named_ok + 1))
  else
    echo "acceptance: the score of $so_doc has no KPI $so_kpi with the direction of its catalogue row (${so_word:-none}) and a number" >&2
  fi
done
so_unlisted=$(sort -u "$so_out/unlisted.txt" | tr '\n' ' ')
if [ -n "$so_unlisted" ]; then
  echo "acceptance: orgspec KPI ids with no row in its catalogue (direction none): $so_unlisted" >&2
fi

row orgspec score:exit "$so_exit" "$so_n" "metaspec score --json: exit 0, state ran"
if [ "$so_no_ajv" = 1 ]; then so_schema_ok=-; fi
row orgspec score:schema "$so_schema_ok" "$so_n" "ajv: schema/metaspec-score-1.schema.json"
row orgspec score:valid "$so_valid" "$so_n" "valid of orgspec check --json"
row orgspec score:gated "$so_gated" "$so_n" "refusals and violations with gate true of orgspec check --json"
row orgspec score:directions "$so_dirs" "$so_n" "the catalogue row's word through kpis.directions, none without a row"
row orgspec score:named "$so_named_ok" "$so_n" "$so_kpi: the direction its catalogue row writes, and a number"
row orgspec score:kpis "$so_mine" "$so_own" "kpis of orgspec check --json"


# --- the search, on a marked copy ---
sr_out=$work/score/orgspec/search
sr_pack=$sr_out/pack
sr_exit=0 sr_schema=0 sr_ran=0 sr_points=1 sr_named=0 sr_ready=1
# sr_fail <message>: the copy cannot be made; no search runs and its rows fail, with the message
sr_fail() {
  echo "acceptance: the search copy of orgspec: $1; no search" >&2
  sr_ready=0
}
# sr_inside <path>: a relative path that stays inside the pack (not absolute, no .. part)
sr_inside() {
  case "$1" in
    '' | /* | .. | ../* | */../* | */..) return 1 ;;
  esac
  return 0
}
# sr_copy <what> <path>: copies <path> of the checkout to the same path in the copy; a path that
# is not inside the pack, or a copy that fails, fails the search rows with a message
sr_copy() {
  [ "$sr_ready" = 1 ] || return 0
  if ! sr_inside "$2"; then
    sr_fail "$1 '$2' is no path inside the pack"
  elif ! { mkdir -p "$(dirname -- "$sr_pack/$2")" && cp -R "$org/$2" "$sr_pack/$2"; } 2> "$sr_out/copy.log"; then
    sr_fail "$1 '$2' cannot be copied: $(head -n 1 "$sr_out/copy.log")"
  fi
}
rm -rf "$sr_out"
mkdir -p "$sr_pack/organizations" || sr_fail "the directory $sr_pack cannot be made"
sr_blocks=$(yq -r '.blocks.path // ""' "$so_manifest" 2> /dev/null || true)
sr_tool=$(yq -r '.tool.run[0] // ""' "$so_manifest" 2> /dev/null || true)
sr_copy "the blocks" "$sr_blocks"
while IFS= read -r sr_catalogue; do
  sr_copy "the KPI catalogue" "$sr_catalogue"
done < "$so_out/catalogues.txt"
sr_copy "the types (the tool reads types/ of its working directory)" types
case "$sr_tool" in
  '') sr_fail "packs/orgspec.yaml names no tool" ;;
  */*) sr_copy "the tool" "$sr_tool" ;;
esac

# The first example that marks no place, and the first numeric field of its first part that has
# one: ["<part>", "<field>", <value>].
sr_doc= sr_place=null
for sr_file in "$org"/organizations/*.yaml; do
  [ "$sr_ready" = 1 ] || break
  [ -f "$sr_file" ] || continue
  grep -q 'vary:' "$sr_file" && continue
  sr_place=$(yq -o=json '.' "$sr_file" 2> /dev/null | jq -c \
    '[.parts // {} | to_entries[] | .key as $p | .value | objects | to_entries[]
      | select(.value | type == "number") | [$p, .key, .value]] | .[0]' 2> /dev/null || true)
  [ -n "$sr_place" ] || sr_place=null
  if [ "$sr_place" != null ]; then
    sr_doc=organizations/$(basename "$sr_file")
    break
  fi
done
if [ "$sr_ready" = 1 ] && [ -z "$sr_doc" ]; then
  sr_fail "orgspec has no example that marks no place and has a numeric field of a part"
fi

if [ "$sr_ready" = 1 ]; then
  sr_part=$(echo "$sr_place" | jq -r '.[0]')
  sr_field=$(echo "$sr_place" | jq -r '.[1]')
  sr_value=$(echo "$sr_place" | jq -r '.[2]')
  if ! P=$sr_part F=$sr_field V=$sr_value yq '.parts[strenv(P)][strenv(F)] = {"value": (strenv(V) | from_yaml), "vary": [(strenv(V) | from_yaml), (strenv(V) | from_yaml) + 1]}' \
    "$org/$sr_doc" > "$sr_pack/$sr_doc" 2> "$sr_out/mark.log"; then
    sr_fail "$sr_doc cannot be marked: $(head -n 1 "$sr_out/mark.log")"
  fi
fi

if [ "$sr_ready" = 1 ]; then
  echo "acceptance: orgspec search on $sr_doc, $sr_part.$sr_field marked { value: $sr_value, vary: [$sr_value, $sr_value + 1] }" >&2
  "$metaspec" trust orgspec --pack "$sr_pack" > /dev/null 2>&1 || true
  sr_code=0
  "$metaspec" search orgspec --pack "$sr_pack" "$sr_doc" --seed 1 --out "$sr_out/result.json" > "$sr_out/search.log" 2>&1 || sr_code=$?
  if [ "$sr_code" = 0 ] && jq -e '.format' "$sr_out/result.json" > /dev/null 2>&1; then
    sr_exit=1
    case "$(so_schema "$sr_out/result.json" result)" in
      1) sr_schema=1 ;;
      -) sr_schema=- ;;
      *) echo "acceptance: the search result of orgspec does not follow its schema:" >&2; cat "$sr_out/result.json.schema.log" >&2 ;;
    esac
    sr_ran=$(jq '[.variants[]? | select(.score.state == "ran")] | length' "$sr_out/result.json")
    jq -c '.baseline.score // empty, .variants[]?.score' "$sr_out/result.json" > "$sr_out/scores.jsonl"
    sr_named=$(jq -s --arg id "$so_kpi" --arg word "$so_word" \
      '[.[] | select(any(.kpis[]?; .id == $id and $word != "" and .direction == $word and (.value | type) == "number"))] | length' \
      "$sr_out/scores.jsonl")
  else
    echo "acceptance: metaspec search orgspec $sr_doc: exit $sr_code" >&2
    cat "$sr_out/search.log" >&2
  fi
fi

row orgspec search:exit "$sr_exit" 1 "metaspec search --seed 1 on a marked copy: exit 0, a result"
row orgspec search:schema "$sr_schema" 1 "ajv: schema/metaspec-result-1.schema.json, its scores and findings"
row orgspec search:variants "$sr_ran" "$sr_points" "variants with state ran: the points of the space after the original"
row orgspec search:named "$sr_named" "$((sr_points + 1))" "$so_kpi in the scores of the result: the direction its catalogue row writes, and a number"
