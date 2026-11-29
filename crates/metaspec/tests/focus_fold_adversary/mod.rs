//! Adversary cases of story:focus-fold (D262), on manifests made in scratch from the fixture
//! manifests. They close what the cases of `focus_fold` leave open:
//!
//! - every case there folds every class of a pack alike, so a page that read the `fold` of
//!   another class (the first `parts-links/1` class, say) would pass; here one class folds and
//!   the other does not, on the static pages and on the docs site;
//! - the docs site is tested there with both tables only, so a docs page that folded both
//!   tables when one is named would pass; here each table alone;
//! - on the static page that case checks only that the summary comes before `<table>`, so a
//!   `<details>` closed right after its summary, the table below it and open, would pass; here
//!   the table is inside its details, from `<summary>` to `</details>`.

use super::{
    files, manifest_of, metaspec_with, packs, page_data, render_with, scratch, trust_with,
};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The names of the `parts-links/1` classes of the fixture manifest of `dir`.
fn graph_classes(dir: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    manifest["documents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["shape"] == "parts-links/1")
        .map(|c| c["class"].as_str().unwrap().to_string())
        .collect()
}

/// The fixture manifest of `dir` with `focus.fold = fold` on the `parts-links/1` classes that
/// `only` names (each of them when `None`), written under `root`.
fn manifest_with_fold(dir: &Path, root: &Path, fold: &[&str], only: Option<&str>) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    for class in manifest["documents"].as_array_mut().unwrap() {
        if class["shape"] != "parts-links/1" {
            continue;
        }
        if only.is_some_and(|o| class["class"] != o) {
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

/// Trusts the pack under `manifest` in `<root>/state`, renders it into `<root>/pages` and
/// builds its docs site into `<root>/site`.
fn pages_and_site(dir: &Path, manifest: &Path, root: &Path) -> (PathBuf, PathBuf) {
    let state = root.join("state");
    let pages = root.join("pages");
    let site = root.join("site");
    let trusted = trust_with(&state, dir, manifest);
    assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
    let run = render_with(&state, dir, manifest, &pages, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let args: Vec<OsString> = vec![
        "docs".into(),
        "build".into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        "--out".into(),
        site.clone().into(),
    ];
    let run = metaspec_with(&state, &args);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    (pages, site)
}

/// The class of a focus page at `rel`, `…/<class>/<document>/focus/<part>.<ext>`.
fn class_of(rel: &str) -> Option<&str> {
    let parts: Vec<&str> = rel.split('/').collect();
    let at = parts.iter().position(|p| *p == "focus")?;
    (at >= 2 && at + 1 < parts.len()).then(|| parts[at - 2])
}

/// `<n> row` or `<n> rows`.
fn rows_word(n: usize) -> String {
    if n == 1 {
        String::from("1 row")
    } else {
        format!("{n} rows")
    }
}

/// The section `<section id="<table>"` of `html`, up to and with its `</section>`.
fn section<'a>(html: &'a str, table: &str) -> &'a str {
    let open = format!("<section id=\"{table}\"");
    let at = html
        .find(&open)
        .unwrap_or_else(|| panic!("{open} on the page"));
    let end = at + html[at..].find("</section>").expect("the section ends") + "</section>".len();
    &html[at..end]
}

/// Whether `section` is the section of `table` (`title`) with its whole table inside one closed
/// `<details>` whose summary is `<title> · <rows>`: the heading, the details, the summary, the
/// table and its wrapper, `</details>`, `</section>`, in that order, nothing between.
fn table_inside_details(section: &str, table: &str, title: &str, rows: usize) -> bool {
    let head = format!(
        "<section id=\"{table}\" aria-labelledby=\"{table}-h\"><h2 id=\"{table}-h\">{title}</h2><details><summary>{title} · {}</summary><div class=\"table-wrap\"><table>",
        rows_word(rows)
    );
    section.starts_with(&head)
        && section.ends_with("</tbody></table></div></details></section>")
        && section.matches("<details").count() == 1
        && section.matches("</details>").count() == 1
}

/// The lines of `## <title>` in `mdx`, from the line after the heading to the next heading.
fn mdx_section<'a>(mdx: &'a str, title: &str) -> Vec<&'a str> {
    mdx.lines()
        .skip_while(|l| *l != format!("## {title}"))
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .collect()
}

