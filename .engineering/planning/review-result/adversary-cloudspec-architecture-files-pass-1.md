---
format: aep.planning-md/3
id: review-result:adversary-cloudspec-architecture-files-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:cloudspec-architecture-files
relations:
- reviews: story:cloudspec-architecture-files
revision: 1
---
# aep:adversary, pass 1, story:cloudspec-architecture-files


unit: story:cloudspec-architecture-files, the uncommitted tree on base 3fbe0d9 in `<worktree>`
verdict: INFEASIBLE (1 red case: a file whose `format` is not a text vanishes from its class with no page and no finding; no current cloudspec file reaches it)
cases: executed 553→555, red 1
origin: introduced 2 / pre-existing 1 / undecided 0
wrote-outside-worktree: 1 path (a scratch directory)
needs-coordinator: whether a non-text `format` should count as "absent" or give a finding (D285 as written says such a file is left out with no finding)

**1. Diff stat**

`git --no-pager diff --stat` covers the implementor's uncommitted change plus my work. My part of it is three test files:
- `crates/metaspec-core/tests/cases/mod.rs`: +1 line, `mod formats_adversary;`
- `crates/metaspec-core/tests/cases/formats_adversary.rs`: new, untracked
- `scripts/acceptance.d/cloudspec-architecture-files.sh`: new, untracked, an acceptance row file

I touched no implementation file.

**2. Cases added**

- **`formats_adversary::a_format_that_is_no_text_does_not_vanish_without_a_word`** — red.
  - Setup: copies of a document of the first class, with `format: ~`, `2`, `[x]` and `{ a: b }`; `formats: [<own>]` set on the class.
  - It asserts each file is either read as a document of the class or named somewhere in the report.
  - Run alone, captured verbatim when written:
    ```
    panicked at crates/metaspec-core/tests/cases/formats_adversary.rs:76:5:
    files whose `format` is no text left the class without a page or a finding: ["null", "number", "list", "mapping"]; read ["harbors/cove.yaml", "harbors/inlet.yaml", "harbors/lagoon.yaml", "harbors/marina.yaml", "harbors/reef.yaml"]
    ```
- **`formats_adversary::a_file_that_is_no_yaml_or_empty_stays_a_broken_document_of_the_class`** — green.
  - A file that does not parse (`format: [unclosed`) and an empty file, with `formats` set, are both read and both named under `document:<file>`.
- **Acceptance rows in `scripts/acceptance.d/cloudspec-architecture-files.sh`** — green.
  - `files:architecture` and `files:broken`: the file names (without `.yaml`) of each class's pages are compared one by one with the files cloudspec answers with `parts` (`comm -3`, want 0).
    - Run alone against `target/acceptance` from the implementor's last run (7a52ba1): 0 and 0.
    - With one file in the list swapped for a KPI file: 2, red.
  - `files:unnamed`: runs the real `cloud_architectures` against a stand-in cloudspec. The stand-in answers 4 entries: one named architecture, one architecture without a name, one other file without the `architecture` key, one with `architecture: null`.
    - With the change: `named.yaml,unnamed.yaml` = want.
    - With base 3fbe0d9's `has("architecture")` filter: `named.yaml,nulled.yaml`, red.
    - Harness: `run-row.sh` in my scratch directory (part 6).

**3. Suite run, after the cases existed**

`cargo nextest run -p metaspec-core -p metaspec-docs -p metaspec`
```
Starting 555 tests across 2 binaries
FAIL [0.230s] (195/555) metaspec-core::main cases::formats_adversary::a_format_that_is_no_text_does_not_vanish_without_a_word
Summary [18.563s] 555 tests run: 554 passed, 1 failed, 0 skipped
error: test run failed
```
The same run with `-E 'not test(formats_adversary)'`, to get the "before" count: `553 tests run: 553 passed, 2 skipped` (61.7 s wall). No test came near 60 s.

**4. Findings**

| # | file:line | finding | verdict | origin |
|---|---|---|---|---|
| 1 | `crates/metaspec-core/src/pack.rs:1613` | `of_formats` keeps a file without `format` but drops one whose `format` is null, a number, a list or a mapping. The file gets no page, no count and no finding. cloudspec reads all of these exactly as "no format" (`str_at` → `None`, the error "format None is none of…"). So a `format:` key left empty disappears in metaspec while a missing key is kept, and the page sentence "…one of … or absent" is wrong for that file. | INFEASIBLE | introduced |
| 2 | `scripts/acceptance.sh:224` | No committed row or test sees the D258 change. On both consumers, `has("architecture")` and `.parts != null` pick the same files (5e3fefd: 92 and 92, checked on the scratch file `caf/5e3f-broken.json`), and no cloudspec file is an architecture without a name. Reverting the filter keeps every row green. | CONFIRMED | introduced |
| 3 | `scripts/acceptance.sh:229` | The rows `documents:*` and `pages:*` compare counts only. A metaspec that left out the right number of files by another rule (by file name, or by an `exclude`) would pass them; the other per-file rows only print "no page for" to stderr. | CONFIRMED | pre-existing |

What reaches each:
- **Finding 1:** nothing found. Every top-level `format` in cloudspec 5e3fefd and 7a52ba1 is a text. The suggested fix is to treat a non-text value as absent (`Some(Value::Null)` and any non-string → `true`), or to keep the file and name it. Either way D285's wording has to say which, so this one is the coordinator's call.
- **Finding 2:** the third acceptance bullet of the story. The `files:unnamed` row I added now covers it.
- **Finding 3:** the documented `scripts/acceptance.sh` workflow. The `files:*` rows I added now cover it. On 5e3fefd, the files picked by format and the files cloudspec answers with `parts` are the same 92 (diff empty).

**5. Attacked and not broken**
- A file that does not parse, or is empty: kept and named.
- Top-level `format` only: a key nested deeper, or a document whose top level is a list, is kept.
- Ordering: the filter runs after `exclude` and after `paths` dedupe. `class_empty` gives the formats message only when files were matched.
- Check and simulate batches: they get `pack.documents`, so a left-out file is never sent to the tool. `class_of`, search and the companion copy also go only through the documents read.
- The trust digest covers the tool only.
- `extends`: `documents` are never inherited, so it does not apply.
- Byte stability: a pack without `formats` writes no `formats` and gets the same sentence on its class page.
- Mutants: flipping `None => true`, accepting every string, or dropping the `matched > 0` message are each caught by `formats.rs`.
- 7a52ba1: the 18 NO rows in the implementor's log are orgspec and agenticspec score and search rows. They come from a missing `orgspec-main/target/debug/orgspec`, not from this change.

**6. Paths written outside the worktree**
- `<scratch>/caf/adversary/` — holds `run-row.sh`, `acceptance.base.sh`, `5e3f-formats.txt`, `5e3f-parts.txt` and `work/`.

```findings
[
{"file":"crates/metaspec-core/src/pack.rs","line":1613,"category":"boundary","severity":"warning","verdict":"INFEASIBLE","origin":"introduced","message":"a file whose top-level format is null, a number, a list or a mapping is dropped from its class without a page or finding, while cloudspec reads such a value as no format and metaspec keeps a file with no format"},
{"file":"scripts/acceptance.sh","line":224,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"reverting the D258 filter to has(\"architecture\") changes no row on either consumer, so nothing committed observed the change until the added files:unnamed row"},
{"file":"scripts/acceptance.sh","line":229,"category":"mutant","severity":"note","verdict":"CONFIRMED","origin":"pre-existing","message":"documents and pages rows compare counts only and pass for any set of files of the right size; the added files:architecture and files:broken rows compare the files themselves"}
]
```
