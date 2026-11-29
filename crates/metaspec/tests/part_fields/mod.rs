//! Part fields drawn (story:part-structured-fields, D200, D201): each link the reader adds for a
//! class's `refs` is an edge marked as added in the document's first scene and brings its far
//! end onto the holder's focus page; each table of a `parts-links/1` class is on the focus page
//! of every part whose field `at` holds a non-empty list of records, one row per record, and
//! nowhere else. No word of a pack is written here: classes, fields and titles are read from
//! the fixture manifests.

use super::metaspec_with;
use super::{files, manifest_of, packs, page_data, render_with, schema, scratch, trust_with};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The classes of a fixture manifest, as JSON.
fn classes(dir: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    manifest["documents"].as_array().unwrap().clone()
}

/// Every fixture pack rendered with its tool trusted, under `root/<pack>`.
fn rendered(root: &Path) -> Vec<(PathBuf, PathBuf)> {
    packs()
        .into_iter()
        .map(|dir| {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            let state = root.join(format!("{name}-state"));
            let out = root.join(&name);
            let trusted = trust_with(&state, &dir, &manifest_of(&dir));
            assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
            let run = render_with(&state, &dir, &manifest_of(&dir), &out, &[]);
            assert_eq!(run.status.code(), Some(0), "{run:?}");
            (dir, out)
        })
        .collect()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The part a focus page is about, from its heading.
fn focus_part(html: &str) -> String {
    let start = "<h1>Focus on <code>";
    let from = html.find(start).expect("a focus heading") + start.len();
    let to = from + html[from..].find("</code>").unwrap();
    html[from..to].to_string()
}

/// A focus page: its part, its data and its HTML.
type FocusPage = (String, Value, String);

/// The document pages of one class of a render, `<class>/<stem>.html`, and for each its focus
/// pages by part.
fn class_pages(out: &Path, class: &str) -> Vec<(Value, Vec<FocusPage>)> {
    let mut pages = Vec::new();
    for file in files(&out.join(class)) {
        if file.contains('/') || !file.ends_with(".html") {
            continue;
        }
        let doc = page_data(&read(&out.join(class).join(&file)));
        let stem = file.trim_end_matches(".html");
        let focus: Vec<FocusPage> = files(&out.join(class).join(stem).join("focus"))
            .into_iter()
            .map(|f| {
                let html = read(&out.join(class).join(stem).join("focus").join(&f));
                (focus_part(&html), page_data(&html), html)
            })
            .collect();
        pages.push((doc, focus));
    }
    pages
}

#[test]
fn part_fields_render_draws_each_added_link_and_brings_its_end_onto_the_holders_focus_page() {
    let root = scratch("part-fields-links");
    let mut added = 0;
    let mut neighbours = 0;
    let mut ghosts = 0;
    for (dir, out) in rendered(&root) {
        for class in classes(&dir) {
            if class["shape"] != "parts-links/1" {
                continue;
            }
            let refs: Vec<String> = class["refs"]
                .as_array()
                .map(|r| {
                    r.iter()
                        .map(|x| x["field"].as_str().unwrap().to_string())
                        .collect()
                })
                .unwrap_or_default();
            for (doc, focus) in class_pages(&out, class["class"].as_str().unwrap()) {
                let parts: Vec<&str> = doc["graph"]["parts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| p["id"].as_str().unwrap())
                    .collect();
                for link in doc["graph"]["links"].as_array().unwrap() {
                    let Some(by) = link["added_by"].as_str() else {
                        continue;
                    };
                    assert!(refs.iter().any(|r| r == by), "{by} is a ref of the class");
                    added += 1;
                    let id = link["id"].as_str().unwrap();
                    let edge = doc["scenes"][0]["edges"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|e| e["id"] == id)
                        .unwrap_or_else(|| panic!("{id} is an edge of the first scene"));
                    assert_eq!(edge["added_by"], link["added_by"], "{id}");
                    let from = link["from"].as_str().unwrap();
                    let to = link["to"].as_str().unwrap();
                    let (_, page, _) = focus
                        .iter()
                        .find(|(p, _, _)| p == from)
                        .unwrap_or_else(|| panic!("a focus page of {from}"));
                    let near: Vec<&str> = page["graph"]["parts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|p| p["id"].as_str().unwrap())
                        .collect();
                    // A focus page holds the links among its parts: a link to a ghost end is
                    // drawn on the document's page only, as a link of `links` is.
                    let on_focus = page["graph"]["links"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|l| l["id"] == id);
                    assert_eq!(
                        on_focus,
                        parts.contains(&to),
                        "{id} on the focus page of {from}"
                    );
                    if parts.contains(&to) && to != from {
                        assert!(near.contains(&to), "{to} on the focus page of {from}");
                        neighbours += 1;
                    } else if !parts.contains(&to) {
                        ghosts += 1;
                    }
                }
                if refs.is_empty() {
                    assert!(
                        doc["graph"]["links"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .all(|l| l.get("added_by").is_none()),
                        "a class without refs adds no link"
                    );
                }
            }
        }
    }
    assert!(
        added >= 3 && neighbours >= 2 && ghosts >= 1,
        "{added} added, {neighbours} brought a part, {ghosts} to a ghost"
    );
}

/// The rows a table of a class wants on the focus page of a part: its field `at` as a
/// non-empty list of records, or none.
fn wanted_rows(part: &Value, at: &str) -> Option<usize> {
    let items = part["fields"].get(at)?.as_array()?;
    (!items.is_empty() && items.iter().all(Value::is_object)).then_some(items.len())
}

#[test]
fn part_fields_render_writes_each_table_on_the_focus_page_of_a_part_with_records_only() {
    let root = scratch("part-fields-tables");
    let mut tables = 0;
    let mut without = 0;
    for (dir, out) in rendered(&root) {
        for class in classes(&dir) {
            if class["shape"] != "parts-links/1" {
                continue;
            }
            let declared = class["tables"].as_array().cloned().unwrap_or_default();
            for (doc, focus) in class_pages(&out, class["class"].as_str().unwrap()) {
                assert_eq!(doc.get("tables"), None, "the document page holds no table");
                assert_eq!(
                    schema("metaspec-document-1.schema.json", &doc),
                    Vec::<String>::new()
                );
                for (part, page, html) in &focus {
                    assert_eq!(
                        schema("metaspec-document-1.schema.json", page),
                        Vec::<String>::new(),
                        "{part}"
                    );
                    let holder = doc["graph"]["parts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["id"] == part.as_str())
                        .unwrap();
                    let want: Vec<(String, usize)> = declared
                        .iter()
                        .filter_map(|t| {
                            let n = wanted_rows(holder, t["at"].as_str().unwrap())?;
                            Some((t["title"].as_str().unwrap().to_string(), n))
                        })
                        .collect();
                    let got: Vec<(String, usize)> = page
                        .get("tables")
                        .and_then(Value::as_array)
                        .map(|ts| {
                            ts.iter()
                                .map(|t| {
                                    (
                                        t["title"].as_str().unwrap().to_string(),
                                        t["rows"].as_array().unwrap().len(),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    assert_eq!(got, want, "{part}");
                    for (title, _) in &want {
                        assert!(
                            html.contains(&format!(">{title}</h2>")),
                            "{part}: {title} drawn"
                        );
                    }
                    if want.is_empty() {
                        assert_eq!(page.get("tables"), None, "{part}: no key without a table");
                        without += 1;
                    }
                    tables += want.len();
                }
            }
        }
    }
    assert!(
        tables >= 2 && without >= 2,
        "{tables} tables, {without} pages without"
    );
}

#[test]
fn part_fields_docs_site_puts_each_table_on_the_focus_page_of_a_part_with_records() {
    let root = scratch("part-fields-site");
    let state = root.join("state");
    let out = root.join("site");
    let mut args: Vec<OsString> = vec!["docs".into(), "build".into()];
    for dir in packs() {
        let trusted = trust_with(&state, &dir, &manifest_of(&dir));
        assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
        let mut spec = OsString::from(manifest_of(&dir));
        spec.push("=");
        spec.push(&dir);
        args.push("--pack".into());
        args.push(spec);
    }
    args.push("--out".into());
    args.push(out.clone().into());
    let run = metaspec_with(&state, &args);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let mut tables = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        for class in classes(&dir) {
            if class["shape"] != "parts-links/1" {
                continue;
            }
            let declared = class["tables"].as_array().cloned().unwrap_or_default();
            let pages = out
                .join(&name)
                .join("pages")
                .join(class["class"].as_str().unwrap());
            for file in files(&pages) {
                if !file.contains("/focus/") {
                    if file.ends_with(".json") && !file.ends_with("index.json") {
                        let page: Value = serde_json::from_str(&read(&pages.join(&file))).unwrap();
                        assert_eq!(
                            page["data"].get("tables"),
                            None,
                            "{file}: no table on a document page"
                        );
                    }
                    continue;
                }
                let page: Value = serde_json::from_str(&read(&pages.join(&file))).unwrap();
                let got = page["data"]
                    .get("tables")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let markdown = page["markdown"].as_str().unwrap();
                for (n, t) in got.iter().enumerate() {
                    let title = t["title"].as_str().unwrap();
                    assert!(
                        declared.iter().any(|d| d["title"] == title),
                        "{file}: {title}"
                    );
                    assert!(
                        !t["rows"].as_array().unwrap().is_empty(),
                        "{file}: {title} has rows"
                    );
                    assert!(
                        markdown.contains(&format!("<RecordTable data={{page.data.tables[{n}]}}")),
                        "{file}: {title} drawn"
                    );
                    tables += 1;
                }
                if got.is_empty() {
                    assert!(!markdown.contains("RecordTable"), "{file}");
                }
            }
        }
    }
    assert!(tables >= 2, "{tables} tables on focus pages");
}

/// The docs site of every fixture pack with its tool trusted, under `root/site`.
fn built_site(root: &Path) -> PathBuf {
    let state = root.join("state");
    let out = root.join("site");
    let mut args: Vec<OsString> = vec!["docs".into(), "build".into()];
    for dir in packs() {
        let trusted = trust_with(&state, &dir, &manifest_of(&dir));
        assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
        let mut spec = OsString::from(manifest_of(&dir));
        spec.push("=");
        spec.push(&dir);
        args.push("--pack".into());
        args.push(spec);
    }
    args.push("--out".into());
    args.push(out.clone().into());
    let run = metaspec_with(&state, &args);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    out
}

/// D215: the links column of a drawn class's index on the docs site counts the links each
/// document writes in `links`, as the acceptance compares them (D202), not the links its
/// class's refs add.
#[test]
fn part_fields_docs_class_index_counts_the_links_the_document_writes() {
    let out = built_site(&scratch("part-fields-index"));
    let mut rows = 0;
    let mut with_added = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        for class in classes(&dir) {
            if class["shape"] != "parts-links/1" {
                continue;
            }
            let has_refs = class["refs"].as_array().is_some_and(|r| !r.is_empty());
            let pages = out
                .join(&name)
                .join("pages")
                .join(class["class"].as_str().unwrap());
            let index: Value = serde_json::from_str(&read(&pages.join("index.json"))).unwrap();
            for line in index["markdown"].as_str().unwrap().lines() {
                let Some(rest) = line.strip_prefix("| [") else {
                    continue;
                };
                let stem = rest
                    .split("](./")
                    .nth(1)
                    .and_then(|r| r.split(".mdx)").next())
                    .unwrap();
                let cells: Vec<&str> = line.split(" | ").collect();
                let shown: usize = cells[2].trim().parse().unwrap();
                let page: Value =
                    serde_json::from_str(&read(&pages.join(format!("{stem}.json")))).unwrap();
                let source = page["front_matter"]["source"].as_str().unwrap();
                let doc: Value = serde_yaml_ng::from_str(&read(&dir.join(source))).unwrap();
                let own = doc["links"].as_array().map_or(0, Vec::len);
                assert_eq!(shown, own, "{name} {stem}: the links the document writes");
                rows += 1;
                if has_refs {
                    with_added += 1;
                }
            }
        }
    }
    assert!(
        rows >= 3 && with_added >= 1,
        "{rows} rows, {with_added} of a class with refs"
    );
}

/// The text of a mapping in a table cell, as the Fields column of the docs site writes it
/// (`key value, key value`), for a mapping of texts and numbers.
fn pairs(map: &serde_json::Map<String, Value>) -> String {
    map.iter()
        .map(|(k, v)| match v {
            Value::String(s) => format!("{k} {s}"),
            other => format!("{k} {other}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// D216: a record's mapping in a column of a focus-page table is a cell of `key value` pairs,
/// not JSON, on the rendered page and on the docs site.
#[test]
fn part_fields_a_mapping_cell_of_a_focus_table_is_written_as_pairs() {
    let root = scratch("part-fields-mapping");
    let site = built_site(&root);
    let mut mappings = 0;
    for (dir, out) in rendered(&root) {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        for class in classes(&dir) {
            if class["shape"] != "parts-links/1" {
                continue;
            }
            let class_id = class["class"].as_str().unwrap();
            for (doc, focus) in class_pages(&out, class_id) {
                for (part, page, html) in &focus {
                    let Some(tables) = page.get("tables").and_then(Value::as_array) else {
                        continue;
                    };
                    let holder = doc["graph"]["parts"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["id"] == part.as_str())
                        .unwrap();
                    for t in tables {
                        let columns: Vec<&str> = t["columns"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|c| c.as_str().unwrap())
                            .collect();
                        let records = holder["fields"][t["at"].as_str().unwrap()]
                            .as_array()
                            .unwrap();
                        for (record, row) in records.iter().zip(t["rows"].as_array().unwrap()) {
                            for (c, cell) in columns.iter().zip(row.as_array().unwrap()) {
                                let Some(map) = record[*c].as_object() else {
                                    continue;
                                };
                                let want = pairs(map);
                                assert_eq!(cell.as_str().unwrap(), want, "{part} {c}");
                                assert!(
                                    html.contains(&format!("<td>{want}</td>")),
                                    "{part} {c}: drawn as {want}"
                                );
                                // The docs site carries the same rows.
                                let stem = doc["page"]
                                    .as_str()
                                    .unwrap()
                                    .rsplit('/')
                                    .next()
                                    .unwrap()
                                    .trim_end_matches(".html");
                                let on_site = files(
                                    &site
                                        .join(&name)
                                        .join("pages")
                                        .join(class_id)
                                        .join(stem)
                                        .join("focus"),
                                )
                                .into_iter()
                                .map(|f| {
                                    read(
                                        &site
                                            .join(&name)
                                            .join("pages")
                                            .join(class_id)
                                            .join(stem)
                                            .join("focus")
                                            .join(f),
                                    )
                                })
                                .any(|text| text.contains(&format!("\"{want}\"")));
                                assert!(on_site, "{part} {c}: {want} on the docs site");
                                mappings += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        mappings >= 1,
        "a fixture record holds a mapping in a table column"
    );
}
