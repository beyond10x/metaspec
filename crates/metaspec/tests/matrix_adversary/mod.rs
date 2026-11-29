//! Adversarial cases of the static page of a view of layout `matrix`.

use super::{files, manifest_of, packs, render_with, scratch, trust_with};
use serde_json::Value;

/// The matrix CSS is in the head of a page with a matrix only: with the matrix views taken out
/// of a fixture manifest, no page carries it. Every document page of both fixture packs has a
/// matrix now, so no other case would see the CSS written on every page.
#[test]
fn matrix_adv_page_without_a_matrix_has_no_matrix_css() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
        let mut removed = 0;
        for class in manifest["documents"].as_array_mut().unwrap() {
            if let Some(views) = class.get_mut("views").and_then(Value::as_array_mut) {
                let before = views.len();
                views.retain(|v| v["layout"] != "matrix");
                removed += before - views.len();
            }
        }
        assert!(removed >= 1, "{name}: a matrix view to take out");
        let root = scratch(&format!("matrix-adv-css-{name}"));
        let changed = root.join(format!("{name}.yaml"));
        std::fs::write(&changed, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
        let state = root.join("state");
        let out = root.join("pages");
        let trusted = trust_with(&state, &dir, &changed);
        assert_eq!(trusted.status.code(), Some(0), "{name}: {trusted:?}");
        let run = render_with(&state, &dir, &changed, &out, &[]);
        assert_eq!(run.status.code(), Some(0), "{run:?}");
        let mut pages = 0;
        for rel in files(&out) {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            assert!(
                !html.contains(".matrix-wrap{") && !html.contains("table.matrix"),
                "{name}: {rel} carries the matrix CSS without a matrix"
            );
            pages += 1;
        }
        assert!(pages >= 2, "{name}: pages rendered");
    }
}
