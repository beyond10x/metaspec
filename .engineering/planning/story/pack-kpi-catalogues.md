---
format: aep.planning-md/3
id: story:pack-kpi-catalogues
kind: story
status: draft
title: A pack manifest names more than one KPI catalogue, and counts that are no KPI
summary: 'Backlog from adversary pass 1 of search-simulate-adapter: one kpis.path leaves the second catalogue''s KPIs undirected and lets count ids enter scores.'
relations:
- decomposes: epic:shared-search
revision: 1
---
# A pack manifest names more than one KPI catalogue, and counts that are no KPI

## Context

Found by adversary pass 1 of story:search-simulate-adapter (finding on `packs/agenticspec.yaml`
line 13, INFEASIBLE in that story). The story's Context says directions are read from both
catalogues of the agenticspec pack and that a count is no KPI and scores nothing.
`metaspec-pack/1` allows one `kpis.path`, so the two directed KPIs of the second catalogue get
direction `none`, and the 14 count ids the simulation answers enter a simulated score as KPIs.
The three-pack acceptance reports 16 simulated ids the catalogue does not list.

## Scope

- Open: a list of catalogues in `kpis`, or a second key; how a count id is told from a KPI (a
  catalogue row kind, or a list in the manifest).
- To be scoped before it enters a wave.

## Acceptance

To be written when the shape is decided.
