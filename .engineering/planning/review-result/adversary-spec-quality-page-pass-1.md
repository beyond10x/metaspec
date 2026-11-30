---
format: aep.planning-md/3
id: review-result:adversary-spec-quality-page-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:spec-quality-page
relations:
- reviews: story:spec-quality-page
revision: 1
---
# aep:adversary, pass 1, story:spec-quality-page


unit: story:spec-quality-page, uncommitted tree at <worktree> (branch spec-quality-page, base 33af574)
verdict: nothing found (no red case; two small notes, neither holds the unit)
cases: executed 750→750 (I added no case and did not run the suite; 750 is the implementor's gate count), red 0
origin: introduced 1 / pre-existing 1 / undecided 0
wrote-outside-worktree: 9 paths, all in the assigned scratch directory (part 6)
needs-coordinator: none

**1. `git --no-pager diff --stat`** (the implementor's change; I wrote nothing in the worktree)
```
 CHANGELOG.md                                 |   9 ++
 crates/metaspec/tests/main.rs                | 152 ++++++++++++++++++++++-----
 design/metaspec.md                           |   4 +
 fixtures/expected/harbor/pages/quality.html  |  63 ++++++++++-
 fixtures/expected/orchard/pages/quality.html |  63 ++++++++++-
 5 files changed, 262 insertions(+), 29 deletions(-)
?? fixtures/quality-reports/{harbor,orchard}/spec.json
?? scripts/acceptance.d/spec-quality-page.sh
```
None of these paths is mine.

**2. Cases added:** none. Every theory below either reproduced as correct or could not be made into a case that is red today.

**3. Suite run:** not run, because I added no case. I ran only the two cases this unit changed, alone:
`cargo nextest run -p metaspec --test main -E 'test(/recorded_spec_report|render_with_the_recorded_reports|.../)'`
- `render_with_the_recorded_reports_writes_the_committed_quality_page` passed in 0.440 s.
- `the_recorded_spec_report_..._holds_every_measure` passed in 0.037 s.
- This unit adds under 0.5 s to the test step. The 107 s step time does not come from it.

**4. Findings that could not become a failing case**
- **Stale recording goes unnoticed.** `crates/metaspec/tests/main.rs:1868`: no test ties `fixtures/quality-reports/<pack>/spec.json` to the fixture pack it was recorded from. A grep finds no test that reads the recorded `source_digest` (the only use is line 2417, an escaping probe). If someone edits `fixtures/packs/harbor` and re-blesses the other goldens, the recorded report and `quality.html` keep the old findings, and the suite stays green.
  - What reaches it: any later edit to a fixture pack.
  - That measure stories change neither file is the story's own design (Scope, bullet 2), and I don't dispute it.
  - Possible fix, inside that design: a fast check that the recorded `source_digest` equals `metaspec_core::quality::registry::source_digest` of the pack as loaded now. It needs no ess and does not move when a measure changes.
  - CONFIRMED / introduced, note. `kpis.json` has the same gap from story:kpi-quality-page.
- **Acceptance writes the user's cache.** `scripts/acceptance.d/spec-quality-page.sh:50`: the row file runs `metaspec quality spec` with the ess on PATH and no `XDG_CACHE_HOME`, so `task acceptance` writes `$HOME/.cache/metaspec/ess`. `scripts/acceptance.sh` sets no cache directory.
  - The same write already happens at base through `spec-quality-static.sh:78`, with the same cache keys, so this unit adds no new state there.
  - The cargo tests are clean: the new test sets nothing, and `regenerate_spec` and the existing `quality spec` test set `XDG_CACHE_HOME` under `target/` or scratch.
  - CONFIRMED / pre-existing, note.

**5. Attacked and could not break**
- **Recorded reports vs live output:** I regenerated both `spec.json` files with the stub ess into scratch, once with relative and once with absolute paths. All four outputs are byte-identical to the committed files.
- **Golden comparison:** the render test compares the whole page byte for byte (`want == html`). The acceptance statement is met.
- **Section order:**
  - Flags given in the opposite order are covered by the existing test at about line 2063 (spec first, then KPI; it asserts KPI before spec).
  - The implementor's mutants m1–m4 (one section dropped, the value changed, the duplicate check changed) all turn the rows red.
- **Anchors:**
  - No measure id is shared between the two questions in `kpis/catalogue.yaml`, and the harbor golden has no duplicate `id=`.
  - The nav links, the `aria-labelledby` targets and `question-<q>-gaps` are unique per question.
- **Escaping:**
  - Every field goes through `esc`, and the JSON block escapes `<`.
  - The pre-existing test `adversary_the_quality_page_escapes_what_a_report_carries` covers this.
  - The recorded names contain no `<>&'"`, so this unit's goldens don't exercise escaping. I found no gap.
- **Rows that stay green when metaspec fails:**
  - Every comparison has a `-n "$sp_want"` guard.
  - `quality:spec-page-catalogue` takes its expected list from `kpis/catalogue.yaml` (yq), not from output under test.
  - `quality:spec-page-kpis` takes its expected list from `kpis.json` of the earlier row file.
  - A failed render gives a 0≠1 row.
- **Docs site:** `web/` (excluding `node_modules` and build output) has no quality page, so there is nothing to show. The landing table is out of scope by the story.
- **Vocabulary:** `slot sh scripts/check-vocabulary.sh` reports "none in the code".
- **Private paths:** none in the recorded reports or the goldens (grep for `/home`, `scratch`, `worktree`).

**6. Paths written outside the worktree** (all under <scratch>/sqp/adversary/)
- `regen.sh`
- `harbor.spec.json`, `harbor.spec.log`, `harbor.abs.json`
- `orchard.spec.json`, `orchard.spec.log`, `orchard.abs.json`
- `cache/`, `cache2/` (stub-ess answer caches)

**7. Findings block**

```findings
[
{"file":"crates/metaspec/tests/main.rs","line":1868,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no test compares the recorded spec.json source_digest with the current digest of its fixture pack, so a fixture-pack edit leaves a stale recorded report and quality.html golden while every test stays green"},
{"file":"scripts/acceptance.d/spec-quality-page.sh","line":50,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"the acceptance rows run quality spec without XDG_CACHE_HOME and write the user's $HOME/.cache/metaspec/ess, as spec-quality-static.sh already did at base"}
]
```
