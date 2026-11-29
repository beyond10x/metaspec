#!/bin/sh
# A check stub for the tests of the rules a check did not run and of the arguments a document
# class is checked with (`not_run` and `classes` of the check adapter). It implements no rule and
# knows no pack; it answers in a shape of its own:
#
#   stub-check-companion.sh [--against <file>] <document>
#
# Without --against, exit 0 and one object:
#
#   {"ok": true, "problems": [], "skipped": ["first_rule", "second_rule"]}
#
# the document is fine, and the two rules that read a companion file did not run.
#
# With --against <file>, the document is read against that companion, and the object is the one
# entry of a list: exit 1 and
#
#   [{"ok": false, "problems": [{"rule": "against_companion", "hard": true,
#     "text": "<document> read against <file>"}], "skipped": []}]
#
# Exit 2 with {"error": ...} when the document or the companion is no file, or on wrong
# arguments.

fail() {
  printf '{"error": "%s"}\n' "$1"
  exit 2
}

against=
if [ "${1:-}" = --against ]; then
  [ $# -ge 2 ] || fail "--against takes a file"
  against=$2
  shift 2
fi
[ $# -eq 1 ] || fail "usage: stub-check-companion.sh [--against <file>] <document>"
[ -f "$1" ] || fail "no such document"

if [ -z "$against" ]; then
  printf '{"ok": true, "problems": [], "skipped": ["first_rule", "second_rule"]}\n'
  exit 0
fi
[ -f "$against" ] || fail "no such companion"
printf '[{"ok": false, "problems": [{"rule": "against_companion", "hard": true, "text": "%s read against %s"}], "skipped": []}]\n' "$1" "$against"
exit 1
