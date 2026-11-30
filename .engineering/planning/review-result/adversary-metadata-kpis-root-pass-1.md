---
format: aep.planning-md/3
id: review-result:adversary-metadata-kpis-root-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:metadata-kpis-root
relations:
- reviews: story:metadata-kpis-root
revision: 1
---
# aep:adversary, pass 1, story:metadata-kpis-root


adversary metadata-kpis-root pass 1

```
unit: story:metadata-kpis-root, uncommitted working tree of <worktree> on base 52d135a
verdict: INFEASIBLE
cases: executed 13→14 (script test files of check:scripts; before = the same run without my file, which runs last), red 1 (2 of its 9 scenarios)
origin: introduced 0 / pre-existing 2 / undecided 0
wrote-outside-worktree: 7 paths
needs-coordinator: none
```

Both disagreements I could make red are older than this story. Each needs a manifest that no pack has. The new inheritance branch agreed with `metaspec quality spec` in every scenario you asked me to attack.

**1. diff --stat**

```
 CHANGELOG.md                                       |   9 ++
 .../metaspec-core/tests/cases/quality/metadata.rs  | 102 ++++++++++++++++++++-
 design/metaspec.md                                 |  38 ++++++++
 scripts/acceptance.d/spec-quality-metadata.sh      |  55 ++++++++---
 4 files changed, 191 insertions(+), 13 deletions(-)
?? scripts/spec-quality-metadata-extends.adversary.test.sh
```

All four tracked changes are the implementor's. My only file is the untracked test file. I changed no file that is not a test.

**2. Cases added**

File: `<worktree>/scripts/spec-quality-metadata-extends.adversary.test.sh`
- It copies `fixtures/extends` into a temp root and changes it one way per scenario. It takes the extends part out of `spec-quality-metadata.sh`, without the `fixtures/manifests` loop or the three real-pack calls, and sources it.
- In each scenario, every row of `workshop` except `quality:metadata-report` must read the same on both sides. Where the code refuses the pack, both `quality spec` and the acceptance must refuse it.
- One run takes about 3 s.
- It skips itself when `target/debug/metaspec`, `ess`, `yq` or `jq` is missing.

| # | Scenario | Now |
|---|---|---|
| 1 | fixture as it is (blocks and kpis inherited) | green |
| 2 | blocks inherited, own `kpis.path: kpis/own.yaml` | green |
| 3 | own blocks, kpis inherited | green |
| 4 | base names 2 catalogues: a numeric id, a row with no id, a described row | green |
| 5 | base names `kpis/catalogue.yaml` and `./kpis/catalogue.yaml` | **red** |
| 6 | `../lantern/kpis/catalogue.yaml` (schema refuses `..`; both refuse) | green |
| 7 | `kpis/the catalogue.yaml` (a space in the name) | **red** |
| 8 | glob `kpis/*.yaml` (both refuse) | green |
| 9 | chain: the base extends `zz-ember` (both refuse, `workshop` named) | green |

Red output of the case run alone, verbatim:
```
workshop	quality:metadata-behind.kpis	0	1	the items without a description, sorted
acceptance: names behind metadata.kpis of workshop:
1a2,3
> flame_flicker_count
> wick_burn_hours
spec-quality-metadata-extends.adversary.test: FAIL: one catalogue under two spellings: the acceptance and metaspec quality spec differ
workshop	quality:metadata.kpis	0.000000	gap	described over 0 items, read with ess, yq and jq
workshop	quality:metadata-behind.kpis	0	1	the items without a description, sorted
acceptance: names behind metadata.kpis of workshop:
1,2d0
< flame_flicker_count
< wick_burn_hours
spec-quality-metadata-extends.adversary.test: FAIL: a catalogue path with a space: the acceptance and metaspec quality spec differ
```

The first run of the case also failed scenarios 6 and 9, but because I built them wrong: the schema refuses `..`, and `zz_ember` does not match the pack-name pattern. I changed 6 to a both-refuse scenario and renamed the pack in 9 to `zz-ember`. The run quoted above is the second one.

**3. Suite**

`TMPDIR=<scratch> slot --timeout 10m task check:scripts` exited 201 after 17 s. The 13 existing script tests passed; mine ran last and failed:
```
check:scripts: sh scripts/spec-quality-metadata-extends.adversary.test.sh
... (same two FAIL lines as in part 2)
task: Failed to run task "check:scripts": exit status 1
```

**4. Findings**

| file:line | Finding | Verdict | Origin | What reaches it |
|---|---|---|---|---|
| `scripts/acceptance.d/spec-quality-metadata.sh:269` | The acceptance reads a catalogue named twice under two spellings twice. The code reads it once (`pack.rs:608`, `read.insert(resolved)`). The "names behind" row then differs. D629 already records this as left as it was. | INFEASIBLE | pre-existing (the base script on lantern as a standalone pack gives `metadata-behind.kpis 0 1`) | nothing found: no manifest in `packs/`, `fixtures/manifests/` or `fixtures/extends/manifests/` names a path twice |
| `scripts/acceptance.d/spec-quality-metadata.sh:269` | The unquoted `$(yq …)` word-splits a `kpis.path` that has a space in it, so the acceptance reads `gap` where the code reads `0.000000`. The same command substitution also glob-expands in the current directory, but a glob path is refused by the code first. Fix: read the paths with `while IFS= read -r`, not `for … in $(…)`. | INFEASIBLE | pre-existing (base probe: `quality:metadata.kpis 0.000000 gap`) | nothing found: no catalogue path has a space |

**5. Attacked and not broken**

- Blocks inherited with own kpis, own blocks with kpis inherited, several catalogues in the base, and `#n` indices across catalogues: the script agrees with the code.
- Extends chain, glob path, `..` path: metaspec refuses each one, and the acceptance stops and names the pack.
- The five current packs' path: with no base argument every new branch reduces to the old values. Harbor and orchard rows, run through the base script and through the new one, are byte-for-byte the same.
- Your driver run: `workshop` agrees on every row except `metadata-report`, which reads `-` without ajv (as you said).
- Rust case `metadata_kpis_of_a_pack_that_inherits_its_catalogues_reads_the_base_rows`: it would fail if `inherited.kpis` were turned off, if `kpis_place` read the extending pack's own directory, or if `kpis_root` returned the own root. It is not a test that cannot fail.
- Outside the scope: `packs/topospec.yaml` (in the base) has no metadata row in this script. That is older than this story, and it has no `extends`.

**6. Paths written outside the worktree**

- `<scratch>/mkr/adv/case.log`
- `<scratch>/mkr/adv/suite.log`
- `<scratch>/mkr/adv/base-probe.sh` and `.../adv/base-probe/`
- `<scratch>/mkr/adv/driver-work/` and `.../adv/driver.log`
- `<scratch>/mkr/adv/driver-base.sh`, `.../adv/base-sqm.sh`, `.../adv/driver-base-work/`, `.../adv/driver-base.log`

The case's own temp directories were made under `.../mkr/adv/` (through `TMPDIR`) and removed by its trap.

**7. Findings block**

```findings
[
{"file":"scripts/acceptance.d/spec-quality-metadata.sh","line":269,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"pre-existing","message":"a catalogue named twice under two spellings is read twice by the acceptance and once by pack.rs:608, so metadata-behind.kpis differs; no manifest names one twice (D629 records it)"},
{"file":"scripts/acceptance.d/spec-quality-metadata.sh","line":269,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"pre-existing","message":"the unquoted $(yq ...) word-splits a kpis.path with a space, so the acceptance reads gap where metaspec reads the catalogue; no catalogue path has a space"}
]
```
