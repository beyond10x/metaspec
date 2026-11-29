//! Band order, attacked (story:rows-band-order, D341): the layer name of the contract blocks is
//! a band word of `order`, as the layer names of the blocks are. No fixture pack has contract
//! blocks, so this test gives each a copy with invented ones in an invented layer. No test names
//! a word of a pack.

use super::common::{compiled, copy_dir, manifest_of, packs, scratch};
use metaspec_core::load_with;
use metaspec_core::manifest;
use serde_json::{Value, json};
use std::path::Path;

const DIR: &str = "zz_contracts";
const LAYER: &str = "zz_contract_layer";

fn manifest_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).expect("the manifest");
    serde_yaml_ng::from_str(&text).expect("the manifest is YAML")
}

/// A rows view `zz_v` of the first `parts-links/1` class with `order: [LAYER]`.
fn add_view(value: &mut Value) {
    let class = value["documents"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["shape"] == "parts-links/1")
        .expect("a class of drawn documents");
    let views = class
        .as_object_mut()
        .unwrap()
        .entry("views")
        .or_insert(json!([]));
    views
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "zz_v", "title": "V", "layout": "rows", "order": [LAYER] }));
}

fn unknown_band_of_view(report: &metaspec_core::Report) -> Vec<String> {
    report
        .warnings
        .iter()
        .filter(|w| w.code == "view_unknown_band" && w.subject.ends_with("/zz_v"))
        .map(|w| w.message.clone())
        .collect()
}

#[test]
fn band_order_takes_the_layer_name_of_the_contract_blocks() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("band-order-contracts-{name}")).join(&name);
        copy_dir(&dir, &copy);
        std::fs::create_dir_all(copy.join(DIR)).unwrap();
        std::fs::write(
            copy.join(DIR).join("zz_contract_one.yaml"),
            "summary: one\n",
        )
        .unwrap();
        let mut v = manifest_json(&manifest_of(&dir));
        add_view(&mut v);
        let (report, _) = load_with(&copy, manifest::parse(&v.to_string()).unwrap(), &compiled);
        assert_eq!(
            unknown_band_of_view(&report).len(),
            1,
            "{name}: the scenario: without contract blocks the word names no layer"
        );
        v["blocks"]["contracts"] = json!({ "path": DIR, "layer": { "number": 1, "name": LAYER } });
        let (report, pack) = load_with(&copy, manifest::parse(&v.to_string()).unwrap(), &compiled);
        assert!(pack.is_some(), "{name}: {:?}", report.errors);
        assert_eq!(
            unknown_band_of_view(&report),
            Vec::<String>::new(),
            "{name}: the layer of the contract blocks is a band word"
        );
    }
}
