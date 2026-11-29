---
format: aep.planning-md/3
id: review-result:adversary-result-beam-width-strategy-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:result-beam-width-strategy
relations:
- reviews: story:result-beam-width-strategy
revision: 1
---
# aep:adversary, pass 1, story:result-beam-width-strategy

```
unit: story:result-beam-width-strategy, uncommitted working tree on a7f57a8 (branch result-beam-width-strategy)
verdict: CONFIRMED (notes only; no red case)
cases: executed 526→529, red 0
origin: introduced 3 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none
```

I couldn't break it. None of my 3 new cases went red, and the full gate passed with exit 0 and 529 tests. I found three small notes.

**1. What I touched**

```
 CHANGELOG.md                                      |  9 +++   (implementor)
 crates/metaspec-core/src/search/result.rs         |  3 +-   (implementor)
 crates/metaspec-core/tests/cases/mod.rs           |  1 +     (mine: one `mod` line)
 crates/metaspec-core/tests/cases/search_result.rs | 83 +++  (implementor)
 design/metaspec.md                                |  2 +    (implementor)
 schema/metaspec-result-1.schema.json              |  5 +-   (implementor)
?? crates/metaspec-core/tests/cases/search_result_beam_width_adversary.rs   (mine)
```

I changed only test files. The only tracked file I edited is `cases/mod.rs`.

**2. Cases I added** (`<worktree>/crates/metaspec-core/tests/cases/search_result_beam_width_adversary.rs`), all green when first run alone and green now:
- `..._every_bypass_of_the_pairing_is_refused_at_beam_width`: 13 inputs, each must be refused by `validate` and by `read`, with the exact subjects asserted, code `result_invalid`, and the `at <subject>: ` message prefix:
  - `strategy` null, 7 or `"Beam"` beside a `beam_width`: refused at `/strategy` and `/beam_width`.
  - `strategy` beam with `beam_width` 0, null, `"2"`, `2.0`, `2.5` or `1e0`: refused at `/beam_width`.
  - `strategy` hill_climb with `beam_width` `2.0`: refused at `/beam_width`.
  - `strategy` enumerate with `beam_width` null: refused at `/beam_width`.
  - no `strategy` with `beam_width` null or 0: refused at `/beam_width`.
- `..._the_test_schema_reader_agrees_with_validate`: the tests' own schema reader (`common::schema_errors`) refuses the 4 bad pairings and accepts the 4 good ones.
- `..._write_refuses_either_pairing_built_in_rust`: `result::write` refuses the 4 bad pairings at `/beam_width`. The 4 good ones survive a write and a read unchanged, including `beam_width` `u64::MAX`.

The run of these cases alone, verbatim:
```
Starting 4 tests across 1 binary (345 tests skipped)
PASS ... search_result_beam_width_the_test_schema_reader_agrees_with_validate
PASS ... search_result::search_result_beam_width_goes_with_strategy_beam_and_no_other
PASS ... search_result_beam_width_write_refuses_either_pairing_built_in_rust
PASS ... search_result_beam_width_every_bypass_of_the_pairing_is_refused_at_beam_width
Summary [1.043s] 4 tests run: 4 passed, 345 skipped
exit 0
```

**3. Full gate:** `slot --timeout 30m sh -c 'task web:install && task check'`. Rust: `529 tests run: 529 passed`, 13.7 s. Vitest: `67 passed`. Exit 0. My first two runs failed on my own file (rustfmt, then clippy `type_complexity`). I fixed both in my file; neither is a finding.

**4. Findings that aren't failing cases** (all on the uncommitted tree):
- **TypeScript type** (`web/ui/src/types.ts:369-370`): `ResultData.beam_width` still reads "The width of a beam search." The type lets `beam_width` sit beside any strategy. The Rust doc comment and the schema were updated; this mirror was not. Nothing reaches it: the page only gets results that passed `result::read` in `docs build`. Note.
- **Walk test** (`crates/metaspec-core/tests/cases/search_result.rs:377`): it skips any file whose `format` is not `metaspec-result/1`. A new result file is caught, because the count of 21 is fixed. A result with a wrong or missing `format` is skipped silently. No such file exists today. Fix: require every file there to be either a result or a score (`metaspec-score/1`). Note.
- **Message and formatting** (`schema/metaspec-result-1.schema.json:33`): the refusal beside another strategy reads `at /beam_width: False schema does not allow 2`, the text of jsonschema 0.58.6. It doesn't name `strategy`. The subject is stable enough for the refusal table, and the table checks only the prefix. The same line is also missing a space in `none.","type"`. Note.

**5. Attacked and not broken:**
- **Bypassing the `if`/`then`/`else`:** null or non-string `strategy`; `beam_width` 0, null or as a float. All refused.
- **CLI:** `metaspec search` refuses `--beam-width` with any strategy but beam (exit 2) and refuses 0 through clap. Beam always writes a width (default 4), climb writes none, enumerate writes neither. `write` validates either way.
- **Consumers:** `docs build --result` goes through `result::read`. No other copy of the schema exists. No page data holds `beam_width`.
- **ajv:** a throwaway probe with ajv 8.17.1 (`strict: false`, the same options as `scripts/acceptance.d/search-orgspec.sh`) agrees on all 15 pairings and accepts all 21 recorded results. The worktree has no `web/node_modules`, so I used an ajv from another install on the host.
- **Mutants:**
  - dropping `required: ["strategy"]` from the `if`, dropping `then` or dropping `else`: each is caught by the implementor's pairing test or the walk test.

**6. Paths outside the worktree:** none. My scratch is all inside the worktree: `target/adversary-scratch/{ajv-probe.js,cases.log,gate.log}`.

```findings
[
{"file":"web/ui/src/types.ts","line":369,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the TypeScript mirror of metaspec-result/1 still documents beam_width as \"The width of a beam search.\" and lets it sit beside any strategy, while the schema and the Rust doc now tie it to strategy beam"},
{"file":"crates/metaspec-core/tests/cases/search_result.rs","line":377,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the walk over fixtures/expected/search silently skips any file whose format is not metaspec-result/1, so a result with a wrong or missing format would go unread; requiring each file to be a result or a score closes it"},
{"file":"schema/metaspec-result-1.schema.json","line":33,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the refusal beside another strategy reads \"False schema does not allow 2\" without naming strategy, and the beam_width line lacks the space before \"type\" that every other line has"}
]
```