/// The body rows of the Markdown table among `lines`, or none for `None.`.
fn mdx_rows(lines: &[&str]) -> usize {
    lines
        .iter()
        .filter(|l| l.starts_with("| "))
        .count()
        .saturating_sub(1)
}

/// Whether the docs section `lines` of `title` opens a closed details with the summary of its
/// rows right after the heading, and closes it after its last row (or after `None.`).
fn mdx_folded(lines: &[&str], title: &str) -> bool {
    let rows = mdx_rows(lines);
    let summary = format!("<summary>{title} · {}</summary>", rows_word(rows));
    let close = lines.iter().position(|l| *l == "</details>");
    let last = lines
        .iter()
        .rposition(|l| l.starts_with("| ") || *l == "None.");
    lines.get(..3) == Some(&["", "<details>", summary.as_str()][..])
        && close.is_some()
        && last.is_some()
        && close > last
        && lines.iter().filter(|l| l.starts_with("<details")).count() == 1
}

/// Whether the docs section `lines` holds no details at all.
fn mdx_open(lines: &[&str]) -> bool {
    !lines
        .iter()
        .any(|l| l.contains("<details") || l.contains("</details>") || l.contains("<summary>"))
}

/// A manifest with two `parts-links/1` classes, one with `fold: [parts, links]`: the focus pages
/// of that class fold both tables, on the static pages and on the docs site, and those of the
/// other class fold none. Then the other way round.
#[test]
fn focus_fold_adversary_fold_of_one_class_folds_only_the_pages_of_that_class() {
    let (dir, classes) = packs()
        .into_iter()
        .map(|d| {
            let c = graph_classes(&d);
            (d, c)
        })
        .find(|(_, c)| c.len() >= 2)
        .expect("a fixture pack with two parts-links/1 classes");
    for (n, folding) in classes.iter().enumerate() {
        let root = scratch(&format!("focus-fold-adversary-one-class-{n}"));
        let manifest = manifest_with_fold(&dir, &root, &["parts", "links"], Some(folding));
        let (pages, site) = pages_and_site(&dir, &manifest, &root);
        let mut seen = (0, 0);
        for (out, ext) in [(&pages, ".html"), (&site, ".mdx")] {
            for rel in files(out) {
                if !rel.ends_with(ext) {
                    continue;
                }
                let Some(class) = class_of(&rel) else {
                    continue;
                };
                assert!(classes.iter().any(|c| c == class), "{rel}: a graph class");
                let text = std::fs::read_to_string(out.join(&rel)).unwrap();
                // A table without rows is not folded (D293).
                let (details, with_rows) = if ext == ".html" {
                    let data = page_data(&text);
                    let with_rows = ["parts", "links"]
                        .iter()
                        .filter(|t| !data["graph"][**t].as_array().unwrap().is_empty())
                        .count();
                    (text.matches("<details>").count(), with_rows)
                } else {
                    let with_rows = ["Parts", "Links"]
                        .iter()
                        .filter(|t| mdx_rows(&mdx_section(&text, t)) > 0)
                        .count();
                    (
                        text.lines().filter(|l| *l == "<details>").count(),
                        with_rows,
                    )
                };
                if class == folding {
                    seen.0 += 1;
                    assert_eq!(
                        details, with_rows,
                        "{rel}: its class {class} folds both tables that have rows"
                    );
                } else {
                    seen.1 += 1;
                    assert_eq!(details, 0, "{rel}: its class {class} names no fold");
                }
            }
        }
        assert!(
            seen.0 >= 2 && seen.1 >= 2,
            "focus pages of both classes: {seen:?}"
        );
    }
}

