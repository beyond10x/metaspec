---
format: aep.planning-md/3
id: review-result:adversary-cloudspec-check-companions-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:cloudspec-check-companions
relations:
- reviews: story:cloudspec-check-companions
revision: 1
---
# aep:adversary, pass 1, story:cloudspec-check-companions

unit: story:cloudspec-check-companions, the uncommitted working tree on base 6a0a112 (worktree `<worktree>`)
verdict: NEEDS-CHANGE
cases: executed 548→550, red 2
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: none
needs-coordinator: none

**1. `git --no-pager diff --stat`**
```
 CHANGELOG.md                             | 25 +++++++++
 crates/metaspec-core/src/adapter.rs      | 35 +++++++++++-
 crates/metaspec-core/src/manifest.rs     | 60 +++++++++++++++++++++
 crates/metaspec-core/src/pack.rs         | 11 ++++
 crates/metaspec-core/src/search/batch.rs | 19 +++++--
 crates/metaspec-core/src/search/run.rs   | 11 +++-
 crates/metaspec-core/src/tool.rs         | 31 ++++++++++-
 crates/metaspec-core/tests/cases/mod.rs  |  2 +
 crates/metaspec/tests/main.rs            |  1 +
 design/metaspec.md                       | 92 +++++++++++++++++++++++++++++---
 packs/cloudspec.yaml                     | 15 +++++-
 schema/metaspec-pack-1.schema.json       | 27 ++++++++++
 scripts/acceptance.sh                    | 48 ++++++++++-------
 spec/domains/packs.yaml                  | 43 +++++++++++++++
 14 files changed, 381 insertions(+), 39 deletions(-)
```
The tree was handed to me uncommitted, so the stat includes the implementor's work. What I changed is all test files:
- one `mod` line in `crates/metaspec-core/tests/cases/mod.rs`;
- one `mod` line in `crates/metaspec/tests/main.rs`;
- the new file `crates/metaspec-core/tests/cases/check_companions_adversary.rs`;
- the new file `crates/metaspec/tests/check_companions_adversary/mod.rs`.

No non-test path is mine.

**2. Cases added (both red now; red the first time they ran, each alone)**

- **Case A:** `crates/metaspec-core/tests/cases/check_companions_adversary.rs`, test `check_companions_adversary_a_search_reads_the_companion_of_the_document_for_each_candidate`.
  - Setup: a copy of the harbor pack, with a stub check written into the test's scratch directory. The stub refuses the document with the gated rule `companion_rule` when `<name>.companion` lies beside it. Without the companion, the document is valid and the stub names `companion_rule` in `not_run`. This is the behaviour of cloudspec's `--binding-beside`.
  - Assertion: every candidate of the search is refused like the baseline.
  - Red output:
    ```
    panicked at crates/metaspec-core/tests/cases/check_companions_adversary.rs:112:5:
    every candidate is checked with the companion of harbors/inlet.yaml, as its baseline is: (id, valid, feasible, rules not run) [("v1", Some(true), Some(true), ["companion_rule"]), ("v2", Some(true), Some(true), ["companion_rule"])]
    ```
- **Case B:** `crates/metaspec/tests/check_companions_adversary/mod.rs`, test `check_companions_adversary_a_rule_not_run_is_listed_as_broken_by_no_document_on_the_rules_page`.
  - Setup: `metaspec docs build` with a stub whose documents are all valid and that names one rule in `not_run`.
  - Assertion: that rule is in no row of "documents that break it".
  - Red output:
    ```
    panicked at crates/metaspec/tests/check_companions_adversary/mod.rs:73:5:
    a rule no document breaks, only not run, is in no row of the documents that break it:
    The pack's tool checked 5 of 5 drawn documents. ...
    | rule | gate | documents that break it |
    |---|---|---|
    | `companion_rule` | not gated | [cove](./plan/cove.mdx) (1), [inlet](./plan/inlet.mdx) (1), [lagoon](./plan/lagoon.mdx) (1), [marina](./plan/marina.mdx) (1), [reef](./plan/reef.mdx) (1) |
    ```

**3. Suite run (after both cases existed)**

`cargo nextest run --workspace --locked`: exit 100.
```
     Summary [  24.284s] 550 tests run: 548 passed, 2 failed, 0 skipped
        FAIL [   0.342s] ( 17/550) metaspec::main check_companions_adversary::check_companions_adversary_a_rule_not_run_is_listed_as_broken_by_no_document_on_the_rules_page
        FAIL [   0.068s] (115/550) metaspec-core::main cases::check_companions_adversary::check_companions_adversary_a_search_reads_the_companion_of_the_document_for_each_candidate
```
The 548 matches the implementor's gate count.

**4. Findings**

