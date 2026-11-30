#!/bin/sh
# Tests of scripts/ui-pack-files.mjs, which check-ui-package.sh uses to read the files of
# `npm pack --dry-run --json`: npm 10 writes a list with one entry per package, npm 11 and later an
# object keyed by the package name. Both give the same paths; any other shape fails with a message.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname -- "$here")
dir=$root/target/check-ui-package-test
read=$here/ui-pack-files.mjs
cases=0

fail() { echo "check-ui-package.test: FAIL: $1" >&2; exit 1; }
command -v node > /dev/null || fail "no node on PATH"
rm -rf "$dir"
mkdir -p "$dir"

files='"files": [{"path": "package.json", "size": 1, "mode": 420}, {"path": "dist/element.js", "size": 2, "mode": 420}, {"path": "LICENSE", "size": 3, "mode": 420}]'
want=$(printf '%s\n' LICENSE dist/element.js package.json)

printf '[{"id": "@beyond10x/metaspec-ui@0.2.0", "name": "@beyond10x/metaspec-ui", %s}]\n' "$files" > "$dir/npm10.json"
printf '{"@beyond10x/metaspec-ui": {"id": "@beyond10x/metaspec-ui@0.2.0", "name": "@beyond10x/metaspec-ui", %s}}\n' "$files" > "$dir/npm12.json"
for shape in npm10 npm12; do
  cases=$((cases + 1))
  got=$(node "$read" "$dir/$shape.json" | sort) || fail "$shape: exit $?"
  [ "$got" = "$want" ] || fail "$shape: got '$(echo "$got" | tr '\n' ' ')', wanted '$(echo "$want" | tr '\n' ' ')'"
done

printf '%s\n' '[]' > "$dir/empty-list.json"
printf '%s\n' '{}' > "$dir/empty-object.json"
printf '%s\n' '{"a": {"files": []}, "b": {"files": []}}' > "$dir/two.json"
printf '%s\n' '[{"name": "a"}]' > "$dir/no-files.json"
printf '%s\n' '{"a": {"files": [{"size": 1}]}}' > "$dir/no-path.json"
printf '%s\n' 'npm error' > "$dir/not-json.json"
for bad in empty-list empty-object two no-files no-path not-json; do
  cases=$((cases + 1))
  if node "$read" "$dir/$bad.json" > "$dir/$bad.out" 2> "$dir/$bad.err"; then fail "$bad: exit 0, wanted a failure"; fi
  grep -q '^ui-pack-files: ' "$dir/$bad.err" || fail "$bad: no message of ui-pack-files: $(head -3 "$dir/$bad.err" | tr '\n' ' ')"
  if grep -q 'TypeError' "$dir/$bad.err"; then fail "$bad: a TypeError, not a message"; fi
done

echo "check-ui-package.test: $cases cases pass"
