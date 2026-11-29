# zz-quality-ratchet: the rows of `metaspec quality ratchet`, sourced by scripts/acceptance.sh
# last (name order), after every row file that writes a report under $work/quality/ (it uses
# row, $metaspec, $work, $root and $org).
#
# The reports are every $work/quality/<pack>/*.json of format metaspec-quality/1 whose pack is
# <pack>: harbor, orchard, orgspec and agenticspec. A report of a manifest this run made from a
# pack's own (agenticspec-no-tool, which names the pack agenticspec) is no report of the pack
# and is left out.
#
#   quality:ratchet           (all) `metaspec quality ratchet` over those reports, run in the
#                             checkout without --baselines, exits 0: the first run writes the
#                             baselines, every later one holds the values against them.
#   quality:ratchet-files     per pack: every measure its reports read as a value has its file
#                             in quality/baselines/<pack>/; a measure read as a gap may keep an
#                             older file and is not counted (D395); a file of a measure the
#                             reports do not name is.
#   quality:ratchet-committed (all) `git status --porcelain quality/baselines/` prints nothing:
#                             the run took no value that is not committed.
#   quality:ratchet-worse     per pack: for each measure read as a value, a copy of its report
#                             with a worse value (one less for higher_is_better, one more for
#                             lower_is_better, the direction of its row in kpis/catalogue.yaml),
#                             held against a copy of quality/baselines/ (--baselines), exits 1,
#                             names the measure and leaves every file of the copy as it was; the
#                             count of measures that did.
#   quality:ratchet-private   a manifest of this run made from packs/orgspec.yaml with
#                             `visibility: private` and the pack orgspec-private: the ratchet of
#                             its `quality kpis` report, run in the checkout without --baselines
#                             and with XDG_STATE_HOME of this row, writes one file per measure
#                             read as a value under
#                             $XDG_STATE_HOME/metaspec/quality/baselines/orgspec-private/;
#   quality:ratchet-private-checkout  and nothing under the checkout's quality/baselines/.

qr_out=$work/ratchet
mkdir -p "$qr_out"

# qr_values <report>...: the measures the reports read as a value, sorted, each once (two reports
# of one pack, such as spec.json and page-spec.json, read the same measures), one per line
qr_values() {
  jq -r '.measurements[] | select(.reading.kind == "value") | .measure' "$@" | sort -u
}

# qr_gaps <report>...: the measures the reports read as a gap, sorted, one per line
qr_gaps() {
  jq -r '.measurements[] | select(.reading.kind == "gap") | .measure' "$@" | sort -u
}

# qr_files <dir>: the names of the baselines in <dir>, without .json, sorted, one per line
qr_files() {
  [ -d "$1" ] || return 0
  find "$1" -maxdepth 1 -name '*.json' -type f | sed 's|.*/||; s/\.json$//' | sort
}

: > "$qr_out/reports"
for qr_dir in "$work"/quality/*/; do
  qr_pack=$(basename "$qr_dir")
  for qr_report in "$qr_dir"*.json; do
    [ -f "$qr_report" ] || continue
    if [ "$(jq -r 'if type == "object" then "\(.format) \(.pack)" else "" end' "$qr_report" 2> /dev/null)" = "metaspec-quality/1 $qr_pack" ]; then
      printf '%s\n' "$qr_report" >> "$qr_out/reports"
    fi
  done
done

qr_code=0
(cd "$root" && "$metaspec" quality ratchet $(cat "$qr_out/reports")) > "$qr_out/ratchet.out" 2> "$qr_out/ratchet.err" || qr_code=$?
[ "$qr_code" = 0 ] || cat "$qr_out/ratchet.err" >&2
row all quality:ratchet "$qr_code" 0 "metaspec quality ratchet over $(wc -l < "$qr_out/reports" | tr -d ' ') reports, in the checkout ($qr_out/ratchet.out)"

for qr_pack in $(sed 's|/[^/]*$||; s|.*/||' "$qr_out/reports" | sort -u); do
  qr_files "$root/quality/baselines/$qr_pack" > "$qr_out/$qr_pack.files"
  qr_values $(grep "/quality/$qr_pack/" "$qr_out/reports") > "$qr_out/$qr_pack.values"
  qr_gaps $(grep "/quality/$qr_pack/" "$qr_out/reports") > "$qr_out/$qr_pack.gaps"
  qr_missing=$(comm -23 "$qr_out/$qr_pack.values" "$qr_out/$qr_pack.files" | tr '\n' ' ')
  qr_stray=$(sort -u "$qr_out/$qr_pack.values" "$qr_out/$qr_pack.gaps" | comm -13 - "$qr_out/$qr_pack.files" | tr '\n' ' ')
  if [ -z "$qr_missing" ] && [ -z "$qr_stray" ]; then qr_same=1; else
    qr_same=0
    echo "acceptance: baselines of $qr_pack: no file for the values [$qr_missing], files of no measure of the reports [$qr_stray]" >&2
  fi
  row "$qr_pack" quality:ratchet-files "$qr_same" 1 "every measure read as a value has a file in quality/baselines/$qr_pack; a gap may keep an older one"
