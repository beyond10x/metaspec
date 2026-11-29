#!/bin/sh
# A simulate stub of the invented orchard pack, for the tests of `metaspec score --simulate` and
# `metaspec search --simulate`. It simulates nothing: it reads the hands of the orchard's marked
# picker and answers what this file says for them, in the shape of an orchard season: one JSON
# object whose yields are plain numbers, the whole orchard's and per station.
#
#   stub-simulate-orchard.sh [--starts <file>] season --length long <orchard>
#   stub-simulate-orchard.sh [--starts <file>] season --length long --all <orchard> ...
#
# One orchard: prints one JSON object and exits 0. Exit 3 with {"problem": ...} when the orchard
# cannot be read or has hands this stub does not answer.
#
# --all, the batch mode: prints {"seasons": [...]} with one object per orchard, in the order
# given, each as the one of a single orchard; an orchard it does not answer is an object with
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

answer() {
  printf '{"orchard": "%s", "yield": {"tree_yield_kilograms": %s, "basket_overflow_count": %s, "grove_unpicked_share": %s, "ladder_move_count": %s}, "by_station": {"picker": {"tree_yield_kilograms": %s}, "basket": {"basket_overflow_count": %s}}}' \
    "$name" "$1" "$2" "$3" "$4" "$1" "$2"
}

# The object of one orchard on stdout, without a newline; returns 0, or 3 when it is refused.
entry() {
  if [ ! -f "$1" ]; then
    printf '{"problem": "%s"}' "no such orchard"
    return 3
  fi
  name=$(basename -- "$1" .yaml)
  hands=$(tr '\n' ' ' <"$1" | tr -d "'\"" | sed -n 's/.*hands:[ {]*value: *\([^ ,}]*\).*/\1/p')
  case "$hands" in
  1) answer 80 0 0.4 8 ;;
  2) answer 120 0 0.2 14 ;;
  3) answer 150 2 0.1 20 ;;
  *)
    printf '{"problem": "%s"}' "the orchard has no hands this stub answers"
    return 3
    ;;
  esac
}

[ "${1:-}" = season ] || fail "usage: stub-simulate-orchard.sh season --length long <orchard>"
[ "${2:-}" = --length ] && [ "${3:-}" = long ] || fail "season takes --length long"

if [ "${4:-}" = --all ]; then
  shift 4
  [ $# -ge 1 ] || fail "season --all takes one orchard or more"
  [ -z "${starts:-}" ] || printf 'batch %s\n' "$#" >>"$starts"
  sep=
  printf '{"seasons": ['
  for orchard in "$@"; do
    printf '%s' "$sep"
    entry "$orchard" || :
    sep=', '
  done
  printf ']}\n'
  exit 0
fi

[ -z "${starts:-}" ] || printf 'single\n' >>"$starts"
[ $# -eq 4 ] || fail "season takes one orchard"
entry "$4"
code=$?
printf '\n'
exit "$code"
