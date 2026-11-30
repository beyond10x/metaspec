# spec-quality-layering: the rows of the measure layering of `metaspec quality spec`, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, $metaspec, $work, $root, $org and
# $agentic).
#
# For harbor, orchard, orgspec and agenticspec, with the ess on PATH:
#
#   quality:layering        the value of layering equal to the edges counted here, apart from
#                           metaspec, from `ess specify compile --format json` run in the blocks
#                           directory and the layer of each domain file of the specification list
#                           of its ess-inputs.yaml (the number of its directory `<N>-<name>`): the
#                           edges to a higher layer plus the edges inside one layer on a cycle
#                           inside it ("gap" on both sides when a domain file is in no numbered
#                           directory).
#   quality:layering-edges  the edges behind it, `<from>-><to>` sorted, equal to those, each
#                           domain without the manifest's blocks.strip_prefix; "none" for none.
#
# For orgspec and agenticspec:
#
#   quality:layering-own    "pass" when layering is 0, equal to "pass" when the pack's own
#                           scripts/check-layers.sh exits 0.
#   quality:layering-pairs  the dependency pairs metaspec reads (layering::dependencies through
#                           the example layering_pairs of metaspec-core, on the compile answer
#                           above), "<count>:<sha256 of the sorted list>", equal to the pairs the
#                           pack's own scripts/check-layers.sh reads (the edges.txt it writes in
#                           its target/check-layers/, without the bindings of components.yaml,
#                           D423), so that a rule the jq copy above shares with metaspec is held
#                           to the pack's own script and not only to 0 against nonzero (D426);
#                           "-" with the reason saying so when the script wrote no such list.
#
# A dependency of domain A on domain B, as the packs' scripts/check-layers.sh count it: a
# declared type of B named in a member of A (an entity, command, event, view, error or type),
# directly or through the declared types it names; the identity type of an entity of B; a
# relation of an entity of A to an entity of B. A name is of the domain whose entity it
# identifies, else of the domain that lists it, else of the longest domain it starts with.
#
# The reports are $work/layering/<pack>/spec.json, outside $work/quality/: this file is sourced
# before spec-quality-static.sh (name order), whose reports hold the same value for the ratchet.

