//! Focus pages in the layout `sides` (story:focus-sections, D223 to D230), on a manifest made in
//! scratch from the harbor fixture: its plan class with `focus: { sides: ... }`. Every focus page
//! of the class draws in `sides`, its middle box is the part's card, and it ends with a selector:
//! the regions of the document, then the parts of this part's region, each a link to a written
//! focus page. The words of the fixture are read from its pages, not written here.

use super::trust_with;
use super::{files, manifest_of, metaspec_with, packs, page_data, render_with, schema, scratch};
use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The fixture pack whose plan class contains parts in parts (`contain.in`).
fn pack() -> PathBuf {
    packs()
        .into_iter()
        .find(|dir| {
            let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
            let m: Value = serde_yaml_ng::from_str(&text).unwrap();
            m["documents"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["contain"]["in"].is_string() && c["views"].is_array())
        })
        .expect("a fixture pack with a class that contains parts")
}

/// The fixture manifest with `focus: { sides: <sides> }` on each `parts-links/1` class that
/// contains parts, written under `root`; the field its parts are contained by is returned too.
fn manifest(dir: &Path, root: &Path, sides: &dyn Fn(&str) -> Value) -> PathBuf {
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
    for class in m["documents"].as_array_mut().unwrap() {
        if class["shape"] == "parts-links/1"
            && let Some(inside) = class["contain"]["in"].as_str().map(String::from)
        {
            class["focus"] = serde_json::json!({ "sides": sides(&inside) });
        }
    }
    let path = root.join("sides.yaml");
    std::fs::write(&path, serde_yaml_ng::to_string(&m).unwrap()).unwrap();
    path
}

fn rendered(dir: &Path, manifest: &Path, root: &Path) -> PathBuf {
    let state = root.join("state");
    let out = root.join("pages");
    let trusted = trust_with(&state, dir, manifest);
    assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
    let run = render_with(&state, dir, manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    out
}

fn ids(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|x| x["id"].as_str().unwrap().to_string())
        .collect()
}

/// The hrefs inside the element of `html` that starts with `open`, up to its `</section>`.
fn hrefs_in(html: &str, open: &str) -> Vec<String> {
    let Some(at) = html.find(open) else {
        return Vec::new();
    };
    let end = at + html[at..].find("</section>").expect("the section ends");
    html[at..end]
        .split("href=\"")
        .skip(1)
        .map(|s| s[..s.find('"').unwrap()].to_string())
        .collect()
}

/// The path of `href` from the page file `from`, both relative to the output directory.
fn resolve(from: &str, href: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for seg in href.split('/') {
        match seg {
            ".." => {
                parts.pop();
            }
            "." => {}
            s => parts.push(s),
        }
    }
    parts.join("/")
}

