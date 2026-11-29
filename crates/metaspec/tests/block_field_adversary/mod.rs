//! Adversarial cases of `blocks.field` on the page: `metaspec render` reads each document's
//! graph through the manifest's listed fields, not through `block` alone.

use super::{files, manifest_of, packs, page_data, render_with, scratch};
use serde_json::Value;

/// With `blocks.field: zz_field_a`, which no part of a fixture document writes, the page of
/// every document draws no part in a block, and a part's key `block` is one more field in the
/// graph the page carries.
#[test]
fn block_field_adv_page_reads_the_listed_field() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
        manifest["blocks"]["field"] = Value::from("zz_field_a");
        let root = scratch(&format!("block-field-adv-page-{name}"));
        let changed = root.join(format!("{name}.yaml"));
        std::fs::write(&changed, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
        let out = root.join("pages");
        let run = render_with(&root.join("state"), &dir, &changed, &out, &[]);
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        let (mut parts, mut with_block_field) = (0, 0);
        for rel in files(&out).iter().filter(|f| f.ends_with(".html")) {
            let html = std::fs::read_to_string(out.join(rel)).unwrap();
            if !html.contains("id=\"metaspec-data\"") {
                continue;
            }
            let data = page_data(&html);
            let Some(list) = data["graph"]["parts"].as_array() else {
                continue;
            };
            for part in list {
                parts += 1;
                assert!(
                    part.get("block").is_none(),
                    "{name}: {rel}: {} has a block: {part}",
                    part["id"]
                );
                if part["fields"]["block"].is_string() {
                    with_block_field += 1;
                }
            }
        }
        assert!(parts >= 1, "{name}: a part on a page");
        assert!(with_block_field >= 1, "{name}: a part with the field block");
    }
}
