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
#   simulate:exit        the command exits 0 with state ran (1 of 1).
#   simulate:numbers     the KPI entries with source simulate whose value is a number, against the
#                        KPI values of the answer at /kpis that the manifest's `counts` does not
#                        list.
#   simulate:unlisted    the KPI entries with source simulate whose id is in no catalogue of
#                        agenticspec (every kpis.path of packs/agenticspec.yaml, read with yq) and
#                        not in its `counts`, against the ids of the answer in neither: such an id
#                        is reported with direction none, not refused. The ids are named on stderr.
#   simulate:counts      the score holds no id of `counts`, and `counts` of
#                        packs/agenticspec.yaml equals the ids of the pack's kpis/counts.yaml, as
#                        sets with no id repeated (2 of 2).
#   simulate:directions  the KPIs false_completions_shipped and merge_conflicts of the pack's second
#                        catalogue carry direction lower in the score (2 of 2).
#
# The score is $work/simulate/<name>.json, the answer of agenticspec $work/simulate/<name>.own.json.

sm_manifest=$root/packs/agenticspec.yaml
sm_out=$work/simulate
mkdir -p "$sm_out"
# The ids of every catalogue kpis.path names, one path or a list; a catalogue that cannot be read
# lists no KPI, with a message.
yq -r '[.kpis.path // []] | flatten | .[]' "$sm_manifest" > "$sm_out/catalogues.txt"
: > "$sm_out/listed.txt"
while IFS= read -r sm_catalogue; do
  if ! yq -o=json '.' "$agentic/$sm_catalogue" > "$sm_out/catalogue.json" 2> "$sm_out/listed.log" \
    || ! jq -r '.kpis[]?.id | tostring' "$sm_out/catalogue.json" >> "$sm_out/listed.txt" 2>> "$sm_out/listed.log"; then
    echo "acceptance: the KPI catalogue $sm_catalogue of agenticspec cannot be read; it lists no KPI:" >&2
    head -n 5 "$sm_out/listed.log" >&2
  fi
done < "$sm_out/catalogues.txt"
jq -R . "$sm_out/listed.txt" | jq -s . > "$sm_out/listed.json"
# The ids of `counts`, and the ids the pack's own kpis/counts.yaml lists.
yq -o=json '.counts // []' "$sm_manifest" > "$sm_out/counts.json"
if ! yq -o=json '.' "$agentic/kpis/counts.yaml" > "$sm_out/own-counts.yaml.json" 2> "$sm_out/own-counts.log" \
  || ! jq '[.counts[]?.id | tostring]' "$sm_out/own-counts.yaml.json" > "$sm_out/own-counts.json" 2>> "$sm_out/own-counts.log"; then
  echo "acceptance: kpis/counts.yaml of agenticspec cannot be read:" >&2
  head -n 5 "$sm_out/own-counts.log" >&2
  echo '[]' > "$sm_out/own-counts.json"
fi
# Neither a KPI nor a count: the ids of both lists.
jq -s 'add' "$sm_out/listed.json" "$sm_out/counts.json" > "$sm_out/known.json"
# The argv of the adapter: tool.run, then tool.verbs.simulate.args; the document is appended.
yq -o=json '(.tool.run + .tool.verbs.simulate.args)' "$sm_manifest" > "$sm_out/argv.json"

