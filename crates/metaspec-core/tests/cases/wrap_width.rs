//! `wrap_width` of a view (story:view-wrap-width, D265, D266): the manifest takes a positive
//! integer, writes none when it is absent, and `metaspec pack check` warns
//! `view_wrap_width_ignored` on a view of layout nested or matrix, which ignore it.

use super::common::{codes, load_changed, packs, repo};
use metaspec_core::manifest::{Focus, FocusLimit, FocusSides, Layout, View, parse};

const CODE: &str = "view_wrap_width_ignored";

fn manifest(keys: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{keys} }}] }}\n"
    )
}

#[test]
fn wrap_width_manifest_takes_a_positive_integer() {
    let of = |keys: &str| {
        let m = parse(&manifest(keys)).unwrap_or_else(|e| panic!("{keys}: {e:?}"));
        m.documents[0].views[0].wrap_width
    };
    assert_eq!(of(""), None, "no wrap_width by default");
    assert_eq!(of(", wrap_width: 1198"), Some(1198));
    assert_eq!(of(", wrap_width: 1"), Some(1));
    assert_eq!(of(", wrap: 4, wrap_width: 800"), Some(800), "beside wrap");
    for bad in [
        ", wrap_width: 0",
        ", wrap_width: -10",
        ", wrap_width: '800'",
        ", wrap_width: 800.5",
        ", wrap_width: 800px",
    ] {
        assert!(parse(&manifest(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&manifest("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("wrap_width"),
        "a view without wrap_width writes none, so a manifest's digest stays"
    );
}

#[test]
fn wrap_width_on_nested_or_matrix_is_named() {
    let schema = std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json"))
        .expect("the pack check schema");
    assert!(schema.contains(CODE), "the schema names {CODE}");
    for (name, dir) in packs() {
        let with = |layout: Layout, wrap_width: Option<u32>| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.wrap = None;
                view.wrap_width = wrap_width;
                view.hubs = None;
                view.collapse = None;
                view.targets = None;
                view.cells = None;
                view.cards = None;
            })
            .0
        };
        let class = load_changed(&dir, |_| {})
            .1
            .expect("loads")
            .manifest
            .documents[0]
            .clone();
        let subject = format!("view:{}/{}", class.class, class.views[0].id);
        for layout in [Layout::Nested, Layout::Matrix] {
            let report = with(layout, Some(800));
            assert!(report.valid, "{name}");
            let named: Vec<_> = report.warnings.iter().filter(|w| w.code == CODE).collect();
            assert_eq!(named.len(), 1, "{name} {layout:?}: {:?}", report.warnings);
            assert_eq!(
                named[0].subject, subject,
                "{name}: the warning names the view"
            );
            assert!(
                named[0].message.contains("800"),
                "{name}: {}",
                named[0].message
            );
            assert_eq!(
                codes(&with(layout, None).warnings),
                codes(&report.warnings)
                    .into_iter()
                    .filter(|c| *c != CODE)
                    .collect::<Vec<_>>(),
                "{name} {layout:?}: wrap_width adds that warning and no other"
            );
        }
        for layout in [Layout::Rows, Layout::Cards, Layout::Lanes] {
            let report = with(layout, Some(800));
            assert!(
                !codes(&report.warnings).contains(&CODE),
                "{name} {layout:?}: {:?}",
                report.warnings
            );
        }
    }
}

/// D324: in a class whose focus pages draw in `sides`, the first view that draws focus (D248)
/// bounds its focus pages (D317), so its `wrap_width` is not named, whatever its layout. A later
/// view of layout nested or matrix is named as before, and so is the first one of a class
/// without `sides`.
#[test]
fn wrap_width_on_the_first_focus_view_of_a_class_with_sides_is_not_named() {
    for (name, dir) in packs() {
        let named = |sides: bool, first: Layout, lead: Option<Layout>| -> Vec<String> {
            let report = load_changed(&dir, |m| {
                let class = &mut m.documents[0];
                let mut view = class.views.first().expect("a view").clone();
                view.wrap = None;
                view.hubs = None;
                view.collapse = None;
                view.targets = None;
                view.cells = None;
                view.cards = None;
                let mut views = Vec::new();
                if let Some(layout) = lead {
                    views.push(View {
                        id: String::from("zz_lead"),
                        layout,
                        wrap_width: None,
                        ..view.clone()
                    });
                }
                views.push(View {
                    id: String::from("zz_first"),
                    layout: first,
                    wrap_width: Some(800),
                    ..view.clone()
                });
                views.push(View {
                    id: String::from("zz_later"),
                    layout: Layout::Matrix,
                    wrap_width: Some(700),
                    ..view
                });
                class.views = views;
                class.focus = sides.then(|| {
                    Focus::Limit(FocusLimit {
                        min_links: None,
                        sides: Some(FocusSides {
                            by: None,
                            order: Vec::new(),
                            label: Vec::new(),
                            card: Vec::new(),
                            group_over: Some(8),
                        }),
                        fold: Vec::new(),
                    })
                });
            })
            .0;
            assert!(report.valid, "{name}: {:?}", report.errors);
            let mut out: Vec<String> = report
                .warnings
                .iter()
                .filter(|w| w.code == CODE)
                .map(|w| w.subject.rsplit('/').next().unwrap_or_default().to_string())
                .collect();
            out.sort();
            out
        };
        for first in [Layout::Nested, Layout::Matrix] {
            assert_eq!(
                named(true, first, None),
                ["zz_later"],
                "{name} {first:?}: the first view of a class with sides bounds its focus pages"
            );
            assert_eq!(
                named(true, first, Some(Layout::Cards)),
                ["zz_later"],
                "{name} {first:?} after a cards view: the first view that draws focus"
            );
            assert_eq!(
                named(false, first, None),
                ["zz_first", "zz_later"],
                "{name} {first:?}: without sides the first view ignores it as before"
            );
        }
    }
}
