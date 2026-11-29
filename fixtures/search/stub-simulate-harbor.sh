#!/bin/sh
# A simulate stub of the invented harbor pack, for the tests of `metaspec score --simulate` and
# `metaspec search --simulate`. It simulates nothing: it reads the draught of the plan's marked
# vessel and answers what this file says for it, in the shape of a harbor forecast: one list
# entry whose gauges are objects with a mean and a spread, the whole plan's and per vessel.
#
#   stub-simulate-harbor.sh [--starts <file>] forecast --runs 4 <plan>
#   stub-simulate-harbor.sh [--starts <file>] forecast --runs 4 --each <plan> ...
#
# One plan: prints a JSON list with one entry and exits 0. Exit 2 with {"refusal": ...} in the
# entry when the plan cannot be read or has a draught this stub does not answer.
#
# --each, the batch mode: prints a JSON list with one entry per plan, in the order given, each
# entry as the one of a single plan; a plan it does not answer is an entry with "refusal". Exit
# 0, or 2 on wrong arguments.
#
# --starts <file> appends one line per start to the file: `single`, or `batch <n>`.

fail() {
  printf '[{"refusal": "%s"}]\n' "$1"
  exit 2
}

if [ "${1:-}" = --starts ]; then
  [ $# -ge 2 ] || fail "--starts takes a file"
  starts=$2
  shift 2
fi

answer() {
  printf '{"plan": "%s", "forecast": {"berth_idle_share": {"mean": %s, "spread": 0.05}, "tug_wait_minutes": {"mean": %s, "spread": 2}, "crane_lift_rate": {"mean": %s, "spread": 1}, "tide_turn_count": {"mean": %s, "spread": 0}}, "per_vessel": {"barge": {"tug_wait_minutes": {"mean": %s, "spread": 2}}}}' \
    "$name" "$1" "$2" "$3" "$4" "$2"
}

# The entry of one plan on stdout, without a newline; returns 0, or 2 when the plan is refused.
entry() {
  if [ ! -f "$1" ]; then
    printf '{"refusal": "%s"}' "no such plan"
    return 2
  fi
  name=$(basename -- "$1" .yaml)
  draught=$(tr '\n' ' ' <"$1" | tr -d "'\"" | sed -n 's/.*draught:[ {]*value: *\([^ ,}]*\).*/\1/p')
  case "$draught" in
  2m) answer 0.45 12 6 3 ;;
  3m) answer 0.3 18 7 4 ;;
  4m) answer 0.15 24 8 5 ;;
  *)
    printf '{"refusal": "%s"}' "the plan has no draught this stub answers"
    return 2
    ;;
  esac
}

[ "${1:-}" = forecast ] || fail "usage: stub-simulate-harbor.sh forecast --runs 4 <plan>"
[ "${2:-}" = --runs ] && [ "${3:-}" = 4 ] || fail "forecast takes --runs 4"

if [ "${4:-}" = --each ]; then
  shift 4
  [ $# -ge 1 ] || fail "forecast --each takes one plan or more"
  [ -z "${starts:-}" ] || printf 'batch %s\n' "$#" >>"$starts"
  sep=
  printf '['
  for plan in "$@"; do
    printf '%s' "$sep"
    entry "$plan" || :
    sep=', '
  done
  printf ']\n'
  exit 0
fi

[ -z "${starts:-}" ] || printf 'single\n' >>"$starts"
[ $# -eq 4 ] || fail "forecast takes one plan"
printf '['
entry "$4"
code=$?
printf ']\n'
exit "$code"
