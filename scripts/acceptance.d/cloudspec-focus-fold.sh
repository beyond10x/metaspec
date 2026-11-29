# cloudspec-focus-fold: the rows of folded focus tables (story:focus-fold, D262 to D264, D293
# to D295), sourced by scripts/acceptance.sh after its wave rows. It uses row, $metaspec, $work,
# $root, $cloud, the lists $work/cloud-architectures and $work/cloud-broken, and the pages
# acceptance.sh rendered into $work/pages-cloudspec from packs/cloudspec.yaml, which names no
# `fold`. cloudspec main 7a52ba1 or later.
#
# packs/cloudspec.yaml is not changed (D264): a scratch copy of it gets `fold: [parts, links]` on
# the focus of each parts-links/1 class, and it is trusted and rendered in a state directory of
# its own. The wants are read from cloudspec's files (the focus pages expected: one per part, the
# keys of `parts` of each architecture and broken architecture, read with yq), from the render
# without the key ($work/pages-cloudspec) and from a docs site built here from
# packs/cloudspec.yaml by name, never from the copy under test.
#
# A table counts as folded only when its section opens `<details><summary>` after its heading and
# ends `</details></section>`, the table closed inside its details (D294); a table without rows
# is not folded, it is written as without fold (D293).
#
#   focus:fold           focus pages without fold, the focus pages of the copy whose `<details>`
#                        are as many as their tables with rows and none open, those whose rows
#                        are each inside the details of a table with rows and equal the rows of
#                        the page without fold, those whose summaries are `Parts · <n> row(s)` and
#                        `Links · <m> row(s)` for the tables with rows and none else, and the
#                        tables without rows written as without fold, against the parts of the
#                        files four times and the tables without rows of the render without fold.
#   focus:fold-default   files of the copy's render equal to the render without fold, byte for
#                        byte, after the `<details><summary>…</summary>` and `</details>` of the
#                        focus pages are taken out (no other page changed), and the one docs site
#                        of both fixture packs equal to the committed one (`docs build --check`),
#                        against the files without fold and 1.
#   focus:fold-docs      focus pages of the docs site of the copy, those whose `<details>` lines
#                        are as many as their tables with rows and none open, and those whose
#                        tables with rows are folded around the rows of the site of
#                        packs/cloudspec.yaml with their summaries and whose tables without rows
#                        are as there, against the parts of the files three times.
#   focus:fold-unknown   a copy whose `fold` names `tables` refused with manifest_invalid at the
#                        focus of a class, against 1.
#
# Everything is under $work/focus-fold/.

ff_out=$work/focus-fold
ff_state=$ff_out/state
rm -rf "$ff_out"
mkdir -p "$ff_state" "$ff_out/state-plain" "$ff_out/state-unknown"

# the focus pages expected: one per part of each document, from cloudspec's files
ff_parts=0
for ff_list in "$work/cloud-architectures" "$work/cloud-broken"; do
  while IFS= read -r ff_f; do
    [ -n "$ff_f" ] || continue
    ff_n=$(yq -o=json '.parts // {}' "$cloud/$ff_f" | jq 'if type == "object" then length else 0 end')
    ff_parts=$((ff_parts + ff_n))
  done < "$ff_list"
done

yq '(.documents[] | select(.shape == "parts-links/1" and (.focus | tag) != "!!bool") | .focus.fold) = ["parts", "links"]' \
  "$root/packs/cloudspec.yaml" > "$ff_out/cloudspec-fold.yaml"
XDG_STATE_HOME=$ff_state "$metaspec" trust --manifest "$ff_out/cloudspec-fold.yaml" --pack "$cloud" > /dev/null 2>&1 || true
ff_ok=1
if ! XDG_STATE_HOME=$ff_state "$metaspec" render --manifest "$ff_out/cloudspec-fold.yaml" --pack "$cloud" \
  --out "$ff_out/pages" > "$ff_out/pages.log" 2>&1; then
  echo "acceptance: render with fold failed ($ff_out/pages.log)" >&2
  ff_ok=0
fi