/// On the docs site of every fixture pack, `fold: [links]` folds the table of links of each
/// focus page and leaves its table of parts open; `fold: [parts]` the other way round.
#[test]
fn focus_fold_adversary_docs_site_folds_only_the_table_it_names() {
    for (fold, folded, open) in [("links", "Links", "Parts"), ("parts", "Parts", "Links")] {
        let mut focus_pages = 0;
        for dir in packs() {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            let root = scratch(&format!("focus-fold-adversary-docs-{fold}-{name}"));
            let manifest = manifest_with_fold(&dir, &root, &[fold], None);
            let (_, site) = pages_and_site(&dir, &manifest, &root);
            for rel in files(&site) {
                if !(rel.ends_with(".mdx") && class_of(&rel).is_some()) {
                    continue;
                }
                focus_pages += 1;
                let mdx = std::fs::read_to_string(site.join(&rel)).unwrap();
                // A table without rows is not folded (D293).
                let has_rows = mdx_rows(&mdx_section(&mdx, folded)) > 0;
                if has_rows {
                    assert!(
                        mdx_folded(&mdx_section(&mdx, folded), folded),
                        "{rel}: fold [{fold}] folds {folded}:\n{mdx}"
                    );
                } else {
                    assert!(
                        mdx_open(&mdx_section(&mdx, folded)),
                        "{rel}: fold [{fold}] leaves {folded} without rows open:\n{mdx}"
                    );
                }
                assert!(
                    mdx_open(&mdx_section(&mdx, open)),
                    "{rel}: fold [{fold}] leaves {open} open:\n{mdx}"
                );
                assert_eq!(
                    mdx.lines().filter(|l| *l == "<details>").count(),
                    usize::from(has_rows),
                    "{rel}: one details when {folded} has rows"
                );
            }
        }
        assert!(
            focus_pages >= 20,
            "{focus_pages} docs focus pages, fold [{fold}]"
        );
    }
}

/// On every static focus page of every fixture pack with `fold: [parts, links]`, each table with
/// its wrapper is inside its one closed `<details>`, right after the summary that counts the
/// part's or link's entries of the page's data, and the details closes after the table. A page
/// whose details closes right after its summary is refused by the same check.
#[test]
fn focus_fold_adversary_static_table_is_inside_its_details_not_after_it() {
    let mut focus_pages = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("focus-fold-adversary-static-{name}"));
        let manifest = manifest_with_fold(&dir, &root, &["parts", "links"], None);
        let (pages, _) = pages_and_site(&dir, &manifest, &root);
        for rel in files(&pages) {
            if !(rel.ends_with(".html") && class_of(&rel).is_some()) {
                continue;
            }
            focus_pages += 1;
            let html = std::fs::read_to_string(pages.join(&rel)).unwrap();
            let data = page_data(&html);
            for (table, title) in [("parts", "Parts"), ("links", "Links")] {
                let rows = data["graph"][table].as_array().unwrap().len();
                let mine = section(&html, table);
                if rows == 0 {
                    // A table without rows is not folded (D293).
                    assert!(
                        !mine.contains("<details") && !mine.contains("</details>"),
                        "{rel}: the table of {table} without rows is not folded:\n{mine}"
                    );
                    continue;
                }
                assert!(
                    table_inside_details(mine, table, title, rows),
                    "{rel}: the table of {table} inside its details:\n{mine}"
                );
                // The same check refuses the details closed before its table.
                let summary_end = mine.find("</summary>").unwrap() + "</summary>".len();
                let shut = format!(
                    "{}</details>{}",
                    &mine[..summary_end],
                    mine[summary_end..].replacen("</details></section>", "</section>", 1)
                );
                assert!(
                    !table_inside_details(&shut, table, title, rows),
                    "{rel}: a details closed before the table of {table} is refused"
                );
            }
        }
    }
    assert!(focus_pages >= 20, "{focus_pages} static focus pages");
}
