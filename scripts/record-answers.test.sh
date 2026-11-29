#!/bin/sh
# Tests of scripts/record-answers.sh, on a copy of it in a root of the test's own with an
# invented pack: without --filter it writes the tool's stdout byte for byte and its exit code;
# with --filter <jq program> it writes what the filter makes of stdout (compact JSON) and the same
# exit code, and nothing else changes; a filter that does not apply to an answer and bad usage
# exit 2 with a line on stderr.

set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/record-answers-test.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

fail() { echo "record-answers.test: FAIL: $1" >&2; exit 1; }

root=$work/root
mkdir -p "$root/scripts" "$root/packs" "$root/fixtures/answers/zz_pack/zz_class" "$work/pack"
cp "$here/record-answers.sh" "$root/scripts/"
sut=$root/scripts/record-answers.sh
cat > "$root/packs/zz_pack.yaml" << 'EOF'
tool:
  run: [sh, zz_tool.sh]
  verbs:
    check:
      args: [zz_check, --json]
EOF
# The tool answers with the path it was given and exits 1 for a document named zz_fail.
cat > "$work/pack/zz_tool.sh" << 'EOF'
case "$3" in
  *zz_text*) echo "zz no json"; exit 0 ;;
esac
printf '{\n  "file": "%s",\n  "keep": [1, 2]\n}\n' "$3"
case "$3" in *zz_fail*) exit 1 ;; esac
exit 0
EOF
cases=$root/fixtures/answers/zz_pack/zz_class
echo 'zz: 1' > "$cases/zz_pass.yaml"
echo 'zz: 2' > "$cases/zz_fail.yaml"

# expect <exit> <label> [args...]: run and compare the exit code; output in $work/out
expect() {
  want=$1; label=$2; shift 2
  got=0
  sh "$sut" "$@" > "$work/out" 2>&1 || got=$?
  [ "$got" -eq "$want" ] || { cat "$work/out" >&2; fail "$label: exit $got, wanted $want"; }
}

expect 0 "without a filter" zz_pack "$work/pack"
printf '{\n  "file": "%s",\n  "keep": [1, 2]\n}\n' "$cases/zz_pass.yaml" > "$work/want"
cmp -s "$cases/zz_pass.stdout.json" "$work/want" || fail "without a filter: not stdout byte for byte"
[ "$(cat "$cases/zz_pass.exit")" = 0 ] || fail "without a filter: exit file of zz_pass"
[ "$(cat "$cases/zz_fail.exit")" = 1 ] || fail "without a filter: exit file of zz_fail"

expect 0 "with a filter" --filter '{keep}' zz_pack "$work/pack"
printf '{"keep":[1,2]}\n' > "$work/want"
cmp -s "$cases/zz_pass.stdout.json" "$work/want" || fail "with a filter: not the filtered answer"
cmp -s "$cases/zz_fail.stdout.json" "$work/want" || fail "with a filter: zz_fail not filtered"
[ "$(cat "$cases/zz_fail.exit")" = 1 ] || fail "with a filter: the exit code changed"
if grep -q "$work" "$cases"/*.stdout.json; then fail "with a filter: a path was written"; fi
[ "$(find "$cases" -type f | wc -l | tr -d ' ')" = 6 ] || fail "with a filter: a file other than the answers was left"

echo 'zz: 3' > "$cases/zz_text.yaml"
expect 2 "a filter that does not apply" --filter '{keep}' zz_pack "$work/pack"
grep -q "zz_text" "$work/out" || fail "a filter that does not apply: the case is not named"
[ ! -e "$cases/zz_text.stdout.json" ] || fail "a filter that does not apply: an answer was written"
rm "$cases/zz_text.yaml"

expect 2 "--filter without a program" --filter
expect 2 "--filter without pack and directory" --filter '{keep}'
expect 2 "no arguments"

echo "record-answers.test: ok"
