#!/bin/sh
# A simulate stub of the invented harbor pack, for the tests of `metaspec score --simulate` and
# `metaspec search --simulate`. It simulates nothing: it reads the draught of the plan's marked
# vessel and answers what this file says for it, in the shape of a harbor forecast: one list
# entry whose gauges are objects with a mean and a spread, the whole plan's and per vessel.
#
#   stub-simulate-harbor.sh forecast --runs 4 <plan>
#
# Prints a JSON list with one entry and exits 0. Exit 2 with {"refusal": ...} in the entry when
# the plan cannot be read or has a draught this stub does not answer.

fail() {
  printf '[{"refusal": "%s"}]\n' "$1"
  exit 2
}

[ "${1:-}" = forecast ] || fail "usage: stub-simulate-harbor.sh forecast --runs 4 <plan>"
[ "${2:-}" = --runs ] && [ "${3:-}" = 4 ] || fail "forecast takes --runs 4"
[ $# -eq 4 ] || fail "forecast takes one plan"
[ -f "$4" ] || fail "no such plan"
name=$(basename -- "$4" .yaml)
draught=$(tr '\n' ' ' <"$4" | tr -d "'\"" | sed -n 's/.*draught:[ {]*value: *\([^ ,}]*\).*/\1/p')

answer() {
  printf '[{"plan": "%s", "forecast": {"berth_idle_share": {"mean": %s, "spread": 0.05}, "tug_wait_minutes": {"mean": %s, "spread": 2}, "crane_lift_rate": {"mean": %s, "spread": 1}, "tide_turn_count": {"mean": %s, "spread": 0}}, "per_vessel": {"barge": {"tug_wait_minutes": {"mean": %s, "spread": 2}}}}]\n' \
    "$name" "$1" "$2" "$3" "$4" "$2"
}

case "$draught" in
2m) answer 0.45 12 6 3 ;;
3m) answer 0.3 18 7 4 ;;
4m) answer 0.15 24 8 5 ;;
*) fail "the plan has no draught this stub answers" ;;
esac
