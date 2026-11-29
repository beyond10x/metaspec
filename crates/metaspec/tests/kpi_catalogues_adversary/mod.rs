//! `metaspec docs build` of a pack whose manifest names two KPI catalogues
//! (`story:pack-kpi-catalogues`): the catalogue page lists the rows of both and names the first
//! path as its source. The pack is a scratch copy of a fixture pack whose last catalogue row is
//! moved to a second catalogue written in the copy. No word of a pack is written here.

use super::{files, manifest_of, metaspec_with, packs, scratch, trust_with};
use serde_json::{Value, json};
use std::ffi::OsString;

#[test]
fn kpi_catalogues_adversary_the_catalogue_page_of_two_catalogues_lists_the_rows_of_both() {
    let dir = packs().remove(0);
    let name = dir.file_name().unwrap().to_string_lossy().into_owned();
    let root = scratch("kpi-catalogues-adversary");
    let copy = root.join(&name);
    super::copy(&dir, &copy);
    let mut manifest: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap();
    let first = manifest["kpis"]["path"].as_str().unwrap().to_string();
    let file = copy.join(&first);
    let mut catalogue: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let rows = catalogue["kpis"].as_array_mut().unwrap();
    let ids: Vec<String> = rows
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    let moved = rows.pop().unwrap();
    let second = "kpis/second.yaml";
    std::fs::write(&file, serde_yaml_ng::to_string(&catalogue).unwrap()).unwrap();
    std::fs::write(
        copy.join(second),
        serde_yaml_ng::to_string(&json!({ "format": catalogue["format"], "kpis": [moved] }))
            .unwrap(),
    )
    .unwrap();
    manifest["kpis"]["path"] = json!([first, second]);
    let written = root.join("manifest.yaml");
    std::fs::write(&written, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();

    let state = scratch("kpi-catalogues-adversary-state");
    assert_eq!(trust_with(&state, &copy, &written).status.code(), Some(0));
    let out = root.join("site");
    let mut spec = OsString::from(&written);
    spec.push("=");
    spec.push(&copy);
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
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let pack = manifest["pack"].as_str().unwrap();
    let pages = out.join(pack).join("pages");
    let found: Vec<Value> = files(&pages)
        .into_iter()
        .map(|rel| {
            serde_json::from_str::<Value>(&std::fs::read_to_string(pages.join(rel)).unwrap())
                .unwrap()
        })
        .filter(|p| p["kind"] == "kpis")
        .collect();
    assert_eq!(found.len(), 1, "one catalogue page");
    let page = &found[0];
    assert_eq!(page["front_matter"]["source"], json!(first), "{page}");
    let listed: Vec<String> = page["data"]["catalogue"]["kpis"]
        .as_array()
        .unwrap_or_else(|| panic!("{page}"))
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(listed, ids, "the rows of both catalogues, in order");
}
