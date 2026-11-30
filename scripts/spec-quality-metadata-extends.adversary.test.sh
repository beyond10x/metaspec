#!/bin/sh
# Cases added by the adversarial pass on story:metadata-kpis-root: the rows of
# scripts/acceptance.d/spec-quality-metadata.sh for a pack whose manifest extends its base,
# against `metaspec quality spec` on the same pack, on copies of fixtures/extends changed one way
# each. The part of the file that runs the extending packs is taken out of it (without the loop
# of fixtures/manifests and the three calls of the real packs) and sourced with a fake root
# whose fixtures/extends is the copy. Every row of the extending pack but quality:metadata-report
# (which reads ajv) must read the same on both sides; a pack metaspec refuses must stop the
# acceptance, as `metaspec quality spec` refuses it. Scenarios 10 to 14 came with the fix round
# (D630, D631).
#
# Needs target/debug/metaspec (or METASPEC), ess, yq and jq; skipped without them.

set -eu
LC_ALL=C
export LC_ALL

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
src=$(dirname -- "$here")
sut=$src/scripts/acceptance.d/spec-quality-metadata.sh
metaspec=${METASPEC:-$src/target/debug/metaspec}
for tool in ess yq jq; do
  command -v "$tool" > /dev/null 2>&1 || { echo "spec-quality-metadata-extends.adversary.test: skipped, no $tool"; exit 0; }
done
[ -x "$metaspec" ] || { echo "spec-quality-metadata-extends.adversary.test: skipped, no $metaspec"; exit 0; }

tmp=$(mktemp -d "${TMPDIR:-/tmp}/sqm-extends-adversary.XXXXXX")
trap 'rm -rf "$tmp"' EXIT INT TERM

awk '/^for md_file in "\$root"\/fixtures\/manifests\//{skip = 1} skip && /^done$/ {skip = 0; next} !skip' "$sut" \
  | grep -Ev '^md_metadata (orgspec|agenticspec|cloudspec) ' > "$tmp/part.sh"
grep -q '^md_ext=' "$tmp/part.sh" || { echo "no extends loop in $sut" >&2; exit 1; }

failed=0
bad() { echo "spec-quality-metadata-extends.adversary.test: FAIL: $1" >&2; failed=1; }

# scenario <name>: a fresh copy of fixtures/extends as <tmp>/<name>/fixtures/extends; prints
# the fake root
scenario() {
  r=$tmp/$1
  mkdir -p "$r/fixtures"
  cp -R "$src/fixtures/extends" "$r/fixtures/extends"
  echo "$r"
}

