# dropped-keys-findings: the rows of what metaspec does not read of cloudspec's architectures,
# sourced by scripts/acceptance.sh after its wave rows (it uses row, page_data, $metaspec, $work,
# $root and $cloud, the pages of cloudspec under $work/pages-cloudspec and the list
# $work/cloud-architectures). cloudspec main 7cc0c24 or later (unread:sequences: 7a52ba1 or later).
#
# A top-level key of a parts-links/1 document that is not format, summary, parts, links, border,
# the key the class names (`name`) or the key its sequences read (`sequences.at`), not in the
# class's `ignore` and holds no marked place (`{value, vary}`) is a finding `unread_key` that does
# not gate, its message starting with the key's pointer. A top-level member of the check's answer
# outside the first segment of the adapter's pointers (valid, error, counts, kpis, findings[].at,
# not_run.at, not_run.outcome.at) and outside the adapter's `ignore` is a finding `unread_member`, its message
# starting with the member's pointer. The key of the sequences is cloudspec's word for its
# journeys, `journeys` (format cloudspec-architecture/2), not read from the manifest under test
# (D245): a manifest whose sequences read another key turns unread:keys and unread:sequences
# red. Every other want is read here at run time, with yq and jq, from the documents, from
# packs/cloudspec.yaml and from cloudspec's own answer (`check --json --batch --binding-beside`
# of every architecture, as the adapter runs it):
#
#   unread:keys        unread_key findings on the pages of class architecture, against the
#                      top-level keys of the documents outside the known ones.
#   unread:named       the (file, pointer) pairs of those findings equal those read with yq: the
#                      count when both lists are equal, else 0.
#   unread:not-gated   pages whose validity equals cloudspec's `valid` and on which no unread
#                      finding gates, against the architectures.
#   unread:ignore      unread_key findings with a manifest copy whose class architecture ignores
#                      the first key of unread:keys, then with one that ignores every key of
#                      unread:keys, against the keys left; each copy trusted in a state directory
#                      of its own, so the trust of packs/cloudspec.yaml in the run's state
#                      directory stays.
#   unread:sequences   unread_key findings of the key `journeys` with a copy without
#                      `sequences`, against the architectures that hold the key; and a copy that
#                      ignores the key beside `sequences`, against "refused" (manifest_invalid).
#   unread:part-keys   parts of the architectures with `ports` in the source, against the parts
#                      whose fields on the page hold `ports`; "-" when an unread finding names a
#                      pointer under /parts.
#   unread:members     unread_member findings on the pages, against the members of cloudspec's
#                      answers outside the declared pointers and the ignore list of
#                      packs/cloudspec.yaml: the count when the (file, pointer) pairs are equal,
#                      else 0.
#   unread:classed-members  unread_member findings in `metaspec score` of each document of a
#                      class with an entry in the check's `classes` (read through another
#                      document), and the scores that ran: against 0 and the documents (D211).
#
# The lists and the copies are under $work/unread/.

dk_out=$work/unread
mkdir -p "$dk_out"
dk_manifest=$root/packs/cloudspec.yaml
dk_class=architecture
dk_name=$(yq -r ".documents[] | select(.class == \"$dk_class\") | .name" "$dk_manifest")
dk_ignore=$(yq -o=json -I=0 ".documents[] | select(.class == \"$dk_class\") | .ignore // []" "$dk_manifest")
# cloudspec's key of its journeys (format cloudspec-architecture/2), which the sequences of the
# class read: a word of cloudspec, not of the manifest under test (D245)
dk_at=journeys

# dk_pointer: jq that writes a key as a JSON pointer
dk_pointer='"/" + (gsub("~"; "~0") | gsub("/"; "~1"))'

# --- wants: the top-level keys outside the known ones, with yq ---
: > "$dk_out/keys-own.txt"
: > "$dk_out/parts-own.txt"
while IFS= read -r dk_f; do
  [ -n "$dk_f" ] || continue
  yq -o=json '.' "$cloud/$dk_f" > "$dk_out/doc.tmp"
  jq -r --arg f "$dk_f" --arg name "$dk_name" --arg at "$dk_at" --argjson ignore "$dk_ignore" '
    . as $d
    | keys_unsorted[]
    | select(. as $k | (["format", "summary", "parts", "links", "border", $name, $at] + $ignore) | index([$k]) | not)
    | select([$d[.] | .. | objects | select((keys | sort) == ["value", "vary"])] | length == 0)
    | "\($f) \('"$dk_pointer"')"' "$dk_out/doc.tmp" >> "$dk_out/keys-own.txt"
  jq '[.parts // {} | objects | to_entries[] | select(.value | type == "object" and has("ports"))] | length' \
    "$dk_out/doc.tmp" >> "$dk_out/parts-own.txt"
