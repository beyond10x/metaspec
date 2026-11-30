---
format: aep.planning-md/3
id: review-result:adversary-document-links-pass-1
kind: review-result
status: active
title: aep:adversary, pass 1, story:document-links
relations:
- reviews: story:document-links
revision: 1
---
# aep:adversary, pass 1, story:document-links


unit: story:document-links, uncommitted tree at <worktree> (branch document-links, base 33af574, plus the implementor's uncommitted changes)
verdict: NEEDS-CHANGE
cases: executed 758→760, red 2
origin: introduced 2 / pre-existing 0 / undecided 0
wrote-outside-worktree: 1 path (scratch directory, listed in part 6)
needs-coordinator: whether D327's "`{document}` is the document's id as its page path names it" or the design doc's "the file name without `.yaml`" is binding (finding 2)

**Summary:** I found no XSS or URL injection on either renderer. Two new tests fail: a relative class link points somewhere different in the index row than on the document page, and `{document}` is not the page's id when the file name is changed for the page.

### 1. Diff stat

Of the files in `git --no-pager diff --stat`, I changed only `crates/metaspec/tests/main.rs` (one line added, `mod document_links_adversary;`). I also added the untracked file `crates/metaspec/tests/document_links_adversary/mod.rs`. Both are test files. Every other path in the stat is the implementor's.

### 2. Cases added (in `crates/metaspec/tests/document_links_adversary/mod.rs`, both red now)

**`a_class_link_in_the_index_row_leads_where_the_same_link_on_the_document_page_leads`**
- What it does: renders each fixture pack, then resolves each class link twice, the way a browser would. Once from `index.html` (the index row) and once from `<class>/<doc>.html` (the document page header). It asserts both lead to the same place.
- Red output when run alone:
```
assertion `left == right` failed: orchard: the link "Interim drawing" of layout/hillside.html leads to "../drawings/orchards/hillside/index.html" from the index (href "../drawings/orchards/hillside/index.html") and to "drawings/orchards/hillside/index.html" from the document page (href "../drawings/orchards/hillside/index.html")
  left: "../drawings/orchards/hillside/index.html"
 right: "drawings/orchards/hillside/index.html"
```

**`document_stands_for_the_id_the_page_path_names`**
- What it does: copies the orchard pack and adds two documents, `index.yaml` and `v1.2.yaml`. It renders the pack and asserts that the `{document}` link equals the page's id.
- Red output when run alone:
```
assertion `left == right` failed: orchards/index.yaml: drawn on layout/index-2.html, its link names "https://example.org/survey/index"
  left: "index"
 right: "index-2"
```

### 3. Suite run, after the cases existed

- Command: `cargo nextest run --workspace --locked`, run through the slot shim.
- Result: `Summary [22.251s] 760 tests run: 758 passed, 2 failed, 0 skipped`, exit status 100.
- The 2 failures are exactly the two cases above.
- The "before" count of 758 is the implementor's reported count; 758 + 2 = 760 matches.

### 4. Findings

| # | file:line | verdict | origin | finding |
|---|---|---|---|---|
| 1 | `crates/metaspec/src/page.rs:951` and `crates/metaspec-docs/src/documents.rs:380` | NEEDS-CHANGE | introduced | A relative class href is written unchanged into the index row and onto the document page, so it leads to different places. The fixture's own "Interim drawing" link from `index.html` resolves above the output directory. |
| 2 | `crates/metaspec-core/src/links.rs:29` | CONFIRMED | introduced | `{document}` is the URL-encoded file name, not the page's id. The page name is built by `file_stem`, which turns any character outside `A-Za-z0-9-_` into `-`, adds `-2` for a duplicate, and gives `index.yaml` the page `index-2`. |

**Finding 1, details.**
- What reaches it: any class `href` that is relative. The consumer's "interim drawing" use case is the motivating example, and the fixture itself writes `../drawings/{path}/index.html`.
- The docs site has the same split. The class index route is `/orchard/layout` and the document route is `/orchard/layout/hillside` (from `slug_of`). From the index the link reaches `/drawings/…`; from the document page it reaches `/orchard/drawings/…`.
- The design doc only admits that the static page and the docs site differ from each other. It does not mention a difference inside one renderer.
- Suggested fix:
  - Rebase a relative href per page: prefix the class page directory in the static index row.
  - Or define relative hrefs against the output root and adjust them per page depth on both renderers.
  - Or refuse relative hrefs in index cells.

**Finding 2, details.**
- The story body's D327 says `{document}` is "the document's id as its page path names it". The design doc's D330 text and the code use the file name instead.
- The two agree for plain names. They differ for `index.yaml`, a name containing `.`, a space or `:`, and a file name repeated in another directory.
- What reaches it: any pack with such file names. Neither fixture has one; the test builds the case.
- Either fix D327's wording or fix the code.

**Judgement notes (no test written):**
- The test `the_static_pages_carry_the_root_and_class_links_with_the_document_put_in` in `crates/metaspec/tests/document_links/mod.rs` gets its expected value from `links::of_document`, the code under test. On its own it would still pass if `put_in` returned the href unchanged. The literal unit test in `metaspec-core` and the goldens catch that mutation, so I did not file it as a finding.
- `PageLinks.tsx` renders `href` from the site JSON without checking it. React 19.3.1 blocks `javascript:` but would render `data:`. Getting there requires hand-editing generated JSON, and whoever can do that can also edit the MDX. INFEASIBLE, not filed.

### 5. Attacked and could not break

- **Scheme filter.** I passed 72 hostile hrefs through `pack check` with the real binary, then resolved every accepted one with Node's WHATWG `URL` parser. None came out with a scheme other than http(s). Refused:
  - `javascript:` in any casing, with leading space, tab, CR or LF, NUL, U+001F, NBSP, U+2028, U+0085, BOM or zero-width space inside or before it
  - full-width `ｊ`, Cyrillic `а` and dotless `ı` lookalikes in the scheme
  - `data:`, `vbscript:`, `file:`, `blob:`, `about:`, `ws:`, `mailto:`
  - `http:x`, `https:/x`, a leading `//` or `///`, and backslash forms
- **Accepted but harmless.** Entity forms (`&#106;…`, `&colon;`), `%6A`, and lookalike colons (`：`, `﹕`) all resolve as https paths.
- **Placeholder substitution.** A document named `javascript:alert(1).yaml` or `a b#c?d%e&f"g'<h>.yaml` becomes fully percent-encoded in `{document}` and `{path}`. No scheme appears after substitution.
- **Static page escaping.** `"`, `'`, `<` and `&` in href and title are escaped. A title of `</script><script>…` is escaped. The data script escapes `<` as `\u003c`.
- **Docs site.** The title and href travel as JSON data, not MDX source, and React renders the title as text.
- **Other limits.**
  - A placeholder in a root href is refused; so is an unknown or nested `{…}`.
  - The schema refuses an empty title or href and extra keys such as `target`.
  - `..` in a document path cannot happen, because `path_leaves_pack` refuses it.
  - `extends` keeps the extending manifest's own `links`.
  - Every load goes through `load_inherited`, so the refusal is always run.
  - Refusal messages name the key, e.g. `/links/<i>/href`.
- **Byte stability (D329).** The harbor and cloudspec pages are unchanged and the golden tests are green.

### 6. Paths written outside the worktree

- `<scratch>/dl/adversary/`, holding:
  - `suite.log`
  - `probe/gen.mjs`, `probe/judge.mjs` (temporary probe scripts, not committed)
  - `probe/m.yaml`, `probe/m2.yaml`, `probe/hrefs.json`, `probe/check.json`
  - `probe/pack/` (a copy of the orchard fixture pack), `probe/state/`, `probe/out/`, `probe/site/`
- The tests' own scratch directories are under the worktree's `target/` (`CARGO_TARGET_TMPDIR`).

### 7. Findings block

```findings
[
{"file":"crates/metaspec/src/page.rs","line":951,"category":"acceptance","severity":"warning","verdict":"NEEDS-CHANGE","origin":"introduced","message":"a relative class href is drawn unchanged in the index row (index.html) and on the document page (<class>/<doc>.html), so the same per-document link leads to two places, and the fixture's own ../drawings/{path}/index.html resolves above the output directory from the index; the docs site class index (/<pack>/<class>) shows the same split"},
{"file":"crates/metaspec-core/src/links.rs","line":29,"category":"contract-drift","severity":"note","verdict":"CONFIRMED","origin":"introduced","message":"D327 defines {document} as the id the page path names, but the code puts in the encoded file name, so index.yaml (page index-2), names with characters outside A-Za-z0-9-_ and repeated file names get a {document} that is not their page id"}
]
```