#[test]
fn sides_render_draws_every_focus_page_of_the_class_in_sides_with_its_card() {
    let dir = pack();
    let root = scratch("sides-render");
    // Sections by the field that holds a part's container, and the same field on the card.
    let manifest = manifest(
        &dir,
        &root,
        &|inside| serde_json::json!({ "by": inside, "label": ["zz_no_such_field"], "card": [inside, "zz_absent"] }),
    );
    let text = std::fs::read_to_string(&manifest).unwrap();
    let m: Value = serde_yaml_ng::from_str(&text).unwrap();
    let inside = m["documents"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|c| c["focus"]["sides"]["by"].as_str().map(String::from))
        .unwrap();
    let out = rendered(&dir, &manifest, &root);
    let all = files(&out);
    let mut pages = 0;
    for rel in all.iter().filter(|f| f.contains("/focus/")) {
        let html = std::fs::read_to_string(out.join(rel)).unwrap();
        let data = page_data(&html);
        assert_eq!(
            schema("metaspec-document-1.schema.json", &data),
            Vec::<String>::new(),
            "{rel}"
        );
        let scene = &data["scenes"][0];
        if scene["view"]["layout"] != "sides" {
            continue;
        }
        pages += 1;
        assert_eq!(
            schema("metaspec-scene-1.schema.json", scene),
            Vec::<String>::new(),
            "{rel}"
        );
        // The graph of the page stays the neighbourhood: the part and its neighbours.
        let part = rel
            .rsplit('/')
            .next()
            .unwrap()
            .strip_suffix(".html")
            .unwrap();
        let near: BTreeSet<String> = ids(&data["graph"]["parts"]).into_iter().collect();
        assert!(near.contains(part), "{rel}");
        let callers: BTreeSet<String> = data["graph"]["links"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["to"] == part && l["from"] != part)
            .map(|l| l["from"].as_str().unwrap().to_string())
            .collect();
        let callees: BTreeSet<String> = data["graph"]["links"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["from"] == part && l["to"] != part)
            .map(|l| l["to"].as_str().unwrap().to_string())
            .collect();
        let on = |side: &str| -> BTreeSet<String> {
            scene["boxes"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|b| {
                    b["parent"]
                        .as_str()
                        .is_some_and(|p| p.starts_with(&format!("side:{side}:")))
                })
                .map(|b| b["id"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(on("callers"), callers, "{rel}: callers left");
        assert_eq!(on("callees"), callees, "{rel}: callees right");
        // One section per value of the field on a side, `other` for a part without it.
        let value_of = |id: &str| -> String {
            data["graph"]["parts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == id)
                .and_then(|p| p["fields"][&inside].as_str())
                .unwrap_or("other")
                .to_string()
        };
        for (side, near) in [("callers", &callers), ("callees", &callees)] {
            let want: BTreeSet<String> = near
                .iter()
                .map(|id| format!("side:{side}:{}", value_of(id)))
                .collect();
            let got: BTreeSet<String> = scene["boxes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b["id"].as_str().unwrap().to_string())
                .filter(|id| id.starts_with(&format!("side:{side}:")))
                .collect();
            assert_eq!(got, want, "{rel}: the sections of {side}");
        }
        let middle: Vec<&Value> = scene["boxes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|b| b["id"] == part && b["parent"].is_null())
            .collect();
        assert_eq!(middle.len(), 1, "{rel}: one middle box");
        let lines: Vec<&str> = middle[0]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l.as_str().unwrap())
            .collect();
        let held = data["graph"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == part)
            .unwrap()["fields"][&inside]
            .clone();
        let count = |n: usize, one: &str| {
            if n == 1 {
                format!("1 {one}")
            } else {
                format!("{n} {one}s")
            }
        };
        let mut want: Vec<String> = Vec::new();
        if let Some(holder) = held.as_str() {
            want.push(format!("{inside}: {holder}"));
        }
        want.push(count(callers.len(), "caller"));
        want.push(count(callees.len(), "callee"));
        assert_eq!(&lines[..want.len()], want, "{rel}: the card");
        for e in scene["edges"].as_array().unwrap() {
            assert_eq!(e["points"].as_array().unwrap().len(), 2, "{rel}: {e}");
            assert!(e["from"] == part || e["to"] == part, "{rel}: {e}");
        }
    }
    assert!(pages >= 10, "{pages} focus pages drawn in sides");
}

#[test]
fn sides_selector_links_the_regions_then_the_parts_of_the_region_and_none_dangles() {
    let dir = pack();
    let root = scratch("sides-selector");
    let manifest = manifest(&dir, &root, &|inside| serde_json::json!({ "by": inside }));
    let out = rendered(&dir, &manifest, &root);
    let all: BTreeSet<String> = files(&out).into_iter().collect();
    let mut links = 0;
    let mut members_seen = 0;
    for rel in all.iter().filter(|f| f.contains("/focus/")) {
        let html = std::fs::read_to_string(out.join(rel)).unwrap();
        let data = page_data(&html);
        if data["scenes"][0]["view"]["layout"] != "sides" {
            continue;
        }
        let doc_rel = format!("{}.html", rel.split("/focus/").next().unwrap());
        let doc = page_data(&std::fs::read_to_string(out.join(&doc_rel)).unwrap());
        let parts = doc["graph"]["parts"].as_array().unwrap();
        let part = rel
            .rsplit('/')
            .next()
            .unwrap()
            .strip_suffix(".html")
            .unwrap();
        let holds = |id: &str| parts.iter().any(|p| p["inside"] == id);
        let regions: Vec<String> = parts
            .iter()
            .map(|p| p["id"].as_str().unwrap().to_string())
            .filter(|id| holds(id))
            .collect();
        let me = parts.iter().find(|p| p["id"] == part).unwrap();
        let region = if holds(part) {
            Some(part.to_string())
        } else {
            me["inside"].as_str().map(String::from)
        };
        let members: Vec<String> = parts
            .iter()
            .filter(|p| region.as_deref().is_some_and(|r| p["inside"] == r))
            .map(|p| p["id"].as_str().unwrap().to_string())
            .collect();
        let selector = &data["selector"];
        assert_eq!(
            selector["regions"],
            serde_json::json!(regions),
            "{rel}: the regions of the document"
        );
        assert_eq!(
            selector["members"],
            serde_json::json!(members),
            "{rel}: the parts of the region"
        );
        let hrefs = hrefs_in(&html, "<section id=\"selector\"");
        let want: Vec<String> = regions
            .iter()
            .chain(&members)
            .map(|id| format!("{id}.html"))
            .collect();
        assert_eq!(hrefs, want, "{rel}: regions first, then the region's parts");
        for href in &hrefs {
            let target = resolve(rel, href);
            assert!(all.contains(&target), "{rel}: {href} is a written page");
        }
        assert!(
            html.rfind("<section id=\"selector\"") > html.rfind("<section id=\"links\""),
            "{rel}: the selector ends the page"
        );
        links += hrefs.len();
        members_seen += members.len();
    }
    assert!(links >= 10, "{links} selector links");
    assert!(members_seen >= 2, "{members_seen} region members listed");
}

#[test]
fn sides_docs_site_focus_page_holds_the_selector_with_links_to_written_pages() {
    let dir = pack();
    let root = scratch("sides-docs");
    let manifest = manifest(&dir, &root, &|inside| serde_json::json!({ "by": inside }));
    let state = root.join("state");
    let trusted = trust_with(&state, &dir, &manifest);
    assert_eq!(trusted.status.code(), Some(0), "{trusted:?}");
    let out = root.join("site");
    let mut spec = OsString::from(&manifest);
    spec.push("=");
    spec.push(&dir);
    let run = metaspec_with(
        &state,
        &[
            "docs".into(),
            "build".into(),
            "--pack".into(),
            spec,
            "--out".into(),
            out.clone().into(),
        ],
    );
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let all: BTreeSet<String> = files(&out).into_iter().collect();
    let mut checked = 0;
    for rel in all
        .iter()
        .filter(|f| f.contains("/focus/") && f.ends_with(".json"))
    {
        let page: Value =
            serde_json::from_str(&std::fs::read_to_string(out.join(rel)).unwrap()).unwrap();
        if page["data"]["scene-1"]["view"]["layout"] != "sides" {
            continue;
        }
        let markdown = page["markdown"].as_str().unwrap_or_default();
        let at = markdown
            .find("## Regions")
            .unwrap_or_else(|| panic!("{rel}: a selector"));
        for chunk in markdown[at..].split("](").skip(1) {
            let target = &chunk[..chunk.find(')').unwrap()];
            let page_rel = rel.strip_suffix(".json").unwrap();
            let file = format!(
                "{}.json",
                resolve(page_rel, target).trim_end_matches(".mdx")
            );
            assert!(all.contains(&file), "{rel}: {target} is a written page");
            checked += 1;
        }
    }
    assert!(checked >= 10, "{checked} selector links on the docs site");
}

#[test]
fn sides_static_focus_pages_with_groups_have_unique_html_ids_and_box_ids() {
    // D257: with `group_over: 1` and no `by` every holder of two or more neighbours on a side
    // groups them; group and section box ids stay unique over the scene, and the HTML ids of the
    // static page are unique. A part drawn on both sides (D225) is the one box id drawn twice.
    let dir = pack();
    let root = scratch("sides-ids");
    let manifest = manifest(&dir, &root, &|_| serde_json::json!({ "group_over": 1 }));
    let out = rendered(&dir, &manifest, &root);
    let (mut pages, mut groups) = (0, 0);
    for rel in files(&out).iter().filter(|f| f.contains("/focus/")) {
        let html = std::fs::read_to_string(out.join(rel)).unwrap();
        let mut seen = BTreeSet::new();
        for chunk in html.split(" id=\"").skip(1) {
            let id = &chunk[..chunk.find('"').unwrap()];
            assert!(seen.insert(id.to_string()), "{rel}: HTML id {id} twice");
        }
        let data = page_data(&html);
        let scene = &data["scenes"][0];
        if scene["view"]["layout"] != "sides" {
            continue;
        }
        pages += 1;
        let boxes = scene["boxes"].as_array().unwrap();
        let mut ids = BTreeSet::new();
        for b in boxes {
            let id = b["id"].as_str().unwrap();
            if ids.insert(id) {
                continue;
            }
            let parents: BTreeSet<&str> = boxes
                .iter()
                .filter(|x| x["id"] == id)
                .map(|x| {
                    x["parent"]
                        .as_str()
                        .unwrap_or("")
                        .split(':')
                        .nth(1)
                        .unwrap_or("")
                })
                .collect();
            assert!(
                b["members"].is_null() && parents.len() == 2,
                "{rel}: box id {id} twice, not a part on both sides"
            );
        }
        groups += boxes.iter().filter(|b| b["members"].is_array()).count();
    }
    assert!(
        pages > 0 && groups > 0,
        "{pages} pages in sides, {groups} group boxes"
    );
}
