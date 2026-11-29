# cloudspec-quality-planned: the KPIs the quality measure `planned` of `metaspec quality kpis`
# counts on cloudspec, sourced by scripts/acceptance.sh after its wave rows (it uses row,
# $metaspec, $work, $root and $cloud). It trusts nothing and writes no trust.
#
#   contracts:quality-planned   the ids behind the measure `planned` of
#                               `metaspec quality kpis cloudspec --json`, against the rows of
#                               cloudspec's KPI catalogues (every kpis.path of packs/cloudspec.yaml)
#                               whose block is no domain of blocks/system.yaml (after its last
#                               dot) and no contract file: a YAML file under the contracts path or
#                               a file architectures/*.contract.yaml (D208 of
#                               story:contract-files-beside: a KPI row's block is known when it
#                               names a block or a contract block). The wants are read from
#                               cloudspec's checkout.
#
# The report is $work/quality-planned/kpis.json.

qp2_out=$work/quality-planned
mkdir -p "$qp2_out"
yq -o=json '[.domains[] | split(".") | .[-1]] | unique' "$cloud/blocks/system.yaml" > "$qp2_out/blocks.json"
qp2_path=$(yq -r '.blocks.contracts.path // ""' "$root/packs/cloudspec.yaml")
{
  if [ -n "$qp2_path" ] && [ -d "$cloud/$qp2_path" ]; then
    (cd "$cloud/$qp2_path" && find . \( -name '*.yaml' -o -name '*.yml' \) ! -name '.*' -type f) |
      sed 's|.*/||; s/\.ya\{0,1\}ml$//'
  fi
  find "$cloud/architectures" -maxdepth 1 -name '*.contract.yaml' ! -name '.*' -type f 2> /dev/null |
    sed 's|.*/||; s/\.contract\.yaml$//'
} | sort -u | jq -R . | jq -s . > "$qp2_out/contracts.json"
for qp2_cat in $(yq -r '[.kpis.path] | flatten | .[]' "$root/packs/cloudspec.yaml"); do
  yq -o=json '[.kpis[] | select(.block | type == "!!str") | {"id": .id, "block": .block}]' "$cloud/$qp2_cat"
done | jq -s 'add // []' > "$qp2_out/rows.json"
qp2_want=$(jq -rn --slurpfile r "$qp2_out/rows.json" --slurpfile b "$qp2_out/blocks.json" \
  --slurpfile c "$qp2_out/contracts.json" '
  [$r[0][] | select(.block as $w | ($b[0] | index([$w])) == null and ($c[0] | index([$w])) == null) | .id]
  | sort | length')
qp2_got=-
if "$metaspec" quality kpis cloudspec --pack "$cloud" --json > "$qp2_out/kpis.json" 2> "$qp2_out/kpis.log"; then
  qp2_got=$(jq -r '[.measurements[] | select(.measure == "planned") | .behind[].name] | length' "$qp2_out/kpis.json")
fi
echo "quality-planned: got $qp2_got, want $qp2_want; behind: $(jq -rc '[.measurements[] | select(.measure == "planned") | .behind[].name] | .[0:5]' "$qp2_out/kpis.json" 2> /dev/null)"
row cloudspec contracts:quality-planned "$qp2_got" "$qp2_want" "KPIs behind the quality measure planned of cloudspec = rows of the KPI catalogue whose block is no block of blocks/system.yaml and no contract file (D208)"
