//! Adversary cases for `view_collapse_one_region`: the warning says the view draws a document
//! as about one box, so it is given only where the view's drawing collapses. A view of layout
//! `lanes` ignores `collapse` (the schema: "it ignores `blocks`, `carries`, `where`, `hubs`,
//! `collapse`, `targets` and `cells`"; `metaspec-layout` drops it in `ViewSpec::from`). Invented
//! documents written into a scratch copy of each fixture pack whose first class contains by `in`.

use super::common::{copy_dir, load_changed, manifest_of, packs, scratch};
use metaspec_core::manifest::{Collapse, Every, Layout};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const CODE: &str = "view_collapse_one_region";

/// `zz_r` holding `inside` parts directly, and one part `zz_out` in no part: no root, and the
/// region holds `inside + 1` of `inside + 2` parts.
fn above(field: &str, inside: usize) -> Value {
    let mut parts = serde_json::Map::new();
    parts.insert("zz_r".into(), json!({ "block": "zz_kilo" }));
    for i in 0..inside {
        let mut part = json!({ "block": "zz_kilo" });
        part[field] = Value::from("zz_r");
        parts.insert(format!("zz_in{i}"), part);
    }
    parts.insert("zz_out".into(), json!({ "block": "zz_kilo" }));
    Value::Object(parts)
}

fn inside_field(fixture: &Path) -> Option<String> {
    let manifest = metaspec_core::pack::read_manifest(&manifest_of(fixture)).expect("the manifest");
    manifest.documents[0]
        .contain
        .as_ref()
        .and_then(|c| c.inside.clone())
}

/// A copy of the fixture pack with one more document of the first class; its path in the pack.
fn pack_with(tag: &str, name: &str, fixture: &Path, stem: &str, parts: Value) -> (PathBuf, String) {
    let manifest = metaspec_core::pack::read_manifest(&manifest_of(fixture)).expect("the manifest");
    let class = &manifest.documents[0];
    let dir = scratch(&format!("collapse-one-region-adv-{tag}-{name}")).join(name);
    copy_dir(fixture, &dir);
    let doc = json!({ class.name.as_str(): stem, "parts": parts, "links": [] });
    let path = class.paths[0].replace('*', stem);
    std::fs::write(dir.join(&path), doc.to_string()).unwrap();
    (dir, path)
}

/// The messages of the warning when the first view of the first class has `layout` and
/// `collapse: all`, and no selector.
fn warned(dir: &Path, layout: Layout) -> Vec<String> {
    let report = load_changed(dir, |m| {
        let view = m.documents[0].views.first_mut().expect("a view");
        view.layout = layout;
        view.blocks.clear();
        view.r#where = Default::default();
        view.hubs = None;
        view.wrap = None;
        view.targets = None;
        view.cells = None;
        view.cards = None;
        view.collapse = Some(Collapse::Every(Every::All));
    })
    .0;
    assert!(report.valid, "{:?}", report.errors);
    report
        .warnings
        .iter()
        .filter(|w| w.code == CODE)
        .map(|w| w.message.clone())
        .collect()
}

/// 11 of 12 parts in one region: a view of layout nested that collapses `all` draws the
/// document as about one box and is warned (the control); the same view of layout lanes
/// ignores `collapse`, draws no region box, and must not be told that it does.
#[test]
fn collapse_one_region_adv_a_lanes_view_draws_no_region_and_is_not_warned() {
    let mut tested = 0;
    for (name, fixture) in packs() {
        let Some(field) = inside_field(&fixture) else {
            continue;
        };
        let (dir, path) = pack_with("lanes", &name, &fixture, "zz-lanes", above(&field, 10));
        let nested = warned(&dir, Layout::Nested);
        assert!(
            nested.iter().any(|m| m.contains(&path)),
            "{name}: the control, a nested view, names {path}: {nested:?}"
        );
        let lanes = warned(&dir, Layout::Lanes);
        assert!(
            lanes.is_empty(),
            "{name}: a lanes view ignores collapse and draws no box of a region, yet {CODE} says it does: {lanes:?}"
        );
        tested += 1;
    }
    assert!(tested >= 1, "a fixture class contains by `in`");
}