done < "$work/cloud-architectures"
sort -o "$dk_out/keys-own.txt" "$dk_out/keys-own.txt"

# --- wants: the members of cloudspec's answers outside the declared pointers and ignore ---
yq -o=json -I=0 '.tool.verbs.check | [.valid.at, .error, .counts, .kpis, (.findings // [] | .[].at), .not_run.at, .not_run.outcome.at] | map(select(. != null))' \
  "$dk_manifest" > "$dk_out/pointers.json"
yq -o=json -I=0 '.tool.verbs.check.ignore // []' "$dk_manifest" > "$dk_out/members-ignore.json"
(cd "$cloud" && { target/debug/cloudspec check --json --batch --binding-beside $(cat "$work/cloud-architectures") 2> /dev/null || true; }) \
  > "$dk_out/answer.json"
jq -R . "$work/cloud-architectures" | jq -s . > "$dk_out/files.json"
jq -r --slurpfile files "$dk_out/files.json" --slurpfile pointers "$dk_out/pointers.json" --slurpfile ignore "$dk_out/members-ignore.json" '
  ($pointers[0] | map(sub("^/"; "") | split("/")[0] | gsub("~1"; "/") | gsub("~0"; "~"))) as $read
  | [.results // [] | to_entries[] | {f: $files[0][.key], r: .value}]
  | .[] | .f as $f | .r | objects | keys_unsorted[]
  | select(. as $k | ($read + $ignore[0]) | index([$k]) | not)
  | "\($f) \('"$dk_pointer"')"' "$dk_out/answer.json" | sort > "$dk_out/members-own.txt"

# --- what the pages say ---
# dk_pages <pages> <rule>: the (file, pointer) pairs of the findings of <rule> on the pages of
# class architecture, one per line, sorted
dk_pages() {
  while IFS= read -r dk_f; do
    [ -n "$dk_f" ] || continue
    dk_page=$1/$dk_class/$(basename "$dk_f" .yaml).html
    [ -f "$dk_page" ] || { echo "acceptance: no page for $dk_f in $1" >&2; continue; }
    page_data "$dk_page" | jq -r --arg rule "$2" '.document as $d | .findings[] | select(.rule == $rule)
      | "\($d) \(.message | capture("^(?<p>/[^:]*):").p // "?")"'
  done < "$work/cloud-architectures" | sort
}
dk_pages "$work/pages-cloudspec" unread_key > "$dk_out/keys-mine.txt"
dk_pages "$work/pages-cloudspec" unread_member > "$dk_out/members-mine.txt"

dk_count() {
  wc -l < "$1" | tr -d ' '
}
# dk_equal <mine> <own>: the count of <own> when both lists are equal, else 0
dk_equal() {
  if cmp -s "$1" "$2"; then
    dk_count "$2"
  else
    echo "acceptance: $1 and $2 differ:" >&2
    diff "$1" "$2" | sed 's/^/  /' >&2
    echo 0
  fi
}

row cloudspec unread:keys "$(dk_count "$dk_out/keys-mine.txt")" "$(dk_count "$dk_out/keys-own.txt")" \
  "unread_key findings on the pages of $dk_class = top-level keys outside format, summary, parts, links, border, $dk_name and ignore (yq)"
row cloudspec unread:named "$(dk_equal "$dk_out/keys-mine.txt" "$dk_out/keys-own.txt")" "$(dk_count "$dk_out/keys-own.txt")" \
  "(file, pointer) of each unread_key finding = those read with yq"

# --- not gated ---
dk_same=0
while IFS= read -r dk_f; do
  [ -n "$dk_f" ] || continue
  dk_page=$work/pages-cloudspec/$dk_class/$(basename "$dk_f" .yaml).html
  [ -f "$dk_page" ] || continue
  dk_theirs=$(jq -r --slurpfile files "$dk_out/files.json" --arg f "$dk_f" \
    '($files[0] | index($f)) as $i | .results[$i].valid | tostring' "$dk_out/answer.json")
  if page_data "$dk_page" | jq -e --arg v "$dk_theirs" \
    '(.check.result.valid | tostring) == $v and ([.findings[] | select(.rule == "unread_key" or .rule == "unread_member") | select(.gate)] | length == 0)' \
    > /dev/null; then
    dk_same=$((dk_same + 1))
  else
    echo "acceptance: $dk_f: valid on the page differs from cloudspec's [$dk_theirs], or an unread finding gates" >&2
  fi
done < "$work/cloud-architectures"
row cloudspec unread:not-gated "$dk_same" "$(dk_count "$work/cloud-architectures")" \
  "pages of $dk_class whose validity = cloudspec's valid, no unread finding gated"

# --- ignore ---
# dk_copy_of <name> <yq>: a manifest copy of only class $dk_class (no `classes` entry of another),
# changed by <yq>, written to $dk_out/copy-<name>.yaml; prints its path
dk_copy_of() {
  yq ".documents |= [.[] | select(.class == \"$dk_class\")] | del(.tool.verbs.check.classes) | $2" \
    "$dk_manifest" > "$dk_out/copy-$1.yaml"
  echo "$dk_out/copy-$1.yaml"
}
# dk_rendered <name> <copy>: renders the architectures with <copy>, trusted in a state directory
# of its own; prints the number of unread_key findings
dk_rendered() {
  XDG_STATE_HOME=$dk_out/state-$1 "$metaspec" trust --manifest "$2" --pack "$cloud" > /dev/null 2>&1 || true
  XDG_STATE_HOME=$dk_out/state-$1 "$metaspec" render --manifest "$2" --pack "$cloud" --out "$dk_out/pages-$1" \
    > "$dk_out/pages-$1.log" 2>&1 || echo "acceptance: render with $2 failed" >&2
  dk_pages "$dk_out/pages-$1" unread_key | wc -l | tr -d ' '
}
# dk_ignored <name> <keys as JSON>: dk_rendered with a copy whose class ignores <keys>
dk_ignored() {
  dk_copy=$(dk_copy_of "ignore-$1" ".documents[0].ignore = ((.documents[0].ignore // []) + $2 | unique)")
  [ "$(yq -o=json -I=0 '.documents[0].ignore' "$dk_copy")" != null ] || echo "acceptance: $dk_copy names no ignore" >&2
  dk_rendered "$1" "$dk_copy"
}
# the first unread key of the lists read with yq ("-" for none: then the copy ignores nothing)
dk_first=$(awk 'NR == 1 { print $2 }' "$dk_out/keys-own.txt")
[ -n "$dk_first" ] || dk_first=-
dk_first_key=$(printf '%s\n' "$dk_first" | sed 's#^/##; s#~1#/#g; s#~0#~#g')
dk_one=$(dk_ignored one "$(printf '%s' "$dk_first_key" | jq -R . | jq -cs 'map(select(. != "-"))')")
dk_one_own=$(awk -v p="$dk_first" '$2 != p' "$dk_out/keys-own.txt" | wc -l | tr -d ' ')
dk_all_keys=$(awk '{ print $2 }' "$dk_out/keys-own.txt" | sed 's#^/##; s#~1#/#g; s#~0#~#g' | sort -u | jq -R . | jq -cs .)
dk_all=$(dk_ignored all "$dk_all_keys")
row cloudspec unread:ignore "$dk_one $dk_all" "$dk_one_own 0" \
  "unread_key findings with ignore: [$dk_first_key], then with ignore: $dk_all_keys (manifest copies, own state directories)"

# --- the key of the sequences ---
# The key `sequences.at` of class $dk_class is read: a copy without `sequences` has one
# unread_key finding of it per architecture that holds it (yq), the pages of the copy against
# those; and a copy that ignores it beside `sequences` is refused (manifest_invalid naming it in
# `metaspec pack check --json`).
dk_at_pointer=$(printf "%s" "$dk_at" | jq -Rr "$dk_pointer")
dk_at_own=0
while IFS= read -r dk_f; do
  [ -n "$dk_f" ] && [ -n "$dk_at" ] || continue
  if [ "$(yq -r "has(\"$dk_at\")" "$cloud/$dk_f")" = true ]; then dk_at_own=$((dk_at_own + 1)); fi
done < "$work/cloud-architectures"
dk_bare=$(dk_copy_of bare 'del(.documents[0].sequences)')
dk_rendered bare "$dk_bare" > /dev/null
dk_at_mine=$(dk_pages "$dk_out/pages-bare" unread_key | awk -v p="$dk_at_pointer" '$2 == p' | wc -l | tr -d ' ')
dk_both=$(dk_copy_of both ".documents[0].ignore = ((.documents[0].ignore // []) + [\"$dk_at\"] | unique)")
"$metaspec" pack check --manifest "$dk_both" --pack "$cloud" --json > "$dk_out/both.json" 2> /dev/null || true
dk_refused=$(jq -r --arg at "$dk_at" 'if .valid == false and any(.errors[]?; .code == "manifest_invalid" and (.message | contains($at)))
  then "refused" else "taken" end' "$dk_out/both.json" 2> /dev/null || echo taken)
row cloudspec unread:sequences "$dk_at_mine $dk_refused" "$dk_at_own refused" \
  "unread_key findings of $dk_at_pointer without sequences = architectures holding $dk_at (yq); ignore: [$dk_at] beside sequences refused"

# --- part keys ---
dk_parts_mine=0
dk_under_parts=$(grep -c ' /parts\(/\|$\)' "$dk_out/keys-mine.txt" || true)
while IFS= read -r dk_f; do
  [ -n "$dk_f" ] || continue
  dk_page=$work/pages-cloudspec/$dk_class/$(basename "$dk_f" .yaml).html
  [ -f "$dk_page" ] || continue
  dk_n=$(page_data "$dk_page" | jq '[.graph.parts[] | select(.fields | has("ports"))] | length')
  dk_parts_mine=$((dk_parts_mine + dk_n))
done < "$work/cloud-architectures"
[ "$dk_under_parts" = 0 ] || dk_parts_mine=-
row cloudspec unread:part-keys "$dk_parts_mine" "$(awk '{ s += $1 } END { print s + 0 }' "$dk_out/parts-own.txt")" \
  "parts whose fields on the page hold ports = parts with ports in the source (yq); no unread finding under /parts"

# --- members ---
row cloudspec unread:members "$(dk_equal "$dk_out/members-mine.txt" "$dk_out/members-own.txt")" "$(dk_count "$dk_out/members-own.txt")" \
  "unread_member findings on the pages of $dk_class = members of cloudspec check --json --batch --binding-beside outside the declared pointers and ignore"

# --- an answer read through a class entry (D211) ---
# The documents of each class with an entry in the check's `classes` (in packs/cloudspec.yaml the
# broken load profiles, checked through another architecture at another `at`), each scored with
# `metaspec score cloudspec <document> --json`: the unread_member findings of the scores, then
# how many ran, against 0 and the documents. Their answers carry members no pointer reads, which
# are about the architecture they are checked through, not about the profile.
dk_classed=0 dk_classed_ran=0 dk_classed_docs=0
for dk_c in $(yq -r '.tool.verbs.check.classes // {} | keys | .[]' "$dk_manifest"); do
  dk_paths=$(yq -r ".documents[] | select(.class == \"$dk_c\") | .paths[]" "$dk_manifest")
  for dk_p in $(cd "$cloud" && ls -1 $dk_paths 2> /dev/null); do
    dk_classed_docs=$((dk_classed_docs + 1))
    dk_score=$dk_out/classed-$(basename "$dk_p" .yaml).score.json
    "$metaspec" score cloudspec --pack "$cloud" "$dk_p" --json > "$dk_score" 2> /dev/null || true
    if [ "$(jq -r .state "$dk_score" 2> /dev/null)" = ran ]; then
      dk_classed_ran=$((dk_classed_ran + 1))
      dk_n=$(jq '[.findings.findings[] | select(.rule == "unread_member")] | length' "$dk_score")
      dk_classed=$((dk_classed + dk_n))
    else
      echo "acceptance: metaspec score cloudspec $dk_p did not run: $(jq -c '{state, message}' "$dk_score" 2> /dev/null)" >&2
    fi
  done
done
row cloudspec unread:classed-members "$dk_classed $dk_classed_ran" "0 $dk_classed_docs" \
  "unread_member findings in the scores of the documents of a class with a check classes entry, and scores that ran"