1. **The rules page counts a rule not run as broken** (NEEDS-CHANGE, warning, introduced). `crates/metaspec-docs/src/documents.rs:912`.
   - **What happens:** `rules_page` counts every finding. A rule that was only not run is listed under "documents that break it". The `gate` flag is OR'd across documents, so where one document really breaks the rule, the row says "gate".
   - **What was measured:** case B, and a `metaspec docs build cloudspec` against cloudspec at 74a1185. On that site, `certificate_missing` and the other 7 binding rules each list 92 documents as "gate" breaks, among them valid architectures such as journeys and minimal. Only one document per rule really breaks it.
   - **What reaches it:** `metaspec docs build` of the cloudspec pack with its tool trusted.
   - **Contract:** the design (`design/metaspec.md:2058`, "the rules page ... list it") wants these rules listed, but this page's own wording says the documents break them. The story wants a finding that does not gate.
   - **Cause:** `metaspec-findings/1` has no field that tells a rule not run from a warning, so no consumer can separate them.
   - **Fix to name:** give a rule-not-run finding a mark of its own, and have the rules page leave those findings out or show them in their own column.
2. **A search reads the binding for the baseline but not for its candidates** (INFEASIBLE, warning, introduced). `packs/cloudspec.yaml:64`, together with `Candidate::write` in `crates/metaspec-core/src/search/space.rs:247`.
   - **What happens:** the args are now `--batch --binding-beside`. The baseline is checked inside the pack, with its binding. Candidates are written to `<state>/search/<pid>-<n>/<name>.yaml`, where no binding lies beside them. On every candidate the binding rules become `not_run`, so a candidate can be valid and feasible where the baseline is refused.
   - **What was measured:** case A. Baseline `valid: false`; v1 and v2 `valid: true, feasible: true`.
   - **What reaches it:** nothing today. Cloudspec 74a1185 has 5 architectures with a binding beside them, but no architecture has `vary` marks, so none can be searched. That is why the verdict is INFEASIBLE.
   - **Fix to name:** the search makes the companions available to each candidate, or the design says a search ignores them.

**5. Attacked and could not break**
- `not_run` never gates, never changes `valid` (with or without the adapter's `valid`), and enters neither `gated`, `gate_failed` nor the order. The order uses the gated count; the gate uses KPIs only.
- Absent, null, empty, non-list and non-string `not_run` answers behave as documented; the implementor's tests cover them.
- `at: /results/0` with `--batch`:
  - cloudspec writes one entry per path;
  - zero paths is exit 2 with nothing on stdout, which reads as Failed;
  - an error entry `{file, valid:false, error}` is Refused, as before;
  - a batch with 0 entries or more than one cannot come from cloudspec. With more than one, the extra entries would be ignored silently.
- `classes`:
  - an unknown class key refuses the manifest;
  - there is no document placeholder to leave out of the args (the path is always appended);
  - the trust digest covers `classes`;
  - under `extends`, documents are never inherited, so checking the key against the declaring manifest is right.
- Other packs (orgspec, agenticspec, harbor, orchard) have no `classes` entry, and for them `for_class` is a clone. The committed goldens and the quality-report digests stay unchanged: `skip_serializing_if` leaves those manifests serialised as before, and the 548 tests are green.
- The schema and the Rust types agree (`deny_unknown_fields`, pointer pattern, `key` names). `spec/domains/packs.yaml` passes `check:spec` in the gate log.
- **Acceptance rows:** I ran the handrun driver against a mutated copy of the manifest, given with `--manifest`, at cloudspec 74a1185. The unmutated control gives exit 0 with 21/21 rows green. Every mutation turns at least one row red:

  | Mutation | Rows that turn red |
  |---|---|
  | drop `--binding-beside` | `broken:valid` 9≠1, `broken:binding` 0≠8, `rules-matched` |
  | drop `not_run` | `journeys:warnings` 3≠11, `not-run:score` 0≠18, `rules-matched` |
  | drop the class entry | `broken-load:named`, `refused` and `rules` 0≠5 |
  | `at: /results/1` | 11 rows |
  | drop the class's `at` | `broken-load:refused` and `rules` 0≠5 |
  | class against `groups.yaml` | `broken-load:named` 0≠5, `rules` 1≠5 |

**6. Paths written outside the worktree:** none. My scratch is `target/adversary/` in the worktree, 404 KB: the mutation driver, its rows and logs, and the docs probe log. The tests write under `CARGO_TARGET_TMPDIR`.

```findings
[
{"file":"crates/metaspec-docs/src/documents.rs","line":912,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"the rules page counts each rule a tool did not run as a document breaking it, so the cloudspec site lists 92 documents, valid ones among them, as gated breaks of each of the 8 binding rules"},
{"file":"packs/cloudspec.yaml","line":64,"category":"judgement","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"with --binding-beside a search checks its baseline with the binding beside it but each candidate, written under the state directory, without it, so candidates come out valid and feasible where the baseline is refused; no cloudspec architecture has vary marks today"}
]
```
