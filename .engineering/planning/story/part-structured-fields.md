---
format: aep.planning-md/3
id: story:part-structured-fields
kind: story
status: draft
title: Structured part fields are drawn, not shown as text
summary: Format /2 provides.via, routes and devices; draft until the cloudspec order 1-4 is merged.
relations:
- decomposes: epic:cloudspec-pack
revision: 1
---
# Structured part fields are drawn, not shown as text

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112. Format /2 fields
of cloudspec appear only as text in the Fields column and the hover title: a group's
`provides: [{contract, via: <part>.<port>}]` (2 architectures), gateway `routes` (3) and part
`devices: [{kind, count, memory?, optional?}]` (2). `via: gateway.models` is drawn as nothing,
though it names a part and a port.

## Scope

To be scoped after stories 1–4 of the cloudspec order are merged. Open questions:
- whether `via` becomes a link of the scene, through a manifest declaration that names the field
  and its target form;
- whether lists of records (`routes`, `devices`) get a table on the part's focus page.
No pack word in the code.

## Acceptance

To be written when the shape is decided.
