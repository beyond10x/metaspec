//! Focus pages (story:focus-pages): per document one page per part with the part, every part one
//! link away in either direction, and the links among them, drawn in the layout of the
//! document's first view; each part on the document page links its focus page.

use super::{copy, files, manifest_of, packs, page_data, render_with, schema, scratch};
use super::{metaspec_with, trust_with};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// A fixture manifest with `edit` applied to each `parts-links/1` class, written under `root`.
fn manifest_with(dir: &Path, root: &Path, edit: &dyn Fn(&mut Value)) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    for class in manifest["documents"].as_array_mut().unwrap() {
        if class["shape"] == "parts-links/1" {
            edit(class);
        }
    }
    let path = root.join(format!("{name}.yaml"));
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    path
}

/// Trusts the pack's tool under `manifest` and renders it into `<root>/pages`.
fn rendered(dir: &Path, manifest: &Path, root: &Path) -> PathBuf {
    rendered_with_stdout(dir, manifest, root).0
}

/// [`rendered`] with what the run printed.
fn rendered_with_stdout(dir: &Path, manifest: &Path, root: &Path) -> (PathBuf, String) {
    let state = root.join("state");
    let out = root.join("pages");
    let trusted = trust_with(&state, dir, manifest);
    assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
    let run = render_with(&state, dir, manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    (out, String::from_utf8_lossy(&run.stdout).into_owned())
}

/// The document pages of a render: `<class>/<stem>.html`, beside index.html.
fn document_pages(out: &Path) -> Vec<String> {
    files(out)
        .into_iter()
        .filter(|f| f.ends_with(".html") && f.matches('/').count() == 1)
        .collect()
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|x| x["id"].as_str().unwrap().to_string())
        .collect()
}

/// The links of a graph: id, from, to.
fn links(graph: &Value) -> Vec<(String, Option<String>, Option<String>)> {
    graph["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["id"].as_str().unwrap().to_string(),
                l["from"].as_str().map(String::from),
                l["to"].as_str().map(String::from),
            )
        })
        .collect()
}

/// The part, every part one link away in either direction, and the links among them.
fn neighbourhood(graph: &Value, part: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let parts: BTreeSet<String> = ids(&graph["parts"]).into_iter().collect();
    let mut near = BTreeSet::from([part.to_string()]);
    for (_, from, to) in links(graph) {
        match (from.as_deref(), to.as_deref()) {
            (Some(f), Some(t)) if f == part && parts.contains(t) => {
                near.insert(t.to_string());
            }
            (Some(f), Some(t)) if t == part && parts.contains(f) => {
                near.insert(f.to_string());
            }
            _ => {}
        }
    }
    let among = links(graph)
        .into_iter()
        .filter(|(_, f, t)| {
            f.as_ref().is_some_and(|f| near.contains(f))
                && t.as_ref().is_some_and(|t| near.contains(t))
        })
        .map(|(id, _, _)| id)
        .collect();
    (near, among)
}

/// The number of links of the document with the part at one end.
fn links_of(graph: &Value, part: &str) -> usize {
    links(graph)
        .iter()
        .filter(|(_, f, t)| f.as_deref() == Some(part) || t.as_deref() == Some(part))
        .count()
}

/// The parts and links a scene draws: its boxes and edges, or a matrix's heads, cells and
/// listed links.
fn drawn(scene: &Value) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut parts = BTreeSet::new();
    let mut links = BTreeSet::new();
    if scene["matrix"].is_object() {
        let m = &scene["matrix"];
        for key in ["targets", "callers", "parts"] {
            parts.extend(ids(&m[key]));
        }
        for cell in m["cells"].as_array().unwrap() {
            for l in cell["links"].as_array().unwrap() {
                links.insert(l.as_str().unwrap().to_string());
            }
        }
        links.extend(ids(&m["links"]));
    } else {
        for b in scene["boxes"].as_array().unwrap() {
            assert_eq!(b["ghost"], false, "a focus scene draws no dashed box: {b}");
            parts.insert(b["id"].as_str().unwrap().to_string());
        }
        links.extend(ids(&scene["edges"]));
        if scene["badges"].is_array() {
            links.extend(ids(&scene["badges"]));
        }
    }
    (parts, links)
}

