#!/bin/sh
# Adversarial tests of scripts/replay-answers.sh: file names with a space, a leading `-`, a glob
# character and a dot; an answers directory whose path has a space; a document path given after
# options that look like the script's own. Each case prints its recorded answer byte for byte and
# exits with its recorded code.

set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
sut=$here/replay-answers.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/replay-answers-adversary.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

fail() { echo "replay-answers.adversary.test: FAIL: $1" >&2; exit 1; }

# expect <exit> <label> [args...]
expect() {
  want=$1; label=$2; shift 2
  got=0
  sh "$sut" "$@" > "$work/out" 2> "$work/err" || got=$?
  [ "$got" -eq "$want" ] || { cat "$work/out" "$work/err" >&2; fail "$label: exit $got, wanted $want"; }
}

answers="$work/zz answers dir"
mkdir -p "$answers"

record() {
  printf '{"zz": "%s"}\n' "$1" > "$answers/$1.stdout.json"
  echo "$2" > "$answers/$1.exit"
}

record "zz with space" 0
record "-zz_dash" 1
record "zz*star" 0
record "zz.dotted" 0
record "zz_plain" 0

for name in "zz with space" "-zz_dash" "zz*star" "zz.dotted"; do
  code=$(cat "$answers/$name.exit")
  expect "$code" "$name" "$answers" zz_verb --json "docs/$name.yaml"
  cmp -s "$work/out" "$answers/$name.stdout.json" || fail "$name: not its answer"
  [ ! -s "$work/err" ] || fail "$name: stderr"
done

# A document given bare, its name starting with `-`.
expect 1 "a bare document with a leading dash" "$answers" "-zz_dash.yaml"
cmp -s "$work/out" "$answers/-zz_dash.stdout.json" || fail "bare -zz_dash: not its answer"

# A glob character in the document name matches no other case.
expect 2 "a glob matches nothing" "$answers" "zz*.yaml"
[ ! -s "$work/out" ] || fail "a glob: stdout"

# Arguments that look like options of a shell tool, then the document.
expect 0 "options before the document" "$answers" -- -n -e "zz_plain.yaml"
cmp -s "$work/out" "$answers/zz_plain.stdout.json" || fail "options: not its answer"

echo "replay-answers.adversary.test: ok"
