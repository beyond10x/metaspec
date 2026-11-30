---
format: aep.planning-md/3
id: story:scene-nested-interactive
kind: story
status: draft
title: Scenes pass the accessibility check nested-interactive
relations:
- decomposes: epic:cloudspec-pack
revision: 1
---
# Scenes pass the accessibility check nested-interactive

## Context

Found 2026-11-29 by the implementor of story:document-links, pre-existing on main 33af574: the UX
lane (`scripts/ux.sh`) reports 38 passed, 34 failed, the same on main and on the change. All 34
failures are the axe rule `nested-interactive` (serious) on the SVG scenes of the harbor pages and
of three orchard focus pages: an interactive element (a link or a focusable box) holds another.

## Scope

To be scoped: the SVG scene drawing (`crates/metaspec-layout/src/svg.rs`) and the docs site's
`GraphView`, the UX lane and its baseline.

## Acceptance

To be written when scoped: the UX lane reports 0 `nested-interactive` failures, and every scene
keeps its links and keyboard focus.