/// Every part id of the fixture documents is a plain file name, so its focus page is
/// `<id>.html`.
fn plain(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && id != "index"
}

/// The file name of a document page without its directory and extension.
fn stem(rel: &str) -> &str {
    rel.rsplit('/')
        .next()
        .unwrap()
        .strip_suffix(".html")
        .unwrap()
}

#[test]
fn focus_render_writes_one_focus_page_per_part() {
    let mut total = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("focus-per-part-{name}"));
        let (out, run) = rendered_with_stdout(&dir, &manifest_of(&dir), &root);
        let all: BTreeSet<String> = files(&out).into_iter().collect();
        let pages = document_pages(&out);
        assert!(!pages.is_empty(), "{name}: document pages");
        let mut focus_files = BTreeSet::new();
        for rel in &pages {
            let data = page_data(&std::fs::read_to_string(out.join(rel)).unwrap());
            let base = rel.strip_suffix(".html").unwrap();
            for id in ids(&data["graph"]["parts"]) {
                assert!(plain(&id), "{name} {rel}: {id} is a plain file name");
                let file = format!("{base}/focus/{id}.html");
                assert!(all.contains(&file), "{name}: {file} is written");
                focus_files.insert(file);
            }
        }
        let written: BTreeSet<String> = all
            .iter()
            .filter(|f| f.contains("/focus/"))
            .cloned()
            .collect();
        assert_eq!(
            written, focus_files,
            "{name}: one focus page per part, no other"
        );
        total += focus_files.len();
        assert!(
            run.contains(&format!(
                "render: {} page(s) for {} drawn document(s), {} focus page(s), and index.html",
                pages.len(),
                pages.len(),
                focus_files.len()
            )),
            "{name}: {run}"
        );
    }
    assert!(total >= 20, "{total} focus pages over the fixture packs");
}

