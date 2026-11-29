---
format: aep.planning-md/3
id: review-result:adversary-keyed-figures-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:keyed-figures
relations:
- reviews: story:keyed-figures
revision: 1
---
# aep:adversary, pass 1, story:keyed-figures


unit: story:keyed-figures, uncommitted tree on 3fbe0d9 at <worktree>
verdict: INFEASIBLE (2 red cases; I could not show that any pack reaches either one), NEEDS-CHANGE (1, acceptance row)
cases: executed 684→687, red 2
origin: introduced 4 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path
needs-coordinator: none

**1. What I changed** (only test files; the implementor's own changes to the tree are left out of this list)
```
 crates/metaspec-core/tests/cases/mod.rs                       | +1  (mod search_figures_adversary;)
 crates/metaspec-core/tests/cases/search_figures_adversary.rs  | new, 158 lines
```
I touched no implementation file.

**2. Cases added** (`crates/metaspec-core/tests/cases/search_figures_adversary.rs`). Red output is from running only these three, before the suite ran:
- `search_figures_adv_two_figures_of_two_axes_whose_names_are_alike_are_both_ordered` — **red**. Two figures: one on axis `zz_a`, subject `zz_b zz_c`; the other on axis `zz_a zz_b`, subject `zz_c`. Both get the name `zz_k of zz_a zz_b zz_c`. The candidate is better on the first and worse on the second, and it still dominates:
  ```
  panicked at crates/metaspec-core/tests/cases/search_figures_adversary.rs:53:5:
  worse on the figure of axis "zz_a zz_b", yet it dominates: [KpiVerdict { id: "zz_k of zz_a zz_b zz_c", verdict: Better }]
  ```
- `search_figures_adv_a_kpi_value_named_like_a_figure_does_not_hide_the_figure_from_the_gate` — **red**. The tool answers a whole-document KPI id with no catalogue row whose id equals the name of a gated figure. KPI entries come first in `entries()`, so that `none`-direction KPI hides the figure from `compare` and from the gate:
  ```
  panicked at crates/metaspec-core/tests/cases/search_figures_adversary.rs:73:5:
  a gated figure that is worse fails the gate: [KpiVerdict { id: "zz_k of zz_a zz_s", verdict: NotOrdered }]
  ```
- `search_figures_adv_a_figure_of_a_gated_row_gates_through_the_row_and_a_count_is_no_figure` — **green**. It runs `simulate::join` with a gated row of each fixture pack and checks that the figure's `gate` and `direction` come from the row, that `gate_failed` is `["<id> of zz_axis zz_s"]`, that the score becomes infeasible, and that an id listed in `counts` gives `figures: None`. No other test reads `gate` from a catalogue row for a figure (`higher_id` picks a row that does not gate, and `with_figures` writes `gate` by hand). So the mutants `gate: false` in `score::figure` and "drop the `is_count` filter in `join`" survive the rest of the suite. I judged both by reading the code and did not build them: building a mutated copy needs a second target directory, which the brief forbids.

**3. Suite** (run after the cases existed): `cargo nextest run --workspace --locked --no-fail-fast` → `Summary [14.090s] 687 tests run: 685 passed, 2 failed, 0 skipped`, exit 100. The two failures are the two red cases above. The before count, 684, comes from the implementor's gate log (`kf/gate.log`). `scripts/check-vocabulary.sh` over both fixture packs: exit 0, none in the code.

**4. Findings**

| # | file:line | verdict | origin | what was measured / what reaches it |
|---|---|---|---|---|
| F1 | crates/metaspec-core/src/search/score.rs:331 (`entries`/`compare` key by `FigureScore::name`) | INFEASIBLE | introduced | **Measured:** red case 1. `order.rs` says a figure counts "by its id, axis and subject", but the code keys it by a name string that two figures can share. One of them is then silently dropped from dominance, `verdicts` and `gate_failed`. **Reaches it:** an axis containing a space. `schema/metaspec-pack-1.schema.json` `subjects.propertyNames` checks only `minLength: 1`, and `manifest.rs` checks nothing more, so such a manifest loads. No shipped pack has one: cloudspec uses `route` and `session`, and its ids have no spaces. **Fix:** key entries by `(id, axis, subject)` or a separate namespace, or restrict axis keys to the schema's `key` pattern. |
| F2 | crates/metaspec-core/src/search/score.rs:331 (same keying, KPI against figure) | INFEASIBLE | introduced | **Measured:** red case 2. A worse gated figure passes the gate because a KPI value named like it is found first. **Reaches it:** a tool answering a KPI id containing ` of ` and spaces. Ids without a catalogue row are accepted ("not refused", design/metaspec.md:507). No real tool does this. Same fix as F1. |
| F3 | scripts/acceptance.d/cloudspec-figures.sh:245-279 (`simulate:figures-none`) | NEEDS-CHANGE | introduced | **Measured:** both sides of every comparison are the new binary: `packs/cloudspec.yaml` against a copy without `subjects`. The acceptance asks for "byte for byte as before (front `[baseline, v3, v6, v9]`)". The row only prints the front in its description and never compares it. A change that breaks KPI dominance for documents without figures, such as `entries()` losing the KPI values, changes both outputs the same way, and the row still reports 3 of 3. I found no other row in `scripts/acceptance.d/` that checks a front. Unit tests catch that mutant; this row does not. **Reaches it:** every acceptance run. **Fix:** compare against a fixed reference (the front from the story, or the output of the base binary), not against itself. |
| F4 | crates/metaspec-core/src/search/score.rs:278 (`figure`), :simulate.rs:91 (`is_count` filter) | CONFIRMED | introduced | Test gap. Before the green case above, nothing checked a figure's `gate` taken from a catalogue row or the `counts` filter on figures. `cf_match` in the rows does not compare `gate` either. **Reaches it:** no cloudspec route or session row gates today, so nobody sees it yet. Closed by the added green case. |
| F5 | crates/metaspec/src/score.rs:73-119 (`text`) | CONFIRMED | introduced | Judgement. `metaspec score --simulate` without `--json` prints `kpi` lines only, so figures are invisible in text output. The web result view (`web/ui/src/ResultSections.tsx:165`) builds its columns from `kpis` only, so figure verdicts that move the front are not shown there either. The story does not ask for either; this is a note. |

**5. Attacked and could not break:**
- A figure present in one score and not the other, and a subject that appears or disappears: both follow D274's missing-KPI rule (`dominates` and `gate_failed` both checked).
- The same id under two axes: two separate entries.
- A KPI id that is both whole-document and per-subject: the names differ.
- A direction missing from the catalogue: `none`, not ordered.
- Null or absent `at`: gives no figures. A non-mapping axis, a non-mapping subject or a non-number value fails the run, as documented. cloudspec's `round()` never emits null except where the whole-document KPIs would already be null.
- `--batch`: shares `read_values`, and the row runs the batch path.
- Byte stability without `subjects`: `skip_serializing_if` on both `Score.figures` and `SimulateAdapter.subjects`.
- Result read-back: `result::validate` recomputes verdicts, gates and front through `entries`.
- Score and result schemas: the result schema points to the score schema; the `else` branch forbids `figures`.
- Rows: dropping a figure or flipping a direction makes `simulate:figures-routes/sessions` fail through `cf_match`. Ignoring figures in dominance is caught by the stub unit test (front `all` against `want`).
- `simulate:figures-search` reads its wants from cloudspec's own `simulate --json`. It is weak: candidates v1 and v2 get identical `per_session` answers (`own-1.json` = `own-2.json`), so a swap between those two would pass. That is a note, not a break.

**6. Paths written outside the worktree:**
- <scratch>/kf-adv/ (`red.log`, `suite.log`, `vocab.log`)

```findings
[
{"file":"crates/metaspec-core/src/search/score.rs","line":331,"category":"judgement","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"figures are keyed by the string \"<id> of <axis> <subject>\", so two figures on axes such as \"a\" and \"a b\" collapse into one entry and a candidate worse on the hidden one dominates; the pack schema lets an axis contain spaces."},
{"file":"crates/metaspec-core/src/search/score.rs","line":331,"category":"boundary","severity":"note","verdict":"INFEASIBLE","origin":"introduced","message":"a whole-document KPI id without a catalogue row that equals a figure's name is found first in entries(), so a worse gated figure passes gate_failed and stays feasible."},
{"file":"scripts/acceptance.d/cloudspec-figures.sh","line":245,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"simulate:figures-none compares the new binary with itself and never asserts the front the acceptance names, so a regression in KPI dominance for documents without figures leaves the row green."},
{"file":"crates/metaspec-core/src/search/score.rs","line":278,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"no test read a figure's gate from a catalogue row or the counts filter on figures (mutants gate:false and dropping is_count survived by reading); closed by the added green case."},
{"file":"crates/metaspec/src/score.rs","line":73,"category":"judgement","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"the text output of metaspec score and the web result view show no figures, so a front moved by a figure has no visible reason outside --json."}
]
```
