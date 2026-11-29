# search-simulate: the rows of `metaspec score --simulate`, sourced by scripts/acceptance.sh after
# its wave rows (it uses row, $metaspec, $work, $root and $agentic, and the trust file of the run
# that acceptance.sh exports as XDG_STATE_HOME, where the tool of agenticspec is trusted and
# built). The simulate adapter of packs/agenticspec.yaml runs `agenticspec sim score` (agenticspec
# main d34ea91 or later).
#
# For the first architecture of agenticspec (architectures/*.yaml, in name order), `metaspec score
# agenticspec --pack <agenticspec-dir> architectures/<name>.yaml --simulate --json`, and the
# answer of the simulate adapter's own command, run apart from metaspec:
#
#   simulate:exit      the command exits 0 with state ran (1 of 1).
#   simulate:numbers   the KPI entries with source simulate whose value is a number, against the
#                      KPI values of the answer at /kpis.
#   simulate:unlisted  the KPI entries with source simulate and no row in the catalogue of
#                      agenticspec (the kpis.path of packs/agenticspec.yaml, read with yq), against
#                      the ids of the answer that the catalogue does not list: such an id is
#                      reported with direction none, not refused. The ids are named on stderr.
#
# The score is $work/simulate/<name>.json, the answer of agenticspec $work/simulate/<name>.own.json.

sm_manifest=$root/packs/agenticspec.yaml
sm_out=$work/simulate
mkdir -p "$sm_out"
sm_catalogue=$(yq -r '.kpis.path // ""' "$sm_manifest")
if ! yq -o=json '.' "$agentic/$sm_catalogue" > "$sm_out/catalogue.json" 2> "$sm_out/listed.log" \
  || ! jq '[.kpis[]?.id | tostring]' "$sm_out/catalogue.json" > "$sm_out/listed.json" 2>> "$sm_out/listed.log"; then
  echo "acceptance: the KPI catalogue $sm_catalogue of agenticspec cannot be read; no KPI is listed:" >&2
  head -n 5 "$sm_out/listed.log" >&2
  echo '[]' > "$sm_out/listed.json"
fi
# The argv of the adapter: tool.run, then tool.verbs.simulate.args; the document is appended.
yq -o=json '(.tool.run + .tool.verbs.simulate.args)' "$sm_manifest" > "$sm_out/argv.json"

sm_file=
for sm_one in "$agentic"/architectures/*.yaml; do
  [ -f "$sm_one" ] && { sm_file=$sm_one; break; }
done
sm_exit=0 sm_numbers=0 sm_own=0 sm_unlisted=0 sm_own_unlisted=0
if [ -n "$sm_file" ]; then
  sm_name=$(basename "$sm_file" .yaml)
  sm_doc=architectures/$sm_name.yaml
  sm_score=$sm_out/$sm_name.json
  sm_theirs=$sm_out/$sm_name.own.json
  # The adapter's command as metaspec runs it: in the pack directory, stdin closed.
  (
    cd "$agentic" || exit 1
    jq -r '.[]' "$sm_out/argv.json" > "$sm_out/argv.txt"
    set --
    while IFS= read -r sm_arg; do set -- "$@" "$sm_arg"; done < "$sm_out/argv.txt"
    "$@" "$sm_doc" < /dev/null
  ) > "$sm_theirs" 2> "$sm_theirs.log" || true
  if jq -e '(.kpis // null) | type == "object"' "$sm_theirs" > /dev/null 2>&1; then
    sm_own=$(jq '.kpis | length' "$sm_theirs")
    sm_own_unlisted=$(jq --slurpfile l "$sm_out/listed.json" '[.kpis | keys[] | select(. as $id | $l[0] | index([$id]) | not)] | length' "$sm_theirs")
  else
    echo "acceptance: the simulate command of packs/agenticspec.yaml on $sm_doc printed no KPI mapping at /kpis:" >&2
    head -n 5 "$sm_theirs" "$sm_theirs.log" >&2
  fi
  sm_code=0
  "$metaspec" score agenticspec --pack "$agentic" "$sm_doc" --simulate --json > "$sm_score" 2> "$sm_out/$sm_name.log" || sm_code=$?
  if [ "$sm_code" = 0 ] && [ "$(jq -r .state "$sm_score" 2> /dev/null)" = ran ]; then
    sm_exit=1
    sm_numbers=$(jq '[.kpis[] | select(.source == "simulate" and (.value | type) == "number")] | length' "$sm_score")
    sm_unlisted=$(jq --slurpfile l "$sm_out/listed.json" '[.kpis[] | select(.source == "simulate") | .id | select(. as $id | $l[0] | index([$id]) | not)] | length' "$sm_score")
    sm_names=$(jq -r --slurpfile l "$sm_out/listed.json" '[.kpis[] | select(.source == "simulate") | .id | select(. as $id | $l[0] | index([$id]) | not)] | join(", ")' "$sm_score")
    if [ -n "$sm_names" ]; then
      echo "acceptance: simulated KPI ids of $sm_doc the catalogue does not list (direction none): $sm_names" >&2
    fi
  else
    echo "acceptance: metaspec score agenticspec $sm_doc --simulate: exit $sm_code" >&2
    cat "$sm_score" "$sm_out/$sm_name.log" >&2
  fi
else
  echo "acceptance: agenticspec has no architecture to simulate" >&2
fi

row agenticspec simulate:exit "$sm_exit" 1 "metaspec score --simulate --json: exit 0, state ran"
row agenticspec simulate:numbers "$sm_numbers" "$sm_own" "kpis of the simulate command of packs/agenticspec.yaml"
row agenticspec simulate:unlisted "$sm_unlisted" "$sm_own_unlisted" "ids of that answer not in the catalogue: direction none, reported"