#[test]
fn focus_page_holds_exactly_the_part_its_neighbours_and_the_links_among_them() {
    let mut checked = 0;
    let mut layouts = BTreeSet::new();
    let mut findings_shown = 0;
    let mut cases: Vec<(String, PathBuf, PathBuf)> = Vec::new();
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        cases.push((name.clone(), dir.clone(), manifest_of(&dir)));
        // The same pack with its views in reverse order: another first view, another layout.
        let root = scratch(&format!("focus-reversed-{name}"));
        let reversed = manifest_with(&dir, &root, &|class| {
            if let Some(views) = class.get_mut("views").and_then(Value::as_array_mut) {
                views.reverse();
            }
        });
        cases.push((format!("{name}-reversed"), dir, reversed));
    }
    for (name, dir, manifest) in cases {
        let root = scratch(&format!("focus-holds-{name}"));
        let out = rendered(&dir, &manifest, &root);
        for rel in document_pages(&out) {
            let doc = page_data(&std::fs::read_to_string(out.join(&rel)).unwrap());
            let first = doc["scenes"][0]["view"]["layout"]
                .as_str()
                .unwrap()
                .to_string();
            let base = rel.strip_suffix(".html").unwrap();
            for part in ids(&doc["graph"]["parts"]) {
                let file = format!("{base}/focus/{part}.html");
                let html = std::fs::read_to_string(out.join(&file)).unwrap();
                let data = page_data(&html);
                let place = format!("{name} {file}");
                assert_eq!(
                    schema("metaspec-document-1.schema.json", &data),
                    Vec::<String>::new(),
                    "{place}"
                );
                assert_eq!(
                    schema("metaspec-graph-1.schema.json", &data["graph"]),
                    Vec::<String>::new(),
                    "{place}"
                );
                let (near, among) = neighbourhood(&doc["graph"], &part);
                let got_parts: BTreeSet<String> =
                    ids(&data["graph"]["parts"]).into_iter().collect();
                let got_links: BTreeSet<String> =
                    ids(&data["graph"]["links"]).into_iter().collect();
                assert_eq!(got_parts, near, "{place}: the parts of its graph");
                assert_eq!(got_links, among, "{place}: the links of its graph");
                let scenes = data["scenes"].as_array().unwrap();
                assert_eq!(scenes.len(), 1, "{place}: one drawing");
                assert_eq!(
                    schema("metaspec-scene-1.schema.json", &scenes[0]),
                    Vec::<String>::new(),
                    "{place}"
                );
                assert_eq!(
                    scenes[0]["view"]["layout"], first,
                    "{place}: the layout of the first view"
                );
                let (boxes, edges) = drawn(&scenes[0]);
                assert_eq!(boxes, near, "{place}: the parts drawn");
                assert_eq!(edges, among, "{place}: the links drawn");
                layouts.insert(first.clone());
                // The findings about these parts and links, numbered as on the document page,
                // each drawn on the focus page; no other finding.
                let about = |subject: &str| {
                    subject
                        .strip_prefix("part:")
                        .is_some_and(|id| near.contains(id))
                        || subject
                            .strip_prefix("link:")
                            .is_some_and(|id| among.contains(id))
                };
                let want: Vec<(u64, String)> = doc["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|f| about(f["subject"].as_str().unwrap()))
                    .map(|f| {
                        (
                            f["n"].as_u64().unwrap(),
                            f["subject"].as_str().unwrap().to_string(),
                        )
                    })
                    .collect();
                let got: Vec<(u64, String)> = data["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| {
                        assert!(
                            !f["drawn_in"].as_array().unwrap().is_empty(),
                            "{place}: {f} is drawn"
                        );
                        (
                            f["n"].as_u64().unwrap(),
                            f["subject"].as_str().unwrap().to_string(),
                        )
                    })
                    .collect();
                assert_eq!(got, want, "{place}: the findings");
                findings_shown += got.len();
                checked += 1;
            }
        }
    }
    assert!(checked >= 40, "{checked} focus pages checked");
    assert!(
        layouts.len() >= 3,
        "the first views cover rows, nested and matrix: {layouts:?}"
    );
    assert!(
        findings_shown >= 2,
        "{findings_shown} findings on focus pages"
    );
}

#[test]
fn focus_each_part_on_the_document_page_links_its_focus_page() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("focus-links-{name}"));
        let out = rendered(&dir, &manifest_of(&dir), &root);
        for rel in document_pages(&out) {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            let data = page_data(&html);
            let parts = ids(&data["graph"]["parts"]);
            let s = stem(&rel);
            for part in &parts {
                let link = format!("<a href=\"{s}/focus/{part}.html\"><code>{part}</code></a>");
                assert!(html.contains(&link), "{name} {rel}: {link}");
                let base = rel.strip_suffix(".html").unwrap();
                let focus =
                    std::fs::read_to_string(out.join(format!("{base}/focus/{part}.html"))).unwrap();
                assert!(
                    focus.contains(&format!("<a href=\"../../{s}.html\">")),
                    "{name} {base}/focus/{part}.html links its document page"
                );
                assert!(
                    focus.contains("<a href=\"../../../index.html\">"),
                    "{name} {base}/focus/{part}.html links the index"
                );
                let (near, _) = neighbourhood(&data["graph"], part);
                for other in near {
                    let link = format!("<a href=\"{other}.html\"><code>{other}</code></a>");
                    assert!(
                        focus.contains(&link),
                        "{name} {base}/focus/{part}.html: {link}"
                    );
                }
            }
        }
    }
}

