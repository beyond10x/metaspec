# cloudspec-overview: the rows of the view `regions` of packs/cloudspec.yaml (layout matrix,
# `collapse: all`, `targets: { in_degree: 1 }`, `cells: count`; story:region-matrix-counts),
# sourced by scripts/acceptance.sh after its wave rows (it uses row, page_data, $work, $cloud and
# the pages of cloudspec that acceptance.sh rendered into $work/pages-cloudspec). It renders
# nothing and trusts nothing: it reads the pages already rendered.
#
# For every page of the classes architecture and broken-architecture, the scene of the view
# `regions` against the architecture file in $cloud, read with yq and not from metaspec's graph:
#
#   overview:matrix-total     the documents whose matrix total equals the links of the file:
#                             each object of `links`, and each text of `provides[].via` of a
#                             part (the refs of packs/cloudspec.yaml, the part named before the
#                             first "."), and equals the links drawn (overview:matrix-drawn),
#                             against the documents. The sums are in the source column, with the
#                             links inside a region among them.
#   overview:matrix-drawn     the documents whose matrix draws as many links as its total says:
#                             the ids of every cell's links plus every listed link (a rolled-up
#                             one by the ids it stands for), against the documents. A matrix
#                             that drops a cell or a listed link keeps its total.
#   overview:matrix-cells     the pairs of heads whose off-diagonal cell counts the file's links
#                             between them, against the pairs: per link of the file between two
#                             parts, the outermost holder through `in` of each end, through a
#                             root (the part itself in no region), counted per (row, column)
#                             when the two differ; and every off-diagonal cell of the page. A
#                             matrix that moves a link to another cell keeps its total and its
#                             diagonal.
#   overview:matrix-diagonal  the heads whose diagonal cell counts the file's links inside them,
#                             against those heads: each region (a part that a part sits `in`,
#                             itself in no part but roots; a chain of `in` that closes a cycle
#                             names no region) with the links whose both ends are the region or
#                             a part in it at any depth, 0 without a diagonal cell; each other
#                             part with its links to itself; and every diagonal cell of the page.
#   overview:matrix-shade     the cells whose count equals their links and whose shade is
#                             ceil(4 * count / max), max the largest count of the matrix,
#                             against the cells.
#
# A root (D284) is a part in no part but the roots before it that holds every other part of
# the file that is no root, at any depth: `collapse: all` passes through it, so it is a head of
# its own and the outermost holders inside it are the regions.
#
# The heads that differ are in $work/overview/diagonal.tsv, the pairs in cells.tsv, the documents
# in total.tsv (class/name, total, links of the file, links drawn).

