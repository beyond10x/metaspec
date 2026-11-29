---
format: aep.planning-md/3
id: story:result-beam-width-strategy
kind: story
status: implemented
title: A search result is refused when beam_width does not match its strategy
summary: validate and the result schema tie beam_width to strategy beam.
relations:
- decomposes: epic:shared-search
scope:
- confidence: cited
  path: CHANGELOG.md
- confidence: cited
  path: crates/metaspec-core/src/search/result.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_result.rs
- confidence: cited
  path: crates/metaspec-core/tests/cases/search_result_beam_width_adversary.rs
- confidence: cited
  path: design/metaspec.md
- confidence: cited
  path: fixtures/result
- confidence: cited
  path: schema/metaspec-result-1.schema.json
- confidence: cited
  path: web/ui/src/types.ts
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T07:37:48Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-29T07:37:48Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-29T09:12:07Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1,"review_outcome":1}}}
---
## Outcome

`metaspec_core::search::result::validate` refuses a search result whose `beam_width` does not
match its `strategy`: a result with `strategy: beam` and no `beam_width`, and a result with
`beam_width` beside any other strategy, are each refused with a named error. The result schema
states the same rule.

## Source

Filed from review-result:adversary-search-beam-pass-1, finding 3 (note, pre-existing):
`result::validate` accepts both shapes today, and `story:search-beam` could not change the schema.

## Acceptance

- A test feeds `validate` a beam result without `beam_width`; it is refused.
- A test feeds `validate` a `hill_climb` result with `beam_width`; it is refused.
- The recorded results under `fixtures/expected/search/` still validate.
