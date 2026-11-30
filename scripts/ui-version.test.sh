#!/bin/sh
# Tests of scripts/ui-version.sh: both sides of the rule that @beyond10x/metaspec-ui has the
# workspace version of Cargo.toml and is pinned at it, on a stand-in repository; `sync` makes a
# differing one agree; this repository agrees; the release workflow's version job runs the check.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname -- "$here")
sut=$here/ui-version.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/ui-version-test.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM
cases=0

fail() { echo "ui-version.test: FAIL: $1" >&2; exit 1; }

# expect <exit> <label> <args...> : run the script and compare the exit code; output in $work/out
expect() {
  want=$1; label=$2; shift 2
  cases=$((cases + 1))
  got=0
  sh "$sut" "$@" > "$work/out" 2>&1 || got=$?
  [ "$got" -eq "$want" ] || { cat "$work/out" >&2; fail "$label: exit $got, wanted $want"; }
}

# fixture <dir> <cargo> <ui> <docusaurus pin> <site pin> <lock version> <lock pin>
fixture() {
  d=$1
  mkdir -p "$d/web/ui" "$d/web/docusaurus" "$d/web/site"
  printf '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "%s"\nedition = "2024"\n' "$2" > "$d/Cargo.toml"
  printf '{\n  "name": "@beyond10x/metaspec-ui",\n  "version": "%s",\n  "license": "Apache-2.0"\n}\n' "$3" > "$d/web/ui/package.json"
  printf '{\n  "name": "@beyond10x/metaspec-docusaurus",\n  "version": "0.1.0",\n  "peerDependencies": {\n    "@beyond10x/metaspec-ui": "%s",\n    "react": "^19.0.0"\n  }\n}\n' "$4" > "$d/web/docusaurus/package.json"
  printf '{\n  "name": "site",\n  "version": "0.0.0",\n  "dependencies": {\n    "@beyond10x/metaspec-ui": "%s"\n  }\n}\n' "$5" > "$d/web/site/package.json"
  printf '{\n  "packages": {\n    "site": {\n      "name": "site",\n      "version": "0.0.0",\n      "dependencies": {\n        "@beyond10x/metaspec-ui": "%s",\n        "react": "19.3.1"\n      }\n    },\n    "ui": {\n      "name": "@beyond10x/metaspec-ui",\n      "version": "%s",\n      "license": "Apache-2.0"\n    }\n  }\n}\n' "$7" "$6" > "$d/web/package-lock.json"
}

fixture "$work/same" 1.4.2 1.4.2 1.4.2 1.4.2 1.4.2 1.4.2
expect 0 "all at the workspace version" check "$work/same"
grep -q '1.4.2, as Cargo.toml' "$work/out" || fail "the passing check does not name the version"

fixture "$work/ui" 1.4.2 1.4.1 1.4.2 1.4.2 1.4.2 1.4.2
expect 1 "web/ui behind Cargo.toml" check "$work/ui"
grep -q 'web/ui/package.json is 1.4.1' "$work/out" || fail "the check does not name web/ui's version"

fixture "$work/pin" 1.4.2 1.4.2 1.4.2 1.4.0 1.4.2 1.4.2
expect 1 "web/site pins another version" check "$work/pin"
grep -q 'web/site/package.json pins @beyond10x/metaspec-ui 1.4.0' "$work/out" || fail "the check does not name the pin"

fixture "$work/lock" 1.4.2 1.4.2 1.4.2 1.4.2 1.4.1 1.4.2
expect 1 "the lock holds web/ui at another version" check "$work/lock"

fixture "$work/lockpin" 1.4.2 1.4.2 1.4.2 1.4.2 1.4.2 1.3.0
expect 1 "the lock pins another version" check "$work/lockpin"

fixture "$work/sync" 2.0.0 1.4.1 1.4.1 1.4.1 1.4.1 1.4.1
cp "$work/sync/web/docusaurus/package.json" "$work/docusaurus.before"
expect 1 "before sync" check "$work/sync"
expect 0 "sync" sync "$work/sync"
expect 0 "after sync" check "$work/sync"
grep -q '"version": "2.0.0"' "$work/sync/web/ui/package.json" || fail "sync did not rewrite web/ui's version"
grep -q '"@beyond10x/metaspec-ui": "2.0.0",' "$work/sync/web/docusaurus/package.json" || fail "sync dropped the comma of a pin"
sed 's/2\.0\.0/1.4.1/' "$work/sync/web/docusaurus/package.json" | cmp -s - "$work/docusaurus.before" \
  || fail "sync changed more of web/docusaurus/package.json than the pin"
grep -q '"version": "0.1.0"' "$work/sync/web/docusaurus/package.json" || fail "sync rewrote the version of web/docusaurus"

mkdir -p "$work/none"
printf '[workspace.package]\nversion = "x"\n' > "$work/none/Cargo.toml"
expect 2 "Cargo.toml names no version" check "$work/none"
expect 2 "no mode" ""
expect 2 "an unknown mode" bump "$work/same"

expect 0 "this repository" check "$root"

cases=$((cases + 1))
awk '$0 == "  version:" {on = 1; next} on && /^  [a-z][a-z-]*:$/ {exit} on {print}' "$root/.github/workflows/release.yml" \
  | grep -qx '        run: sh scripts/ui-version.sh check' \
  || fail "the version job of release.yml does not run scripts/ui-version.sh check"

echo "ui-version.test: $cases cases pass"
