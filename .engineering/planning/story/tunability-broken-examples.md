---
format: aep.planning-md/3
id: story:tunability-broken-examples
kind: story
status: draft
title: Tunability leaves out the documents of broken-example classes
revision: 1
---
# Tunability leaves out the documents of broken-example classes

## Context

Filed 2026-11-30 from the batch-36 gate. P4 of story:spec-quality-tunability counts every
document, broken examples included, because no class said it holds them. story:kpi-quality-values
added `expect: invalid` and the class `broken` (harbor `broken/no_quay.yaml`, orgspec
`organizations/broken/*.yaml`). `tunability.documents` moved from 1/6 to 1/7 on harbor and from 3/8
to 3/38 on orgspec. The baselines were taken again at those values. `metadata.*` (D570) and
alive, discrimination and redundancy (D416) already leave such documents out.

## Need

- `tunability.documents` and every other tunability share over documents leave out the documents
  of a class whose `expect` is `invalid`, as D570 does.

## Acceptance

1. On harbor `tunability.documents` reads over 6 documents again, and on orgspec over 8.
2. A manifest whose only classes are `expect: invalid` gives the gap of a share over nothing.
3. The ratchet takes the new values as better or sets them again with a stated reason; no
   baseline is edited by hand.
