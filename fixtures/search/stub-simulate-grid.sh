#!/bin/sh
# A simulate stub of both invented fixture packs, for the tests of hill climbing and beam search
# ranked by distance (`metaspec search --simulate --reference`). It simulates nothing: it reads
# the two marked values of the grid document a test writes (place A and place B, each 0 to 3,
# as `stub-check-grid.sh` reads them) and answers one value, `grid_level`, in one neutral shape:
#
#   {"kpis": {"grid_level": <d(a, b)>}}
#
# d(a, b), row a, column b, the point number n = 4a + b in brackets:
#
#   a \ b   0       1       2       3
#   0       5 (p0)  6 (p1)  6 (p2)  6 (p3)
#   1       4 (p4)  7 (p5)  5 (p6)  5 (p7)
#   2       3 (p8)  6 (p9)  4 (p10) 4 (p11)
#   3       2 (p12) 3 (p13) 1 (p14) 3 (p15)
#
# Against a reference sheet that measured `grid_level` 0, the distance of a point is d.
#
#   stub-simulate-grid.sh <pack> <document>
#
# Exit 0 with the answer, 2 with {"error": ...} when the pack or the document is not one it
# answers.

fail() {
  printf '{"error": "%s"}\n' "$1"
  exit 2
}

[ $# -eq 2 ] || fail "usage: stub-simulate-grid.sh <pack> <document>"
[ -f "$2" ] || fail "no such document"

# The marked value of the field $1 in the document $2, in flow or block style.
marked() {
  tr '\n' ' ' <"$2" | tr -d "'\"" | sed -n "s/.*[ {]$1:[ {]*value: *\([^ ,}]*\).*/\1/p"
}

case "$1" in
harbor)
  a=$(marked reach "$2")
  b=$(marked draught "$2")
  ;;
orchard)
  a=$(marked age "$2")
  b=$(marked hands "$2")
  ;;
*)
  fail "no pack this stub answers"
  ;;
esac

case "$a$b" in
00) d=5 ;; 01) d=6 ;; 02) d=6 ;; 03) d=6 ;;
10) d=4 ;; 11) d=7 ;; 12) d=5 ;; 13) d=5 ;;
20) d=3 ;; 21) d=6 ;; 22) d=4 ;; 23) d=4 ;;
30) d=2 ;; 31) d=3 ;; 32) d=1 ;; 33) d=3 ;;
*) fail "the document is no point of the grid" ;;
esac

printf '{"kpis": {"grid_level": %s}}\n' "$d"
