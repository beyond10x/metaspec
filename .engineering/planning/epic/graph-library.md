---
format: aep.planning-md/3
id: epic:graph-library
kind: epic
status: active
title: One shared library of graph checks over metaspec-graph/1
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:31:32Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:31:32Z", actor: "human:operator", revision: 3}
---
# One shared library of graph checks over metaspec-graph/1

## Context

Three packs (cloudspec, orgspec, agenticspec) each wrote their own checks over the parts and links
of their documents: cycles, reachability, layer rules, containment trees. A fourth adopter, an
architecture specification for software ecosystems whose documents follow the parts/links shape
of `metaspec-graph/1`, needs the same checks. The owner chose on 2026-11-30 one shared library
instead of a fourth private copy.

## Outcome

A pure Rust crate of metaspec, with no IO and a deterministic output order, that answers graph
predicates over a `metaspec-graph/1` graph. Packs call it from their checkers instead of keeping
their own copies.

## Stories

- story:graph-predicates: the crate and its seven predicates.
