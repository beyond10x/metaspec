#!/bin/sh
# A check stub of both invented fixture packs, for the tests of hill climbing and beam search of
# `metaspec search`. It implements no rule: it reads the two marked values of the grid document a
# test writes (place A and place B, each 0 to 3) and answers valid, no finding and one KPI, the
# first KPI of the pack's catalogue whose direction is higher, in one neutral shape:
#
#   {"valid": true, "findings": [], "kpis": {"<kpi>": <k(a, b)>}}
#
# k(a, b), row a, column b, the point number n = 4a + b in brackets:
#
#   a \ b   0       1       2        3
#   0       0 (p0)  3 (p1)  3 (p2)   0 (p3)
#   1       3 (p4)  3 (p5)  2 (p6)   1 (p7)
#   2       3 (p8)  1 (p9)  4 (p10)  5 (p11)
#   3       0 (p12) 2 (p13) 6 (p14)  9 (p15)
#
#   stub-check-grid.sh <pack> <document>
#
# Exit 0 with the answer, 2 with {"error": ...} when the pack or the document is not one it
# answers.

fail() {
  printf '{"error": "%s"}\n' "$1"
  exit 2
}

[ $# -eq 2 ] || fail "usage: stub-check-grid.sh <pack> <document>"
[ -f "$2" ] || fail "no such document"

# The marked value of the field $1 in the document $2, in flow or block style.
marked() {
  tr '\n' ' ' <"$2" | tr -d "'\"" | sed -n "s/.*[ {]$1:[ {]*value: *\([^ ,}]*\).*/\1/p"
}

case "$1" in
harbor)
  kpi=crane_lift_rate
  a=$(marked reach "$2")
  b=$(marked draught "$2")
  ;;
orchard)
  kpi=tree_yield_kilograms
  a=$(marked age "$2")
  b=$(marked hands "$2")
  ;;
*)
  fail "no pack this stub answers"
  ;;
esac

case "$a$b" in
00) k=0 ;; 01) k=3 ;; 02) k=3 ;; 03) k=0 ;;
10) k=3 ;; 11) k=3 ;; 12) k=2 ;; 13) k=1 ;;
20) k=3 ;; 21) k=1 ;; 22) k=4 ;; 23) k=5 ;;
30) k=0 ;; 31) k=2 ;; 32) k=6 ;; 33) k=9 ;;
*) fail "the document is no point of the grid" ;;
esac

printf '{"valid": true, "findings": [], "kpis": {"%s": %s}}\n' "$kpi" "$k"