/// The page of a document with focus on, without the links to the focus pages.
/// The links are the part's id in the table, the box of the part in a drawing (`<a …><g …>…</g></a>`,
/// the box's `</g>` the first one followed by `</a>`), and the box's `focus` in the page's data.
/// A drawing left with no link is `role="img"` again, as one that never had any (D594).
fn without_focus_links(html: &str, s: &str, parts: &[String]) -> String {
    let out = without_focus_anchors(html, s, parts);
    let head = "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"scene\" ";
    let mut done = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(at) = rest.find(head) {
        let end = at + rest[at..].find("</svg>").expect("the end of the drawing");
        let drawing = &rest[at..end];
        let open = drawing.find('>').expect("the end of the svg tag");
        done.push_str(&rest[..at]);
        if drawing[open..].contains("<a ") {
            done.push_str(drawing);
        } else {
            done.push_str(&drawing[..open].replace(" role=\"group\" ", " role=\"img\" "));
            done.push_str(&drawing[open..]);
        }
        rest = &rest[end..];
    }
    done.push_str(rest);
    done
}

fn without_focus_anchors(html: &str, s: &str, parts: &[String]) -> String {
    let mut out = html.to_string();
    for part in parts {
        out = out.replace(
            &format!("<a href=\"{s}/focus/{part}.html\"><code>{part}</code></a>"),
            &format!("<code>{part}</code>"),
        );
        out = out.replace(&format!("\"focus\":\"{s}/focus/{part}.html\","), "");
        let open = format!("<a href=\"{s}/focus/{part}.html\"><g ");
        while let Some(at) = out.find(&open) {
            out.replace_range(at..at + open.len(), "<g ");
            let close = at + out[at..].find("</g></a>").expect("the end of the box");
            out.replace_range(close..close + "</g></a>".len(), "</g>");
        }
    }
    out
}

#[test]
fn focus_false_writes_none_and_the_pages_differ_by_the_links_only() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let on = rendered(
            &dir,
            &manifest_of(&dir),
            &scratch(&format!("focus-on-{name}")),
        );
        let root = scratch(&format!("focus-off-{name}"));
        let manifest = manifest_with(&dir, &root, &|class| {
            class["focus"] = Value::Bool(false);
        });
        let off = rendered(&dir, &manifest, &root);
        let off_files = files(&off);
        assert!(
            !off_files.iter().any(|f| f.contains("/focus/")),
            "{name}: focus: false writes no focus page: {off_files:?}"
        );
        let on_files: Vec<String> = files(&on)
            .into_iter()
            .filter(|f| !f.contains("/focus/"))
            .collect();
        assert_eq!(on_files, off_files, "{name}: the same other pages");
        for rel in &off_files {
            let a = std::fs::read_to_string(on.join(rel)).unwrap();
            let b = std::fs::read_to_string(off.join(rel)).unwrap();
            assert!(!b.contains("/focus/"), "{name} {rel}: no focus link");
            let parts = if rel.matches('/').count() == 1 {
                ids(&page_data(&b)["graph"]["parts"])
            } else {
                Vec::new()
            };
            if rel.matches('/').count() == 1 {
                assert_ne!(a, b, "{name} {rel}: focus on adds links");
            }
            assert!(
                without_focus_links(&a, stem(rel), &parts) == b,
                "{name} {rel}: the page with focus on is the page without, plus the links"
            );
        }
    }
}

