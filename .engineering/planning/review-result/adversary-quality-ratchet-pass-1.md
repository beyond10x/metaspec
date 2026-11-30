---
format: aep.planning-md/3
id: review-result:adversary-quality-ratchet-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:quality-ratchet
relations:
- reviews: story:quality-ratchet
revision: 1
---
# aep:adversary, pass 1, story:quality-ratchet


unit: story:quality-ratchet, uncommitted tree at <worktree> (branch quality-ratchet, base 33af574)
verdict: NEEDS-CHANGE
cases: executed 6→10, red 3
origin: introduced 6 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (a scratch directory, listed in part 6)
needs-coordinator: whether the design doc's "none: exit 2" covers a fixture pack (finding 2), and where a report's visibility should come from (finding 1, a format change)

**1. `git --no-pager diff --stat` (my part only)**
```
 crates/metaspec-core/tests/cases/quality/mod.rs |  1 +   (mod ratchet_adversary;)
 crates/metaspec/tests/main.rs                   |  1 +   (mod ratchet_adversary;)
?? crates/metaspec-core/tests/cases/quality/ratchet_adversary.rs
?? crates/metaspec/tests/ratchet_adversary/mod.rs
```
All four are test files. I edited no implementation file. The other diff lines in `main.rs` are the implementor's. My probes wrote no baseline files into the tree: 40 files under `quality/`, none newer than my first file.

**2. Cases added, each run alone first**

- `crates/metaspec/tests/ratchet_adversary/mod.rs` `adversary_quality_ratchet_keeps_a_private_manifest_out_of_the_checkout_whatever_its_name`: **RED now.**
  - Setup: a copy of the harbor manifest with `visibility: private` and its name kept. `quality kpis` runs on it, then `quality ratchet` runs in a scratch checkout with `XDG_STATE_HOME` set.
  - Asserts: nothing is written under the checkout's `quality/baselines/`.
  ```
  panicked at crates/metaspec/tests/ratchet_adversary/mod.rs:107:5:
  a report of a manifest with `visibility: private` wrote under the checkout: ["harbor/completeness.fields.json", "harbor/coverage.blocks.json", "harbor/planned.json"]; exit Some(0); harbor coverage.blocks: baseline set: 0.6 (higher_is_better)
  ```
- `crates/metaspec-core/tests/cases/quality/ratchet_adversary.rs`:
  - `adversary_fixture_pack_outside_a_checkout_exits_2`: **RED now.**
    ```
    panicked at .../ratchet_adversary.rs:122:5: no checkout: exit 2, and a fixture pack's baselines are not forked into the state directory
      left: (0, {"quality/baselines/harbor/completeness.fields.json", "quality/baselines/harbor/coverage.blocks.json", "quality/baselines/harbor/planned.json"})
     right: (2, {})
    ```
  - `adversary_worse_by_one_beyond_f64_precision_exits_1`: **RED now.**
    ```
    panicked at .../ratchet_adversary.rs:166:5: ... harbor honesty: 9007199254740993 taken, equal to the baseline 9007199254740992 ...
      left: (0, Number(9007199254740993))
     right: (1, Number(9007199254740992))
    ```
  - `adversary_fixture_pack_by_pack_lands_in_the_checkout_only`: **GREEN now. It is a guard.**
    - Mutant tested: in a scratch copy, `private()` returns true for every pack.
    - Result: the 5 story cases all PASS, and this guard FAILS:
    ```
    PASS cases::quality::ratchet::{gap_keeps_baseline,better_value_taken,private_pack_baseline,first_run_writes_baseline,worse_value_exits_1}
    FAIL cases::quality::ratchet_adversary::adversary_fixture_pack_by_pack_lands_in_the_checkout_only
      panicked at .../ratchet_adversary.rs:99:5  left: {}  right: {"harbor/completeness.fields.json", "harbor/coverage.blocks.json", "harbor/planned.json"}
    ```

**3. Suite run, after the cases existed**

`cargo nextest run -p metaspec-core -p metaspec --locked -E 'test(/ratchet/)' --no-fail-fast` gave exit 100: `10 tests run: 7 passed, 3 failed`. The 3 that fail are the red cases above. The story's 6 cases pass, the longest in 0.097 s.

Before count: the same command with `and not test(/ratchet_adversary/)`, which leaves out my two files, gave exit 0 and `6 tests run: 6 passed`.

**4. Findings**

