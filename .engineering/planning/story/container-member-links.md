---
format: aep.planning-md/3
id: story:container-member-links
kind: story
status: implemented
title: A link from a container to a part inside it is drawn readably
summary: Nested layout draws a container-to-member link as a 6-unit stub with a far label; pre-existing, found by the part-structured-fields adversary.
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-layout/src/nested.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/contain_edges.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/member_links_adversary.rs
- confidence: cited
  path: crates/metaspec-layout/tests/cases/mod.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/expected
- confidence: cited
  path: scripts/acceptance.d
revision: 8
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T20:52:45Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-29T20:52:45Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T06:54:33Z", actor: "human:operator", revision: 8, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# A link from a container to a part inside it is drawn readably

## Context

Found by the adversary of story:part-structured-fields (2026-11-29), pre-existing. In the nested
layout (`crates/metaspec-layout/src/nested.rs`, the `ancestor` branch of the edge loop) a link
from a container to a part inside it is drawn as a 6-unit stub, from `(cx, inner.y)` to
`(cx, outer.y + outer.card.h - 6)`, because the children start right under the container's head;
the label does not fit and the candidate loop places it outside the container.

On cloudspec main 7a52ba1 all 4 such links come from `refs` (`provides[].via`), on 4 pages, and
every label crosses a box border:

- `architecture/model-gateway` `llm->gateway`: path `M100.5 123L100.5 129`, label at y=191, across
  `platform`.
- `architecture/model-gateway-host` `llm->gateway`: label at y=102, over the `gateway` box.
- `broken-architecture/group_via_contract` and `group_via_unknown` `front->api`: label at y=250,
  136 below the stub, across `shop`.

The harbor fixture has the same shape: `east_quay->berth_d:moors_at` in
`fixtures/expected/harbor/scenes/chart/bay.chart.json`, points `[[218,59],[218,65]]`, label at
y=127 below the box.

## Decisions (2026-11-29)

- D315: a container with a shown link to a direct member reserves a gap under its head
  (`LINK_GAP`, at least the label height plus a margin); its children start below the gap, the
  stub spans the gap, and the label's first candidate is beside the stub inside the gap. A
  container without such a link keeps its size, so every other scene is byte-identical.
- D316: a link from a container to a deeper member (a grandchild) is not in this story.

## Scope

`crates/metaspec-layout/src/nested.rs` (`Node`, `size`, `place`, the `ancestor` edge branch, the
label candidates, the module comment), `crates/metaspec-layout/tests/cases/contain_edges.rs`, the
goldens `fixtures/expected/harbor/scenes/chart/bay.chart.json`,
`fixtures/expected/harbor/pages/chart/bay.html`, `fixtures/expected/site/harbor/pages/chart/bay.json`,
`scripts/acceptance.d/` rows, `design/metaspec.md`, `CHANGELOG.md`.

## Acceptance

On cloudspec main (f0b606e or later), the links read from cloudspec's own files
(`architectures/model-gateway.yaml`, `model-gateway-host.yaml`,
`broken/group_via_contract.yaml`, `broken/group_via_unknown.yaml`, `provides[].via`):

- `member-links:stub`: each of the 4 links is a stub at least the label height long (today 6).
- `member-links:labels`: the count of these labels that cross a box border or overlap a box is 0
  (today 4), and each lies inside its container.
- `member-links:count`: the count of container-to-member links drawn equals the count of
  `provides[].via` links to a member that cloudspec's files name.
- Harbor fixture: the label of `east_quay->berth_d:moors_at` lies inside `east_quay`; the blessed
  files differ only in that scene's heights, label positions and points.
- A unit case with a container linked to two members: the two labels do not overlap each other or
  a box text.
- Every nested scene without a container-to-member link is byte-identical to before.

## Decisions in delivery (2026-11-29)

- D331: member-link labels are placed before every other label, and the gap rows are an obstacle
  for every other label, so a sibling or outside link cannot take the gap.
- D332: a member label wider than its container takes no gap row; it is placed as before.
- D333: the row `member-links:labels` also counts a label over its container's head text or across a
  stub.
- Pre-existing, not in this story: the schema test of the committed site can read it while a bless
  run rewrites it.
- D339: a stub tries the middle of the part's top edge, then 12 px from either end; a label that fits
  its container but no place beside a stub sits across its own stub inside the gap, as a last resort.
- D370: a label of another link that loses its place to a gap takes the first earlier candidate
  that crosses no box border; the row `member-links:others` holds the count of such crossings on the
  four pages to the count on the base.
- D370, as built: a place counts as lost when it lies in a gap row or under a member label. Such a
  label tries its old candidates, then the place below the innermost box holding both ends of its
  link (with none, below the outermost box around each end), and takes the first that crosses no
  border; only with none it keeps the first free place. The row also wants 0 crossings that the
  base render does not have.