# ql_count <blocks-dir> <compile.json>: "<from>-><to>" of each edge the measure counts, sorted;
# "gap" when a domain file of the specification list is in no numbered directory
ql_count() {
  ql_layers=$ql_out/layers.txt
  : > "$ql_layers"
  for ql_file in $(yq -r '.specification[]' "$1/ess-inputs.yaml"); do
    ql_domain=$(yq -r '.domain // ""' "$1/$ql_file" 2> /dev/null || true)
    [ -n "$ql_domain" ] || continue
    case "$ql_file" in
      */*/*) ql_n=none ;;
      */*) ql_dir=${ql_file%%/*} ql_n=${ql_dir%%-*} ql_rest=${ql_dir#*-}
        case "$ql_n" in '' | *[!0-9]*) ql_n=none ;; esac
        { [ "$ql_rest" != "$ql_dir" ] && [ -n "$ql_rest" ]; } || ql_n=none ;;
      *) ql_n=none ;;
    esac
    printf '%s %s\n' "$ql_domain" "$ql_n" >> "$ql_layers"
  done
  if grep -q ' none$' "$ql_layers"; then
    echo gap
    return 0
  fi
  jq -r --rawfile layers "$ql_layers" '
    ($layers | split("\n") | map(select(. != "") | split(" ")) | map({key: .[0], value: (.[1] | tonumber)}) | from_entries) as $layer
    | (.domains | keys) as $domains
    | if any($domains[]; $layer[.] == null) then "gap" else
    def prefixed: . as $n | [$domains[] | select(($n | length) > length and ($n | startswith(.)) and ($n[length:length + 1] == "."))] | max_by(length);
    ((.domains // {}) | to_entries | map(.key as $d | .value | [(.entities, .commands, .events, .views, .errors, .types) | (. // [])[]] | map({key: ., value: $d})) | add // [] | from_entries) as $listed
    | def home: $listed[.] // prefixed;
    ((.entities // {}) | to_entries | map({key: .value.identity.type_ref.name, value: .value.domain}) | map(select(.key != null)) | from_entries) as $identity
    | def owner: $identity[.] // home;
    ((.types // {}) | to_entries | map({key: .key, value: [.value | .. | objects | select(.kind? == "declared") | .name] | unique}) | from_entries) as $direct
    | def closure: . as $s | ([$s[], ($s[] | ($direct[.] // [])[])] | unique) as $n | if ($n | length) == ($s | length) then $s else ($n | closure) end;
    [
      (("entities", "commands", "events", "views", "errors", "types") as $c
        | (.[$c] // {}) | to_entries[] | .key as $k | .value as $v
        | ($v.domain? // ($k | home)) as $from | select($from != null)
        | ([$v | .. | objects | select(.kind? == "declared") | .name] | unique | closure)[]
        | owner as $to | select($to != null and $to != $from) | [$from, $to]),
      ((.entities // {}) as $entities | $entities | to_entries[] | .key as $k | .value as $e
        | ($e.domain // ($k | home)) as $from
        | ($e.relations // [])[]
        | ($entities[.target].domain // (.target | home)) as $to
        | select($from != null and $to != null and $to != $from) | [$from, $to])
    ] | unique as $edges
    | ($edges | map(select($layer[.[0]] == $layer[.[1]]))) as $inside
    | def step: . as $s | [$s[], ($inside[] | select(.[0] as $a | $s | index([$a])) | .[1])] | unique;
    def reach: until((step | length) == length; step);
    ($edges[] | select($layer[.[1]] > $layer[.[0]]) | "\(.[0])->\(.[1])"),
    ($inside[] | select(.[0] as $a | [.[1]] | reach | index([$a])) | "\(.[0])->\(.[1])")
    end
  ' "$2" | sort
}

# ql_value <report>: the value of layering, or "gap"
ql_value() {
  jq -r '.measurements[] | select(.measure == "layering") | if .reading.kind == "value" then .reading.value else "gap" end' "$1"
}

# quality_layering <name> <dir> <name|manifest-file>
quality_layering() {
  ql_name=$1 ql_dir=$2
  case "$3" in
    */*) ql_manifest=$3; set -- --manifest "$3" ;;
    *) ql_manifest=$root/packs/$3.yaml; set -- "$3" ;;
  esac
  ql_out=$work/layering/$ql_name
  mkdir -p "$ql_out"
  ql_blocks=$ql_dir/$(yq -r .blocks.path "$ql_manifest")
  ql_prefix=$(yq -r '.blocks.strip_prefix // ""' "$ql_manifest")
  if "$metaspec" quality spec "$@" --pack "$ql_dir" --json > "$ql_out/spec.json" 2> "$ql_out/spec.log"; then
    ql_got=$(ql_value "$ql_out/spec.json")
    ql_got_edges=$(jq -r '.measurements[] | select(.measure == "layering") | .behind[] | .name' "$ql_out/spec.json" | sort | tr '\n' ',' | sed 's/,$//')
  else
    echo "acceptance: metaspec quality spec $ql_name failed:" >&2
    cat "$ql_out/spec.log" >&2
    ql_got=failed ql_got_edges=failed
  fi
  if (cd "$ql_blocks" && ess specify compile --path . --format json > "$ql_out/compile.json" 2> "$ql_out/compile.log"); then
    ql_count "$ql_blocks" "$ql_out/compile.json" > "$ql_out/edges.txt"
  else
    echo "acceptance: ess specify compile $ql_name failed:" >&2
    cat "$ql_out/compile.log" >&2
    echo failed > "$ql_out/edges.txt"
  fi
  case "$(cat "$ql_out/edges.txt")" in
    gap | failed) ql_want=$(cat "$ql_out/edges.txt") ql_want_edges=$ql_want ;;
    *) ql_want=$(grep -c . "$ql_out/edges.txt" || true)
      ql_want_edges=$(awk -v p="$ql_prefix" '
        function bare(d) { return (p != "" && index(d, p) == 1) ? substr(d, length(p) + 1) : d }
        { split($0, e, "->"); print bare(e[1]) "->" bare(e[2]) }' "$ql_out/edges.txt" | sort | tr '\n' ',' | sed 's/,$//') ;;
  esac
  [ -n "$ql_got_edges" ] || ql_got_edges=none
  [ -n "$ql_want_edges" ] || ql_want_edges=none
  row "$ql_name" quality:layering "$ql_got" "$ql_want" "ess specify compile: edges to a higher layer and on a cycle inside one ($ql_out/edges.txt)"
  row "$ql_name" quality:layering-edges "$ql_got_edges" "$ql_want_edges" "the same edges, <from>-><to> without blocks.strip_prefix"
}

