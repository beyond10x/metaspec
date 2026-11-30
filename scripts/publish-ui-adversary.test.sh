#!/bin/sh
# Adversarial tests of .github/workflows/publish-ui.yml: the real publish is reachable only from a
# pushed version tag. publish-ui.test.sh checks that the publish job's `if:` *contains* the tag
# condition, so an `if:` that adds `|| <anything>` passes it; these check the whole line, and the
# triggers by their keys.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
workflow=${PUBLISH_UI_WORKFLOW:-$(dirname -- "$here")/.github/workflows/publish-ui.yml}
cases=0

fail() { echo "publish-ui-adversary.test: FAIL: $1" >&2; exit 1; }
[ -f "$workflow" ] || fail "no $workflow"

job() { awk -v k="  $1:" '$0 == k {on = 1; next} on && /^  [^ #]/ {exit} on {print}' "$workflow"; }

# The triggers: the keys at two spaces under `on:` are exactly push and pull_request; push has
# only tags.
cases=$((cases + 1))
keys=$(awk '/^on:$/ {on = 1; next} on && /^[^ ]/ {exit} on && /^  [^ ]/ {print}' "$workflow" | tr -d ' ' | tr '\n' ' ')
[ "$keys" = "push: pull_request: " ] || fail "the triggers are '$keys', wanted 'push: pull_request: '"
cases=$((cases + 1))
push=$(awk '/^  push:$/ {on = 1; next} on && /^  [^ ]/ {exit} on && /^    [^ ]/ {print}' "$workflow" | tr -d ' ' | tr '\n' ' ')
[ "$push" = "tags: " ] || fail "push has '$push', wanted only 'tags: '"

# The publish job: its `if:` line is the tag condition and nothing else, at the job's level.
publish=$(job publish)
cases=$((cases + 1))
ifs=$(printf '%s\n' "$publish" | grep -c '^    if:' || true)
[ "$ifs" -eq 1 ] || fail "the publish job has $ifs if: lines at its level, wanted 1"
cases=$((cases + 1))
printf '%s\n' "$publish" | grep -qx "    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/')" \
  || fail "the publish job's if: is not exactly the tag condition: $(printf '%s\n' "$publish" | grep '^    if:')"
cases=$((cases + 1))
printf '%s\n' "$publish" | grep -qx '    environment: npm' || fail "the publish job's environment is not exactly npm"

# No other job holds a token or an environment.
cases=$((cases + 1))
jobs=$(awk '/^jobs:$/ {on = 1; next} on && /^  [^ #]/ {sub(":$", ""); sub("^  ", ""); print}' "$workflow")
for j in $jobs; do
  [ "$j" = publish ] && continue
  if job "$j" | grep -qE 'secrets\.|environment:|id-token'; then fail "job $j holds a secret, an environment or id-token"; fi
done

echo "publish-ui-adversary.test: $cases cases pass"
