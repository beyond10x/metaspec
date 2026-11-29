---
format: aep.planning-md/3
id: story:cloudspec-views
kind: story
status: implemented
title: packs/cloudspec.yaml declares views that keep its architectures readable
summary: Nested and wrapped default view; groups is 4705 px wide today, bound 1600 px.
relations:
- decomposes: epic:cloudspec-pack
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: packs/cloudspec.yaml
- confidence: cited
  path: scripts/acceptance.d/cloudspec-views.sh
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T09:50:08Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T09:50:08Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:35:41Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
# packs/cloudspec.yaml declares views that keep its architectures readable

## Context

Found by a read-only run of cloudspec main 74a1185 through metaspec 6a0a112 (goal first,
epic:cloudspec-pack). `packs/cloudspec.yaml` has one view, a plain `rows` layout with no wrap,
collapse or hubs. Widths of the drawn scene, measured on that binary:
- `groups`: 40 parts and 31 links in one row, 4705 px. Groups are drawn apart from their members,
  and `in` shows only as a text line. A scratch view with `wrap: 8` gave 1595 px, and a `nested`
  view gave 1070 px.
- `node-pools` (9 parts): 2646 px. `scope-pools` (7 parts): 2452 px. `nested` gave 964 and
  1067 px. `wrap` does not change them.

## Scope

- `packs/cloudspec.yaml`: the default view of an architecture draws containment (`in`, `per`)
  nested, and rows wrap at a set number of boxes, using features metaspec already has
  (story:band-wrap, story:contain-in-and-per, the `nested` layout). A view may be added for each
  of the link families cloudspec names, if the manifest's selectors express it. No code change is
  expected. A change of code found necessary is reported, not made.
- The committed docs goldens are not affected: they are built from the fixture packs.
- An acceptance row records the widest cloudspec architecture scene in px and fails above a bound
  set from this run: 1600 px.
- `CHANGELOG.md`, and the cloudspec paragraph of `design/metaspec.md` if it describes the view.

## Constraints

No test over 60 s, the test step within 120 s, a slot job within 10 minutes. No Python.

## Acceptance

`task acceptance` with cloudspec main 74a1185 or later exits 0. Its cloudspec view row shows that
no architecture's default scene is wider than 1600 px, and that `groups` draws its members inside
their group.
