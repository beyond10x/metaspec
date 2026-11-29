//! Folded tables of focus pages (story:focus-fold, D262 to D264), on manifests made in scratch
//! from the fixture manifests: each `parts-links/1` class with `focus.fold`. A folded table is
//! written inside a closed `<details>` whose `<summary>` names the table and its row count, on
//! the static page and on the docs site's focus page; without the wrapper the page is the page
//! of the manifest without `fold`, byte for byte. The rows are counted on the pages, not here.

use super::{
    files, manifest_of, metaspec_with, packs, page_data, render_with, scratch, trust_with,
};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The fixture manifest of `dir` with `fold` on the focus of each `parts-links/1` class that
/// writes focus pages, under `root`.
fn folded_manifest(dir: &Path, root: &Path, fold: &[&str]) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    for class in manifest["documents"].as_array_mut().unwrap() {
        if class["shape"] != "parts-links/1" {
            continue;
        }
        match &mut class["focus"] {
            Value::Object(focus) => {
                focus.insert(String::from("fold"), serde_json::json!(fold));
            }
            Value::Bool(false) => {}
            other => *other = serde_json::json!({ "fold": fold }),
        }
    }
    let path = root.join(format!("{name}.yaml"));
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    path
}

/// Trusts the pack's tool under `manifest` in `<root>/state` and renders it into `<root>/pages`.
fn rendered(dir: &Path, manifest: &Path, root: &Path) -> PathBuf {
    let state = root.join("state");
    let out = root.join("pages");
    let trusted = trust_with(&state, dir, manifest);
    assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
    let run = render_with(&state, dir, manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    out
}

/// `<n> row` or `<n> rows`.
fn rows_word(n: usize) -> String {
    if n == 1 {
        String::from("1 row")
    } else {
        format!("{n} rows")
    }
}

/// The text of the element of `html` that starts with `open`, up to its `</section>`.
fn section<'a>(html: &'a str, open: &str) -> &'a str {
    let at = html
        .find(open)
        .unwrap_or_else(|| panic!("{open} on the page"));
    let end = at + html[at..].find("</section>").expect("the section ends");
    &html[at..end]
}

/// The body rows of the table in `section`, each `<tr>…</tr>` line.
fn body_rows(section: &str) -> Vec<&str> {
    let body = section.split_once("<tbody>").expect("a table body").1;
    body.lines().filter(|l| l.starts_with("<tr>")).collect()
}

/// `html` without the `<details><summary>…</summary>` and `</details>` of its folded tables.
fn unfolded(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find("<details><summary>") {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let end = after.find("</summary>").expect("the summary ends") + "</summary>".len();
        rest = &after[end..];
    }
    out.push_str(rest);
    out.replace("</details>", "")
}