sm_file=
for sm_one in "$agentic"/architectures/*.yaml; do
  [ -f "$sm_one" ] && { sm_file=$sm_one; break; }
done
sm_exit=0 sm_numbers=0 sm_own=0 sm_unlisted=0 sm_own_unlisted=0 sm_no_count=0 sm_directed=0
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
    sm_own=$(jq --slurpfile c "$sm_out/counts.json" '[.kpis | keys[] | select(. as $id | $c[0] | index([$id]) | not)] | length' "$sm_theirs")
    sm_own_unlisted=$(jq --slurpfile l "$sm_out/known.json" '[.kpis | keys[] | select(. as $id | $l[0] | index([$id]) | not)] | length' "$sm_theirs")
  else
    echo "acceptance: the simulate command of packs/agenticspec.yaml on $sm_doc printed no KPI mapping at /kpis:" >&2
    head -n 5 "$sm_theirs" "$sm_theirs.log" >&2
  fi
  sm_code=0
  "$metaspec" score agenticspec --pack "$agentic" "$sm_doc" --simulate --json > "$sm_score" 2> "$sm_out/$sm_name.log" || sm_code=$?
  if [ "$sm_code" = 0 ] && [ "$(jq -r .state "$sm_score" 2> /dev/null)" = ran ]; then
    sm_exit=1
    sm_numbers=$(jq '[.kpis[] | select(.source == "simulate" and (.value | type) == "number")] | length' "$sm_score")
    sm_unlisted=$(jq --slurpfile l "$sm_out/known.json" '[.kpis[] | select(.source == "simulate") | .id | select(. as $id | $l[0] | index([$id]) | not)] | length' "$sm_score")
    sm_names=$(jq -r --slurpfile l "$sm_out/known.json" '[.kpis[] | select(.source == "simulate") | .id | select(. as $id | $l[0] | index([$id]) | not)] | join(", ")' "$sm_score")
    if [ -n "$sm_names" ]; then
      echo "acceptance: simulated KPI ids of $sm_doc in no catalogue and not in counts (direction none): $sm_names" >&2
    fi
    sm_held=$(jq -r --slurpfile c "$sm_out/counts.json" '[.kpis[] | .id | select(. as $id | $c[0] | index([$id]))] | join(", ")' "$sm_score")
    if [ -z "$sm_held" ]; then
      sm_no_count=1
    else
      echo "acceptance: the score of $sm_doc holds ids of counts: $sm_held" >&2
    fi
    sm_directed=$(jq '[.kpis[] | select((.id == "false_completions_shipped" or .id == "merge_conflicts") and .direction == "lower")] | length' "$sm_score")
    if [ "$sm_directed" != 2 ]; then
      echo "acceptance: false_completions_shipped and merge_conflicts of $sm_doc: $(jq -c '[.kpis[] | select(.id == "false_completions_shipped" or .id == "merge_conflicts") | {id, direction}]' "$sm_score")" >&2
    fi
  else
    echo "acceptance: metaspec score agenticspec $sm_doc --simulate: exit $sm_code" >&2
    cat "$sm_score" "$sm_out/$sm_name.log" >&2
  fi
else
  echo "acceptance: agenticspec has no architecture to simulate" >&2
fi

if jq -e -n --slurpfile a "$sm_out/counts.json" --slurpfile b "$sm_out/own-counts.json" \
  '($a[0] | length) > 0 and ($a[0] | sort) == ($b[0] | sort) and ($a[0] | unique | length) == ($a[0] | length)' > /dev/null; then
  sm_same=1
else
  sm_same=0
  echo "acceptance: counts of packs/agenticspec.yaml $(jq -c . "$sm_out/counts.json"), kpis/counts.yaml of agenticspec $(jq -c . "$sm_out/own-counts.json")" >&2
fi

row agenticspec simulate:exit "$sm_exit" 1 "metaspec score --simulate --json: exit 0, state ran"
row agenticspec simulate:numbers "$sm_numbers" "$sm_own" "kpis of the simulate command of packs/agenticspec.yaml, counts left out"
row agenticspec simulate:unlisted "$sm_unlisted" "$sm_own_unlisted" "ids of that answer in no catalogue and not in counts: direction none, reported"
row agenticspec simulate:counts "$((sm_no_count + sm_same))" 2 "no id of counts in the score; counts equal to kpis/counts.yaml"
row agenticspec simulate:directions "$sm_directed" 2 "false_completions_shipped and merge_conflicts: lower"