co_out=$work/overview
mkdir -p "$co_out"
: > "$co_out/total.tsv"
: > "$co_out/diagonal.tsv"
: > "$co_out/cells.tsv"
co_docs=0 co_total_ok=0 co_got_links=0 co_want_links=0 co_inside=0 co_drawn_ok=0
co_heads=0 co_heads_ok=0 co_cells=0 co_cells_ok=0 co_pairs=0 co_pairs_ok=0
for co_class in architecture broken-architecture; do
  case "$co_class" in
    architecture) co_dir=architectures ;;
    *) co_dir=architectures/broken ;;
  esac
  for co_page in "$work/pages-cloudspec/$co_class"/*.html; do
    [ -f "$co_page" ] || continue
    co_name=$(basename "$co_page" .html)
    co_docs=$((co_docs + 1))
    page_data "$co_page" | jq '[.scenes[] | select(.view.id == "regions")][0].matrix // null' > "$co_out/matrix.json"
    yq -o=json '.' "$cloud/$co_dir/$co_name.yaml" < /dev/null 2> "$co_out/source.log" > "$co_out/source.json" || echo null > "$co_out/source.json"
    # One line: total got, total want, links inside regions, heads, heads equal, cells, cells
    # equal; then a line per head that differs.
    jq -r --arg n "$co_class/$co_name" --slurpfile m "$co_out/matrix.json" '
      def word: if type == "object" and has("value") then .value else . end
        | if type == "string" then . elif type == "number" or type == "boolean" then tostring else null end;
      ($m[0]) as $m
      | (if type == "object" then . else {} end) as $doc
      | (($doc.parts // {}) | if type == "object" then . else {} end) as $parts
      | ($parts | to_entries | map(select(.value | type == "object")
          | {key, value: (.value.in | word)} | select(.value as $v | $v != null and $v != .key and ($parts | has($v))))
          | from_entries) as $up
      # the parts a part sits in through `in`, nearest first, cut where the chain closes
      | def ancestors($x): def up($c; $seen): ($up[$c] // null) as $y
            | if $y == null or $y == $x or ($seen | index([$y])) != null then empty else $y, up($y; $seen + [$y]) end;
          [up($x; [])];
      def within($r): all(.[]; . as $a | $r | index([$a]) != null);
      ($parts | keys) as $ids
      # the roots, outermost first (D284): a part in no part but the roots before it that holds
      # every other part that is no root
      | def roots: def step($r): [$ids[] | select(. as $k | $r | index([$k]) == null)] as $rest
            | ([$rest[] | . as $c
                | select((ancestors($c) | within($r)) and ($rest | length) > 1
                    and ($rest | all(.[]; . == $c or ((ancestors(.) | index([$c])) != null))))] | first) as $n
            | if $n == null then $r else step($r + [$n]) end;
          step([]);
      roots as $rootparts
      | ([$up[]] | unique) as $holders
      | [$holders[] | select(. as $h | ($rootparts | index([$h])) == null and (ancestors($h) | within($rootparts)))] as $regions
      | ($ids | map(. as $k | {key: $k, value: (if ($regions | index([$k])) != null then $k
          else [ancestors($k)[] | select(. as $a | $regions | index([$a]) != null)] | first end)})
          | from_entries) as $owner
      | ([($doc.links // []) | if type == "array" then .[] else empty end | objects | [(.from | word), (.to | word)]]
         + [$parts | to_entries[] | .key as $p | .value | objects | (.provides // []) | if type == "array" then .[] else empty end
            | objects | (.via | word) | select(. != null) | split(".")[0] | select(. != "") | [$p, .]]) as $links
      | [$links[] | select(.[0] != null and .[1] != null) | [$owner[.[0]], $owner[.[1]], .[0], .[1]]] as $ends
      | (reduce $regions[] as $r ({}; .[$r] = ([$ends[] | select(.[0] == $r and .[1] == $r)] | length))) as $inside
      | (reduce ($ends[] | .[2] as $a | select(.[0] == null and .[1] == null and $a == .[3] and ($parts | has($a))) | $a) as $p
          ({}; .[$p] += 1)) as $loops
      | (($m.cells // []) | map(select(.caller == .target) | {key: .caller, value: .count}) | from_entries) as $diag
      | ($inside + $loops) as $want
      | (($want | keys) + ($diag | keys) | unique) as $heads
      | ([($m.cells // [])[] | .count // 0] | max // 0) as $max
      | [$heads[] | select(($diag[.] // 0) == ($want[.] // 0))] as $equal
      | [($m.cells // [])[] | select(.count == (.links | length) and $max > 0
          and .shade == (((4 * .count) + $max - 1) / $max | floor))] as $shaded
      # the links drawn: the ids of every cell, and every listed link by the ids it stands for
      | (([($m.cells // [])[] | .links | length] | add // 0)
         + ([($m.links // [])[] | if ((.links // []) | length) > 0 then (.links | length) else 1 end] | add // 0)) as $drawn
      # per pair of heads, row and column: the links of the file between two parts whose
      # outermost holders (the part itself outside a region) differ
      | (reduce ($links[] | . as [$f, $t] | select($f != null and $t != null and ($parts | has($f)) and ($parts | has($t)))
          | [($owner[$f] // $f), ($owner[$t] // $t)] | select(.[0] != .[1]) | tojson) as $k
          ({}; .[$k] += 1)) as $pairs
      | (reduce (($m.cells // [])[] | select(.caller != .target)) as $c ({}; .[[$c.caller, $c.target] | tojson] = $c.count)) as $drawncells
      | (($pairs | keys) + ($drawncells | keys) | unique) as $cellkeys
      | [$cellkeys[] | select($pairs[.] != null and $drawncells[.] == $pairs[.])] as $cellsequal
      | "#\t\($m.total // -1)\t\($links | length)\t\([$inside[]] | add // 0)\t\($heads | length)\t\($equal | length)\t\(($m.cells // []) | length)\t\($shaded | length)\t\($drawn)\t\($cellkeys | length)\t\($cellsequal | length)",
        ($heads[] | select(($diag[.] // 0) != ($want[.] // 0)) | "D\t\($n)\t\(.)\tdiagonal \($diag[.] // 0)\twant \($want[.] // 0)"),
        ($cellkeys[] | select($pairs[.] == null or $drawncells[.] != $pairs[.])
          | (fromjson | join(" -> ")) as $p | "C\t\($n)\t\($p)\tcell \($drawncells[.] // 0)\twant \($pairs[.] // 0)")
    ' "$co_out/source.json" > "$co_out/doc.tmp" 2> "$co_out/doc.log" \
      || { echo "acceptance: the regions matrix of cloudspec $co_dir/$co_name cannot be read:" >&2; head -n 3 "$co_out/source.log" "$co_out/doc.log" >&2; }
    grep '^D' "$co_out/doc.tmp" | cut -f 2- >> "$co_out/diagonal.tsv" || true
    grep '^C' "$co_out/doc.tmp" | cut -f 2- >> "$co_out/cells.tsv" || true
    co_line=$(grep '^#' "$co_out/doc.tmp" || echo "#	-1	0	0	0	0	0	0	-2	0	0")
    co_got=$(echo "$co_line" | cut -f 2)
    co_want=$(echo "$co_line" | cut -f 3)
    co_drawn=$(echo "$co_line" | cut -f 9)
    printf '%s\t%s\t%s\t%s\n' "$co_class/$co_name" "$co_got" "$co_want" "$co_drawn" >> "$co_out/total.tsv"
    if [ "$co_got" = "$co_want" ] && [ "$co_drawn" = "$co_got" ]; then
      co_total_ok=$((co_total_ok + 1))
    else
      echo "acceptance: the regions matrix of cloudspec $co_class/$co_name totals $co_got links and draws $co_drawn, the file has $co_want" >&2
    fi
    if [ "$co_drawn" = "$co_got" ]; then
      co_drawn_ok=$((co_drawn_ok + 1))
    fi
    co_pairs=$((co_pairs + $(echo "$co_line" | cut -f 10)))
    co_pairs_ok=$((co_pairs_ok + $(echo "$co_line" | cut -f 11)))
    [ "$co_got" -ge 0 ] && co_got_links=$((co_got_links + co_got))
    co_want_links=$((co_want_links + co_want))
    co_inside=$((co_inside + $(echo "$co_line" | cut -f 4)))
    co_heads=$((co_heads + $(echo "$co_line" | cut -f 5)))
    co_heads_ok=$((co_heads_ok + $(echo "$co_line" | cut -f 6)))
    co_cells=$((co_cells + $(echo "$co_line" | cut -f 7)))
    co_cells_ok=$((co_cells_ok + $(echo "$co_line" | cut -f 8)))
  done
done
if [ -s "$co_out/diagonal.tsv" ]; then
  echo "acceptance: diagonal cells of the regions matrix that differ from the files ($(wc -l < "$co_out/diagonal.tsv" | tr -d ' ')):" >&2
  head -n 10 "$co_out/diagonal.tsv" >&2
fi
if [ -s "$co_out/cells.tsv" ]; then
  echo "acceptance: cells of the regions matrix that differ from the files ($(wc -l < "$co_out/cells.tsv" | tr -d ' ')):" >&2
  head -n 10 "$co_out/cells.tsv" >&2
fi

row cloudspec overview:matrix-total "$co_total_ok" "$co_docs" "documents whose regions matrix totals the links of the file and draws as many (yq; $co_got_links of $co_want_links links, $co_inside inside regions)"
row cloudspec overview:matrix-drawn "$co_drawn_ok" "$co_docs" "documents whose regions matrix draws, in its cells and listed below it, as many links as its total"
if [ "$co_pairs" = 0 ]; then co_pairs="1 or more"; fi
row cloudspec overview:matrix-cells "$co_pairs_ok" "$co_pairs" "row and column pairs whose off-diagonal cell counts the file's links between their outermost holders, through a root (yq)"
if [ "$co_heads" = 0 ]; then co_heads="1 or more"; fi
row cloudspec overview:matrix-diagonal "$co_heads_ok" "$co_heads" "regions and diagonal heads whose diagonal cell counts the links inside them in the file (yq; $co_inside links inside regions)"
if [ "$co_cells" = 0 ]; then co_cells="1 or more"; fi
row cloudspec overview:matrix-shade "$co_cells_ok" "$co_cells" "cells whose count equals their links and whose shade is ceil(4 * count / max)"
