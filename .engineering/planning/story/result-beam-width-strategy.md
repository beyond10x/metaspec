---
format: aep.planning-md/3
id: story:result-beam-width-strategy
kind: story
status: draft
title: A search result is refused when beam_width does not match its strategy
summary: validate and the result schema tie beam_width to strategy beam.
relations:
- decomposes: epic:shared-search
revision: 1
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
