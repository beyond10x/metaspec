//! Adversary cases of story:document-links (D327 to D330). A class's link is one link per
//! document, drawn on the document's page and beside the document in the index. When its `href`
//! is relative, the two anchors must lead to the same place, whatever page draws them.

use super::{files, manifest_of, packs, page_data, render_with, scratch};

/// The `href` of every anchor with `rel="noopener"` in `html`, with its title, in order.
fn anchors(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in html.split("<a href=\"").skip(1) {
        let (href, rest) = part.split_once('"').unwrap();
        if let Some(rest) = rest.strip_prefix(" rel=\"noopener\">") {
            let title = rest.split("</a>").next().unwrap();
            out.push((href.replace("&amp;", "&"), title.to_string()));
        }
    }
    out
}

/// `href` resolved against the page file `from` (relative to the output directory), as a browser
/// resolves a relative reference: the directory of `from`, then each segment, `..` taking one
/// away (kept as `..` above the output directory). An absolute URL is itself.
fn resolve(from: &str, href: &str) -> String {
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return href.to_string();
    }
    let path = href.split(['?', '#']).next().unwrap();
    let mut out: Vec<String> = if path.starts_with('/') {
        Vec::new()
    } else {
        let mut dir: Vec<String> = from.split('/').map(String::from).collect();
        dir.pop();
        dir
    };
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|s| s != "..") {
                    out.pop();
                } else {
                    out.push(String::from(".."));
                }
            }
            s => out.push(s.to_string()),
        }
    }
    out.join("/")
}

/// Copies the directory `from` into `to`, file by file.
fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            copy_dir(&path, &to.join(entry.file_name()));
        } else {
            std::fs::copy(&path, to.join(entry.file_name())).unwrap();
        }
    }
}

