#!/bin/sh
# The check stub of the grid (`stub-check-grid.sh`, beside this file) with an infeasible corner: the
# points p0 (a 0, b 0), p1 (a 0, b 1) and p4 (a 1, b 0) answer valid false and no KPI, p0 with two
# gated findings and p1 and p4 with one each; every other point answers what `stub-check-grid.sh`
# answers. It implements no rule.
#
#   {"valid": false, "findings": [{"rule": ..., "message": ...}, ...]}
#
#   stub-check-grid-invalid.sh <pack> <document>
#
# Exit 0 with the answer, 2 with {"error": ...} when the pack or the document is not one it
# answers.

fail() {
  printf '{"error": "%s"}\n' "$1"
  exit 2
}

[ $# -eq 2 ] || fail "usage: stub-check-grid-invalid.sh <pack> <document>"
[ -f "$2" ] || fail "no such document"

marked() {
  tr '\n' ' ' <"$2" | tr -d "'\"" | sed -n "s/.*[ {]$1:[ {]*value: *\([^ ,}]*\).*/\1/p"
}

case "$1" in
harbor) a=$(marked reach "$2") b=$(marked draught "$2") ;;
orchard) a=$(marked age "$2") b=$(marked hands "$2") ;;
*) fail "no pack this stub answers" ;;
esac

one='{"rule": "zz_grid_corner", "message": "zz_the corner of the grid is closed"}'
case "$a$b" in
00) printf '{"valid": false, "findings": [%s, {"rule": "zz_grid_origin", "message": "zz_the origin of the grid is closed"}]}\n' "$one" ;;
01 | 10) printf '{"valid": false, "findings": [%s]}\n' "$one" ;;
*) exec sh "$(dirname -- "$0")/stub-check-grid.sh" "$@" ;;
esac
