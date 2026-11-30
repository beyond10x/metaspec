# spec-quality-metadata: the rows of whether a pack carries meaningful metadata, sourced by
# scripts/acceptance.sh after its wave rows (it uses row, $metaspec, $work, $root, $org,
# $agentic and $cloud, and the reports $work/<pack>.json of `metaspec pack check --json`).
#
# For harbor, orchard, orgspec, agenticspec and cloudspec. This file is sourced before
# spec-quality-static.sh (name order), so it writes its own reports to
# $work/metadata/<pack>/spec.json, outside $work/quality/: the reports of spec-quality-static.sh
# hold the same rows for the ratchet of zz-quality-ratchet.sh, and spec-quality-page.sh holds the
# rows of its quality page to every row of kpis/catalogue.yaml (quality:spec-page-catalogue).
# cloudspec runs with METASPEC_ESS_DEADLINE=1, as in spec-quality-tunability.sh: no row here
# reads a measure of `ess specify validate`. The wants are read from the pack files with ess, yq
# and jq, never from metaspec. A text describes an item when it is a text with a character that
# is no white space and its `ascii_downcase | gsub("[^a-z0-9]"; "")` differs from that of the
# item's own name, or that of the name is empty (D577):
#
#   quality:metadata-report        `metaspec quality spec --json` exits 0 and its report is valid
#                                  against schema/metaspec-quality-1 (ajv of web/; "-" without it).
#   quality:metadata-listed        per class but those of `expect: invalid`, the documents
#                                  resolved here from the manifest's paths, exclude and formats
#                                  are as many as `metaspec pack check --json` lists.
#   quality:metadata.blocks        `naming.summary` of the domains of `ess specify compile --path .
#                                  --format json`, run in the blocks directory, against the
#                                  domain's last segment.
#   quality:metadata.declarations  of its entities, commands, events and types, but the types an
#                                  entity names as `state_type`, against the last segment.
#   quality:metadata.fields        of its entities' fields, `<entity>.<field>`, against the field.
#   quality:metadata.documents     the top-level `summary` of those documents whose value is a
#                                  mapping, against the document's name (the key the class names,
#                                  else the file's stem).
#   quality:metadata.parts         the first field of the class's `describe` (default summary,
#                                  description) a part of a parts-links/1 document holds as a
#                                  text that is not blank (a marker read as its value, by the
#                                  rule of graph::marked, D576), against the part's id.
#   quality:metadata.links         the same of the links the document writes, against the link's
#                                  carries; a link's id is `<from>-><to>:<carries>`, `?` for an
#                                  end or name that is no text, number or boolean, `#<n>` on the
#                                  n-th repeat.
#   quality:metadata.kpis          `summary` and `how` both, of the rows of every kpis.path file,
#                                  against the KPI's id, a number or boolean as its text (D575);
#                                  a row without one is `#<n>`, its place among all the rows.
#   quality:metadata-behind.<m>    per measure: the names behind it, sorted, equal to the items
#                                  read here without a description (blocks by the manifest's
#                                  strip_prefix, as metaspec names them).
#
# Each share is compared to 6 places; "gap" on both sides when there is no item.

md_measures="blocks declarations fields documents parts links kpis"

# The rule of a description, for jq. A name with no ASCII letter or digit matches no text (D577).
# A marker is read by the rule of graph::marked (D576), that of `points` in
# spec-quality-tunability.sh: a mapping of exactly value and vary whose vary is a non-empty list,
# or {min, max, step} of numbers or of texts of one unit, step above 0, min not above max, at
# most 100000 values with value; any other such mapping stays a mapping.
md_rule='
def letters: ascii_downcase | gsub("[^a-z0-9]"; "");
def nm: if type == "string" then . elif type == "number" or type == "boolean" then tostring else null end;
def ok($text; $name): ($text | type) == "string" and ($text | test("\\S"))
  and (($name | letters) == "" or ($text | letters) != ($name | letters));
