#!/bin/sh
# Tests of scripts/replay-answers.sh: it prints the recorded answer of the case its last argument
# names and exits with the recorded code; the arguments before the document are ignored; a case
# without a recorded answer, a bad exit file and bad usage exit 2 with a line on stderr and print
# nothing on stdout. The recorded cases under fixtures/answers replay byte for byte.

set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/.." && pwd)
sut=$here/replay-answers.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/replay-answers-test.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

fail() { echo "replay-answers.test: FAIL: $1" >&2; exit 1; }

# expect <exit> <label> [args...] : run and compare the exit code; stdout in $work/out, stderr
# in $work/err
expect() {
  want=$1; label=$2; shift 2
  got=0
  sh "$sut" "$@" > "$work/out" 2> "$work/err" || got=$?
  [ "$got" -eq "$want" ] || { cat "$work/out" "$work/err" >&2; fail "$label: exit $got, wanted $want"; }
}

answers=$work/answers
mkdir -p "$answers" "$work/pack/docs"
printf '{"zz": 1}\n' > "$answers/zz_pass.stdout.json"
echo 0 > "$answers/zz_pass.exit"
printf '{"zz": 2}\n' > "$answers/zz_fail.stdout.json"
echo 1 > "$answers/zz_fail.exit"
printf '{"zz": 3}\n' > "$answers/zz_bad.stdout.json"
echo nope > "$answers/zz_bad.exit"
printf '{"zz": 4}\n' > "$answers/zz_no_exit.stdout.json"

expect 0 "a case that passed" "$answers" zz_verb --json "$work/pack/docs/zz_pass.yaml"
cmp -s "$work/out" "$answers/zz_pass.stdout.json" || fail "a case that passed: not its answer"
[ ! -s "$work/err" ] || fail "a case that passed: stderr"

expect 1 "a case that failed" "$answers" zz_verb "docs/zz_fail.yaml"
cmp -s "$work/out" "$answers/zz_fail.stdout.json" || fail "a case that failed: not its answer"

expect 0 "no arguments before the document, a .yml file" "$answers" zz_pass.yml
cmp -s "$work/out" "$answers/zz_pass.stdout.json" || fail ".yml: not its answer"

expect 2 "no recorded answer" "$answers" zz_verb docs/zz_other.yaml
[ ! -s "$work/out" ] || fail "no recorded answer: stdout"
grep -q 'no recorded answer of zz_other' "$work/err" || fail "no recorded answer: not named"

expect 2 "no exit file" "$answers" zz_no_exit.yaml
[ ! -s "$work/out" ] || fail "no exit file: stdout"

expect 2 "an exit file without a number" "$answers" zz_bad.yaml
[ ! -s "$work/out" ] || fail "a bad exit file: stdout"

expect 2 "no document"  "$answers"
expect 2 "no arguments"
expect 2 "no such directory" "$work/none" zz_pass.yaml

# The recorded cases replay as their pack's tool answered.
n=0
for exit_file in "$root"/fixtures/answers/*/*/*.exit; do
  [ -f "$exit_file" ] || continue
  stem=${exit_file%.exit}
  expect "$(cat "$exit_file")" "recorded ${stem#"$root"/}" "$(dirname "$exit_file")" zz_verb "$stem.yaml"
  cmp -s "$work/out" "$stem.stdout.json" || fail "recorded ${stem#"$root"/}: not its answer"
  n=$((n + 1))
done
[ "$n" -gt 0 ] || fail "no recorded case under fixtures/answers"

echo "replay-answers.test: ok ($n recorded case(s))"