done

qr_dirty=$(git -C "$root" status --porcelain -- quality/baselines/ | wc -l | tr -d ' ')
[ "$qr_dirty" = 0 ] || git -C "$root" status --porcelain -- quality/baselines/ | head -5 >&2
row all quality:ratchet-committed "$qr_dirty" 0 "git status --porcelain quality/baselines/"

# The worse value of each measure, against a copy of the baselines.
for qr_report in $(cat "$qr_out/reports"); do
  qr_pack=$(basename "$(dirname "$qr_report")")
  qr_name=$qr_pack-$(basename "$qr_report" .json)
  qr_held=0 qr_all=0
  for qr_measure in $(qr_values "$qr_report"); do
    qr_all=$((qr_all + 1))
    qr_case=$qr_out/worse/$qr_name/$qr_measure
    rm -rf "$qr_case"
    mkdir -p "$qr_case"
    cp -R "$root/quality/baselines" "$qr_case/baselines"
    cp -R "$root/quality/baselines" "$qr_case/before"
    qr_direction=$(yq -r ".kpis[] | select(.id == \"$qr_measure\") | .direction" "$root/kpis/catalogue.yaml")
    case "$qr_direction" in
      higher_is_better) qr_step=-1 ;;
      lower_is_better) qr_step=1 ;;
      *) echo "acceptance: no direction of $qr_measure in kpis/catalogue.yaml" >&2; continue ;;
    esac
    jq --arg m "$qr_measure" --argjson s "$qr_step" \
      '(.measurements[] | select(.measure == $m) | .reading.value) |= . + $s' "$qr_report" > "$qr_case/report.json"
    qr_c=0
    "$metaspec" quality ratchet "$qr_case/report.json" --baselines "$qr_case/baselines" \
      > "$qr_case/out" 2> "$qr_case/err" || qr_c=$?
    if [ "$qr_c" = 1 ] && grep -q "$qr_pack $qr_measure: .* worse than the baseline" "$qr_case/err" \
      && diff -r "$qr_case/before" "$qr_case/baselines" > /dev/null; then
      qr_held=$((qr_held + 1))
    else
      echo "acceptance: a worse $qr_measure of $qr_name: exit $qr_c, $(head -n 1 "$qr_case/err")" >&2
    fi
  done
  row "$qr_name" quality:ratchet-worse "$qr_held" "$qr_all" "a worse value exits 1 naming the measure, the baselines unchanged"
done

# A private pack: its baselines in the state directory, nothing in the checkout.
yq '.pack = "orgspec-private" | .visibility = "private"' "$root/packs/orgspec.yaml" > "$qr_out/orgspec-private.yaml"
rm -rf "$qr_out/state"
if "$metaspec" quality kpis --manifest "$qr_out/orgspec-private.yaml" --pack "$org" --json \
  > "$qr_out/orgspec-private.json" 2> "$qr_out/orgspec-private.log"; then
  qr_c=0
  (cd "$root" && XDG_STATE_HOME=$qr_out/state "$metaspec" quality ratchet "$qr_out/orgspec-private.json") \
    > "$qr_out/private.out" 2> "$qr_out/private.err" || qr_c=$?
  [ "$qr_c" = 0 ] || cat "$qr_out/private.err" >&2
  qr_got=$(qr_files "$qr_out/state/metaspec/quality/baselines/orgspec-private" | tr '\n' ' ')
  qr_want=$(qr_values "$qr_out/orgspec-private.json" | tr '\n' ' ')
  if [ "$qr_c" = 0 ] && [ -n "$qr_want" ] && [ "$qr_got" = "$qr_want" ]; then qr_same=1; else
    qr_same=0
    echo "acceptance: private baselines: exit $qr_c, files [$qr_got], values [$qr_want]" >&2
  fi
  row orgspec-private quality:ratchet-private "$qr_same" 1 "one file per value under \$XDG_STATE_HOME/metaspec/quality/baselines/orgspec-private"
  qr_in=$(find "$root/quality/baselines" -path '*orgspec-private*' 2> /dev/null | wc -l | tr -d ' ')
  row orgspec-private quality:ratchet-private-checkout "$qr_in" 0 "files of orgspec-private under the checkout's quality/baselines/"
else
  cat "$qr_out/orgspec-private.log" >&2
  row orgspec-private quality:ratchet-private 0 1 "metaspec quality kpis of the private manifest"
fi