#[test]
fn focus_min_links_writes_pages_for_parts_with_that_many_links_only() {
    let mut with = 0;
    let mut without = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("focus-min-links-{name}"));
        let manifest = manifest_with(&dir, &root, &|class| {
            class["focus"] = serde_json::json!({ "min_links": 2 });
        });
        let out = rendered(&dir, &manifest, &root);
        let all: BTreeSet<String> = files(&out).into_iter().collect();
        for rel in document_pages(&out) {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            let data = page_data(&html);
            let base = rel.strip_suffix(".html").unwrap();
            let s = stem(&rel);
            let paged: BTreeMap<String, bool> = ids(&data["graph"]["parts"])
                .into_iter()
                .map(|p| {
                    let n = links_of(&data["graph"], &p);
                    (p, n >= 2)
                })
                .collect();
            for (part, has) in &paged {
                let file = format!("{base}/focus/{part}.html");
                let link = format!("href=\"{s}/focus/{part}.html\"");
                assert_eq!(all.contains(&file), *has, "{name}: {file}");
                assert_eq!(html.contains(&link), *has, "{name} {rel}: {link}");
                if *has {
                    with += 1;
                    let focus = std::fs::read_to_string(out.join(&file)).unwrap();
                    let (near, _) = neighbourhood(&data["graph"], part);
                    for other in near {
                        assert_eq!(
                            focus.contains(&format!("href=\"{other}.html\"")),
                            paged[&other],
                            "{name} {file}: a neighbour is linked when it has a focus page"
                        );
                    }
                } else {
                    without += 1;
                }
            }
        }
        let extra: Vec<&String> = all
            .iter()
            .filter(|f| f.contains("/focus/"))
            .filter(|f| {
                let (doc, part) = f.split_once("/focus/").unwrap();
                !all.contains(&format!("{doc}.html")) || part.is_empty()
            })
            .collect();
        assert!(extra.is_empty(), "{name}: {extra:?}");
    }
    assert!(with >= 3 && without >= 3, "{with} with, {without} without");
}

