//! Lanes on a page (story:journey-lanes, D220, D222): `render` of a scratch copy of the first
//! fixture pack whose first `parts-links/1` class declares sequences and a lanes view first
//! writes a lanes scene whose part boxes open the parts' focus pages, while every focus page is
//! drawn in the first view that is not lanes. No word of a pack is written here: the trips are
//! made at run time from the links of a document of the copy, and the manifest is derived from
//! the fixture's. The committed pages and site of the fixture packs stay byte for byte
//! (`render_of_a_trusted_fixture_pack_writes_the_committed_pages` and
//! `docs_build_of_both_trusted_fixture_packs_writes_the_committed_site`).

use super::{copy, files, manifest_of, packs, page_data, render_with, schema, scratch};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// A copy of the first fixture pack under `root/pack`, its derived manifest `root/lanes.yaml`,
/// the class the manifest changed, and the page stem of the document that gained trips.
fn derived(root: &Path) -> (PathBuf, PathBuf, String, String) {
    let fixture = packs().into_iter().next().expect("a fixture pack");
    let pack = root.join("pack");
    copy(&fixture, &pack);
    let text = std::fs::read_to_string(manifest_of(&fixture)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let classes = manifest["documents"].as_array_mut().unwrap();
    let class = classes
        .iter_mut()
        .find(|c| c["shape"] == "parts-links/1")
        .expect("a parts-links/1 class");
    class["sequences"] =
        json!({"at": "trips", "name": "label", "start": "rider", "steps": "route"});
    let views = class["views"].as_array_mut().unwrap();
    views.insert(
        0,
        json!({"id": "zz_lanes", "title": "Trips", "layout": "lanes"}),
    );
    let name = class["name"].as_str().unwrap().to_string();
    let class_id = class["class"].as_str().unwrap().to_string();
    let pattern = class["paths"][0].as_str().unwrap().to_string();
    let path = root.join("lanes.yaml");
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();

    // The first document of the class (the glob's directory, the first file of it) gains two
    // trips: one along its first links, one that leaves its first link for a step it has not.
    let dir = pattern.rsplit_once('/').map_or("", |(d, _)| d);
    let file = files(&pack.join(dir))
        .into_iter()
        .find(|f| f.ends_with(".yaml") && !f.contains('/'))
        .expect("a document of the class");
    let at = pack.join(dir).join(&file);
    let mut doc: Value = serde_yaml_ng::from_str(&std::fs::read_to_string(&at).unwrap()).unwrap();
    let links: Vec<(String, String)> = doc["links"]
        .as_array()
        .expect("the document's links")
        .iter()
        .filter_map(|l| {
            Some((
                l["from"].as_str()?.to_string(),
                l["to"].as_str()?.to_string(),
            ))
        })
        .collect();
    assert!(links.len() >= 2, "{} has two links", at.display());
    let (from, to) = &links[0];
    doc["trips"] = json!([
        {"label": "t1", "rider": from, "route": links.iter().take(3).map(|(f, t)| format!("{f}->{t}")).collect::<Vec<_>>()},
        {"label": "t2", "rider": from, "route": [format!("{from}->{to}"), format!("{to}->zz_nowhere")]},
    ]);
    assert!(doc.get(&name).is_some(), "the document names itself");
    std::fs::write(&at, serde_yaml_ng::to_string(&doc).unwrap()).unwrap();
    (
        pack,
        path,
        class_id,
        file.trim_end_matches(".yaml").to_string(),
    )
}

#[test]
fn lane_page_writes_lanes_and_links_focus_pages_that_ignore_lanes() {
    let root = scratch("lane-page");
    let (pack, manifest, class, stem) = derived(&root);
    let out = root.join("out");
    let run = render_with(&root.join("state"), &pack, &manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let page = out.join(&class).join(format!("{stem}.html"));
    let data = page_data(&std::fs::read_to_string(&page).unwrap());
    assert_eq!(
        data["graph"]["sequences"].as_array().map(Vec::len),
        Some(2),
        "{}",
        data["graph"]
    );
    let scenes = data["scenes"].as_array().unwrap();
    assert_eq!(scenes[0]["view"]["id"], "zz_lanes");
    assert_eq!(scenes[0]["view"]["layout"], "lanes");
    for s in scenes {
        assert_eq!(
            schema("metaspec-scene-1.schema.json", s),
            Vec::<String>::new()
        );
    }
    let lanes = &scenes[0];
    let titles: Vec<&str> = lanes["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles.len(), 2, "{titles:?}");
    assert!(titles[0].starts_with("t1 · ") && titles[1].starts_with("t2 · "));
    let mut linked = 0;
    for b in lanes["boxes"].as_array().unwrap() {
        if b["ghost"] == true {
            assert!(b.get("focus").is_none(), "{b}");
            continue;
        }
        let focus = b["focus"].as_str().unwrap_or_else(|| panic!("{b}"));
        let target = page.parent().unwrap().join(focus);
        assert!(target.is_file(), "{}", target.display());
        let html = std::fs::read_to_string(&target).unwrap();
        let focus_data = page_data(&html);
        let layouts: Vec<&str> = focus_data["scenes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["view"]["layout"].as_str().unwrap())
            .collect();
        assert_eq!(layouts.len(), 1);
        assert_ne!(layouts[0], "lanes", "a focus page draws no lanes");
        assert_eq!(
            Some(layouts[0]),
            scenes[1]["view"]["layout"].as_str(),
            "the first view that is not lanes"
        );
        linked += 1;
    }
    assert!(linked >= 3, "{linked}");
    let html = std::fs::read_to_string(&page).unwrap();
    assert!(html.contains("Layout lanes"), "the page names the layout");
    assert!(
        html.contains("zz_nowhere"),
        "a step that names no link is shown"
    );
}

#[test]
fn lane_page_drops_a_lanes_view_of_a_document_without_sequences() {
    let root = scratch("lane-page-dropped");
    let (pack, manifest, class, stem) = derived(&root);
    let out = root.join("out");
    let run = render_with(&root.join("state"), &pack, &manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let mut others = 0;
    for file in files(&out.join(&class)) {
        if file.contains('/') || !file.ends_with(".html") || file == format!("{stem}.html") {
            continue;
        }
        let data = page_data(&std::fs::read_to_string(out.join(&class).join(&file)).unwrap());
        assert!(data["graph"].get("sequences").is_none(), "{file}");
        assert!(
            data["scenes"]
                .as_array()
                .unwrap()
                .iter()
                .all(|s| s["view"]["layout"] != "lanes"),
            "{file}"
        );
        others += 1;
    }
    assert!(others >= 1, "another document of the class");
}