/// Renders every fixture pack with and without `fold`; on every focus page each table of `fold`
/// with rows is in one closed `<details>` whose summary names the table and its rows, and that
/// closes after the table; a table of `fold` without rows is written as without `fold` (D293);
/// the rows are those of the page without `fold`, and without the wrapper every file is the
/// file without `fold`, byte for byte. Returns the focus pages and the tables of `fold` without
/// rows.
fn static_pages_fold(fold: &[&str]) -> (usize, usize) {
    let mut focus_pages = 0;
    let mut empty = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let tag = fold.join("-");
        let plain_root = scratch(&format!("focus-fold-plain-{tag}-{name}"));
        let plain = rendered(&dir, &manifest_of(&dir), &plain_root);
        let root = scratch(&format!("focus-fold-{tag}-{name}"));
        let out = rendered(&dir, &folded_manifest(&dir, &root, fold), &root);
        let all = files(&out);
        assert_eq!(all, files(&plain), "{name}: the same files");
        for rel in &all {
            let html = std::fs::read_to_string(out.join(rel)).unwrap();
            let before = std::fs::read_to_string(plain.join(rel)).unwrap();
            if !rel.contains("/focus/") {
                assert!(html == before, "{name} {rel}: no focus page, byte for byte");
                continue;
            }
            focus_pages += 1;
            let data = page_data(&html);
            let with_rows = fold
                .iter()
                .filter(|t| !data["graph"][**t].as_array().unwrap().is_empty())
                .count();
            assert_eq!(
                html.matches("<details>").count(),
                with_rows,
                "{name} {rel}: one closed details per folded table with rows"
            );
            assert!(!html.contains("<details open"), "{name} {rel}: closed");
            for (table, title) in [("parts", "Parts"), ("links", "Links")] {
                let open = format!("<section id=\"{table}\"");
                let mine = section(&html, &open);
                let rows = body_rows(mine);
                assert_eq!(
                    rows,
                    body_rows(section(&before, &open)),
                    "{name} {rel}: the rows of {table} are those without fold"
                );
                assert_eq!(
                    rows.len(),
                    data["graph"][table].as_array().unwrap().len(),
                    "{name} {rel}: one row per {table} of the page"
                );
                let summary = format!(
                    "<details><summary>{title} · {}</summary>",
                    rows_word(rows.len())
                );
                if fold.contains(&table) && !rows.is_empty() {
                    assert_eq!(mine.matches(&summary).count(), 1, "{name} {rel}: {summary}");
                    assert!(
                        mine.find(&summary) < mine.find("<table>"),
                        "{name} {rel}: the summary of {table} is before its table"
                    );
                    assert!(
                        mine.ends_with("</tbody></table></div></details>"),
                        "{name} {rel}: the table of {table} closes inside its details"
                    );
                } else {
                    if fold.contains(&table) {
                        empty += 1;
                    }
                    assert!(
                        !mine.contains("<details") && !mine.contains("</details>"),
                        "{name} {rel}: {table} is written as without fold"
                    );
                    assert!(
                        mine == section(&before, &open),
                        "{name} {rel}: {table} byte for byte as without fold"
                    );
                }
            }
            assert!(
                unfolded(&html) == before,
                "{name} {rel}: without the details, the page without fold"
            );
        }
    }
    (focus_pages, empty)
}

#[test]
fn focus_fold_one_table_folds_only_that_table_on_every_focus_page() {
    let (pages, empty) = static_pages_fold(&["links"]);
    assert!(pages >= 20, "{pages} focus pages over the fixture packs");
    assert!(empty >= 1, "{empty} pages without links: D293 is exercised");
}

#[test]
fn focus_fold_both_tables_fold_on_every_focus_page() {
    let (pages, empty) = static_pages_fold(&["parts", "links"]);
    assert!(pages >= 20, "{pages} focus pages over the fixture packs");
    assert!(empty >= 1, "{empty} empty tables: D293 is exercised");
}

/// `metaspec docs build --pack <manifest>=<dir> ... --out <root>/site` with the tools trusted.
fn site(root: &Path, packs: &[(PathBuf, PathBuf)]) -> PathBuf {
    let state = root.join("state");
    let out = root.join("site");
    let mut args: Vec<OsString> = vec!["docs".into(), "build".into()];
    for (dir, manifest) in packs {
        let trusted = trust_with(&state, dir, manifest);
        assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
        let mut spec = OsString::from(manifest);
        spec.push("=");
        spec.push(dir);
        args.push("--pack".into());
        args.push(spec);
    }
    args.push("--out".into());
    args.push(out.clone().into());
    let run = metaspec_with(&state, &args);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    out
}

/// `mdx` without the `<details>`, `<summary>…</summary>` and `</details>` lines of its folded
/// tables and the blank line after each.
fn unfolded_mdx(mdx: &str) -> String {
    let mut out = String::new();
    let mut rest = mdx;
    while let Some(at) = rest.find("<details>\n<summary>") {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let end = after.find("</summary>\n\n").expect("the summary ends") + "</summary>\n\n".len();
        rest = &after[end..];
    }
    out.push_str(rest);
    out.replace("</details>\n\n", "")
}

/// The table lines of `## <title>` in `mdx`: from the heading to the next heading.
fn mdx_section<'a>(mdx: &'a str, title: &str) -> Vec<&'a str> {
    mdx.lines()
        .skip_while(|l| *l != format!("## {title}"))
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .collect()
}