# ff_rows <page>: per table of parts and links, `F <table> <0|1>` (1: folded, its section opens
# `<details><summary>` and ends `</details></section>`), `S <table> <summary>` for a summary,
# and one line `R <table> <in|out> <row>` per body row, `in` only for a row of a folded table
ff_rows() {
  awk '
    /<section id="(parts|links)"/ {
      sec = ($0 ~ /<section id="parts"/) ? "parts" : "links"
      opened = index($0, "<h2 id=\"" sec "-h\">") > 0 && index($0, "</h2><details><summary>") > 0
      if (index($0, "<summary>") > 0) { s = $0; sub(/.*<summary>/, "", s); sub(/<\/summary>.*/, "", s); print "S " sec " " s }
      on = 1
      n = 0
      next
    }
    on && /^<tr>/ { n++; row[n] = $0; next }
    on && /<\/section>/ {
      folded = opened && $0 ~ /<\/details><\/section>$/
      print "F " sec " " (folded ? 1 : 0)
      for (i = 1; i <= n; i++) print "R " sec " " (folded ? "in" : "out") " " row[i]
      on = 0
    }
  ' "$1"
}

# ff_summary <table> <n>: the summary a folded table of n rows has
ff_summary() {
  case "$1" in parts) ff_t=Parts ;; *) ff_t=Links ;; esac
  if [ "$2" = 1 ]; then echo "$ff_t · 1 row"; else echo "$ff_t · $2 rows"; fi
}

