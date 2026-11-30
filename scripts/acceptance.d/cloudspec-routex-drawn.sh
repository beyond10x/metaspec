# cloudspec-routex-drawn: an adversary row of story:rows-route-direct (D361, D362), sourced by
# scripts/acceptance.sh after cloudspec-route.sh (its name sorts after it), from that file's
# scenes $work/route/groups-plain.json and $work/route/groups-direct.json (the scene `layers` of
# architectures/groups.yaml without `route` and with `route: direct`).
#
#   route:groups-drawn-crossings  the pairs of edges of that scene whose lines cross as svg.rs
#                         draws them (each line sampled: an edge with a `bend` is an arc with
#                         both control points at that height, D368; else a direct edge with both
#                         points in one row is an arc with its control points 32 px above its
#                         ends, any other pair of points a vertical line or a cubic with its
#                         control points at the middle height), with `direct` at most those
#                         without it (1 or 0), against 1. Before D368 route:groups-crossings
#                         counted on the points, where an arc lies flat on the box tops and
#                         crosses nothing; it now counts the drawn lines too.

rx_plain=$work/route/groups-plain.json
rx_direct=$work/route/groups-direct.json
rx_jq='
  def bez($p0; $p1; $p2; $p3):
    [range(0; 24) | . / 23 | . as $t | (1 - $t) as $u
     | [($u*$u*$u*$p0[0] + 3*$u*$u*$t*$p1[0] + 3*$u*$t*$t*$p2[0] + $t*$t*$t*$p3[0]),
        ($u*$u*$u*$p0[1] + 3*$u*$u*$t*$p1[1] + 3*$u*$t*$t*$p2[1] + $t*$t*$t*$p3[1])]];
  def seg($a; $b):
    if (($a[0] - $b[0]) | fabs) < 0.05 then [$a, $b]
    else (($a[1] + $b[1]) / 2) as $my | bez($a; [$a[0], $my]; [$b[0], $my]; $b) end;
  def drawn:
    .points as $p
    | if .bend != null and ($p | length) == 2
      then bez($p[0]; [$p[0][0], .bend]; [$p[1][0], .bend]; $p[1])
      elif .weight != null and ($p | length) == 2 and (($p[0][1] - $p[1][1]) | fabs) < 0.05
      then bez($p[0]; [$p[0][0], $p[0][1] - 32]; [$p[1][0], $p[0][1] - 32]; $p[1])
      else [range(0; ($p | length) - 1) as $i | seg($p[$i]; $p[$i + 1]) | if $i > 0 then .[1:] else . end] | add
      end;
  def orient($a; $b; $c): (($b[0] - $a[0]) * ($c[1] - $a[1]) - ($b[1] - $a[1]) * ($c[0] - $a[0]))
    | if . > 1e-9 then 1 elif . < -1e-9 then -1 else 0 end;
  [.edges | to_entries[] | .key as $i | (.value | drawn) as $q
    | range(0; ($q | length) - 1) | {e: $i, a: $q[.], b: $q[. + 1]}] as $s
  | [range(0; $s | length) as $i | $s[$i] as $x
     | range($i + 1; $s | length) as $j | $s[$j] as $y
     | select($x.e != $y.e)
     | select(orient($x.a; $x.b; $y.a) * orient($x.a; $x.b; $y.b) < 0
          and orient($y.a; $y.b; $x.a) * orient($y.a; $y.b; $x.b) < 0)
     | [$x.e, $y.e]] | unique | length'
if [ -s "$rx_plain" ] && [ -s "$rx_direct" ]; then
  rx_cross_plain=$(jq "$rx_jq" "$rx_plain")
  rx_cross_direct=$(jq "$rx_jq" "$rx_direct")
  rx_cross=$([ "$rx_cross_direct" -le "$rx_cross_plain" ] && echo 1 || echo 0)
else
  echo "acceptance: route: no scenes of groups.yaml under $work/route (cloudspec-route.sh not run first)" >&2
  rx_cross_plain=none rx_cross_direct=none rx_cross=missing
fi
row cloudspec route:groups-drawn-crossings "$rx_cross" 1 \
  "groups.yaml layers: pairs of edges whose drawn lines cross with route: direct $rx_cross_direct, at most those without it ($rx_cross_plain)"
