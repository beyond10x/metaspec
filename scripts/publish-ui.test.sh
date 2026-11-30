#!/bin/sh
# Tests of .github/workflows/publish-ui.yml, which publishes @beyond10x/metaspec-ui: a pull request
# runs only `npm publish --dry-run`, with no token; the real publish is one job, after the pack job,
# behind a pushed version tag, the protected environment `npm` and the repository variable
# METASPEC_UI_PUBLISH set to `yes` (the job `allowed`, which it needs, runs only then; D479).
#
# The triggers and each job's `if:` are compared whole, not searched for a substring, so an added
# trigger or an `||` in a condition fails. Run with no PUBLISH_UI_WORKFLOW, the test also runs itself
# on mutants of the workflow under target/publish-ui-mutants and fails if one of them passes.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname -- "$here")
workflow=${PUBLISH_UI_WORKFLOW:-$root/.github/workflows/publish-ui.yml}
cases=0

fail() { echo "publish-ui.test: FAIL: $1" >&2; exit 1; }
[ -f "$workflow" ] || fail "no $workflow"

# job <name>: the lines of one job, from its key to the next job's key.
job() { awk -v k="  $1:" 'on && /^  [^ #]/ {exit} $0 == k {on = 1; next} on {print}' "$workflow"; }
# keys <indent> <text>: the keys at exactly <indent> spaces, one line, space-separated.
keys() { printf '%s\n' "$2" | awk -v n="$1" '{ m = match($0, /[^ ]/) } m == n + 1 && /^ *[A-Za-z_][A-Za-z0-9_-]*:/ { sub(/^ */, ""); sub(/:.*/, ""); printf "%s ", $0 }'; }
# exactly <label> <got> <want>
exactly() { cases=$((cases + 1)); [ "$2" = "$3" ] || fail "$1: '$2', wanted '$3'"; }
# has <label> <text> <fixed string>: the text holds the string.
has() { cases=$((cases + 1)); printf '%s\n' "$2" | grep -qF -- "$3" || fail "$1: no '$3'"; }
# lacks <label> <text> <fixed string>: the text does not hold the string.
lacks() { cases=$((cases + 1)); if printf '%s\n' "$2" | grep -qF -- "$3"; then fail "$1: '$3'"; fi; }
# line <label> <text> <key>: the one value of `<key>:` at the job's level (4 spaces).
line() {
  n=$(printf '%s\n' "$2" | grep -c "^    $3:" || true)
  [ "$n" -eq 1 ] || fail "$1: $n '$3:' lines at the job's level, wanted 1"
  printf '%s\n' "$2" | sed -n "s/^    $3: *//p"
}

on=$(awk '/^on:$/ {on = 1; next} on && /^[^ ]/ {exit} on {print}' "$workflow")
exactly "triggers" "$(keys 2 "$on")" "push pull_request "
push=$(printf '%s\n' "$on" | awk '/^  push:$/ {on = 1; next} on && /^  [^ ]/ {exit} on {print}')
exactly "push" "$(keys 4 "$push")" "tags "
exactly "push tags" "$(printf '%s\n' "$push" | sed -n 's/^      - //p' | tr '\n' ' ')" "'[0-9]+.[0-9]+.[0-9]+' "
pr=$(printf '%s\n' "$on" | awk '/^  pull_request:$/ {on = 1; next} on && /^  [^ ]/ {exit} on {print}')
exactly "pull_request" "$(keys 4 "$pr")" "paths "
for t in workflow_dispatch workflow_call workflow_run repository_dispatch schedule pull_request_target; do
  lacks "no trigger $t" "$(cat "$workflow")" "$t"
done

jobs=$(awk '/^jobs:$/ {on = 1; next} on && /^[^ ]/ {exit} on {print}' "$workflow")
exactly "jobs" "$(keys 2 "$jobs")" "pack allowed publish "

pack=$(job pack)
has "pack" "$pack" "npm publish --dry-run"
has "pack" "$pack" "sh scripts/ui-version.sh check"
has "pack" "$pack" "sh scripts/check-ui-package.sh"
lacks "pack runs with no token" "$pack" "secrets."
lacks "pack runs with no token" "$pack" "NODE_AUTH_TOKEN"
lacks "pack runs with no token" "$pack" "registry-url"
lacks "pack runs with no token" "$pack" "id-token"
lacks "pack" "$pack" "environment:"
lacks "pack" "$pack" "    if:"

