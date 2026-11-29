#!/bin/sh
# A simulate stub that answers figures per subject and no KPI value of the whole document, for the
# tests of `tool.verbs.simulate.subjects`. It serves both fixture packs: the KPI id of its figures
# is its first argument, so a test passes an id of the pack's own catalogue. It simulates nothing:
# it reads the first marked place of the document (`{value, vary}`, the value first) and answers
# the place of its value in the vary list, from 1 up.
#
#   stub-simulate-figures.sh <kpi-id> <document>
#
# Prints one JSON object and exits 0: `whole` is an empty mapping; `by_lane` maps the subject
# lane-a to {<kpi-id>: {"mean": <place>}} and the subject lane-b to {<kpi-id>: 1}, a plain
# number. Exit 2 with {"fault": ...} on wrong arguments or a document without a marked place.

fail() {
  printf '{"fault": "%s"}\n' "$1"
  exit 2
}

[ $# -eq 2 ] || fail "usage: stub-simulate-figures.sh <kpi-id> <document>"
id=$1
document=$2
[ -f "$document" ] || fail "no such document"

# One word per line, the keys with their colon; list dashes, brackets, braces, commas and quotes
# dropped. A marked place is `value:`, its value, `vary:`, then its values up to the next key.
set -f
# shellcheck disable=SC2046
place=$(printf '%s\n' $(tr '\n[]{},' '      ' <"$document" | tr -d "'\"") | awk '
  $0 == "-" { next }
  in_vary && /:$/ { in_vary = 0 }
  in_vary { n++; if ($0 == value) { print n; exit } next }
  $0 == "value:" { getline value; next }
  $0 == "vary:" { in_vary = 1; n = 0; next }
')
[ -n "$place" ] || fail "the document has no marked place"

printf '{"whole": {}, "by_lane": {"lane-a": {"%s": {"mean": %s}}, "lane-b": {"%s": 1}}}\n' \
  "$id" "$place" "$id"
