#!/bin/sh
# A check stub of the invented orchard pack, for the tests of `metaspec search`. It implements no
# rule: it reads the hands of the orchard's marked picker and answers what this file says for
# them, in the shape of the orchard tool.
#
#   stub-check-orchard.sh [--starts <file>] survey <orchard>
#   stub-check-orchard.sh [--starts <file>] survey --all <orchard> ...
#
# One orchard: prints one JSON object and exits 0, whatever the verdict. Exit 3 with
# {"problem": ...} when the orchard cannot be read.
#
# --all, the batch mode: prints {"surveys": [...]} with one object per orchard, in the order
# given, each as the one of a single orchard; an orchard it cannot read is an object with
# "problem". Exit 0, or 3 on wrong arguments.
#
# --starts <file> appends one line per start to the file: `single`, or `batch <n>`.

fail() {
  printf '{"problem": "%s"}\n' "$1"
  exit 3
}

if [ "${1:-}" = --starts ]; then
  [ $# -ge 2 ] || fail "--starts takes a file"
  starts=$2
  shift 2
fi

# The object of one orchard on stdout, without a newline; returns 0, or 3 when it cannot be
# read.
entry() {
  if [ ! -f "$1" ]; then
    printf '{"problem": "%s"}' "no such orchard"
    return 3
  fi
  name=$(basename -- "$1" .yaml)
  hands=$(tr '\n' ' ' <"$1" | tr -d "'\"" | sed -n 's/.*hands:[ {]*value: *\([^ ,}]*\).*/\1/p')
  case "$hands" in
  1)
    printf '{"orchard": "%s", "verdict": "sound", "observations": [{"concern": "harvest_unhauled", "severity": "advisory", "on": "station", "name": "crop", "detail": "One hand leaves part of the harvest unpicked."}]}' "$name"
    ;;
  2)
    printf '{"orchard": "%s", "verdict": "sound", "observations": []}' "$name"
    ;;
  3)
    printf '{"orchard": "%s", "verdict": "unsound", "observations": [{"concern": "fill_over_capacity", "severity": "blocking", "on": "route", "name": "picker->basket:fills", "detail": "Three hands fill one basket faster than it is hauled away."}]}' "$name"
    ;;
  *)
    printf '{"problem": "%s"}' "the orchard has no hands this stub answers"
    return 3
    ;;
  esac
}

[ "${1:-}" = survey ] || fail "usage: stub-check-orchard.sh survey <orchard>"

if [ "${2:-}" = --all ]; then
  shift 2
  [ $# -ge 1 ] || fail "survey --all takes one orchard or more"
  [ -z "${starts:-}" ] || printf 'batch %s\n' "$#" >>"$starts"
  sep=
  printf '{"surveys": ['
  for orchard in "$@"; do
    printf '%s' "$sep"
    entry "$orchard" || :
    sep=', '
  done
  printf ']}\n'
  exit 0
fi

[ -z "${starts:-}" ] || printf 'single\n' >>"$starts"
[ $# -eq 2 ] || fail "survey takes one orchard"
entry "$2"
code=$?
printf '\n'
exit "$code"