/// D327 (story body): "In a class's `href`, `{document}` stands for the document's id as its page
/// path names it". A document whose file is `index.yaml` is drawn on the page `<class>/index-2`
/// (the name `index` is the class index's), and one whose file name holds a character other than
/// `A-Z a-z 0-9 - _` on a page with that character as `-`: the link names the page's id.
#[test]
fn document_stands_for_the_id_the_page_path_names() {
    let dir = packs()
        .into_iter()
        .find(|d| {
            std::fs::read_to_string(manifest_of(d))
                .unwrap()
                .contains("{document}")
        })
        .expect("a fixture pack whose class links name {document}");
    let root = scratch("document-links-adversary-page-id");
    let pack = root.join("pack");
    copy_dir(&dir, &pack);
    let manifest = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let class_dir = manifest
        .lines()
        .find_map(|l| l.trim().strip_prefix("paths: [")?.split('/').next())
        .unwrap()
        .to_string();
    let first = std::fs::read_dir(pack.join(&class_dir))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "yaml"))
        .unwrap();
    std::fs::copy(&first, pack.join(&class_dir).join("index.yaml")).unwrap();
    std::fs::copy(&first, pack.join(&class_dir).join("v1.2.yaml")).unwrap();
    let out = root.join("pages");
    let run = render_with(&root.join("state"), &pack, &manifest_of(&dir), &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let mut checked = 0;
    for rel in files(&out) {
        if !rel.ends_with(".html") || rel == "index.html" || rel.contains("/focus/") {
            continue;
        }
        let html = std::fs::read_to_string(out.join(&rel)).unwrap();
        let data = page_data(&html);
        let Some(links) = data.get("links").and_then(|l| l.as_array()) else {
            continue;
        };
        let id = rel.rsplit('/').next().unwrap().trim_end_matches(".html");
        let document = data["document"].as_str().unwrap();
        for l in links {
            let href = l["href"].as_str().unwrap();
            if !href.starts_with("https://example.org/survey/") {
                continue;
            }
            assert_eq!(
                href.trim_start_matches("https://example.org/survey/"),
                id,
                "{document}: drawn on {rel}, its link names {href:?}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 3, "checked {checked} links");
}

#[test]
fn a_class_link_in_the_index_row_leads_where_the_same_link_on_the_document_page_leads() {
    let mut compared = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("document-links-adversary-{name}"));
        let out = root.join("pages");
        let run = render_with(&root.join("state"), &dir, &manifest_of(&dir), &out, &[]);
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        let index = std::fs::read_to_string(out.join("index.html")).unwrap();
        for rel in files(&out) {
            if !rel.ends_with(".html") || rel == "index.html" || rel.contains("/focus/") {
                continue;
            }
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            if page_data(&html).get("links").is_none() {
                continue;
            }
            let head = html.split("</header>").next().unwrap();
            let row = index
                .lines()
                .find(|l| l.starts_with(&format!("<tr><td><a href=\"{rel}\">")))
                .unwrap_or_else(|| panic!("{name}: the index row of {rel}"));
            let on_page = anchors(head);
            let in_row = anchors(row);
            assert_eq!(on_page.len(), in_row.len(), "{name} {rel}");
            for ((page_href, title), (row_href, _)) in on_page.iter().zip(&in_row) {
                assert_eq!(
                    resolve("index.html", row_href),
                    resolve(&rel, page_href),
                    "{name}: the link {title:?} of {rel} leads to {:?} from the index \
                     (href {row_href:?}) and to {:?} from the document page (href {page_href:?})",
                    resolve("index.html", row_href),
                    resolve(&rel, page_href),
                );
                compared += 1;
            }
        }
    }
    assert!(compared > 0, "a fixture pack draws a class link");
}

/// D376 on the docs site: a class link in the cell of a document in the class's index leads where
/// the same link on the document's page leads, each resolved against its page's route (the
/// committed site, `site.json`'s `slug`).
#[test]
fn a_class_link_in_the_docs_site_index_leads_where_the_same_link_on_the_document_page_leads() {
    let site = super::committed_site();
    let mut compared = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let pack = site.join(&name);
        let index: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(pack.join("site.json")).unwrap())
                .unwrap();
        let slug = |id: &str| -> String {
            index["pages"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == id)
                .and_then(|p| p["slug"].as_str())
                .unwrap_or_else(|| panic!("{name}: the slug of {id}"))
                .trim_start_matches('/')
                .to_string()
        };
        let read = |id: &str| -> serde_json::Value {
            let file = pack.join("pages").join(format!("{id}.json"));
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
        };
        for p in index["pages"].as_array().unwrap() {
            if p["kind"] != "class" {
                continue;
            }
            let id = p["id"].as_str().unwrap();
            let class = read(id);
            let dir = id.trim_end_matches("index");
            for row in class["markdown"].as_str().unwrap().lines() {
                let Some(key) = row
                    .split("<PageLinks data={page.data[\"")
                    .nth(1)
                    .and_then(|r| r.split('"').next())
                else {
                    continue;
                };
                let target = row.split("](./").nth(1).unwrap().split(".mdx)").next();
                let doc_id = format!("{dir}{}", target.unwrap());
                let doc = read(&doc_id);
                let in_row = class["data"][key]["links"].as_array().unwrap();
                let on_page = doc["data"]["links"]["links"]
                    .as_array()
                    .unwrap_or_else(|| panic!("{name}: the links of {doc_id}"));
                assert_eq!(in_row.len(), on_page.len(), "{name} {doc_id}");
                for (r, d) in in_row.iter().zip(on_page) {
                    let (row_href, page_href) =
                        (r["href"].as_str().unwrap(), d["href"].as_str().unwrap());
                    assert_eq!(
                        resolve(&slug(id), row_href),
                        resolve(&slug(&doc_id), page_href),
                        "{name}: the link {} of {doc_id} leads elsewhere from the class index \
                         (href {row_href:?}) than from the document page (href {page_href:?})",
                        r["title"]
                    );
                    compared += 1;
                }
            }
        }
    }
    assert!(
        compared > 0,
        "a fixture pack draws a class link on the docs site"
    );
}
