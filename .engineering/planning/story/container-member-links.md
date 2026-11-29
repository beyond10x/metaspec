---
format: aep.planning-md/3
id: story:container-member-links
kind: story
status: draft
title: A link from a container to a part inside it is drawn readably
summary: Nested layout draws a container-to-member link as a 6-unit stub with a far label; pre-existing, found by the part-structured-fields adversary.
revision: 1
---
# A link from a container to a part inside it is drawn readably

## Context

Found by the adversary of story:part-structured-fields (2026-11-29), pre-existing. In the nested
layout (`crates/metaspec-layout/src/nested.rs:381`) a link from a container to a part inside it
is drawn as a 6-unit stub, with its label up to 62 units away and crossing the border of an outer
box. Example on cloudspec main 7cc0c24: `model-gateway` `llm->gateway`, path
`M100.5 123L100.5 129`, label at y=191, across the border of `platform`. Every link the cloudspec
pack adds through `refs` (`provides[].via`, 4 links) has this shape; orgspec's `clinic`
`director->board`, a link of the document, draws the same way.

## Scope

To be scoped when accepted. Generic: the nested layout routes a link between a container and its
own member so the path is visible and its label sits beside it.

## Acceptance

To be written when accepted.
