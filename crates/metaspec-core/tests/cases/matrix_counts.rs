//! `cells: count` of a view of layout `matrix` (story:region-matrix-counts, D236): the manifest
//! reads it, the schema refuses any other word, and `metaspec pack check` warns
//! `view_cells_not_matrix` when a view of another layout carries it.

use super::common::{codes, load_changed, load_pack, packs, repo};
use metaspec_core::manifest::{Cells, Layout, parse};

fn manifest(rest: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: matrix{rest} }}] }}\n"
    )
}

#[test]
fn matrix_counts_manifest_takes_cells_count_and_refuses_other_words() {
    let m = parse(&manifest(", cells: count")).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(m.documents[0].views[0].cells, Some(Cells::Count));
    let plain = parse(&manifest("")).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(plain.documents[0].views[0].cells, None);
    assert!(
        !serde_json::to_string(&plain).unwrap().contains("cells"),
        "a view without cells writes none, so a manifest's digest stays"
    );
    for bad in [
        ", cells: names",
        ", cells: 2",
        ", cells: [count]",
        ", cells: {}",
    ] {
        assert!(parse(&manifest(bad)).is_err(), "{bad} is refused");
    }
}

#[test]
fn matrix_counts_cells_on_another_layout_is_a_warning() {
    let schema = std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json"))
        .expect("the pack check schema");
    assert!(
        schema.contains("view_cells_not_matrix"),
        "the schema names view_cells_not_matrix"
    );
    for (name, dir) in packs() {
        let with = |layout: Layout, cells: bool| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.wrap = None;
                view.hubs = None;
                view.collapse = None;
                view.targets = None;
                view.cells = cells.then_some(Cells::Count);
            })
            .0
        };
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        let subject = format!("view:{}/{}", class.class, class.views[0].id);

        let report = with(Layout::Matrix, true);
        assert!(report.valid, "{name}");
        assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);

        for layout in [Layout::Rows, Layout::Nested] {
            let report = with(layout, true);
            assert!(report.valid, "{name}: a warning does not refuse the pack");
            assert_eq!(
                codes(&report.warnings),
                vec!["view_cells_not_matrix"],
                "{name}: {:?}",
                report.warnings
            );
            assert_eq!(report.warnings[0].subject, subject, "{name}");
            let report = with(layout, false);
            assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);
        }
    }
}
