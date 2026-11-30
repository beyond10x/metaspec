---
format: aep.planning-md/3
id: story:inactive-nested
kind: story
status: draft
title: Inactive dimming reaches nested drawings and the embed element
revision: 1
---
# Inactive dimming reaches nested drawings and the embed element

## Context

Filed 2026-11-30 from the merge of story:graph-inactive-parts. `inactive` dims the boxes, edges, badges and direct-edge pills of the top-level drawing (D530 to D542). The boxes and edges a nested drawing draws, the expand buttons, and `<metaspec-graph>` (which takes no `inactive`) are left out.

## Need

- Decide whether the ids of `inactive` also name parts of a nested document, which has ids of its own, and dim them by that rule.
- An expand button on a dimmed part is dimmed with it.
- `<metaspec-graph>` takes `inactive` as a property and an attribute (a list of ids or its JSON text).

## Scope

To be scoped.
