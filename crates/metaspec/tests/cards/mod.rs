//! Cards on a page (story:region-overview, D232, D233): `render` of a scratch copy of the first
//! fixture pack whose first `parts-links/1` class gains a view of layout cards (`collapse:
//! all`, a summary field) after its views writes a cards scene: no edge and no badge, one card
//! per region with the summary of the region's part, and each card of a region or group a link
//! to the drill view drawn on the same page. No word of a pack is written here: the class's `in`
//! field and the region are read at run time from the fixture's manifest and documents. The
//! committed pages and site of the fixture packs stay byte for byte
//! (`render_of_a_trusted_fixture_pack_writes_the_committed_pages` and
//! `docs_build_of_both_trusted_fixture_packs_writes_the_committed_site`).

use super::{copy, files, manifest_of, packs, page_data, render_with, schema, scratch};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const SUMMARY: &str = "zz summary of the region";

/// A copy of the first fixture pack under `root/pack`, its derived manifest `root/cards.yaml`,
/// the class the manifest changed, the page stem of a document with a region, and the region.
fn derived(root: &Path) -> (PathBuf, PathBuf, String, String, String) {
    let fixture = packs().into_iter().next().expect("a fixture pack");
    let pack = root.join("pack");
    copy(&fixture, &pack);
    let text = std::fs::read_to_string(manifest_of(&fixture)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let classes = manifest["documents"].as_array_mut().unwrap();
    let class = classes
        .iter_mut()
        .find(|c| c["shape"] == "parts-links/1" && c["contain"]["in"].is_string())
        .expect("a parts-links/1 class with an in field");
    class["views"].as_array_mut().unwrap().push(json!({
        "id": "zz_cards",
        "title": "Cards",
        "layout": "cards",
        "collapse": "all",
        "cards": {"summary": "zz_note"},
    }));
    let inside = class["contain"]["in"].as_str().unwrap().to_string();
    let class_id = class["class"].as_str().unwrap().to_string();
    let pattern = class["paths"][0].as_str().unwrap().to_string();
    let path = root.join("cards.yaml");
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();

    // The first document of the class with a part that another part sits in: that part, an
    // outermost holder, gains the summary field.
    let dir = pattern.rsplit_once('/').map_or("", |(d, _)| d);
    for file in files(&pack.join(dir)) {
        if !file.ends_with(".yaml") || file.contains('/') {
            continue;
        }
        let at = pack.join(dir).join(&file);
        let mut doc: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&at).unwrap()).unwrap();
        let Some(parts) = doc["parts"].as_object() else {
            continue;
        };
        let holder = parts.iter().find_map(|(_, p)| {
            let h = p[&inside].as_str()?;
            let held = parts.get(h)?;
            // outermost: it sits in no part of the document
            held[&inside]
                .as_str()
                .is_none_or(|up| !parts.contains_key(up))
                .then(|| h.to_string())
        });
        let Some(region) = holder else { continue };
        doc["parts"][&region]["zz_note"] = json!(SUMMARY);
        std::fs::write(&at, serde_yaml_ng::to_string(&doc).unwrap()).unwrap();
        return (
            pack,
            path,
            class_id,
            file.trim_end_matches(".yaml").to_string(),
            region,
        );
    }
    panic!("no document of the class holds a region");
}

#[test]
fn overview_page_writes_cards_that_open_their_drill_views() {
    let root = scratch("cards-page");
    let (pack, manifest, class, stem, region) = derived(&root);
    let out = root.join("out");
    let run = render_with(&root.join("state"), &pack, &manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let page = out.join(&class).join(format!("{stem}.html"));
    let html = std::fs::read_to_string(&page).unwrap();
    let data = page_data(&html);
    let scenes = data["scenes"].as_array().unwrap();
    for s in scenes {
        assert_eq!(
            schema("metaspec-scene-1.schema.json", s),
            Vec::<String>::new()
        );
    }
    assert_ne!(
        scenes[0]["view"]["id"], "zz_cards",
        "the first view stays first"
    );
    let cards = scenes
        .iter()
        .find(|s| s["view"]["id"] == "zz_cards")
        .expect("a cards scene");
    assert_eq!(cards["view"]["layout"], "cards");
    assert_eq!(cards["edges"].as_array().map(Vec::len), Some(0));
    assert!(cards.get("badges").is_none(), "{}", cards["badges"]);
    let boxes = cards["boxes"].as_array().unwrap();
    let card = boxes
        .iter()
        .find(|b| b["id"] == region.as_str())
        .unwrap_or_else(|| panic!("no card of {region}"));
    assert_eq!(card["collapsed"]["summary"], SUMMARY, "{card}");
    assert!(
        card["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l == SUMMARY),
        "{card}"
    );
    let mut opened = 0;
    for b in boxes.iter().filter(|b| b.get("collapsed").is_some()) {
        let drill = b["collapsed"]["view"].as_str().unwrap();
        let drawn = scenes
            .iter()
            .find(|s| s["view"]["id"] == drill)
            .unwrap_or_else(|| panic!("the page draws {drill}"));
        assert_eq!(drawn["view"]["layout"], "rows", "{drill}");
        assert!(
            html.contains(&format!("href=\"#view-{drill}\"")),
            "the card of {} links #view-{drill}",
            b["id"]
        );
        opened += 1;
    }
    assert!(opened >= 1);
    assert!(html.contains("Layout cards"), "the page names the layout");
    let bands = cards["rows"].as_array().unwrap().len();
    assert!(
        html.contains(&format!("{} cards in {bands} bands, no edges", boxes.len())),
        "the drawing's description counts its cards and bands"
    );
}
