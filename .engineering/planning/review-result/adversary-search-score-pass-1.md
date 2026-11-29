---
format: aep.planning-md/3
id: review-result:adversary-search-score-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:search-score
relations:
- reviews: story:search-score
revision: 1
---
# aep:adversary, pass 1, story:search-score

unit: story:search-score, uncommitted working tree on branch search-score (base 3ff98df)
verdict: CONFIRMED
cases: executed 361→371 (derived, see part 3), red 4
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path
needs-coordinator: none

The headline: 4 of my new cases fail. The worst is a CLI crash: `metaspec score --deadline 1e30` panics and exits 101, where bad usage should exit 2. The other three are real defects that no current pack or user is shown to reach. I changed no implementation files.

**1. What I touched** (`git diff --stat` only lists tracked files, so the new files are named below it)
```
 crates/metaspec-core/tests/cases/mod.rs | 2 ++   (implementor +1, mine +1: mod search_score_adversary;)
 crates/metaspec/tests/main.rs           | 2 ++   (implementor +1, mine +1: mod search_score_adversary;)
?? crates/metaspec-core/tests/cases/search_score_adversary.rs
?? crates/metaspec/tests/search_score_adversary/mod.rs
?? scripts/replay-answers.adversary.test.sh
```
Every path is a test file. I ran rustfmt on my two Rust files.

**2. Cases added.** Each was run alone first and its red output captured.

| Case | Asserts | Now |
|---|---|---|
| `search_score_adversary_compare_tells_integers_apart_beyond_f64` | in direction higher, reference 9007199254740993 against candidate 9007199254740992 gives `Worse` | RED: `9007199254740993 -> 9007199254740992: the candidate is lower in direction higher  left: Same  right: Worse` |
| `search_score_adversary_an_empty_kpi_id_still_scores_by_the_schema` | a stub tool answers `{"zz_kpis": {"": 1, ...}}`; the score passes its own schema | RED: `left: ["/kpis/0/id: \"\" is shorter than 1 character"]` (state `ran`; the findings schema accepted the answer) |
| `search_score_adversary_a_blank_direction_word_is_refused` | `directions: {higher: [" "], ...}` and `lower: ["\t"]` refuse the manifest | RED: `{"higher":[" "],"lower":["zz_down"]}: a blank word is taken: Some(KpiDirections { higher: [" "], lower: ["zz_down"] })` |
| `search_score_adversary_cli_a_huge_deadline_does_not_panic` | `--deadline 1e30` and `1e20` exit 0 or 2, with no panic | RED: `--deadline 1e30: exit Some(101): thread 'main' panicked at .../core/src/time.rs:962:23: cannot convert float seconds to Duration: value is either too big or NaN` |
| `search_score_adversary_a_finding_on_an_unknown_part_is_a_document_finding` | a finding on an unknown part becomes subject `document`, message `zz_nowhere: zz_msg`, so the graph is found | green |
| `search_score_adversary_symbolic_links_around_the_pack_and_the_document` | pack dir given as a symlink: scored, same document; a symlinked folder inside the pack: scored as its target; a symlink to a folder outside: refused | green |
| `search_score_adversary_values_and_rows_at_their_edges` | u64::MAX, -3, 1.5e300, 0 and 0.25 come through exactly. Direction is `none` for: a numeric `direction`, a null `direction`, an unlisted word, and an id with no catalogue row. `gate` is false for the string `"true"` and false with no row. The tool writes stderr and exits 1. `valid: true` with 1 gated finding. Schema valid. | green |
| `search_score_adversary_answers_that_are_no_answer_score_their_state` | cut-off JSON, JSON followed by text, empty stdout, plain text, a string KPI value, a null KPI value, exit 2: all give `failed`; an `error` answer gives `refused` with its message; all with a message and schema valid | green |
| `search_score_adversary_cli_a_document_with_a_space_and_a_leading_dash` | `-- "<folder>/-zz odd.yaml"` exits 0, state `ran`, document named as given | green |
| `search_score_adversary_cli_a_refusal_and_no_json_exit_1_with_their_state` | refused and no-JSON both exit 1; the JSON follows the schema; the text says `check refused` / `check failed` | green |
| `scripts/replay-answers.adversary.test.sh` | names with a space, a leading `-`, a `*`, a dot; an answers dir with a space; a bare `-` document; a glob matching nothing exits 2; option-like arguments before the document | green (`replay-answers.adversary.test: ok`) |

