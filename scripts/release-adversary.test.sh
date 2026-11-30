#!/bin/sh
# Cases added by the adversarial pass on story:release-binaries: what
# .github/workflows/release.yml must keep that scripts/release.test.sh does not check. The
# scripts of two steps (the version check and the SHA256SUMS step) are taken out of the workflow
# and run; the guards of publication (who may write, which event attaches, which pull requests
# run the workflow, which binary is packed) are read from the job they belong to.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(dirname -- "$here")
workflow=$root/.github/workflows/release.yml
work=$(mktemp -d "${TMPDIR:-/tmp}/release-adversary.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

fail() { echo "release-adversary.test: FAIL: $1" >&2; exit 1; }

[ -f "$workflow" ] || fail "workflow: $workflow missing"

# run_block <anchor> : the `run: |` script of the first step at or after the line matching the
# fixed text <anchor>, dedented.
run_block() {
  awk -v anchor="$1" '
    !found && index($0, anchor) { found = 1 }
    found && !inrun && /^ *run: \|$/ { inrun = 1; match($0, /^ */); ind = RLENGTH; next }
    inrun {
      if ($0 ~ /^ *$/) { print ""; next }
      match($0, /^ */)
      if (RLENGTH <= ind) exit
      print substr($0, ind + 3)
    }
  ' "$workflow"
}

# job <name> : the lines of the job <name> under `jobs:`.
job() {
  awk -v name="  $1:" '
    $0 == name { injob = 1; print; next }
    injob && /^  [A-Za-z_-]+:/ { exit }
    injob { print }
  ' "$workflow"
}

version=$(sed -n '/^\[workspace.package\]$/,/^\[/s/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml")
[ -n "$version" ] || fail "Cargo.toml names no workspace version"

# --- the version step refuses a tag that is not the workspace version
script=$(run_block 'id: version')
[ -n "$script" ] || fail "version: no run block after 'id: version'"
mkdir -p "$work/version"
cp "$root/Cargo.toml" "$work/version/"
# version_step <ref_type> <tag> : the exit of the step's script
version_step() {
  : > "$work/version/output"
  got=0
  (cd "$work/version" && env REF_TYPE="$1" TAG="$2" GITHUB_OUTPUT="$work/version/output" \
    sh -c "$script") > "$work/version/log" 2>&1 || got=$?
  echo "$got"
}
[ "$(version_step tag "$version")" = 0 ] || { cat "$work/version/log" >&2; fail "version: the tag $version of the workspace version is refused"; }
grep -qx "version=$version" "$work/version/output" || fail "version: no output version=$version"
[ "$(version_step tag 9.9.9)" != 0 ] || fail "version: a tag 9.9.9 that is not the workspace version $version builds"
[ "$(version_step tag "$version-rc1")" != 0 ] || fail "version: the tag $version-rc1 builds"
[ "$(version_step branch main)" = 0 ] || fail "version: a branch run is refused"

# --- the SHA256SUMS step: exactly the five archives of the version, else it fails
script=$(run_block 'name: Write SHA256SUMS over the five archives')
[ -n "$script" ] || fail "sums: no run block"
targets="x86_64-unknown-linux-gnu.tar.gz aarch64-unknown-linux-gnu.tar.gz x86_64-apple-darwin.tar.gz aarch64-apple-darwin.tar.gz x86_64-pc-windows-msvc.zip"
# sums_step <case> <file>... : the exit of the step's script over a dist holding <file>...
sums_step() {
  dir=$work/sums-$1
  shift
  mkdir -p "$dir/scripts" "$dir/dist"
  cp "$root/scripts/release.sh" "$dir/scripts/"
  for f in "$@"; do echo "$f" > "$dir/dist/$f"; done
  got=0
  (cd "$dir" && env VERSION=1.2.3 sh -c "$script") > "$dir/log" 2>&1 || got=$?
  echo "$got"
}
five=
for t in $targets; do five="$five metaspec-1.2.3-$t"; done
# shellcheck disable=SC2086
[ "$(sums_step five $five)" = 0 ] || { cat "$work/sums-five/log" >&2; fail "sums: five archives are refused"; }
[ "$(wc -l < "$work/sums-five/dist/SHA256SUMS" | tr -d ' ')" = 5 ] || fail "sums: SHA256SUMS does not list five"
# shellcheck disable=SC2086
[ "$(sums_step four ${five% *})" != 0 ] || fail "sums: four archives pass"
# shellcheck disable=SC2086
[ "$(sums_step six $five metaspec-1.2.3-riscv64gc-unknown-linux-gnu.tar.gz)" != 0 ] || fail "sums: a sixth archive passes"
# shellcheck disable=SC2086
[ "$(sums_step other ${five% *} metaspec-1.2.2-x86_64-pc-windows-msvc.zip)" != 0 ] || fail "sums: an archive of another version passes"

# --- who may write: contents: read for the workflow, contents: write in the attach job alone
top=$(awk '/^permissions:/ { p = 1; next } p && /^[^ ]/ { exit } p { print }' "$workflow")
[ "$top" = "  contents: read" ] || fail "permissions: the workflow grants '$top', wanted '  contents: read'"
[ "$(grep -c 'write' "$workflow")" = 1 ] || fail "permissions: 'write' is granted more than once"
job attach | grep -qE '^      contents: write$' || fail "permissions: attach does not hold contents: write"
for j in version answer build sums; do
  job "$j" | grep -q '^    permissions:' && fail "permissions: the job $j grants its own permissions"
done

# --- only a tag push attaches; workflow_dispatch on a tag ref does not
cond=$(job attach | sed -n 's/^    if: //p')
case "$cond" in
  *"github.event_name == 'push'"*"startsWith(github.ref, 'refs/tags/')"*) ;;
  *) fail "attach: runs on '$cond', not only on a push of a tag" ;;
esac

# --- a pull request that changes the workflow or one of its scripts runs it (D320, CHANGELOG)
paths=$(awk '/^  pull_request:/ { p = 1; next } p && /^  [a-z]/ { exit } p { print }' "$workflow")
for p in .github/workflows/release.yml scripts/release.sh scripts/ess-replay.rs; do
  printf '%s\n' "$paths" | grep -qE "^ +- $p\$" || fail "pull_request: a change of $p does not run the workflow"
done

# --- the binary smoked is the binary built and the binary packed
built=$(job build | grep -c 'cargo build --locked --release -p metaspec --target "\$TARGET"')
[ "$built" = 1 ] || fail "build: no 'cargo build --locked --release -p metaspec --target \$TARGET'"
binary='"target/$TARGET/release/metaspec$EXE"'
job build | grep -F 'scripts/release.sh smoke' | grep -qF "$binary" || fail "build: smoke runs another binary than $binary"
job build | grep -F 'scripts/release.sh archive' | grep -qF "$binary" || fail "build: archive packs another binary than $binary"

echo "release-adversary.test: ok"
