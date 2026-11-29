---
format: aep.planning-md/3
id: story:dropped-keys-findings
kind: story
status: draft
title: Document keys metaspec does not read surface as findings
summary: resilience, ports, contracts are dropped silently today; draft until the cloudspec order 1-4 is merged.
relations:
- decomposes: epic:cloudspec-pack
revision: 1
---
# Document keys metaspec does not read surface as findings

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112. metaspec silently
drops document keys and check-answer members it does not map: cloudspec's `resilience`, part
`ports` and the top-level `contracts` of an architecture. A silently dropped field should at
least surface as a finding (the operator's direction, 2026-11-29).

## Scope

To be scoped after stories 1–4 of the cloudspec order are merged. Generic: a key of a document
that neither the document reader nor the manifest maps gives one non-gating finding per key and
document, with the key's path. The manifest can name keys it ignores on purpose. No pack word in
the code.

## Acceptance

To be written when the shape is decided.
