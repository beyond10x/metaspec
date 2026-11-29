#!/bin/sh
# A simulate stub of the invented orchard pack, for the tests of `metaspec score --simulate` and
# `metaspec search --simulate`. It simulates nothing: it reads the hands of the orchard's marked
# picker and answers what this file says for them, in the shape of an orchard season: one JSON
# object whose yields are plain numbers, the whole orchard's and per station.
#
#   stub-simulate-orchard.sh season --length long <orchard>
#
# Prints one JSON object and exits 0. Exit 3 with {"problem": ...} when the orchard cannot be
# read or has hands this stub does not answer.

fail() {
  printf '{"problem": "%s"}\n' "$1"
  exit 3
}

[ "${1:-}" = season ] || fail "usage: stub-simulate-orchard.sh season --length long <orchard>"
[ "${2:-}" = --length ] && [ "${3:-}" = long ] || fail "season takes --length long"
[ $# -eq 4 ] || fail "season takes one orchard"
[ -f "$4" ] || fail "no such orchard"
name=$(basename -- "$4" .yaml)
hands=$(tr '\n' ' ' <"$4" | tr -d "'\"" | sed -n 's/.*hands:[ {]*value: *\([^ ,}]*\).*/\1/p')

answer() {
  printf '{"orchard": "%s", "yield": {"tree_yield_kilograms": %s, "basket_overflow_count": %s, "grove_unpicked_share": %s, "ladder_move_count": %s}, "by_station": {"picker": {"tree_yield_kilograms": %s}, "basket": {"basket_overflow_count": %s}}}\n' \
    "$name" "$1" "$2" "$3" "$4" "$1" "$2"
}

case "$hands" in
1) answer 80 0 0.4 8 ;;
2) answer 120 0 0.2 14 ;;
3) answer 150 2 0.1 20 ;;
*) fail "the orchard has no hands this stub answers" ;;
esac