/// `metaspec docs build --pack <manifest>=<dir> ... --out <out>` with the tools trusted.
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

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn focus_docs_site_writes_a_focus_page_per_part_linked_from_the_document_page() {
    let root = scratch("focus-docs-on");
    let both: Vec<(PathBuf, PathBuf)> = packs()
        .into_iter()
        .map(|d| {
            let m = manifest_of(&d);
            (d, m)
        })
        .collect();
    let out = site(&root, &both);
    let off_root = scratch("focus-docs-off");
    let off_packs: Vec<(PathBuf, PathBuf)> = packs()
        .into_iter()
        .map(|d| {
            let m = manifest_with(&d, &off_root, &|class| {
                class["focus"] = Value::Bool(false);
            });
            (d, m)
        })
        .collect();
    let off = site(&off_root, &off_packs);
    let mut focus_pages = 0;
    for (dir, _) in &both {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let pack = out.join(&name);
        let site_json = read_json(&pack.join("site.json"));
        let entries = site_json["pages"].as_array().unwrap();
        let sidebar = site_json["sidebar"].to_string();
        let mut want = BTreeSet::new();
        for entry in entries.iter().filter(|e| e["kind"] == "document") {
            let id = entry["id"].as_str().unwrap();
            let page = read_json(&pack.join(format!("pages/{id}.json")));
            let mdx = std::fs::read_to_string(pack.join(format!("docs/{id}.mdx"))).unwrap();
            let off_mdx =
                std::fs::read_to_string(off.join(&name).join(format!("docs/{id}.mdx"))).unwrap();
            let s = id.rsplit('/').next().unwrap();
            let mut stripped = mdx.clone();
            assert!(
                page["data"]["scene-1"].is_object(),
                "{name} {id}: a first scene"
            );
            let graph_parts: Vec<String> = mdx
                .lines()
                .skip_while(|l| *l != "## Parts")
                .skip(4)
                .take_while(|l| l.starts_with("| "))
                .map(|l| {
                    let cell = l.trim_start_matches("| ").split(" |").next().unwrap();
                    let code = cell.split('`').nth(1).unwrap();
                    code.to_string()
                })
                .collect();
            assert!(!graph_parts.is_empty(), "{name} {id}: parts listed");
            for part in &graph_parts {
                let link = format!("[`{part}`](./{s}/focus/{part}.mdx)");
                assert!(mdx.contains(&link), "{name} {id}: {link}");
                stripped = stripped.replace(&link, &format!("`{part}`"));
                let focus_id = format!("{id}/focus/{part}");
                assert!(
                    !sidebar.contains(&format!("\"{focus_id}\"")),
                    "{name}: {focus_id} stays out of the sidebar"
                );
                want.insert(focus_id);
            }
            assert!(
                stripped == off_mdx,
                "{name} {id}: the page with focus on is the page without, plus the links"
            );
        }
        let got: BTreeSet<String> = entries
            .iter()
            .filter(|e| e["kind"] == "focus")
            .map(|e| e["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(got, want, "{name}: one focus page per part");
        for id in &got {
            let page = read_json(&pack.join(format!("pages/{id}.json")));
            assert_eq!(
                schema("metaspec-page-1.schema.json", &page),
                Vec::<String>::new(),
                "{name} {id}"
            );
            let mdx = std::fs::read_to_string(pack.join(format!("docs/{id}.mdx"))).unwrap();
            assert!(
                mdx.contains("<GraphView data={page.data[\"scene-1\"]}"),
                "{name} {id}: draws its neighbourhood"
            );
            let doc = id.split("/focus/").next().unwrap();
            let s = doc.rsplit('/').next().unwrap();
            assert!(
                mdx.contains(&format!("(../../{s}.mdx)")),
                "{name} {id}: links its document page"
            );
            focus_pages += 1;
        }
        let off_site = read_json(&off.join(&name).join("site.json"));
        assert!(
            !off_site["pages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["kind"] == "focus"),
            "{name}: focus: false writes no focus page"
        );
    }
    assert!(focus_pages >= 20, "{focus_pages} focus pages in the site");
}

/// Part ids that make one file name, and the id `index`, still get a page each.
#[test]
fn focus_part_ids_that_share_a_file_name_get_pages_of_their_own() {
    // Any fixture pack: its first parts-links/1 class gets one more document, read untrusted.
    let dir = packs().into_iter().next().expect("a fixture pack");
    let root = scratch("focus-names");
    let pack = root.join("pack");
    copy(&dir, &pack);
    let class_dir = {
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
        let class = manifest["documents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["shape"] == "parts-links/1")
            .unwrap()
            .clone();
        let glob = class["paths"][0].as_str().unwrap().to_string();
        let name_key = class["name"].as_str().unwrap().to_string();
        (
            glob.split('/').next().unwrap().to_string(),
            name_key,
            class["class"].as_str().unwrap().to_string(),
        )
    };
    let (folder, key, class) = class_dir;
    std::fs::write(
        pack.join(&folder).join("zz_names.yaml"),
        format!(
            "{key}: zz_names\nparts:\n  \"zz a\": {{}}\n  \"zz-a\": {{}}\n  \"zz.a\": {{}}\n  index: {{}}\nlinks:\n  - {{ from: \"zz a\", to: \"zz-a\" }}\n  - {{ from: \"zz-a\", to: \"zz.a\" }}\n  - {{ from: index, to: \"zz a\" }}\n"
        ),
    )
    .unwrap();
    let out = root.join("pages");
    let run = render_with(&root.join("state"), &pack, &manifest_of(&dir), &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let rel = format!("{class}/zz_names.html");
    let html = std::fs::read_to_string(out.join(&rel)).unwrap();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let open = "<a href=\"zz_names/focus/";
    let mut rest = html.as_str();
    while let Some(at) = rest.find(open) {
        rest = &rest[at + open.len()..];
        let (file, after) = rest.split_once(".html\"><code>").unwrap();
        let (id, _) = after.split_once("</code>").unwrap();
        names.insert(id.to_string(), file.to_string());
    }
    let want: BTreeSet<String> = ["zz a", "zz-a", "zz.a", "index"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        names.keys().cloned().collect::<BTreeSet<_>>(),
        want,
        "every part linked"
    );
    let files_named: BTreeSet<&String> = names.values().collect();
    assert_eq!(files_named.len(), 4, "four files: {names:?}");
    for (id, file) in &names {
        assert!(
            file.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
            "{file}"
        );
        assert_ne!(file, "index", "{id}: no focus page is named index");
        let focus =
            std::fs::read_to_string(out.join(format!("{class}/zz_names/focus/{file}.html")))
                .unwrap();
        assert!(
            focus.contains(&format!("<h1>Focus on <code>{id}</code></h1>")),
            "{file}.html focuses {id}"
        );
    }
}