# acceptance <root>: sources the part with that root; rows in <root>/work/rows, exit in
# <root>/work/status, stderr in <root>/work/err
acceptance() {
  (
    root=$1
    work=$1/work
    mkdir -p "$work"
    : > "$work/rows"
    row() { printf '%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" "$5" >> "$work/rows"; }
    st=0
    ( . "$tmp/part.sh" ) 2> "$work/err" || st=$?
    echo "$st" > "$work/status"
  )
}

# agree <label> <root> <pack>: every row of <pack> but quality:metadata-report reads the same
# on both sides, and the kpis rows are there
agree() {
  acceptance "$2"
  st=$(cat "$2/work/status")
  [ "$st" -eq 0 ] || { cat "$2/work/err" >&2; bad "$1: the acceptance exited $st"; return 0; }
  grep -q "^$3	quality:metadata.kpis	" "$2/work/rows" || { bad "$1: no row quality:metadata.kpis of $3"; return 0; }
  awk -F '\t' -v p="$3" '$1 == p && $2 != "quality:metadata-report" && $3 != $4 { print }' "$2/work/rows" > "$2/work/differ"
  if [ -s "$2/work/differ" ]; then
    cat "$2/work/differ" >&2
    grep -A20 'names behind' "$2/work/err" >&2 || true
    bad "$1: the acceptance and metaspec quality spec differ"
  fi
}

# refused <label> <root> <pack>: metaspec quality spec refuses the pack, and the acceptance stops
# with the pack named
refused() {
  e=$2/fixtures/extends
  b=$(yq -r .extends "$e/manifests/$3.yaml")
  if "$metaspec" quality spec --manifest "$e/manifests/$3.yaml" --pack "$e/$3" \
    --extends "$e/manifests/$b.yaml" --base-pack "$e/$b" --json > "$2/spec.json" 2> "$2/spec.log"; then
    bad "$1: metaspec quality spec measured a pack it should refuse"
  fi
  acceptance "$2"
  st=$(cat "$2/work/status")
  [ "$st" -ne 0 ] || bad "$1: the acceptance went on with a pack metaspec refuses"
  grep -q "refused the pack $3" "$2/work/err" || { cat "$2/work/err" >&2; bad "$1: the refusal does not name $3"; }
}

# 1. The fixture as it is: blocks and kpis inherited.
r=$(scenario as-is)
agree "fixture as it is" "$r" workshop

# 2. Blocks inherited, the extending pack names its own catalogue.
r=$(scenario own-kpis)
yq -i '.kpis.path = "kpis/own.yaml"' "$r/fixtures/extends/manifests/workshop.yaml"
agree "own kpis, inherited blocks" "$r" workshop

# 3. Own blocks, kpis inherited.
r=$(scenario own-blocks)
cp -R "$r/fixtures/extends/lantern/blocks" "$r/fixtures/extends/workshop/blocks"
yq -i '.blocks = load("'"$r"'/fixtures/extends/manifests/lantern.yaml").blocks' "$r/fixtures/extends/manifests/workshop.yaml"
agree "own blocks, inherited kpis" "$r" workshop

# 4. The base names several catalogues: one described row, a number as id, a row without id.
r=$(scenario several)
cat > "$r/fixtures/extends/lantern/kpis/more.yaml" <<'EOF'
kpis:
  - id: zz_bright
    summary: zz described text.
    how: zz measured text.
  - id: 7
    summary: zz a number id.
  - summary: zz no id.
    how: zz still no id.
EOF
yq -i '.kpis.path = ["kpis/catalogue.yaml", "kpis/more.yaml"]' "$r/fixtures/extends/manifests/lantern.yaml"
agree "several catalogues in the base" "$r" workshop

# 5. The base names one catalogue under two spellings; metaspec reads one file once.
r=$(scenario two-spellings)
yq -i '.kpis.path = ["kpis/catalogue.yaml", "./kpis/catalogue.yaml"]' "$r/fixtures/extends/manifests/lantern.yaml"
agree "one catalogue under two spellings" "$r" workshop

# 6. A path through the parent directory, even one that stays in the base: the manifest schema refuses it.
r=$(scenario parent-path)
yq -i '.kpis.path = "../lantern/kpis/catalogue.yaml"' "$r/fixtures/extends/manifests/lantern.yaml"
refused "a catalogue path through .. inside the base" "$r" workshop

# 7. A catalogue file name with a space.
r=$(scenario space)
mv "$r/fixtures/extends/lantern/kpis/catalogue.yaml" "$r/fixtures/extends/lantern/kpis/the catalogue.yaml"
yq -i '.kpis.path = "kpis/the catalogue.yaml"' "$r/fixtures/extends/manifests/lantern.yaml"
agree "a catalogue path with a space" "$r" workshop

# 8. A glob as catalogue path: metaspec reads no glob there and refuses.
r=$(scenario glob)
yq -i '.kpis.path = "kpis/*.yaml"' "$r/fixtures/extends/manifests/lantern.yaml"
refused "a glob as catalogue path" "$r" workshop

# 9. A chain: the base extends a pack itself.
r=$(scenario chain)
e=$r/fixtures/extends
cp -R "$e/lantern" "$e/zz-ember"
yq '.pack = "zz-ember"' "$e/manifests/lantern.yaml" > "$e/manifests/zz-ember.yaml"
yq -i '.extends = "zz-ember"' "$e/manifests/lantern.yaml"
refused "an extends chain" "$r" workshop

# Cases of the fix round (D630, D631): the rest of the class of findings 5 and 7, a path the
# acceptance splits or a file it reads under two names, in the documents and the catalogues.

# 10. A pattern of the documents with a space in it.
r=$(scenario doc-space)
mv "$r/fixtures/extends/workshop/lamps/bench.yaml" "$r/fixtures/extends/workshop/lamps/the bench.yaml"
yq -i '.documents[0].paths = ["lamps/the *.yaml"]' "$r/fixtures/extends/manifests/workshop.yaml"
agree "a documents pattern with a space" "$r" workshop

# 11. A plain pattern of the documents that matches a file name with a space.
r=$(scenario doc-file-space)
yq '.lamp = "zz_spare"' "$r/fixtures/extends/workshop/lamps/bench.yaml" > "$r/fixtures/extends/workshop/lamps/the spare.yaml"
agree "a document file name with a space" "$r" workshop

# 11b. An exclude with a space in it: it leaves out the one file it names, not every file.
r=$(scenario exclude-space)
yq '.lamp = "zz_old"' "$r/fixtures/extends/workshop/lamps/bench.yaml" > "$r/fixtures/extends/workshop/lamps/the old.yaml"
yq -i '.documents[0].exclude = ["lamps/* old.yaml"]' "$r/fixtures/extends/manifests/workshop.yaml"
agree "an exclude with a space" "$r" workshop

# 12. Two patterns of the documents that match one file; metaspec lists it once.
r=$(scenario doc-twice)
yq -i '.documents[0].paths = ["lamps/*.yaml", "lamps/bench.yaml"]' "$r/fixtures/extends/manifests/workshop.yaml"
agree "one document matched by two patterns" "$r" workshop

# 13. A pattern of the documents through ./; metaspec names the file without it.
r=$(scenario doc-dot)
yq -i '.documents[0].paths = ["./lamps/*.yaml"]' "$r/fixtures/extends/manifests/workshop.yaml"
yq -i 'del(.summary)' "$r/fixtures/extends/workshop/lamps/bench.yaml"
agree "a documents pattern through ./" "$r" workshop

# 14. The base names one catalogue and a symbolic link to it; metaspec reads the file once.
r=$(scenario kpis-link)
ln -s catalogue.yaml "$r/fixtures/extends/lantern/kpis/link.yaml"
yq -i '.kpis.path = ["kpis/catalogue.yaml", "kpis/link.yaml"]' "$r/fixtures/extends/manifests/lantern.yaml"
agree "a catalogue and a link to it" "$r" workshop

[ "$failed" -ne 0 ] || echo "spec-quality-metadata-extends.adversary.test: ok (15 scenarios)"
exit "$failed"
