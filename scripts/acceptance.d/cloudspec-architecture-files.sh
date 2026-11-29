# cloudspec-architecture-files: the pages of the two drawn classes of cloudspec are the files
# cloudspec reads as architectures, file by file, not only as many (story:cloudspec-architecture-
# files, D258, D285 and D300). Sourced by scripts/acceptance.sh after its wave rows; it uses row,
# $work, cloud_architectures, the pages of cloudspec under $work/pages-cloudspec and the lists
# $work/cloud-architectures and $work/cloud-broken (cloud_architectures: the entries of
# `cloudspec check --json` whose `format` is an architecture format, or, in an answer without
# `format`, that have `parts`).
#
#   files:architecture  the stems of architectures/*.yaml that cloudspec reads as architectures
#                       and metaspec draws no page for, and the pages of the class architecture
#                       whose stem is no such file: together 0.
#   files:broken        the same for architectures/broken/*.yaml and the class
#                       broken-architecture.
#   files:unnamed       cloud_architectures on a stand-in answer without `format` (the fallback).
#   files:format        cloud_architectures on a stand-in answer with `format` (D300).
#
# A metaspec that leaves out the right number of files by another rule than their format (a file
# name, an exclude) passes documents:* and pages:* and fails here.

caf_out=$work/architecture-files
mkdir -p "$caf_out"
# caf_apart <class> <list>: how many stems are in only one of the pages of <class> and <list>
caf_apart() {
  find "$work/pages-cloudspec/$1" -mindepth 1 -maxdepth 1 -name '*.html' -exec basename {} .html \; \
    | LC_ALL=C sort > "$caf_out/$1.pages"
  while IFS= read -r caf_f; do
    [ -n "$caf_f" ] && basename "$caf_f" .yaml
  done < "$2" | LC_ALL=C sort > "$caf_out/$1.files"
  LC_ALL=C comm -3 "$caf_out/$1.pages" "$caf_out/$1.files" | tee "$caf_out/$1.apart" | wc -l | tr -d ' '
}
row cloudspec files:architecture "$(caf_apart architecture "$work/cloud-architectures")" 0 \
  "page stems of architecture against the files cloudspec reads as architectures (comm -3)"
row cloudspec files:broken "$(caf_apart broken-architecture "$work/cloud-broken")" 0 \
  "page stems of broken-architecture against the files cloudspec reads as architectures (comm -3)"

# files:unnamed: cloud_architectures of scripts/acceptance.sh, run on a stand-in for cloudspec
# that answers four files (one named architecture, one architecture without a name, one file of
# another format without the key, one with `architecture: null`), keeps the two with `parts`.
# No checkout of cloudspec has an architecture without a name yet, so no other row sees D258.
mkdir -p "$caf_out/stand-in/target/debug"
cat > "$caf_out/stand-in/target/debug/cloudspec" <<'EOF'
#!/bin/sh
printf '%s\n' '[{"file":"named.yaml","valid":true,"architecture":"named","parts":0,"links":0},{"file":"unnamed.yaml","valid":false,"parts":1,"links":0},{"file":"other.yaml","valid":false,"violations":[],"kpis":{}},{"file":"nulled.yaml","valid":false,"architecture":null,"kpis":{}}]'
exit 1
EOF
chmod +x "$caf_out/stand-in/target/debug/cloudspec"
caf_cloud=$cloud
cloud=$caf_out/stand-in
caf_unnamed=$(cloud_architectures '*.yaml' | paste -sd, -)
cloud=$caf_cloud
row cloudspec files:unnamed "${caf_unnamed:-none}" "named.yaml,unnamed.yaml" \
  "cloud_architectures on a stand-in answer without format: the entries with parts, named or not"

# files:format: the same on a stand-in whose answer names each file's `format` (D300): one file of
# each architecture format, one of another format with `parts`, one of another format without, and
# one whose `format` is null (as cloudspec answers a binding). The format decides, not `parts`.
mkdir -p "$caf_out/stand-in-format/target/debug"
cat > "$caf_out/stand-in-format/target/debug/cloudspec" <<'EOF'
#!/bin/sh
printf '%s\n' '[{"file":"current.yaml","format":"cloudspec-architecture/2","valid":true,"architecture":"current","parts":0,"links":0},{"file":"retired.yaml","format":"cloudspec-architecture/1","valid":false,"violations":[]},{"file":"parted.yaml","format":"cloudspec-measured/1","valid":false,"parts":1,"links":0},{"file":"binding.yaml","format":"cloudspec-kpi-binding/1","valid":false,"kpis":{}},{"file":"nulled.yaml","format":null,"valid":false,"error":"x"}]'
exit 1
EOF
chmod +x "$caf_out/stand-in-format/target/debug/cloudspec"
cloud=$caf_out/stand-in-format
caf_format=$(cloud_architectures '*.yaml' | paste -sd, -)
cloud=$caf_cloud
row cloudspec files:format "${caf_format:-none}" "current.yaml,retired.yaml" \
  "cloud_architectures on a stand-in answer with format: the entries of an architecture format"
