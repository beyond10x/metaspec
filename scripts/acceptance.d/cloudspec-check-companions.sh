# cloudspec-check-companions: the rows of cloudspec's check with the documents beside an
# architecture, sourced by scripts/acceptance.sh after its wave rows (it uses row, documents,
# page_data, cloud_check, $metaspec, $work, $root and $cloud, the pages of cloudspec under
# $work/pages-cloudspec, the lists $work/cloud-architectures and $work/cloud-broken, and the trust
# file of the run that acceptance.sh exports as XDG_STATE_HOME, where the tool of cloudspec is
# trusted and built).
#
# The check adapter of packs/cloudspec.yaml runs `cloudspec check --json --batch --binding-beside`
# (each architecture with the binding beside it, `<name>.binding.yaml`, when there is one) and
# reads the answer's `not_run` (the rules that read a binding, not run without one) as findings
# that do not gate. Its class broken-load-profile (architectures/broken/*.load.yaml, records/1)
# is checked with the arguments `classes` names for it: against one architecture with `--load`.
#
#   broken:valid           the broken architectures whose page says valid, by name, against those
#                          `cloudspec check --json --batch --binding-beside` answers valid.
#   broken:valid-count     how many: the same two lists counted.
#   broken:binding         the broken architectures with a binding beside them whose page says
#                          not valid, against the number of such architectures.
#   broken-load:documents  the documents of the class broken-load-profile of `metaspec pack
#                          check`, against the files architectures/broken/*.load.yaml.
#   broken-load:named      the profiles whose architecture (the one each names in its summary,
#                          "Checked with <architecture>.") is the one the arguments of the class
#                          name in packs/cloudspec.yaml.
#   broken-load:refused    `metaspec score cloudspec <profile> --json` ran and says not valid,
#                          against the profiles `cloudspec check --json --load <profile>
#                          <architecture it names>` refuses.
#   broken-load:rules      the gated rules of that score equal the rules of the violations of
#                          cloudspec's own answer, per profile.
#   not-run:score          for every architecture of architectures/*.yaml that cloudspec answers
#                          valid with rules in `not_run`, `metaspec score cloudspec <it> --json`
#                          is valid and lists each of them as a finding that does not gate.
#
# The scores and answers are under $work/companions/.

cc_out=$work/companions
mkdir -p "$cc_out"
# cc_answer <file> <out>: cloudspec's answer for one architecture as the check adapter runs it,
# the list of its one entry (cloud_check of scripts/acceptance.sh)
cc_answer() {
  (cd "$cloud" && cloud_check "$1") > "$2"
}

# --- broken architectures ---
: > "$cc_out/broken-mine.txt"
: > "$cc_out/broken-theirs.txt"
cc_binding=0 cc_binding_refused=0
while IFS= read -r cc_f; do
  [ -n "$cc_f" ] || continue
  cc_stem=$(basename "$cc_f" .yaml)
  cc_page=$work/pages-cloudspec/broken-architecture/$cc_stem.html
  cc_answer "$cc_f" "$cc_out/broken.answer"
  if [ "$(jq -r '.[0].valid' "$cc_out/broken.answer")" = true ]; then
    echo "$cc_stem" >> "$cc_out/broken-theirs.txt"
  fi
  cc_valid=-
  if [ -f "$cc_page" ]; then
    cc_valid=$(page_data "$cc_page" | jq -r '.check.result.valid | if . == null then "none" else tostring end')
  else
    echo "acceptance: no page for $cc_f" >&2
  fi
  [ "$cc_valid" = true ] && echo "$cc_stem" >> "$cc_out/broken-mine.txt"
  if [ -f "$cloud/${cc_f%.yaml}.binding.yaml" ]; then
    cc_binding=$((cc_binding + 1))
    if [ "$cc_valid" = false ]; then
      cc_binding_refused=$((cc_binding_refused + 1))
    else
      echo "acceptance: $cc_f has a binding beside it; its page says valid $cc_valid" >&2
    fi
  fi
done < "$work/cloud-broken"
cc_mine=$(sort "$cc_out/broken-mine.txt" | paste -sd, -)
cc_theirs=$(sort "$cc_out/broken-theirs.txt" | paste -sd, -)
row cloudspec broken:valid "${cc_mine:-none}" "${cc_theirs:-none}" "broken architectures valid on their page = valid in cloudspec check --json --batch --binding-beside"
row cloudspec broken:valid-count "$(wc -l < "$cc_out/broken-mine.txt" | tr -d ' ')" "$(wc -l < "$cc_out/broken-theirs.txt" | tr -d ' ')" "how many broken architectures are valid"
# a checkout without a binding beside a broken architecture tests nothing: the row then wants "1 or more"
cc_own=$cc_binding
[ "$cc_own" -gt 0 ] || cc_own="1 or more"
row cloudspec broken:binding "$cc_binding_refused" "$cc_own" "broken architectures with a binding beside them: not valid on their page"

