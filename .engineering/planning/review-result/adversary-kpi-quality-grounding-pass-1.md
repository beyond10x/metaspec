---
format: aep.planning-md/3
id: review-result:adversary-kpi-quality-grounding-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:kpi-quality-grounding
relations:
- reviews: story:kpi-quality-grounding
revision: 1
---
# aep:adversary, pass 1, story:kpi-quality-grounding


unit: story:kpi-quality-grounding, the uncommitted tree at <worktree> (base 10343a8 plus the unit's diff and untracked files)
verdict: CONFIRMED
cases: executed 515→517, red 1
origin: introduced 5 / pre-existing 0 / undecided 0
wrote-outside-worktree: 11 paths (10 scratch files and 1 managed worktree)
needs-coordinator: whether D401 should keep counting entities with one state and no transitions as lifecycles (finding 3)

**1. Diff stat (my changes only, both test files)**
```
 crates/metaspec-core/tests/cases/quality/mod.rs | 1 +
?? crates/metaspec-core/tests/cases/quality/grounding_adversary.rs
```
No path outside the tests was touched.

**2. Cases added** (`crates/metaspec-core/tests/cases/quality/grounding_adversary.rs`)

- `adversary_a_catalogue_whose_every_reads_is_null_is_the_reads_gap_for_both`: when every row has `reads: null`, both measures should be the L1 gap naming `reads`. **Red now.** Run alone:
  ```
  panicked at crates/metaspec-core/tests/cases/quality/grounding_adversary.rs:70:22:
  coverage.lifecycles: a gap naming `reads`, not a value: Value { value: Number(0.0), behind: [Behind { kind: "lifecycle", name: "t.a.A" }, Behind { kind: "lifecycle", name: "t.b.B" }] }
  Summary [   0.242s] 2 tests run: 1 passed, 1 failed, 515 skipped
  ```
- `adversary_behind_grounding_keeps_the_order_of_the_catalogue_and_of_first_reading`: the names behind grounding keep the order D402 gives (KPIs in catalogue order, then events in the order first read), using inputs where that order is the reverse of sorted order. **Green now.** I mutated a copy in managed worktree `kqg-adv-mutant`, adding `events.sort();` before `let grounded = …` in `grounding.rs`. Against that mutant all 13 of the unit's grounding cases pass and this case fails:
  ```
  left: [("kpi", "z_late"), ("kpi", "a_early"), ("event", "t.b.Unknown"), ("event", "t.y.Unknown"), ("event", "t.z.Unknown")]
  right: [("kpi", "z_late"), ("kpi", "a_early"), ("event", "t.z.Unknown"), ("event", "t.y.Unknown"), ("event", "t.b.Unknown")]
  Summary [   1.213s] 15 tests run: 13 passed, 2 failed, 502 skipped
  ```

**3. Suite runs, made after the cases existed**
- `cargo nextest run -p metaspec-core --locked`: `517 tests run: 516 passed, 1 failed, 0 skipped`, 109.3 s, exit 100. The failure is case 1.
- The same run with `-E 'not test(/quality::grounding_adversary::/)'` (my module left out): `515 tests run: 515 passed, 2 skipped`, 99.5 s, exit 0.
- No test came near 5 s. The crate's step took 99 to 109 s on a busy build node, close to the 120 s budget.

**4. Findings** (all against the tree above)

| # | file:line | verdict | origin | what was measured / what reaches it |
|---|---|---|---|---|
| 1 | crates/metaspec-core/src/quality/kpis/grounding.rs:48 | INFEASIBLE | introduced | **Measured:** a row with `reads: null` counts as having the column, so a catalogue where every row is like that gives grounding a gap but coverage.lifecycles the value 0. D400 says "no `reads` on any row" is a gap of both, and the story says "never a silent zero". orgspec's check-kpis.sh treats `.reads == null` as missing. **Reaches it:** nothing found. No current pack writes a blank `reads:` on every row. |
| 2 | crates/metaspec-core/tests/cases/quality/grounding.rs:145 | CONFIRMED | introduced | **Measured:** the unit's case uses KPI and event names whose catalogue order is also their sorted order. The acceptance script sorts both sides (`scripts/acceptance.d/kpi-quality-grounding.sh:80-81`). So a mutant that sorts the names behind grounding passes every unit case, every golden and every acceptance row. **Reaches it:** agenticspec's real list of events behind grounding is not in sorted order, and that list is shown on the quality page. My case 2 now pins the order. |
| 3 | crates/metaspec-core/src/quality/kpis/grounding/model.rs:31 | CONFIRMED | introduced | **Measured:** ess gives every entity a `lifecycle` mapping (agenticspec 73/73, orgspec 58/58, cloudspec 85/85, harbor 4/4). So D401's test "lifecycle is a mapping" excludes nothing, and coverage.lifecycles is really a coverage of entities. 8 of orgspec's 10 uncovered "lifecycles" have one state and no transitions (for example `org.type.Kind`, `org.design.Part`); agenticspec has 11 such of its 27 uncovered. The unit's entity without a lifecycle (`t.e.E`) is a shape no ess output produces. **Reaches it:** every real pack. |
| 4 | scripts/acceptance.d/kpi-quality-grounding.sh:132 | CONFIRMED | introduced | **Measured:** `quality:grounding-own` reads only the exit code of orgspec's whole check-kpis.sh. That code covers rules 1 to 6, and exit 2 when yq is missing. The row does not compare the rule-6 messages ("reads X, which is not a declared event") with the events behind grounding. If another rule fails, the row turns red while grounding is correct, and it never checks the event names themselves. **Reaches it:** any rule-1-to-5 failure in orgspec. Today the script exits 0 ("111 KPIs ok"). |
| 5 | scripts/acceptance.d/kpi-quality-grounding.sh:55 | CONFIRMED | introduced | **Measured:** the acceptance script's own calculation repeats D400 to D402 on the same compiled model, with the same rules for `subject.effect`, `affects[].entity` and lifecycle-is-a-mapping. It catches coding slips, but not a meaning both sides share (finding 3). coverage.lifecycles has no independent check at all. **Reaches it:** every acceptance run. |

**5. Attacked and not broken**
- Grounding share and undeclared events: harbor 2/3, orchard 1, orgspec 92/92, agenticspec 139/169. The acceptance rows match the real compiled models.
- D403 holds: agenticspec's check-kpis.sh reads `spec/domains/session.yaml` as declared. The session events do not change the denominator, and metaspec reads no digest of that file.
- Names are matched exactly as written (qualified, case-sensitive), the same way the consumer scripts' `grep -x` does.
- A row that names an event twice, a blank name, a blank id, a missing `kpis` section, a catalogue with no `reads` column: all handled.
- A pack whose blocks fail to compile is refused at pack loading, so no silent zero comes from that.
- The shapes the code reads (`emits` as strings, `affects` entries with `entity`) match all four real models.
- Entities with `deletes` and `preserves` are left out as D401 says.
- Float values are deterministic. Both measures are `higher_is_better`, so the ratchet runs the right way.
- The implementor's report lists `deletes` and `preserves` as counting; the code correctly leaves them out per D401. That is an error in the report, not a defect.

**6. Paths written outside the unit's tree**
- <scratch>/kqg/adversary/mine.sh
- <scratch>/kqg/adversary/mutant.sh
- <scratch>/kqg/adversary/suite.sh
- <scratch>/kqg/adversary/unit.patch
- <scratch>/kqg/adversary/untracked.txt
- <scratch>/kqg/adversary/ag-events.txt
- <scratch>/kqg/adversary/alone.log
- <scratch>/kqg/adversary/mutant-sort.log
- <scratch>/kqg/adversary/suite-after.log
- <scratch>/kqg/adversary/suite-before.log
- Managed worktree <worktree> (id `kqg-adv-mutant`). It holds the unit's state plus the mutant. Builds ran on the build node, and `discard-cache` found nothing to delete. I left the worktree in place for the coordinator to remove.

No target/ folder exists under scratch. I did not take a session lease, so there is none to release.

```findings
[
{"file":"crates/metaspec-core/src/quality/kpis/grounding.rs","line":48,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a catalogue whose every row has reads null passes the column check, so coverage.lifecycles answers 0 instead of the L1 gap naming reads that D400 and orgspec's own reading of a null reads imply"},
{"file":"crates/metaspec-core/tests/cases/quality/grounding.rs","line":145,"category":"mutant","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"a mutant that sorts the names behind grounding passes every unit case, golden and acceptance row because the unit's inputs are already in sorted order and the acceptance sorts both sides, though D402 fixes the order and agenticspec's real list is unsorted"},
{"file":"crates/metaspec-core/src/quality/kpis/grounding/model.rs","line":31,"category":"judgement","severity":"warning","verdict":"CONFIRMED","origin":"introduced","message":"ess gives every entity a lifecycle mapping, so the lifecycle filter excludes nothing and single-state entities without transitions make up 8 of orgspec's 10 and 11 of agenticspec's 27 uncovered lifecycles"},
{"file":"scripts/acceptance.d/kpi-quality-grounding.sh","line":132,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the grounding-own row reads only the exit code of orgspec's whole check-kpis.sh, covering rules 1 to 6 and a missing yq, and never compares the rule-6 event names with the events behind grounding"},
{"file":"scripts/acceptance.d/kpi-quality-grounding.sh","line":55,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the acceptance script repeats D400 to D402 on the same compiled model, so a meaning shared with the Rust goes unchecked and coverage.lifecycles has no independent check"}
]
```
