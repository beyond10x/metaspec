#!/bin/sh
# A check stub of the invented orchard pack, for the tests of `metaspec search`. It implements no
# rule: it reads the hands of the orchard's marked picker and answers what this file says for
# them, in the shape of the orchard tool.
#
#   stub-check-orchard.sh survey <orchard>
#
# Prints one JSON object and exits 0, whatever the verdict. Exit 3 with {"problem": ...} when
# the orchard cannot be read.

fail() {
  printf '{"problem": "%s"}\n' "$1"
  exit 3
}

[ "${1:-}" = survey ] || fail "usage: stub-check-orchard.sh survey <orchard>"
[ $# -eq 2 ] || fail "survey takes one orchard"
[ -f "$2" ] || fail "no such orchard"
name=$(basename -- "$2" .yaml)
hands=$(tr '\n' ' ' <"$2" | tr -d "'\"" | sed -n 's/.*hands:[ {]*value: *\([^ ,}]*\).*/\1/p')

case "$hands" in
1)
  printf '{"orchard": "%s", "verdict": "sound", "observations": [{"concern": "harvest_unhauled", "severity": "advisory", "on": "station", "name": "crop", "detail": "One hand leaves part of the harvest unpicked."}]}\n' "$name"
  ;;
2)
  printf '{"orchard": "%s", "verdict": "sound", "observations": []}\n' "$name"
  ;;
3)
  printf '{"orchard": "%s", "verdict": "unsound", "observations": [{"concern": "fill_over_capacity", "severity": "blocking", "on": "route", "name": "picker->basket:fills", "detail": "Three hands fill one basket faster than it is hauled away."}]}\n' "$name"
  ;;
*)
  fail "the orchard has no hands this stub answers"
  ;;
esac
