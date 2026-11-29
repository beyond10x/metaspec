//! Adversary cases of the cards view (story:region-overview) on a page: a class whose first
//! view is of layout cards. A focus page draws a part's neighbourhood "in the layout of the
//! document's first view" that is not lanes; a cards scene draws no link, so a focus page drawn
//! in it shows none of the links among the neighbours that its own text counts. No word of a
//! pack is written here: the class and its views are read at run time from the fixture's
//! manifest.

use super::{copy, manifest_of, packs, page_data, render_with, scratch};
use serde_json::{Value, json};

#[test]
fn overview_adv_focus_page_of_a_class_whose_first_view_is_cards_draws_its_links() {
    let root = scratch("cards-adv-focus");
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
    // The overview goes first: the view a reader sees when the page opens.
    class["views"].as_array_mut().unwrap().insert(
        0,
        json!({"id": "zz_cards", "title": "Cards", "layout": "cards", "collapse": "all"}),
    );
    let class_id = class["class"].as_str().unwrap().to_string();
    let path = root.join("cards.yaml");
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();

    let out = root.join("out");
    let run = render_with(&root.join("state"), &pack, &path, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");

    // Every focus page of the class: one with links among its parts draws them.
    let dir = out.join(&class_id);
    let mut checked = 0;
    let mut pages: Vec<std::path::PathBuf> = Vec::new();
    let mut stack = vec![dir.clone()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap().flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|e| e == "html") && p.parent() != Some(&dir) {
                pages.push(p);
            }
        }
    }
    pages.sort();
    let mut layouts: Vec<String> = Vec::new();
    for page in &pages {
        let data = page_data(&std::fs::read_to_string(page).unwrap());
        let links = data["graph"]["links"].as_array().map_or(0, Vec::len);
        let Some(scene) = data["scenes"].as_array().and_then(|s| s.first()) else {
            continue;
        };
        if links == 0 {
            continue;
        }
        layouts.push(scene["view"]["layout"].as_str().unwrap_or("").to_string());
        let edges = scene["edges"].as_array().map_or(0, Vec::len);
        let badges = scene["badges"].as_array().map_or(0, Vec::len);
        assert!(
            edges + badges > 0,
            "the focus page {} counts {links} link(s) among its parts and draws none: layout {}",
            page.display(),
            scene["view"]["layout"]
        );
        checked += 1;
    }
    assert!(checked >= 1, "a focus page with links: {pages:?}");
    assert!(
        layouts.iter().all(|l| l != "cards"),
        "a focus page draws no cards: {layouts:?}"
    );
}
