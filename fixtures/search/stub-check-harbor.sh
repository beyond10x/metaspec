#!/bin/sh
# A check stub of the invented harbor pack, for the tests of `metaspec search`. It implements no
# rule: it reads the draught of the plan's marked vessel and answers what this file says for it,
# in the shape of the harbor tool.
#
#   stub-check-harbor.sh [--starts <file>] inspect --json <plan>
#   stub-check-harbor.sh [--starts <file>] inspect --json --each <plan> ...
#
# One plan: prints a JSON list with one entry. Exit 0 when the plan passes, 1 when it does not,
# 2 when the plan cannot be read (the entry then holds "error").
#
# --each, the batch mode: prints a JSON list with one entry per plan, in the order given, each
# entry as the one of a single plan; a plan it cannot read is an entry with "error". Exit 0 when
# every plan passes, 1 when one does not or cannot be read, 2 on wrong arguments.
#
# --starts <file> appends one line per start to the file: `single`, or `batch <n>`.

fail() {
  printf '[{"error": "%s"}]\n' "$1"
  exit 2
}

if [ "${1:-}" = --starts ]; then
  [ $# -ge 2 ] || fail "--starts takes a file"
  starts=$2
  shift 2
fi

# The entry of one plan on stdout, without a newline; returns 0 when it passes, 1 when it does
# not, 2 when it cannot be read.
entry() {
  if [ ! -f "$1" ]; then
    printf '{"error": "%s"}' "no such plan"
    return 2
  fi
  name=$(basename -- "$1" .yaml)
  draught=$(tr '\n' ' ' <"$1" | tr -d "'\"" | sed -n 's/.*draught:[ {]*value: *\([^ ,}]*\).*/\1/p')
  case "$draught" in
  2m)
    printf '{"plan": "%s", "passes": true, "breaches": [], "notices": [], "gauges": {"berth_idle_share": 0.5, "tug_wait_minutes": 10, "vessel_unmoored_count": 0}}' "$name"
    ;;
  3m)
    printf '{"plan": "%s", "passes": true, "breaches": [], "notices": [], "gauges": {"berth_idle_share": 0.25, "tug_wait_minutes": 20, "vessel_unmoored_count": 0}}' "$name"
    ;;
  4m)
    printf '{"plan": "%s", "passes": false, "breaches": [{"bylaw": "draught_over_depth", "blocking": true, "where": "barge", "says": "A draught of 4m is deeper than the berth."}], "notices": [], "gauges": {"berth_idle_share": 0, "tug_wait_minutes": 30, "vessel_unmoored_count": 1}}' "$name"
    return 1
    ;;
  *)
    printf '{"error": "%s"}' "the plan has no draught this stub answers"
    return 2
    ;;
  esac
}

[ "${1:-}" = inspect ] || fail "usage: stub-check-harbor.sh inspect --json <plan>"
[ "${2:-}" = --json ] || fail "inspect prints JSON only: --json"

if [ "${3:-}" = --each ]; then
  shift 3
  [ $# -ge 1 ] || fail "inspect --each takes one plan or more"
  [ -z "${starts:-}" ] || printf 'batch %s\n' "$#" >>"$starts"
  code=0
  sep=
  printf '['
  for plan in "$@"; do
    printf '%s' "$sep"
    entry "$plan" || code=1
    sep=', '
  done
  printf ']\n'
  exit "$code"
fi

[ -z "${starts:-}" ] || printf 'single\n' >>"$starts"
[ $# -eq 3 ] || fail "inspect takes one plan"
printf '['
entry "$3"
code=$?
printf ']\n'
exit "$code"
