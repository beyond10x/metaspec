#!/bin/sh
# A compare stub, for the tests of `tool.verbs.compare` (`metaspec score --simulate --reference`
# and `metaspec search --simulate --reference`). It serves both fixture packs: it knows no word of
# either. It measures nothing: it reads a reference sheet and the answer of a simulation, finds
# the number the simulation answered for each line of the sheet, and answers the difference.
#
#   stub-compare-distance.sh [--fail-at <number>] sheet <reference> --model <simulated>
#
# <reference> is a sheet of lines `<group> <subject> <id> <measured> <unit>`, the subject `-` for
# a line about the whole document, at most one line per subject; the group is `whole` or `each`.
# <simulated> is the answer of the simulation as JSON. The number of a line is the first number
# after `"<id>":` in the answer, after `"<subject>":` for a subject.
#
# Prints one JSON object: `tally` counts the calls; `whole` maps each id of a whole line, and
# `each` each subject, then id, to {"gap": <simulated - measured>, "seen": <measured>, "zz_model":
# <simulated>, "unit": <unit>, "call": "near" | "far"}, near when the gap is at most 1 either
# way; an id the answer does not hold is {"call": "unknown", "why": ...}. Exit 0 when every call
# is near or unknown, 1 when one is far. Exit 2 with {"fault": ...} and nothing else on wrong
# arguments, a sheet it cannot read, or with --fail-at when the number of the first line of the
# sheet equals <number>.

fail() {
  printf '{"fault": "%s"}\n' "$1"
  exit 2
}

fail_at=
if [ "${1:-}" = --fail-at ]; then
  [ $# -ge 2 ] || fail "--fail-at takes a number"
  fail_at=$2
  shift 2
fi
[ $# -eq 4 ] && [ "$1" = sheet ] && [ "$3" = --model ] ||
  fail "usage: stub-compare-distance.sh [--fail-at <number>] sheet <reference> --model <simulated>"
sheet=$2
model=$4
[ -f "$sheet" ] || fail "no such sheet"
[ -f "$model" ] || fail "no such answer"
answer=$(tr '\n' ' ' <"$model")

# number_of <subject> <id>: the first number after "<id>": (after "<subject>": unless it is -)
number_of() {
  printf '%s\n' "$answer" | awk -v after="\"$1\":" -v key="\"$2\":" -v whole="$1" '{
    s = $0
    if (whole != "-") { i = index(s, after); if (!i) exit; s = substr(s, i + length(after)) }
    i = index(s, key); if (!i) exit
    s = substr(s, i + length(key))
    if (match(s, /-?[0-9][0-9.eE+-]*/)) print substr(s, RSTART, RLENGTH)
  }'
}

near=0 far=0 unknown=0 first=yes whole= each= subject_open=
while read -r group subject id measured unit; do
  [ -n "$group" ] || continue
  case "$group" in whole | each) ;; *) fail "a line of the sheet names no group whole or each" ;; esac
  simulated=$(number_of "$subject" "$id")
  if [ "$first" = yes ]; then
    first=no
    [ -n "$fail_at" ] && [ "$simulated" = "$fail_at" ] && fail "the first line answers $fail_at"
  fi
  if [ -z "$simulated" ]; then
    unknown=$((unknown + 1))
    entry=$(printf '"%s": {"call": "unknown", "why": "the answer holds no %s"}' "$id" "$id")
  else
    entry=$(awk -v s="$simulated" -v m="$measured" -v id="$id" -v unit="$unit" 'BEGIN {
      gap = s - m
      call = (gap <= 1 && gap >= -1) ? "near" : "far"
      printf "\"%s\": {\"gap\": %.6g, \"seen\": %s, \"zz_model\": %s, \"unit\": \"%s\", \"call\": \"%s\"}", id, gap, m, s, unit, call
    }')
    case "$entry" in
    *'"far"}') far=$((far + 1)) ;;
    *) near=$((near + 1)) ;;
    esac
  fi
  if [ "$group" = whole ]; then
    whole="${whole:+$whole, }$entry"
  else
    each="${each:+$each, }\"$subject\": {$entry}"
  fi
done <"$sheet"

printf '{"tally": {"near": %s, "far": %s, "unknown": %s}, "whole": {%s}, "each": {%s}}\n' \
  "$near" "$far" "$unknown" "$whole" "$each"
[ "$far" -eq 0 ] || exit 1
exit 0
