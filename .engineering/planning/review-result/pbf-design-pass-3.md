---
format: aep.planning-md/3
id: review-result:pbf-design-pass-3
kind: review-result
status: active
title: aep:plan-critic-design, pass 3, story:part-block-field
relations:
- reviews: story:part-block-field
revision: 1
---
approve

`review-result:pbf-design-pass-2` is resolved. D76 adds the rule that was missing and the test that checks it.

- **Rule.** `.engineering/planning/story/search-candidate-space.md:84` says "a marked word in a listed field counts as that field's word, in listed order." It adds that a marked first field wins over a plain second field. The example is `[block, kind]` with a marked `block` and a plain `kind`: the part gets the block of the marker's value. The marker is read before the plain next field is looked at.
- **Test.** `search-candidate-space.md:126` adds `search_space_marked_first_field_wins_over_plain_second`. It expects the block of `zz_word_a` and not the block of `zz_word_b`.
- **Other story agrees.** `.engineering/planning/story/part-block-field.md:205-208` carries the same D76 and names the same test. It still passes a mapping over to the next listed field (D73), and `search-candidate-space.md:84` says so too. The two bodies describe one split with no contradiction.

The `documents.yaml` wording fix holds. `part-block-field.md:93` and `:201` say this story does not change the file. `search-candidate-space.md:103` says the same, and the file is among that story's own surfaces (`:92`). `part-block-field` does not list the file as a surface.

- **Coupling.** The shared point is the one line of `graph::read` at `graph.rs:216`. `part-block-field` owns field selection with the plain reader. `search-candidate-space` owns marker reading, and D76 extends the selection only to read markers first. That is a stated order across one `depends_on` edge, not half an abstraction in each story. Each story can be demonstrated alone: `part-block-field` has its `block_field_*` tests, and `search-candidate-space` has its search tests.
- **Cycles.** None. I ran `tsort` over 152 `depends_on` and `blocks` edges, which is the whole graph and not only these two stories. The one edge between the two points one way, `search-candidate-space` to `part-block-field`.
- **Shared ownership.** Nothing is unowned. `graph.rs` and `Part.fields` go from `part-block-field` to `search-candidate-space` through that edge. `documents.yaml` is edited only by `search-candidate-space`. `aep plan artifact validate` reports valid, 164 artifacts.

**What I read:** both stories in full and `review-result:pbf-design-pass-2`. I ran `aep plan artifact show`, `relations`, `graph` and `validate`, and then `tsort`. I traced 3 acceptance reads from `search-candidate-space` to a producer in this set. All 3 read `blocks.field` and `graph.rs`, which `part-block-field` produces, and the `depends_on` edge records them.

**What I could not establish (none of these set the verdict):**
- Out of my lane, acceptance: `part-block-field.md:347` (`block_field_mapping_value_is_passed_over`) says only "a mapping". If the test writes the mapping as `{value, vary}`, it would fail after `search-candidate-space` lands, because that story then reads the mapping as a marker. The body does not say whether the mapping is a marker.
- Out of my lane, parallel-safety: `kpi-quality-values`, `spec-quality-conformance` and `spec-quality-drift` also edit `manifest.rs` and the schema. I noted this in pass 2 and have not re-checked it.

```findings
[]
```