# ql_pairs_of <file>: "<count>:<first 12 hex of the sha256>" of a sorted list of pairs
ql_pairs_of() {
  printf '%s:%s' "$(grep -c . "$1" || true)" "$(sha256sum < "$1" | cut -c1-12)"
}

# ql_own <name> <dir>: the rows of the pack's own scripts/check-layers.sh: its exit against the
# value 0, and the dependency pairs it reads against those metaspec reads
ql_own() {
  ql_mine=fail
  [ "$(ql_value "$work/layering/$1/spec.json")" = 0 ] && ql_mine=pass
  if (cd "$2" && scripts/check-layers.sh) > "$work/layering/$1/check-layers.log" 2>&1; then
    ql_theirs=pass
  else
    ql_theirs=fail
  fi
  row "$1" quality:layering-own "$ql_mine" "$ql_theirs" "scripts/check-layers.sh of the pack exits 0"
  # The pairs metaspec reads: layering::dependencies on the compile answer of quality_layering,
  # the call metaspec makes. The pairs the script reads: the edges.txt it writes in its work
  # directory, target/check-layers/<cksum of the blocks path>/ ("<from> <to> <via>"), without the
  # bindings of components.yaml, which are no edge here (D423).
  ql_pairs=$work/layering/$1
  if "$ql_pairs_bin" "$ql_pairs/compile.json" 2> "$ql_pairs/pairs.log" | LC_ALL=C sort -u > "$ql_pairs/pairs.metaspec" \
    && [ -s "$ql_pairs/pairs.metaspec" ] && ! [ -s "$ql_pairs/pairs.log" ]; then
    ql_mine=$(ql_pairs_of "$ql_pairs/pairs.metaspec")
  else
    ql_mine=failed
  fi
  ql_edges=$2/target/check-layers/$(printf '%s' "$2/blocks" | cksum | cut -d' ' -f1)/edges.txt
  if [ -s "$ql_edges" ]; then
    awk '$3 !~ /^binding:/ { print $1, $2 }' "$ql_edges" | LC_ALL=C sort -u > "$ql_pairs/pairs.own"
    ql_theirs=$(ql_pairs_of "$ql_pairs/pairs.own")
    ql_why="the dependency pairs metaspec reads (layering_pairs on $ql_pairs/compile.json: pairs.metaspec) equal those of scripts/check-layers.sh ($ql_edges without bindings: pairs.own), <count>:<sha256>"
  else
    ql_theirs=-
    ql_why="scripts/check-layers.sh of the pack wrote no list of its dependency pairs at $ql_edges, so they are not compared"
  fi
  row "$1" quality:layering-pairs "$ql_mine" "$ql_theirs" "$ql_why"
}

(cd "$root" && cargo build --quiet --locked -p metaspec-core --example layering_pairs)
ql_pairs_bin=$root/target/debug/examples/layering_pairs

for ql_file in "$root"/fixtures/manifests/*.yaml; do
  quality_layering "$(basename "$ql_file" .yaml)" "$root/fixtures/packs/$(basename "$ql_file" .yaml)" "$ql_file"
done
quality_layering orgspec "$org" orgspec
quality_layering agenticspec "$agentic" agenticspec
ql_own orgspec "$org"
ql_own agenticspec "$agentic"
