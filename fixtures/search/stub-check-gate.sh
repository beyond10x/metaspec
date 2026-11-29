#!/bin/sh
# A check stub of both invented fixture packs, for the tests of the gate test of `metaspec search`.
# It implements no rule: it reads the one marked value of the pack's marked document and answers
# valid, no finding and one KPI, the gated lower-is-better KPI of the pack, in one neutral shape:
#
#   {"valid": true, "findings": [], "kpis": {"<kpi>": <value>}}
#
# The value is 2 at the original marked value, 1 at the first other value of its range and 3 at
# the second, so the first candidate is better on the gated KPI and the second is worse.
#
#   stub-check-gate.sh <pack> <document>
#
# Exit 0 with the answer, 2 with {"error": ...} when the pack or the document is not one it
# answers.

fail() {
  printf '{"error": "%s"}\n' "$1"
  exit 2
}

[ $# -eq 2 ] || fail "usage: stub-check-gate.sh <pack> <document>"
[ -f "$2" ] || fail "no such document"

# The marked value of the field $1 in the document $2.
marked() {
  tr '\n' ' ' <"$2" | tr -d "'\"" | sed -n "s/.*$1:[ {]*value: *\([^ ,}]*\).*/\1/p"
}

case "$1" in
harbor)
  kpi=vessel_unmoored_count
  case $(marked draught "$2") in
  3m) value=2 ;;
  2m) value=1 ;;
  4m) value=3 ;;
  *) fail "the plan has no draught this stub answers" ;;
  esac
  ;;
orchard)
  kpi=basket_overflow_count
  case $(marked hands "$2") in
  2) value=2 ;;
  1) value=1 ;;
  3) value=3 ;;
  *) fail "the orchard has no hands this stub answers" ;;
  esac
  ;;
*)
  fail "no pack this stub answers"
  ;;
esac

printf '{"valid": true, "findings": [], "kpis": {"%s": %s}}\n' "$kpi" "$value"