def lead: if type == "string" then capture("^(?<n>-?[0-9]+(\\.[0-9]+)?)(?<u>[A-Za-z%]*)$")? else empty end;
def decimals: tostring | (capture("^-?[0-9]*(\\.(?<f>[0-9]+))?([eE](?<e>[-+]?[0-9]+))?$") // {})
  | (((.f // "") | length) - ((.e // "0") | ltrimstr("+") | tonumber)) | if . < 0 then 0 else . end;
def bound: if type == "number" then {n: ., d: decimals, u: null}
  elif type == "string" then ((lead | {n: (.n | tonumber), d: (.n | decimals), u: .u}) // null)
  else null end;
def key: if type == "number" then "n\(. + 0)"
  elif type == "string" then ((lead | "u\(.n | tonumber)|\(.u)") // "s\(.)")
  else "j\(tojson)" end;
def scaled($s): . * pow(10; $s) | round;
def steps: .vary as $v | .value as $value
  | ($v.min | bound) as $lo | ($v.max | bound) as $hi
  | (if $v | has("step") then $v.step | bound else {n: 1, d: 0, u: $lo.u} end) as $by
  | if ($v | keys - ["min", "max", "step"]) != [] or $lo == null or $hi == null or $by == null
       or ([$lo.u, $hi.u, $by.u] | unique | length) != 1 then null
    else ([$lo.d, $hi.d, $by.d] | max) as $s
    | ($lo.n | scaled($s)) as $a | ($hi.n | scaled($s)) as $b | ($by.n | scaled($s)) as $c
    | if $c <= 0 or $a > $b then null
      else ((($b - $a) - (($b - $a) % $c)) / $c + 1) as $count
      | ($value | bound) as $x
      | ($x != null and $x.u == $lo.u
         and ($value | type) == (if $lo.u == null then "number" else "string" end)
         and (($x.n * pow(10; $s)) as $y | ($y | round) as $z
              | (($y - $z) | fabs) < 1e-6 and $z >= $a and $z <= $b and (($z - $a) % $c) == 0)) as $on
      | ($count + (if $on then 0 else 1 end)) as $n
      | if $count > 100000 or $n > 100000 then null else $n end end end;
def points: if (.vary | type) == "array" then
    (if (.vary | length) == 0 then null else (.vary + [.value] | map(key) | unique | length) end)
  elif (.vary | type) == "object" then steps
  else null end;
def unmark: if type == "object" and length == 2 and has("value") and has("vary") and points != null
  then .value else . end;
'

# md_schema <report>: 1 when ajv of web/ finds the report valid against the schema, 0 when not,
# - when ajv is not installed
md_schema() {
  if [ ! -f "$root/web/node_modules/ajv/dist/2020.js" ]; then
    echo -
    return 0
  fi
  if NODE_PATH=$root/web/node_modules node -e '
const Ajv = require("ajv/dist/2020").default;
const fs = require("fs");
const validate = new Ajv({ strict: false, allErrors: true })
  .compile(JSON.parse(fs.readFileSync(process.argv[1], "utf8")));
if (!validate(JSON.parse(fs.readFileSync(process.argv[2], "utf8")))) {
  console.error(JSON.stringify(validate.errors));
  process.exit(1);
}' "$root/schema/metaspec-quality-1.schema.json" "$1" 2> "$1.schema.log"; then
    echo 1
  else
    echo 0
  fi
}

# md_model <compile.json> <strip-prefix> <out-dir>: the items of the compiled model, one
# "<described 0|1>\t<name>" per line, in <out-dir>/{blocks,declarations,fields}
md_model() {
  jq -r --arg strip "$2" "$md_rule"'
def short: split(".") | last;
[(.entities // {})[] | .state_type | select(type == "string")] as $states
| ((.domains // {}) | to_entries[]
   | (.key | ltrimstr($strip)) as $block
   | "blocks\t\(if ok(.value.naming.summary; .key | short) then 1 else 0 end)\t\(if ($block | test("\\S")) then $block else .key end)"),
  ((.entities, .commands, .events, .types) // {} | to_entries[]
   | select(.key as $k | any($states[]; . == $k) | not)
   | "declarations\t\(if ok(.value.naming.summary; .key | short) then 1 else 0 end)\t\(.key)"),
  ((.entities // {}) | to_entries[] | .key as $e | (.value.fields // [])[]
   | "fields\t\(if ok(.naming.summary; .name) then 1 else 0 end)\t\($e).\(.name)")
' "$1" > "$3/model.tsv"
  for md_m in blocks declarations fields; do
    awk -F '\t' -v m="$md_m" '$1 == m { print $2 "\t" $3 }' "$3/model.tsv" > "$3/$md_m"
  done
}

# md_document <document.json> <path> <class-name-key> <shape> <describe-json> <out-dir>
# <block-key true|false>: the items of one document, appended to
# <out-dir>/{documents,parts,links}. The document's name is the graph's: the key the class names
# (a number or boolean as its text), else the file's stem (the whole file name when that is
# empty). The last argument says whether a part's key `block` is a block field, which the graph
# keeps out of the part's fields.
md_document() {
  jq -r --arg path "$2" --arg key "$3" --arg shape "$4" --argjson describe "$5" --argjson blockkey "$7" "$md_rule"'
def described($fields; $name): (first($describe[] as $f | $fields[$f] | unmark
    | select(type == "string" and test("\\S"))) // null) as $text | ok($text; $name);
(.[$key] | nm) as $named
| ($path | split("/") | last) as $file
| ($file | sub("\\.[^.]*$"; "") | if . == "" then $file else . end) as $stem
| ($named // $stem) as $name
| "documents\t\(if ok(.summary; $name) then 1 else 0 end)\t\($path)",
  (if $shape != "parts-links/1" then empty else
    ((if (.parts | type) == "object" then .parts else {} end) | to_entries[]
     | (.value | if type != "object" then {} elif $blockkey then del(.block) else . end) as $f
     | "parts\t\(if described($f; .key) then 1 else 0 end)\t\($path)#\(.key)"),
    ((if (.links | type) == "array" then .links else [] end)
     | reduce (.[] | select(type == "object")) as $l ({seen: {}, out: []};
         ("\($l.from | nm // "?")->\($l.to | nm // "?"):\($l.carries | nm // "?")") as $text
         | .seen[$text] += 1
         | (if .seen[$text] == 1 then $text else "\($text)#\(.seen[$text])" end) as $id
         | ($l | del(.from, .to, .carries)) as $f
         | .out += ["links\t\(if described($f; $l.carries | nm // "") then 1 else 0 end)\t\($path)#\($id)"])
     | .out[])
  end)
' "$1" > "$6/document.tsv"
  for md_m in documents parts links; do
    awk -F '\t' -v m="$md_m" '$1 == m { print $2 "\t" $3 }' "$6/document.tsv" >> "$6/$md_m"
  done
}

# md_files <dir> <manifest> <class-index>: the files of one class, one path relative to the
# pack per line
md_files() {
  md_class=".documents[$3]"
  md_paths=$(yq -r "$md_class.paths[]" "$2")
  md_exclude=$(yq -r "($md_class.exclude // [])[]" "$2")
  md_formats=$(yq -r "($md_class.formats // [])[]" "$2")
  (
    cd "$1" || exit 0
    for md_glob in $md_paths; do
      for md_file in $md_glob; do
        [ -f "$md_file" ] || continue
        md_out=
        for md_x in $md_exclude; do
          # shellcheck disable=SC2254
          case "$md_file" in $md_x) md_out=1 ;; esac
        done
        [ -z "$md_out" ] || continue
        md_format=$(yq -r 'select(.format | tag == "!!str") | .format' "$md_file" 2> /dev/null || true)
        if [ -n "$md_formats" ] && [ -n "$md_format" ]; then
          printf '%s\n' "$md_formats" | grep -qxF "$md_format" || continue
        fi
        printf '%s\n' "$md_file"
      done
    done
  )
}

# md_value <report> <measure>: the value of a measure to 6 places, or "gap"
md_value() {
  jq -r --arg m "$2" '.measurements[] | select(.measure == $m) | if .reading.kind == "value" then .reading.value else "gap" end' "$1" \
    | awk '{ if ($0 == "gap" || $0 == "") print "gap"; else printf "%.6f\n", $0 }'
}

# md_metadata <name> <dir> <name|manifest-file> <check.json> [<env>]
md_metadata() {
  md_name=$1 md_dir=$2 md_check=$4 md_env=${5:-}
  case "$3" in
    */*) md_manifest=$3; set -- --manifest "$3" ;;
    *) md_manifest=$root/packs/$3.yaml; set -- "$3" ;;
  esac
  md_out=$work/metadata/$md_name
  rm -rf "$md_out"
  mkdir -p "$md_out"
  md_report=$md_out/spec.json
  if env $md_env "$metaspec" quality spec "$@" --pack "$md_dir" --json > "$md_report" 2> "$md_out/spec.log"; then
    row "$md_name" quality:metadata-report "$(md_schema "$md_report")" 1 \
      "metaspec quality spec --json: exit 0, ajv: schema/metaspec-quality-1.schema.json"
  else
    cat "$md_out/spec.log" >&2
    row "$md_name" quality:metadata-report 0 1 "metaspec quality spec --json: exit 0"
    return 0
  fi

  md_blocks=$(yq -r .blocks.path "$md_manifest")
  md_strip=$(yq -r '.blocks.strip_prefix // ""' "$md_manifest")
  md_blockkey=$(yq -o=json -I0 '.blocks.field // []' "$md_manifest" \
    | jq '[.] | flatten | length == 0 or any(.[]; . == "block")')
  (cd "$md_dir/$md_blocks" && ess specify compile --path . --format json > "$md_out/compile.json" 2> "$md_out/compile.log")
  md_model "$md_out/compile.json" "$md_strip" "$md_out"

  : > "$md_out/documents"
  : > "$md_out/parts"
  : > "$md_out/links"
  md_classes=$(yq '.documents // [] | length' "$md_manifest")
  md_i=0 md_listed=0 md_want=0
  while [ "$md_i" -lt "$md_classes" ]; do
    md_c=".documents[$md_i]"
    md_i=$((md_i + 1))
    [ "$(yq -r "$md_c.expect // \"\"" "$md_manifest")" = invalid ] && continue
    md_cname=$(yq -r "$md_c.class" "$md_manifest")
    md_key=$(yq -r "$md_c.name" "$md_manifest")
    md_shape=$(yq -r "$md_c.shape" "$md_manifest")
    md_describe=$(yq -o=json -I0 "$md_c.describe // [\"summary\", \"description\"]" "$md_manifest")
    md_files "$md_dir" "$md_manifest" $((md_i - 1)) > "$md_out/files"
    md_listed=$((md_listed + $(wc -l < "$md_out/files" | tr -d ' ')))
    md_want=$((md_want + $(jq --arg c "$md_cname" '[.documents[] | select(.class == $c) | .documents] | add // 0' "$md_check")))
    while IFS= read -r md_doc; do
      [ "$(yq 'tag' "$md_dir/$md_doc" 2> /dev/null)" = '!!map' ] || continue
      yq -o=json -I0 '.' "$md_dir/$md_doc" > "$md_out/document.json"
      md_document "$md_out/document.json" "$md_doc" "$md_key" "$md_shape" "$md_describe" "$md_out" "$md_blockkey"
    done < "$md_out/files"
  done
  row "$md_name" quality:metadata-listed "$md_listed" "$md_want" \
    "metaspec pack check --json: documents of the classes but those of expect: invalid"

  if yq -e '.kpis' "$md_manifest" > /dev/null 2>&1; then
    md_kdir=$md_dir
    for md_k in $(yq -r '[.kpis.path] | flatten | .[]' "$md_manifest"); do
      yq -o=json -I0 '.kpis // []' "$md_kdir/$md_k"
    done | jq -rs "$md_rule"'
      [.[] | if type == "array" then .[] else empty end] | to_entries[]
      | .key as $i | (.value | if type == "object" then . else {} end) as $r
      | ($r.id | nm // "") as $id
      | "\(if ok($r.summary; $id) and ok($r.how; $id) then 1 else 0 end)\t\(if ($id | test("\\S")) then $id else "#\($i)" end)"' > "$md_out/kpis"
  else
    rm -f "$md_out/kpis"
  fi

  for md_m in $md_measures; do
    md_got=$(md_value "$md_report" "metadata.$md_m")
    if [ -f "$md_out/$md_m" ] && [ -s "$md_out/$md_m" ]; then
      md_want=$(awk -F '\t' '{ n++; d += $1 } END { printf "%.6f", d / n }' "$md_out/$md_m")
      md_n=$(wc -l < "$md_out/$md_m" | tr -d ' ')
    else
      md_want=gap md_n=0
    fi
    row "$md_name" "quality:metadata.$md_m" "$md_got" "$md_want" "described over $md_n items, read with ess, yq and jq"
    awk -F '\t' '$1 == 0 { print $2 }' "$md_out/$md_m" 2> /dev/null | sort > "$md_out/$md_m.want"
    jq -r --arg m "metadata.$md_m" '.measurements[] | select(.measure == $m) | .behind[].name' "$md_report" | sort > "$md_out/$md_m.got"
    if diff "$md_out/$md_m.got" "$md_out/$md_m.want" > "$md_out/$md_m.diff"; then md_same=1; else
      md_same=0
      echo "acceptance: names behind metadata.$md_m of $md_name:" >&2
      head -n 20 "$md_out/$md_m.diff" >&2
    fi
    row "$md_name" "quality:metadata-behind.$md_m" "$md_same" 1 "the items without a description, sorted"
  done
}

for md_file in "$root"/fixtures/manifests/*.yaml; do
  md_pack=$(basename "$md_file" .yaml)
  md_metadata "$md_pack" "$root/fixtures/packs/$md_pack" "$md_file" "$work/$md_pack.json"
done
md_metadata orgspec "$org" orgspec "$work/orgspec.json"
md_metadata agenticspec "$agentic" agenticspec "$work/agenticspec.json"
md_metadata cloudspec "$cloud" cloudspec "$work/cloudspec.json" METASPEC_ESS_DEADLINE=1
