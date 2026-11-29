#!/bin/sh
# A check stub of the invented harbor pack, for the tests of `metaspec search`. It implements no
# rule: it reads the draught of the plan's marked vessel and answers what this file says for it,
# in the shape of the harbor tool.
#
#   stub-check-harbor.sh inspect --json <plan>
#
# Prints a JSON list with one entry. Exit 0 when the plan passes, 1 when it does not, 2 when the
# plan cannot be read (the entry then holds "error").

fail() {
  printf '[{"error": "%s"}]\n' "$1"
  exit 2
}

[ "${1:-}" = inspect ] || fail "usage: stub-check-harbor.sh inspect --json <plan>"
[ "${2:-}" = --json ] || fail "inspect prints JSON only: --json"
[ $# -eq 3 ] || fail "inspect takes one plan"
[ -f "$3" ] || fail "no such plan"
name=$(basename -- "$3" .yaml)
draught=$(tr '\n' ' ' <"$3" | tr -d "'\"" | sed -n 's/.*draught:[ {]*value: *\([^ ,}]*\).*/\1/p')

case "$draught" in
2m)
  printf '[{"plan": "%s", "passes": true, "breaches": [], "notices": [], "gauges": {"berth_idle_share": 0.5, "tug_wait_minutes": 10, "vessel_unmoored_count": 0}}]\n' "$name"
  ;;
3m)
  printf '[{"plan": "%s", "passes": true, "breaches": [], "notices": [], "gauges": {"berth_idle_share": 0.25, "tug_wait_minutes": 20, "vessel_unmoored_count": 0}}]\n' "$name"
  ;;
4m)
  printf '[{"plan": "%s", "passes": false, "breaches": [{"bylaw": "draught_over_depth", "blocking": true, "where": "barge", "says": "A draught of 4m is deeper than the berth."}], "notices": [], "gauges": {"berth_idle_share": 0, "tug_wait_minutes": 30, "vessel_unmoored_count": 1}}]\n' "$name"
  exit 1
  ;;
*)
  fail "the plan has no draught this stub answers"
  ;;
esac