ff_details_ok=0 ff_rows_eq=0 ff_sum_eq=0 ff_empty_open=0 ff_empty_plain=0
ff_same=0
(cd "$work/pages-cloudspec" && find . -type f ! -name '*.log' | sort) > "$ff_out/files-plain.txt"
ff_files=$(wc -l < "$ff_out/files-plain.txt" | tr -d ' ')
ff_focus=$(grep -c '/focus/.*\.html$' "$ff_out/files-plain.txt" || true)
while IFS= read -r ff_f; do
  case "$ff_f" in */focus/*.html) ;; *) continue ;; esac
  ff_rows "$work/pages-cloudspec/$ff_f" > "$ff_out/plain.rows"
  for ff_t in parts links; do
    grep -q "^R $ff_t " "$ff_out/plain.rows" || ff_empty_plain=$((ff_empty_plain + 1))
  done
done < "$ff_out/files-plain.txt"
if [ "$ff_ok" = 1 ]; then
  (cd "$ff_out/pages" && find . -type f ! -name '*.log' | sort) > "$ff_out/files-fold.txt"
  cmp -s "$ff_out/files-plain.txt" "$ff_out/files-fold.txt" || echo "acceptance: focus:fold: the files of the two renders differ" >&2
  while IFS= read -r ff_f; do
    ff_plain=$work/pages-cloudspec/$ff_f
    ff_mine=$ff_out/pages/$ff_f
    [ -f "$ff_mine" ] || continue
    case "$ff_f" in
      */focus/*.html)
        sed 's|<details><summary>[^<]*</summary>||g; s|</details>||g' "$ff_mine" > "$ff_out/unfolded.html"
        if cmp -s "$ff_out/unfolded.html" "$ff_plain"; then ff_same=$((ff_same + 1)); else echo "acceptance: focus:fold-default: $ff_f differs beyond its details" >&2; fi
        ;;
      *)
        if cmp -s "$ff_mine" "$ff_plain"; then ff_same=$((ff_same + 1)); else echo "acceptance: focus:fold-default: $ff_f differs" >&2; fi
        continue
        ;;
    esac
    ff_rows "$ff_plain" > "$ff_out/plain.rows"
    ff_rows "$ff_mine" > "$ff_out/mine.rows"
    ff_with=0 ff_req=1 ff_sum=1
    for ff_t in parts links; do
      sed -n "s/^R $ff_t out //p" "$ff_out/plain.rows" > "$ff_out/plain.r"
      ff_n=$(grep -c . "$ff_out/plain.r" || true)
      ff_got=$(sed -n "s/^S $ff_t //p" "$ff_out/mine.rows")
      if [ "$ff_n" -gt 0 ]; then
        ff_with=$((ff_with + 1))
        sed -n "s/^R $ff_t in //p" "$ff_out/mine.rows" > "$ff_out/mine.r"
        if ! grep -qx "F $ff_t 1" "$ff_out/mine.rows" || ! cmp -s "$ff_out/plain.r" "$ff_out/mine.r"; then
          ff_req=0
          echo "acceptance: focus:fold: $ff_f: the rows of $ff_t are not those without fold inside its details" >&2
        fi
        ff_want=$(ff_summary "$ff_t" "$ff_n")
        [ "$ff_got" = "$ff_want" ] || { ff_sum=0; echo "acceptance: focus:fold: $ff_f: summary '$ff_got', want '$ff_want'" >&2; }
      else
        if grep -qx "F $ff_t 0" "$ff_out/mine.rows" && [ -z "$ff_got" ] && ! grep -q "^R $ff_t " "$ff_out/mine.rows"; then
          ff_empty_open=$((ff_empty_open + 1))
        else
          echo "acceptance: focus:fold: $ff_f: $ff_t has no rows and is folded ('$ff_got')" >&2
        fi
      fi
    done
    ff_d=$(grep -o '<details>' "$ff_mine" | wc -l | tr -d ' ')
    ff_o=$(grep -c '<details open' "$ff_mine" || true)
    if [ "$ff_d" = "$ff_with" ] && [ "$ff_o" = 0 ]; then
      ff_details_ok=$((ff_details_ok + 1))
    else
      echo "acceptance: focus:fold: $ff_f has $ff_d details ($ff_o open) for $ff_with tables with rows" >&2
    fi
    ff_rows_eq=$((ff_rows_eq + ff_req))
    ff_sum_eq=$((ff_sum_eq + ff_sum))
  done < "$ff_out/files-plain.txt"
fi

# the one docs site of both fixture packs, against the committed one
ff_fix_state=$ff_out/state-fixtures
mkdir -p "$ff_fix_state"
set --
for ff_m in "$root"/fixtures/manifests/*.yaml; do
  ff_p=$(basename "$ff_m" .yaml)
  XDG_STATE_HOME=$ff_fix_state "$metaspec" trust --manifest "$ff_m" --pack "$root/fixtures/packs/$ff_p" > /dev/null 2>&1 || true
  set -- "$@" --pack "$ff_m=$root/fixtures/packs/$ff_p"
  [ -f "$root/fixtures/expected/search/$ff_p.json" ] && set -- "$@" --result "$root/fixtures/expected/search/$ff_p.json"
done
if XDG_STATE_HOME=$ff_fix_state "$metaspec" docs build "$@" --out "$root/fixtures/expected/site" --check > "$ff_out/site-check.log" 2>&1; then
  ff_site=1
else
  ff_site=0
  echo "acceptance: focus:fold-default: the fixture site differs from the committed one ($ff_out/site-check.log)" >&2
fi
set --

# the docs sites of packs/cloudspec.yaml and of the copy, each in its state directory
ff_docs_ok=1
XDG_STATE_HOME=$ff_out/state-plain "$metaspec" trust cloudspec --pack "$cloud" > /dev/null 2>&1 || true
XDG_STATE_HOME=$ff_out/state-plain "$metaspec" docs build cloudspec --pack "$cloud" --out "$ff_out/docs-plain" > "$ff_out/docs-plain.log" 2>&1 || ff_docs_ok=0
XDG_STATE_HOME=$ff_state "$metaspec" docs build --manifest "$ff_out/cloudspec-fold.yaml" --pack "$cloud" --out "$ff_out/docs-fold" > "$ff_out/docs-fold.log" 2>&1 || ff_docs_ok=0
[ "$ff_docs_ok" = 1 ] || echo "acceptance: focus:fold-docs: a docs build failed ($ff_out/docs-*.log)" >&2

# ff_mdx <file> <title>: in the section `## <title>`, `R <row>` per body row of its table,
# `S <summary>` for a summary, and `F <0|1>` (1: a `<details>` line right after the heading, the
# summary next, and a `</details>` line after the last row)
ff_mdx() {
  awk -v h="## $2" '
    $0 == h { on = 1; k = 0; next }
    on && /^## / { exit }
    on {
      k++
      if (k == 2 && $0 == "<details>") opened = 1
      if (k == 3 && $0 ~ /^<summary>.*<\/summary>$/) summed = 1
      if ($0 ~ /^<summary>/) { s = $0; sub(/^<summary>/, "", s); sub(/<\/summary>$/, "", s); print "S " s }
      if ($0 == "</details>") closed = k
      if ($0 ~ /^\| /) { if (head) print "R " $0; head = 1; last = k }
    }
    END { print "F " ((opened && summed && closed > last) ? 1 : 0) }
  ' "$1"
}

ff_docs_focus=0 ff_docs_details=0 ff_docs_eq=0
if [ "$ff_docs_ok" = 1 ]; then
  ff_dp=$ff_out/docs-plain/$(jq -r '.packs[0].pack' "$ff_out/docs-plain/index.json")
  ff_df=$ff_out/docs-fold/$(jq -r '.packs[0].pack' "$ff_out/docs-fold/index.json")
  (cd "$ff_dp/docs" && find . -path '*/focus/*.mdx' | sort) > "$ff_out/docs-focus.txt"
  while IFS= read -r ff_f; do
    [ -f "$ff_df/docs/$ff_f" ] || { echo "acceptance: focus:fold-docs: $ff_f not written" >&2; continue; }
    ff_docs_focus=$((ff_docs_focus + 1))
    ff_with=0 ff_eq=1
    for ff_t in parts links; do
      case "$ff_t" in parts) ff_h=Parts ;; *) ff_h=Links ;; esac
      ff_mdx "$ff_dp/docs/$ff_f" "$ff_h" > "$ff_out/plain.m"
      ff_mdx "$ff_df/docs/$ff_f" "$ff_h" > "$ff_out/mine.m"
      ff_n=$(grep -c '^R ' "$ff_out/plain.m" || true)
      ff_got=$(sed -n 's/^S //p' "$ff_out/mine.m")
      if [ "$ff_n" -gt 0 ]; then
        ff_with=$((ff_with + 1))
        ff_want=$(ff_summary "$ff_t" "$ff_n")
        if grep -qx 'F 1' "$ff_out/mine.m" && [ "$ff_got" = "$ff_want" ] \
          && [ "$(grep '^R ' "$ff_out/plain.m")" = "$(grep '^R ' "$ff_out/mine.m")" ]; then :; else
          ff_eq=0
          echo "acceptance: focus:fold-docs: $ff_f: $ff_h folded as '$ff_got', want '$ff_want' around the rows without fold" >&2
        fi
      elif ! cmp -s "$ff_out/plain.m" "$ff_out/mine.m"; then
        ff_eq=0
        echo "acceptance: focus:fold-docs: $ff_f: $ff_h has no rows and is not as without fold ('$ff_got')" >&2
      fi
    done
    ff_d=$(grep -cx '<details>' "$ff_df/docs/$ff_f" || true)
    ff_o=$(grep -c '<details open' "$ff_df/docs/$ff_f" || true)
    if [ "$ff_d" = "$ff_with" ] && [ "$ff_o" = 0 ]; then
      ff_docs_details=$((ff_docs_details + 1))
    else
      echo "acceptance: focus:fold-docs: $ff_f has $ff_d details ($ff_o open) for $ff_with tables with rows" >&2
    fi
    ff_docs_eq=$((ff_docs_eq + ff_eq))
  done < "$ff_out/docs-focus.txt"
fi

# an unknown name in fold is refused by the schema
yq '(.documents[] | select(.shape == "parts-links/1" and (.focus | tag) != "!!bool") | .focus.fold) = ["parts", "tables"]' \
  "$root/packs/cloudspec.yaml" > "$ff_out/cloudspec-unknown.yaml"
XDG_STATE_HOME=$ff_out/state-unknown "$metaspec" pack check --manifest "$ff_out/cloudspec-unknown.yaml" --pack "$cloud" --json \
  > "$ff_out/unknown.json" 2> "$ff_out/unknown.log" || true
ff_unknown=$(jq '[.errors[]? | select(.code == "manifest_invalid" and (.message | test("^at /documents/[0-9]+/focus")))] | if length > 0 then 1 else 0 end' \
  "$ff_out/unknown.json" 2> /dev/null || echo 0)

row cloudspec focus:fold "$ff_focus $ff_details_ok $ff_rows_eq $ff_sum_eq $ff_empty_open" \
  "$ff_parts $ff_parts $ff_parts $ff_parts $ff_empty_plain" \
  "focus pages without fold; of the copy with fold: [parts, links] (own state directory) those with one closed details per table with rows, whose rows are inside it and equal those without fold, whose summaries count them; tables without rows not folded = parts of the files (yq) x4, tables without rows without fold"
row cloudspec focus:fold-default "$ff_same $ff_site" "$ff_files 1" \
  "files equal to the render without fold once the details are taken out, fixture site --check = files of the render of packs/cloudspec.yaml, 1"
row cloudspec focus:fold-docs "$ff_docs_focus $ff_docs_details $ff_docs_eq" "$ff_parts $ff_parts $ff_parts" \
  "docs focus pages of the copy, with one details per table with rows, folded around the rows of the site without fold = parts of the files (yq) x3"
row cloudspec focus:fold-unknown "$ff_unknown" 1 \
  "fold: [parts, tables] refused with manifest_invalid at a class's focus"