**3. Suite run** (after the cases existed)
`cargo nextest run --locked -p metaspec-core -p metaspec --no-fail-fast` gave exit 100: `289 tests run: 285 passed, 4 failed, 0 skipped`. The failures are exactly the 4 red cases above. Slowest test: 3.28 s; the run took 5.2 s.

The 361 is the implementor's workspace count. 371 adds my 10 Rust cases; I did not run the workspace. On the two crates I ran, the count went 279→289; 279 is 289 minus my 10, not a separate run.

**4. Findings**

| file:line | Finding | Verdict / origin | What reaches it |
|---|---|---|---|
| `crates/metaspec/src/main.rs:446` | `Duration::from_secs_f64(deadline)` panics for any finite value above about 1.8e19 s; the check above it only tests `is_finite() && > 0`. Fix: `Duration::try_from_secs_f64`, then exit 2. `render` at `:505` and `docs.rs:26` have the same pattern, already at the base. | CONFIRMED / introduced | A user typing a large `--deadline`; the command-line contract says bad usage exits 2. |
| `crates/metaspec-core/src/search/score.rs:237` | `compare` turns both values into f64, so integers that differ above 2^53 come out `same`. Fix: compare u64/i64 exactly when both values are integers. | INFEASIBLE / introduced | Nothing found. The recorded agenticspec KPI values are small counts. |
| `schema/metaspec-score-1.schema.json:47` | The score requires `id` to have at least 1 character, but the findings schema and the adapter accept `""` as a KPI key, so metaspec writes a score that fails its own schema. Fix: drop `minLength` or refuse/skip an empty id. | INFEASIBLE / introduced | Nothing found; no tool is shown to answer an empty id. |
| `crates/metaspec-core/src/manifest.rs:622` | You told me blank words are refused. Only `""` is (by the schema's `minLength`); a whitespace-only word passes. | INFEASIBLE / introduced | Nothing found; no manifest writes such a word. |

**5. Attacked, not broken**
- Exit codes: refused pack → 1; untrusted, refused, failed or timed-out check → 1 with the state printed.
- Document path read relative to `--pack`; symlink escapes (pack dir as a symlink, symlinked parent dirs inside and outside the pack).
- KPI values that are not numbers (string, null) → `failed`.
- In `compare`: KPIs missing from one score, differing directions, a KPI with no catalogue row.
- Gated findings next to `valid`.
- Tool stdout not JSON, or partial; the tool writing to stderr.
- Odd file names in `scripts/replay-answers.sh`.
- Pages of packs not using `score` keep their bytes: no golden file changed, and the committed-page tests pass. The `tool` section digest is unchanged, so existing trust stays valid.
- `kpis.directions` is inherited through `extends` (the whole `Kpis` section is copied).

**6. Paths written outside the worktree**
- `<scratch>/ss-adv/`, holding `core1.log`, `cli1.log`, `suite.log`, and the shell test's temporary directory, which it removed itself.

The tests' own scratch goes under the worktree's `target/` (`CARGO_TARGET_TMPDIR`). I did not touch `target/acceptance` or `web/*/dist`. I took and released my worktree lease.

**7. Findings block**

```findings
[
{"file":"crates/metaspec/src/main.rs","line":446,"category":"boundary","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"metaspec score --deadline 1e30 (any value over about 1.8e19 s) panics in Duration::from_secs_f64 and exits 101 instead of 2 for bad usage."},
{"file":"crates/metaspec-core/src/search/score.rs","line":237,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"compare reads both KPI values as f64, so integers that differ beyond 2^53 get verdict same instead of better or worse."},
{"file":"schema/metaspec-score-1.schema.json","line":47,"category":"contract-drift","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a KPI id \"\" that the findings schema and adapter accept produces a metaspec-score/1 that fails its own schema (kpis[].id minLength 1)."},
{"file":"crates/metaspec-core/src/manifest.rs","line":622,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a whitespace-only word in kpis.directions is accepted although the stated decision says blank words are refused; only the empty string is refused."}
]
```