| # | file:line | verdict | origin | finding | what reaches it |
|---|---|---|---|---|---|
| 1 | crates/metaspec-core/src/quality/ratchet.rs:104 | NEEDS-CHANGE | introduced | `private()` decides by the report's pack name only, and `metaspec-quality/1` does not carry visibility. A private manifest that keeps a fixture or public name writes its values and source digest into the checkout. This breaks the story rule "Nothing of a private pack is written under the checkout". | A probe made a private copy of `packs/orgspec.yaml` with `yq '.visibility = "private"'`, the acceptance row's own method without its rename, and ran it on orgspec-main: 3 files landed in the scratch checkout's `quality/baselines/orgspec/`. The repo already builds name-keeping copies (agenticspec-no-tool). The row `quality:ratchet-private` (zz-quality-ratchet.sh:109) renames to `orgspec-private`, so it never reaches this path. Fix to consider: the report carries `visibility`, or the ratchet takes the manifest, and private is the default when unknown. |
| 2 | crates/metaspec-core/src/quality/ratchet.rs:105 | CONFIRMED | introduced | With no checkout, the fixture check is skipped and harbor counts as an unknown pack, so it is "private": exit 0 and baselines written to the state directory. design/metaspec.md:1625 says "none: exit 2". | Running `metaspec quality ratchet fixtures/ratchet/harbor-kpis.json` from any directory outside a checkout (probe P2). Either the code or the doc line changes. |
| 3 | crates/metaspec-core/tests/cases/quality/ratchet.rs:307 | CONFIRMED | introduced | No story case holds a public or fixture pack under `Place::ByPack`. Every case uses `Place::Dir` except `private_pack_baseline`, which uses an unknown pack. So the mutant "every pack is private" passes all 5. The row `quality:ratchet-files` (zz-quality-ratchet.sh:62) compares against committed files, so once they are committed it stays green on the same mutant. | Mutant run in scratch (part 2). The guard case I added closes the unit-test side. |
| 4 | crates/metaspec-core/src/quality/ratchet.rs:280 | INFEASIBLE | introduced | Values are compared as f64. An integer one worse above 2^53 compares equal, is taken, and overwrites the baseline. | No measure in the catalogue reaches 2^53. I built this state myself. |
| 5 | crates/metaspec-core/src/quality/ratchet.rs:251 | CONFIRMED | introduced | An equal value with a new `source_digest` rewrites the file (probe P5: "files changed"). Any change to a consumer's or fixture's sources with no change in value dirties `quality/baselines/`, and `quality:ratchet-committed` goes red. That conflicts with the story's "git status --porcelain quality/baselines/ is empty" once the consumer dirs move on. | `task acceptance -- <newer orgspec-main> ...`. The digest is path-independent (P3), so the cause is source changes only. |
| 6 | scripts/acceptance.d/zz-quality-ratchet.sh:64 | CONFIRMED | introduced | `quality:ratchet-files` requires the files to equal the measures read as a value. A measure that turns into a gap keeps its file (the story's gap rule), so the row goes red on a state the ratchet calls fine. | A consumer pack losing an input. Found by reading lines 62–64; not run. |
| 7 | crates/metaspec-core/src/quality/ratchet.rs:207 | INFEASIBLE | introduced | Read, decide, then rename, with no lock. Two concurrent runs can lose an update: the later rename writes a worse value over a better one written in between. | No workflow runs two ratchets on one directory at once. Not reproduced. |

Tree covered: the uncommitted worktree above as of this report.

**5. Attacked and not broken**
- Pack traversal (`..`, `.`, `a/../b`, empty) is refused. Unicode slash and dot look-alikes stay inside their directory. The manifest name pattern `^[a-z][a-z0-9-]*$` stops `harbor/` from coming out of a manifest.
- A measure name can only traverse if the catalogue has such a row.
- A gap never replaces a number, and a number after a gap sets the baseline as intended.
- A direction mismatch exits 1 and the file is kept.
- A refused report blocks every write.
- `1.0` against `1` is equal.
- Writes are a temp file plus rename. Bytes are deterministic (fixed field order, trailing newline). The digest does not depend on the path.
- Exit codes 1 and 2 match the help text and design.
- `unsafe set_var` is safe under nextest, one process per test. The Taskfile runs only nextest.
- A baseline claiming another pack or measure is refused.

**6. Paths written outside the worktree**
- <scratch>/qr/adversary/ holds:
  - `probe.sh`, plus `probes/`: scratch checkouts, private manifests, state directories and the orgspec report of probe P1b
  - `mut/`: the mutated source copy, without target
  - `mut.log`, `core-cases.log`, `cli-case.log`, `suite.log`, `suite-before.log`
- I also created `mut-target/` (471 MB) and removed it myself.

**7. Findings block**

```findings
[
{"file":"crates/metaspec-core/src/quality/ratchet.rs","line":104,"category":"acceptance","severity":"blocker","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a private manifest that keeps a fixture or public pack name gets its baselines written under the checkout, because the report carries no visibility and private() decides by name alone"},
{"file":"crates/metaspec-core/src/quality/ratchet.rs","line":105,"category":"contract-drift","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"outside a checkout a fixture pack is treated as unknown and written to the state directory with exit 0, where design/metaspec.md:1625 says exit 2"},
{"file":"crates/metaspec-core/tests/cases/quality/ratchet.rs","line":307,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"no story case routes a public or fixture pack through Place::ByPack, so the mutant private()==true passes all five cases and the committed-file acceptance row"},
{"file":"crates/metaspec-core/src/quality/ratchet.rs","line":280,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"values are compared as f64 so an integer worse by one above 2^53 is taken as equal and overwrites the baseline"},
{"file":"crates/metaspec-core/src/quality/ratchet.rs","line":251,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"an equal value with a new source digest rewrites the committed baseline, so any consumer source change turns quality:ratchet-committed red with no regression"},
{"file":"scripts/acceptance.d/zz-quality-ratchet.sh","line":64,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"quality:ratchet-files requires files to equal current values, so a measure turning into a gap, whose baseline the ratchet keeps by rule, turns the row red"},
{"file":"crates/metaspec-core/src/quality/ratchet.rs","line":207,"category":"concurrency","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"read-decide-rename without a lock lets two concurrent runs overwrite a better baseline with a worse one"}
]
```