allowed=$(job allowed)
exactly "allowed if" "$(line allowed "$allowed" if)" "vars.METASPEC_UI_PUBLISH == 'yes'"
lacks "allowed holds no token" "$allowed" "secrets."
lacks "allowed holds no token" "$allowed" "id-token"
lacks "allowed" "$allowed" "environment:"
lacks "allowed" "$allowed" "needs:"

publish=$(job publish)
exactly "publish if" "$(line publish "$publish" if)" "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/')"
exactly "publish needs" "$(line publish "$publish" needs)" "[pack, allowed]"
exactly "publish environment" "$(line publish "$publish" environment)" "npm"
has "publish" "$publish" "NODE_AUTH_TOKEN: \${{ secrets.NPM_TOKEN }}"
lacks "publish is real" "$publish" "--dry-run"
lacks "publish runs after its needs succeed" "$publish" "always()"
lacks "publish runs after its needs succeed" "$publish" "failure()"
lacks "publish runs after its needs succeed" "$publish" "cancelled()"

cases=$((cases + 1))
n=$(grep -c 'NODE_AUTH_TOKEN' "$workflow")
[ "$n" -eq 1 ] || fail "NODE_AUTH_TOKEN appears $n times, wanted once (the publish job)"
cases=$((cases + 1))
n=$(grep -c 'npm publish' "$workflow")
[ "$n" -eq 2 ] || fail "npm publish appears $n times, wanted twice (dry run and publish)"
cases=$((cases + 1))
n=$(grep -c 'secrets\.' "$workflow")
[ "$n" -eq 1 ] || fail "secrets. appears $n times, wanted once (the publish job)"

# Mutants of the workflow, each of which this test must refuse.
if [ -z "${PUBLISH_UI_WORKFLOW:-}" ]; then
  dir=$root/target/publish-ui-mutants
  rm -rf "$dir"
  mkdir -p "$dir"
  w=$root/.github/workflows/publish-ui.yml
  sed 's/^  pull_request:$/  workflow_dispatch:\n  pull_request:/' "$w" > "$dir/dispatch.yml"
  sed "s/^    if: github.event_name == 'push' && startsWith(github.ref, 'refs\/tags\/')$/& || github.event_name == 'workflow_dispatch'/" "$w" > "$dir/or-dispatch.yml"
  sed "s/^    if: github.event_name == 'push' && startsWith(github.ref, 'refs\/tags\/')$/    if: always() \&\& github.event_name == 'push' \&\& startsWith(github.ref, 'refs\/tags\/')/" "$w" > "$dir/always.yml"
  sed "s/^    if: vars.METASPEC_UI_PUBLISH == 'yes'$/    if: vars.METASPEC_UI_PUBLISH == 'yes' || true/" "$w" > "$dir/or-allowed.yml"
  sed "s/^    if: vars.METASPEC_UI_PUBLISH == 'yes'$/    if: vars.METASPEC_UI_PUBLISH != 'no'/" "$w" > "$dir/allowed-unset.yml"
  sed 's/^    needs: \[pack, allowed\]$/    needs: [pack]/' "$w" > "$dir/no-allowed.yml"
  sed 's/^    environment: npm$/    environment: npm-open/' "$w" > "$dir/environment.yml"
  sed 's/^    tags:$/    branches: [main]\n    tags:/' "$w" > "$dir/push-branch.yml"
  sed "s/^      - '\[0-9\]+.\[0-9\]+.\[0-9\]+'$/&\n      - '*'/" "$w" > "$dir/any-tag.yml"
  for m in "$dir"/*.yml; do
    cases=$((cases + 1))
    cmp -s "$m" "$w" && fail "mutant $(basename "$m") did not change the workflow"
    if PUBLISH_UI_WORKFLOW=$m sh "$0" > "$m.log" 2>&1; then fail "mutant $(basename "$m") passes"; fi
  done
fi

echo "publish-ui.test: $cases cases pass"
