#!/bin/sh
# record-layering.sh: write the recorded compile answer of the tests of the measure layering, and
# the digests of what it is compiled from (D425).
#
#   scripts/record-layering.sh           write fixtures/ess/layering/compile.json and
#                                        fixtures/ess/layering/sources.sha256
#   scripts/record-layering.sh --check   compile again and compare: the bytes of the answer with
#                                        the committed compile.json, and the digests with the
#                                        committed sources.sha256 (task check:layering:slow)
#
# The source: the blocks of the fixture pack harbor (fixtures/packs/harbor/blocks), copied to
# target/record-layering/blocks, with fixtures/ess/layering/source.patch applied: two fields of
# the entity of quay (layer 1) that name the identity types of the entities of vessel (layer 2)
# and of berth (layer 1, which depends on quay already), one upward edge and one cycle of two
# blocks inside one layer. ess compiles it there, `ess specify compile --path . --format json`,
# with the ess its ess-inputs.yaml requires.
#
# sources.sha256 is in the form sha256sum writes, paths from the repository root: every file of
# those blocks, the patch, this script and the answer. The test step compares those digests and
# runs no ess (tests/cases/quality/layering.rs); this script is not part of `task check`.
#
# Needs ess, git (git apply, in place of patch, which not every host has) and sha256sum. Exit 0: written, or (--check) equal. Exit 1 (--check): the
# answer or a digest differs. Exit 2: bad usage, or a tool failed.

set -eu

usage() {
  echo "usage: scripts/record-layering.sh [--check]" >&2
  exit 2
}

check=no
case "$#:${1-}" in
  0:) ;;
  1:--check) check=yes ;;
  *) usage ;;
esac

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
blocks=fixtures/packs/harbor/blocks
here=fixtures/ess/layering
work=target/record-layering
rm -rf "$work"
mkdir -p "$work"
cp -R "$blocks" "$work/blocks"
git apply -p1 --directory="$work/blocks" "$here/source.patch" > "$work/patch.log" 2>&1 || {
  echo "record-layering: $here/source.patch does not apply to $blocks:" >&2
  cat "$work/patch.log" >&2
  exit 2
}
(cd "$work/blocks" && ess specify compile --path . --format json) > "$work/compile.json" 2> "$work/compile.log" || {
  echo "record-layering: ess specify compile failed:" >&2
  cat "$work/compile.log" >&2
  exit 2
}

# digests <answer>: sources.sha256 with <answer> as the bytes of the answer
digests() {
  find "$blocks" -type f | LC_ALL=C sort | while read -r file; do
    printf '%s  %s\n' "$(sha256sum < "$file" | cut -d' ' -f1)" "$file"
  done
  printf '%s  %s\n' "$(sha256sum < "$here/source.patch" | cut -d' ' -f1)" "$here/source.patch"
  printf '%s  %s\n' "$(sha256sum < scripts/record-layering.sh | cut -d' ' -f1)" scripts/record-layering.sh
  printf '%s  %s\n' "$(sha256sum < "$1" | cut -d' ' -f1)" "$here/compile.json"
}

if [ "$check" = no ]; then
  cp "$work/compile.json" "$here/compile.json"
  digests "$here/compile.json" > "$here/sources.sha256"
  echo "record-layering: wrote $here/compile.json and $here/sources.sha256"
  exit 0
fi

status=0
if ! cmp -s "$work/compile.json" "$here/compile.json"; then
  echo "record-layering: ess compiles other bytes than $here/compile.json ($work/compile.json); run scripts/record-layering.sh" >&2
  status=1
fi
digests "$work/compile.json" > "$work/sources.sha256"
if ! cmp -s "$work/sources.sha256" "$here/sources.sha256"; then
  echo "record-layering: the digests differ from $here/sources.sha256:" >&2
  diff "$here/sources.sha256" "$work/sources.sha256" >&2 || true
  status=1
fi
[ "$status" = 0 ] && echo "record-layering: ess compiles the bytes of $here/compile.json, and the digests are those of $here/sources.sha256"
exit "$status"