# --- broken load profiles ---
cc_class=broken-load-profile
ls -1 "$cloud"/architectures/broken/*.load.yaml 2> /dev/null | sed "s#^$cloud/##" > "$cc_out/loads.txt" || true
cc_docs=$(documents cloudspec "$cc_class")
row cloudspec broken-load:documents "${cc_docs:--}" "$(wc -l < "$cc_out/loads.txt" | tr -d ' ')" "ls architectures/broken/*.load.yaml"
# The architecture the arguments of the class name: the one argument that is a file of the pack.
cc_declared=
for cc_arg in $(yq -r ".tool.verbs.check.classes[\"$cc_class\"].args[]" "$root/packs/cloudspec.yaml"); do
  [ -f "$cloud/$cc_arg" ] && cc_declared=$cc_arg
done
cc_n=0 cc_named=0 cc_refused_mine=0 cc_refused_own=0 cc_rules=0
while IFS= read -r cc_p; do
  [ -n "$cc_p" ] || continue
  cc_n=$((cc_n + 1))
  cc_stem=$(basename "$cc_p" .yaml)
  cc_arch=$(sed -n 's/^summary: *"\{0,1\}Checked with \([^ ]*\)\. .*/\1/p' "$cloud/$cc_p")
  if [ -n "$cc_arch" ] && [ "$cc_arch" = "$cc_declared" ]; then
    cc_named=$((cc_named + 1))
  else
    echo "acceptance: $cc_p names the architecture [$cc_arch], packs/cloudspec.yaml checks it against [$cc_declared]" >&2
  fi
  (cd "$cloud" && { target/debug/cloudspec check --json --load "$cc_p" "${cc_arch:-none}" 2> /dev/null || true; }) > "$cc_out/$cc_stem.own.json"
  cc_own_valid=$(jq -r '.[0].valid | if . == null then "none" else tostring end' "$cc_out/$cc_stem.own.json" 2> /dev/null || echo none)
  [ "$cc_own_valid" = false ] && cc_refused_own=$((cc_refused_own + 1))
  cc_code=0
  "$metaspec" score cloudspec --pack "$cloud" "$cc_p" --json > "$cc_out/$cc_stem.score.json" 2> "$cc_out/$cc_stem.log" || cc_code=$?
  if [ "$cc_code" != 0 ] || [ "$(jq -r .state "$cc_out/$cc_stem.score.json" 2> /dev/null)" != ran ]; then
    echo "acceptance: metaspec score cloudspec $cc_p: exit $cc_code" >&2
    cat "$cc_out/$cc_stem.score.json" "$cc_out/$cc_stem.log" >&2
    continue
  fi
  if [ "$(jq -r .valid "$cc_out/$cc_stem.score.json")" = false ]; then
    cc_refused_mine=$((cc_refused_mine + 1))
  else
    echo "acceptance: metaspec score cloudspec $cc_p: valid $(jq -r .valid "$cc_out/$cc_stem.score.json")" >&2
  fi
  cc_m=$(jq -r '[.findings.findings[] | select(.gate) | .rule] | unique | join(" ")' "$cc_out/$cc_stem.score.json")
  cc_t=$(jq -r '[.[0].violations[]? | select(.gate) | .rule] | unique | join(" ")' "$cc_out/$cc_stem.own.json" 2> /dev/null || true)
  if [ -n "$cc_t" ] && [ "$cc_m" = "$cc_t" ]; then
    cc_rules=$((cc_rules + 1))
  else
    echo "acceptance: $cc_p: gated rules of the score [$cc_m], cloudspec [$cc_t]" >&2
  fi
done < "$cc_out/loads.txt"
cc_own=$cc_n
[ "$cc_own" -gt 0 ] || cc_own="1 or more"
row cloudspec broken-load:named "$cc_named" "$cc_own" "profiles checked against the architecture each names in its summary"
row cloudspec broken-load:refused "$cc_refused_mine" "$cc_refused_own" "metaspec score: not valid = refused by cloudspec check --json --load <profile> <architecture>"
row cloudspec broken-load:rules "$cc_rules" "$cc_own" "gated rules of each score = violations of cloudspec check --load"

# --- rules not run, in the score of a valid architecture ---
cc_n=0 cc_ok=0
while IFS= read -r cc_f; do
  [ -n "$cc_f" ] || continue
  cc_stem=$(basename "$cc_f" .yaml)
  cc_answer "$cc_f" "$cc_out/$cc_stem.not-run.answer"
  jq -e '.[0].valid == true and ((.[0].not_run // []) | length) > 0' "$cc_out/$cc_stem.not-run.answer" > /dev/null 2>&1 || continue
  cc_n=$((cc_n + 1))
  cc_code=0
  "$metaspec" score cloudspec --pack "$cloud" "$cc_f" --json > "$cc_out/$cc_stem.not-run.score.json" 2> "$cc_out/$cc_stem.not-run.log" || cc_code=$?
  if [ "$cc_code" != 0 ]; then
    echo "acceptance: metaspec score cloudspec $cc_f: exit $cc_code" >&2
    continue
  fi
  if jq -e --slurpfile a "$cc_out/$cc_stem.not-run.answer" '
      .valid == true
      and ([.findings.findings[] | select(.gate | not) | select(.subject == "document") | .rule] as $listed
           | all($a[0][0].not_run[]; . as $r | $listed | index([$r]) != null))
      and ([.findings.findings[] | select(.gate) | .rule] as $gated
           | all($a[0][0].not_run[]; . as $r | $gated | index([$r]) == null))' \
      "$cc_out/$cc_stem.not-run.score.json" > /dev/null 2>&1; then
    cc_ok=$((cc_ok + 1))
  else
    echo "acceptance: metaspec score cloudspec $cc_f does not list each rule of not_run as a finding that does not gate" >&2
  fi
done < "$work/cloud-architectures"
cc_own=$cc_n
[ "$cc_own" -gt 0 ] || cc_own="1 or more"
row cloudspec not-run:score "$cc_ok" "$cc_own" "valid architectures with rules not run: each a finding of the score that does not gate"
