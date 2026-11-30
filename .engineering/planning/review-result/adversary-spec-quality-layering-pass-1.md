---
format: aep.planning-md/3
id: review-result:adversary-spec-quality-layering-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:spec-quality-layering
relations:
- reviews: story:spec-quality-layering
revision: 1
---
# aep:adversary, pass 1, story:spec-quality-layering


unit: story:spec-quality-layering, the uncommitted tree at <worktree> (base 10343a8 plus the implementor's changes plus my two test files)
verdict: CONFIRMED (5 mutants the suite misses), INFEASIBLE (1 red case)
cases: executed 508→516, red 1
origin: introduced 8 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 directory tree (part 6)
needs-coordinator: whether to keep the 7 green adversary cases, which catch the 5 missed mutants

**1. Diff stat**
```
 CHANGELOG.md                                       |  10 +
 crates/metaspec-core/src/quality/spec/layering.rs  | 282 ++++++++++++++++++++-
 .../metaspec-core/tests/cases/quality/layering.rs  | 280 +++++++++++++++++++-
 crates/metaspec-core/tests/cases/quality/mod.rs    |   1 +
 design/metaspec.md                                 |  28 ++
```
My changes are two test files, nothing else:
- `crates/metaspec-core/tests/cases/quality/mod.rs`: one added line, `mod layering_adversary;`.
- `crates/metaspec-core/tests/cases/quality/layering_adversary.rs`: new and untracked.

`check-vocabulary.sh` is clean against the fixture packs and against orgspec, agenticspec and cloudspec.

**2. Cases added** (`layering_adversary.rs`)

Each case builds a small model of invented blocks and puts it in place of a fixture pack's own, so no case runs ess. I ran them alone with `cargo nextest run -p metaspec-core quality::layering_adversary`: 8 run, 7 passed, 1 failed, all under 0.2 s.

| Case (line) | What it asserts | Now |
|---|---|---|
| :94 cycle of three inside one layer | 3: `aa->bb`, `bb->cc`, `cc->aa` | green |
| :103 an edge leaving the cycle | 2, the edge out of the cycle is not counted | green |
| :112 a cycle through a lower layer | 1, only `cc->aa` | green |
| :120 a cycle across two layers | 1, only the upward edge | green |
| :129 order of `behind` | the order of the blocks, not the order of their names | green |
| :144 a type of another block names a third block's type | `aa->bb`, `aa->cc`, `bb->cc` | green |
| :183 references per dependency | `(aa, bb, 4)` | green |
| :214 entities in the model are a list, not a map | a gap | **red** |

The red output, from that first run:
```
FAIL cases::quality::layering_adversary::adversary_layering_is_no_silent_zero_when_the_entities_of_the_model_are_no_map
panicked at crates/metaspec-core/tests/cases/quality/layering_adversary.rs:226:45:
layering is a gap when the model's entities are no map, not the value 0 (0 behind)
Summary 8 tests run: 7 passed, 1 failed, 508 skipped
exit 100
```

**Mutants.** I copied the source into scratch and switched each mutant on with `LAYERING_MUTANT=<n>`. Then I ran `quality::layering`, which covers the story's 6 tests and my 8. **The story's 6 tests stayed green under every mutant.**

| Mutant | Where | Adversary case that goes red |
|---|---|---|
| m1: a cycle is only an edge straight back | :262 | :94 |
| m2: the cycle search also walks edges of other layers | :256 | :112 |
| m3: no walk through the declared types | :137 | :144 |
| m4: every dependency counts 1 | :182 | :183 |
| m5: `behind` sorted by block name | :265 | :129 |

With no mutant on, only :214 fails.

**3. Suite run** (after the cases existed)
- `cargo nextest run -p metaspec-core --no-fail-fast`: `516 tests run: 515 passed, 1 failed`, 67.3 s, exit 100. The one failure is :214.
- `... -E 'not test(/layering_adversary/)'`: `508 tests run: 508 passed, 8 skipped`, 45.6 s, exit 0.

**4. Findings**

| # | file:line | Finding | Verdict / origin | What reaches it |
|---|---|---|---|---|
| F1 | layering.rs:191 (`members`), :226 | Member tables that are missing or are not maps read as no edges, so layering is 0. The story says "never a silent zero". Fix: a gap when a member kind is not an object. | INFEASIBLE / introduced | Nothing found: ess 0.99.2 always emits maps. I built this state myself. |
| F2 | layering.rs:262 | The only cycle tested has 2 blocks, so the m1 mutant passes the suite. | CONFIRMED / introduced | Any pack with a cycle of 3 or more blocks. Measured with a real ess compile: the value is 3 and correct. |
| F3 | layering.rs:256 | A cycle that leaves the layer is not tested, so m2 passes. | CONFIRMED / introduced | A pack with an upward edge. |
| F4 | layering.rs:137 | The walk through declared types is not tested, so m3 passes. It changes no edge set on harbor, orchard, orgspec or agenticspec. It changes 2 on cloudspec. | CONFIRMED / introduced | cloudspec |
| F5 | layering.rs:182 | `Dependency.count` is only asserted to be at least 1, so m4 passes. | CONFIRMED / introduced | `layering::dependencies` is public. Nothing reads the count yet. |
| F6 | layering.rs:265 | "In the order of the blocks" is not tested, so m5 passes. | CONFIRMED / introduced | Every report with 2 or more edges behind it. |
| F7 | fixtures/ess/layering/compile.json | Provenance is good: the file is byte-identical to a real ess 0.99.2 compile of harbor with `berth_id: BerthId` and `vessel_id: VesselId` added to the Quay entity. But no committed source, command or digest records this, so it goes stale without notice when harbor changes. | CONFIRMED / introduced | The next change to harbor's blocks. |
| F8 | scripts/acceptance.d/spec-quality-layering.sh:129-137 | The `-own` rows do run the consumer's own script and read its exit code. But they compare only zero against nonzero. The `quality:layering` and `-edges` rows use a jq copy of the same D420 rules. So a rule both copies share would pass whenever the value is not 0. | CONFIRMED / introduced | Measured below: no divergence today. |

**5. Attacked and could not break**
- **Dependency pairs on real packs:** the implementor's rules give the same pairs as the consumers' own scripts: orgspec 110 = 110, agenticspec 67 = 67 (bindings left out). Both agenticspec binding pairs are already in that set.
- **Probe packs against an independent oracle:** I compiled 9 small packs with real ess and ran metaspec, orgspec's own script and the row file's jq on each. All three agree on every one. The 9 covered:
  - a cycle of 3 blocks, an edge leaving a cycle, a cycle across layers, two cycles sharing a block;
  - directories `01-x` and `1-y` counted as one layer, and layer numbers with gaps (0, 3, 7);
  - references to a block's own identity type, inside `Optional<>` and `List<>` too (no edges);
  - another block's identity type inside `Optional<>` and `List<>`;
  - the specification list in reverse order.
- **No edge counted twice:** an edge is counted as upward or as on a cycle, never both.
- **Self-edges:** none.
- **Order of `behind`:** deterministic.
- **cloudspec:** the row file's jq gives `cloud.shared->cloud.inventory`, the 1 the implementor reported (D423).
- **Baselines of 0 for orgspec and agenticspec:** right; metaspec reads 0 and both packs' own scripts pass.
- **Other quality reports and pages:** the recorded files are untouched by design (`fixtures/quality-reports/*/spec.json` still reads "not built yet").
- **Unrelated, at the base:** orchard's other 10 baselines carry digest `f90f…`, while orchard's current digest is `70d7…`.
- **Not settled:** agenticspec's script also knows `packs/` and `fields/` tiers; a domain placed there would turn the measure into a gap (D421). Neither tier exists in agenticspec today.

**6. Written outside the worktree** (all under <scratch>/sql/adversary/)
- Scripts: `pairs.sh`, `pairs-noclosure.sh`, `mk.sh`, `run.sh`, `oracle-probes.sh`, `mutate.sh`, `mutants.sh`
- Pair lists: `orgspec-main.ours`, `orgspec-main.theirs`, `agenticspec-main-7e9c076.ours`, `agenticspec-main-7e9c076.theirs`, `bind.pairs`
- Logs: `own-cases.log`, `suite.log`, `suite-without.log`, `mutant-build.log`, `mutant-0.log` to `mutant-5.log`
- Directories:
  - `probe/`: the 9 probe packs with their compiles
  - `org/scripts/check-layers.sh` and `org/target/`: a copy of orgspec's script and what it wrote
  - `prov/`: harbor with the two fields, recompiled
  - `cl/`
  - `mut/`: the mutant copy of the source, including its own `mut/target/` build directory

```findings
[
{"file":"crates/metaspec-core/src/quality/spec/layering.rs","line":191,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"member tables that are missing or are not maps read as no edges, so layering is a silent 0 instead of a gap; ess 0.99.2 always emits maps"},
{"file":"crates/metaspec-core/src/quality/spec/layering.rs","line":262,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"the only cycle tested has two blocks, so treating a cycle as an edge straight back passes the story's tests"},
{"file":"crates/metaspec-core/src/quality/spec/layering.rs","line":256,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"letting the cycle search walk edges of other layers passes the story's tests"},
{"file":"crates/metaspec-core/src/quality/spec/layering.rs","line":137,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"dropping the walk through declared types passes the story's tests and the acceptance rows, and changes no edge set except cloudspec's"},
{"file":"crates/metaspec-core/src/quality/spec/layering.rs","line":182,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"Dependency.count is only asserted to be at least 1, so counting every dependency as 1 passes"},
{"file":"crates/metaspec-core/src/quality/spec/layering.rs","line":265,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the documented order of behind, by block, is untested, so sorting by name passes"},
{"file":"fixtures/ess/layering/compile.json","line":null,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the file is a real ess compile of harbor with two Quay fields added, but no source, command or digest records that, so it goes stale without notice when harbor changes"},
{"file":"scripts/acceptance.d/spec-quality-layering.sh","line":137,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the -own rows compare only zero against nonzero and the other rows use a jq copy of the same rules, so a rule defect both share passes whenever the value is not 0"}
]
```