/// The body rows of a Markdown table among `lines`: the lines that start with `| `, without the
/// head.
fn mdx_rows<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("| "))
        .skip(1)
        .collect()
}

#[test]
fn focus_fold_docs_site_folds_both_tables_of_every_focus_page() {
    let fold = ["parts", "links"];
    let plain_root = scratch("focus-fold-docs-plain");
    let plain_packs: Vec<(PathBuf, PathBuf)> = packs()
        .into_iter()
        .map(|d| {
            let m = manifest_of(&d);
            (d, m)
        })
        .collect();
    let plain = site(&plain_root, &plain_packs);
    let root = scratch("focus-fold-docs");
    let folded_packs: Vec<(PathBuf, PathBuf)> = packs()
        .into_iter()
        .map(|d| {
            let m = folded_manifest(&d, &root, &fold);
            (d, m)
        })
        .collect();
    let out = site(&root, &folded_packs);
    let all = files(&out);
    assert_eq!(all, files(&plain), "the same files");
    let mut focus_pages = 0;
    let mut empty = 0;
    for rel in &all {
        let mine = std::fs::read_to_string(out.join(rel)).unwrap();
        let before = std::fs::read_to_string(plain.join(rel)).unwrap();
        if rel.ends_with(".json") && rel.contains("/focus/") {
            // The data of a focus page holds its Markdown: the same without the details.
            let mut data: Value = serde_json::from_str(&mine).unwrap();
            let markdown = data["markdown"].as_str().expect("the page's Markdown");
            let before: Value = serde_json::from_str(&before).unwrap();
            assert_eq!(
                markdown.matches("\n<details>\n").count(),
                tables_with_rows(before["markdown"].as_str().unwrap()),
                "{rel}: one details per table with rows"
            );
            data["markdown"] = Value::String(unfolded_mdx(markdown));
            assert!(
                data == before,
                "{rel}: without the details, the data without fold"
            );
            continue;
        }
        let is_focus = rel.ends_with(".mdx") && rel.contains("/focus/");
        if !is_focus {
            assert!(mine == before, "{rel}: no focus page, byte for byte");
            continue;
        }
        focus_pages += 1;
        assert_eq!(
            mine.lines().filter(|l| *l == "<details>").count(),
            tables_with_rows(&before),
            "{rel}: one closed details per table with rows"
        );
        assert!(!mine.contains("<details open"), "{rel}: closed");
        for title in ["Parts", "Links"] {
            let lines = mdx_section(&mine, title);
            let rows = mdx_rows(&lines);
            assert_eq!(
                rows,
                mdx_rows(&mdx_section(&before, title)),
                "{rel}: the rows of {title} are those without fold"
            );
            if rows.is_empty() {
                // A table without rows is written as without fold (D293).
                empty += 1;
                assert_eq!(
                    lines,
                    mdx_section(&before, title),
                    "{rel}: ## {title} without rows as without fold"
                );
                continue;
            }
            let summary = format!("<summary>{title} · {}</summary>", rows_word(rows.len()));
            assert_eq!(
                lines.first().copied(),
                Some(""),
                "{rel}: a blank line after ## {title}"
            );
            assert_eq!(
                lines.get(1..3),
                Some(&["<details>", summary.as_str()][..]),
                "{rel}: ## {title} opens its details with {summary}"
            );
            let close = lines.iter().position(|l| *l == "</details>");
            let last_row = lines.iter().rposition(|l| l.starts_with("| "));
            assert!(
                close.is_some() && last_row.is_some() && close > last_row,
                "{rel}: the table of {title} is inside its details"
            );
        }
        assert!(
            unfolded_mdx(&mine) == before,
            "{rel}: without the details, the page without fold"
        );
    }
    assert!(focus_pages >= 20, "{focus_pages} focus pages in the site");
    assert!(empty >= 1, "{empty} tables without rows: D293 is exercised");
}

/// The sections `## Parts` and `## Links` of `mdx` whose table has rows.
fn tables_with_rows(mdx: &str) -> usize {
    ["Parts", "Links"]
        .iter()
        .filter(|t| !mdx_rows(&mdx_section(mdx, t)).is_empty())
        .count()
}
