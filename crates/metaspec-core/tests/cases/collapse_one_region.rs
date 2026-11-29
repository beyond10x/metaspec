//! `view_collapse_one_region`: a view whose collapse draws a document as about one box. The
//! documents are invented and written into a copy of each fixture pack whose first class
//! contains by `in`; the warning names the documents in which one collapsed region (the region
//! and the parts inside it) holds more than 90 % of the shown parts.

use super::common::{codes, copy_dir, load_changed, manifest_of, packs, scratch};
use metaspec_core::manifest::{Collapse, Every};
use serde_json::{Value, json};
use std::path::PathBuf;

const CODE: &str = "view_collapse_one_region";

/// The parts of a document: `region` with `inside` parts in it (the first one directly, each
/// next one in the one before, so the chain has depth), and `outside` parts in no region.
fn parts(field: &str, region: &str, inside: usize, outside: usize) -> Value {
    let mut parts = serde_json::Map::new();
    parts.insert(region.into(), json!({ "block": "zz_kilo" }));
    let mut holder = region.to_string();
    for i in 0..inside {
        let id = format!("zz_in{i}");
        let mut part = json!({ "block": "zz_kilo" });
        // Half the parts sit in the region itself, the other half in the part before.
        part[field] = Value::from(if i % 2 == 0 {
            region.to_string()
        } else {
            holder.clone()
        });
        parts.insert(id.clone(), part);
        holder = id;
    }
    for i in 0..outside {
        parts.insert(format!("zz_out{i}"), json!({ "block": "zz_kilo" }));
    }
    Value::Object(parts)
}

/// `parts` with a part `zz_top` more that the part `zz_r` sits in: `zz_top` holds only `zz_r`.
fn under_top(field: &str, mut parts: Value) -> Value {
    parts["zz_r"][field] = Value::from("zz_top");
    parts["zz_top"] = json!({ "block": "zz_kilo" });
    parts
}

/// A copy of a fixture pack with the documents `(stem, parts)` more in the first class. Returns
/// the copy (under a scratch directory named by `tag`, one per test) and the path in the pack of
/// each document.
fn pack_with(
    tag: &str,
    name: &str,
    fixture: &std::path::Path,
    docs: &[(&str, Value)],
) -> (PathBuf, Vec<String>) {
    let manifest = metaspec_core::pack::read_manifest(&manifest_of(fixture)).expect("the manifest");
    let class = &manifest.documents[0];
    let dir = scratch(&format!("collapse-one-region-{tag}-{name}")).join(name);
    copy_dir(fixture, &dir);
    let mut paths = Vec::new();
    for (stem, parts) in docs {
        let doc = json!({ class.name.as_str(): stem, "parts": parts, "links": [] });
        let path = class.paths[0].replace('*', stem);
        std::fs::write(dir.join(&path), doc.to_string()).unwrap();
        paths.push(path);
    }
    (dir, paths)
}

/// The `in` field of the first class of a fixture pack, when it has one.
fn inside_field(fixture: &std::path::Path) -> Option<String> {
    let manifest = metaspec_core::pack::read_manifest(&manifest_of(fixture)).expect("the manifest");
    manifest.documents[0]
        .contain
        .as_ref()
        .and_then(|c| c.inside.clone())
}

/// The first view of the first class with `collapse` and no selector.
fn first_view_collapsing(
    dir: &std::path::Path,
    collapse: Option<Collapse>,
) -> metaspec_core::Report {
    load_changed(dir, |m| {
        let view = m.documents[0].views.first_mut().expect("a view");
        view.blocks.clear();
        view.r#where = Default::default();
        view.hubs = None;
        view.collapse = collapse;
    })
    .0
}

/// 9 of 10 shown parts in one region is 90 %, no warning; 10 of 11 is above (one stray part
/// outside the region), a warning; a document without a region and a document of one part make
/// none. Under `collapse: all` a root (a part that holds every other part) is not collapsed and
/// its regions inside are, one level or two: no warning.
#[test]
fn one_region_above_ninety_percent_is_named_and_ninety_is_not() {
    let mut tested = 0;
    for (name, fixture) in packs() {
        let Some(field) = inside_field(&fixture) else {
            continue;
        };
        let (dir, paths) = pack_with(
            "ninety",
            &name,
            &fixture,
            &[
                ("zz-ninety", parts(&field, "zz_r", 8, 1)),
                ("zz-above", parts(&field, "zz_r", 9, 1)),
                ("zz-flat", parts(&field, "zz_r", 0, 4)),
                (
                    "zz-one",
                    json!({ "zz_alone": { "block": "zz_kilo", field.as_str(): "zz_nowhere" } }),
                ),
                ("zz-root", parts(&field, "zz_r", 9, 0)),
                (
                    "zz-root-two",
                    under_top(&field, parts(&field, "zz_r", 9, 0)),
                ),
            ],
        );
        let report = first_view_collapsing(&dir, Some(Collapse::Every(Every::All)));
        assert!(report.valid, "{name}: {:?}", report.errors);
        let named: Vec<&metaspec_core::Issue> =
            report.warnings.iter().filter(|w| w.code == CODE).collect();
        assert_eq!(
            named.len(),
            1,
            "{name}: one warning for the view: {:?}",
            report.warnings
        );
        let manifest =
            metaspec_core::pack::read_manifest(&manifest_of(&fixture)).expect("the manifest");
        let class = &manifest.documents[0];
        assert_eq!(
            named[0].subject,
            format!("view:{}/{}", class.class, class.views[0].id),
            "{name}: the warning names the view"
        );
        let message = &named[0].message;
        assert!(message.contains(&paths[1]), "{name}: {message}");
        for path in [&paths[0], &paths[2], &paths[3], &paths[4], &paths[5]] {
            assert!(
                !message.contains(path.as_str()),
                "{name}: {path}: {message}"
            );
        }
        assert!(message.contains("90 %"), "{name}: {message}");
        tested += 1;
    }
    assert!(tested >= 1, "a fixture class contains by `in`");
}

/// The warning reads the collapse of the view: a region the view does not collapse holds no
/// box, and a view without collapse is not judged.
#[test]
fn only_a_region_the_view_collapses_is_judged() {
    let mut tested = 0;
    for (name, fixture) in packs() {
        let Some(field) = inside_field(&fixture) else {
            continue;
        };
        let (dir, paths) = pack_with(
            "judged",
            &name,
            &fixture,
            &[("zz-whole", parts(&field, "zz_r", 5, 0))],
        );
        let ids = |list: &[&str]| Collapse::Parts(list.iter().map(|s| s.to_string()).collect());
        let report = first_view_collapsing(&dir, Some(ids(&["zz_r"])));
        let named: Vec<&str> = report
            .warnings
            .iter()
            .filter(|w| w.code == CODE)
            .map(|w| w.message.as_str())
            .collect();
        assert_eq!(named.len(), 1, "{name}: {:?}", report.warnings);
        assert!(named[0].contains(&paths[0]), "{name}: {}", named[0]);

        // zz_in0 holds zz_in1 only: 2 of 6 parts.
        let report = first_view_collapsing(&dir, Some(ids(&["zz_in0"])));
        assert!(
            !codes(&report.warnings).contains(&CODE),
            "{name}: {:?}",
            report.warnings
        );
        let report = first_view_collapsing(&dir, None);
        assert!(
            !codes(&report.warnings).contains(&CODE),
            "{name}: {:?}",
            report.warnings
        );
        tested += 1;
    }
    assert!(tested >= 1, "a fixture class contains by `in`");
}

/// Under `collapse: all` a region named `edges` inside a root would be collapsed (the root passes
/// it on), so `view_region_edges` names it, as it names an outermost one.
#[test]
fn a_region_named_edges_inside_a_root_is_named() {
    let mut tested = 0;
    for (name, fixture) in packs() {
        let Some(field) = inside_field(&fixture) else {
            continue;
        };
        let (dir, paths) = pack_with(
            "edges-root",
            &name,
            &fixture,
            &[(
                "zz-edges-root",
                json!({
                    "zz_top": { "block": "zz_kilo" },
                    "edges": { "block": "zz_kilo", field.as_str(): "zz_top" },
                    "zz_e1": { "block": "zz_kilo", field.as_str(): "edges" },
                    "zz_o": { "block": "zz_kilo", field.as_str(): "zz_top" },
                }),
            )],
        );
        let report = first_view_collapsing(&dir, Some(Collapse::Every(Every::All)));
        assert!(report.valid, "{name}: {:?}", report.errors);
        let edges: Vec<&str> = report
            .warnings
            .iter()
            .filter(|w| w.code == "view_region_edges")
            .map(|w| w.message.as_str())
            .collect();
        assert_eq!(edges.len(), 1, "{name}: {:?}", report.warnings);
        assert!(edges[0].contains(&paths[0]), "{name}: {}", edges[0]);
        assert!(
            !codes(&report.warnings).contains(&CODE),
            "{name}: {:?}",
            report.warnings
        );
        tested += 1;
    }
    assert!(tested >= 1, "a fixture class contains by `in`");
}
