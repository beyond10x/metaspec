//! `route` of a view (story:rows-route-direct, D360 to D362): the manifest takes `layered` or
//! `direct` and writes none when it is absent; `metaspec pack check` warns `view_route_ignored`
//! on a view of layout nested, matrix, lanes or cards, which ignore it.

use super::common::{codes, load_changed, packs, repo};
use metaspec_core::manifest::{Layout, Route, parse};

const IGNORED: &str = "view_route_ignored";

fn manifest(keys: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{keys} }}] }}\n"
    )
}

#[test]
fn route_manifest_takes_layered_or_direct() {
    let of = |keys: &str| {
        let m = parse(&manifest(keys)).unwrap_or_else(|e| panic!("{keys}: {e:?}"));
        m.documents[0].views[0].route
    };
    assert_eq!(of(""), None, "no route by default");
    assert_eq!(of(", route: layered"), Some(Route::Layered));
    assert_eq!(of(", route: direct"), Some(Route::Direct));
    assert_eq!(
        of(", wrap_width: 900, route: direct"),
        Some(Route::Direct),
        "beside wrap_width"
    );
    for bad in [
        ", route: straight",
        ", route: ''",
        ", route: [direct]",
        ", route: 1",
    ] {
        assert!(parse(&manifest(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&manifest("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("\"route\""),
        "a view without route writes none, so a manifest's digest stays"
    );
}

#[test]
fn route_is_ignored_by_every_layout_but_rows() {
    let schema = std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json"))
        .expect("the pack check schema");
    assert!(schema.contains(IGNORED), "the schema names {IGNORED}");
    for (name, dir) in packs() {
        let with = |layout: Layout, route: Option<Route>| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.wrap = None;
                view.wrap_width = None;
                view.hubs = None;
                view.collapse = None;
                view.targets = None;
                view.cells = None;
                view.cards = None;
                view.order = Vec::new();
                view.route = route;
            })
            .0
        };
        let pack = load_changed(&dir, |_| {}).1.expect("loads");
        let class = pack.manifest.documents[0].clone();
        let subject = format!("view:{}/{}", class.class, class.views[0].id);
        for route in [Route::Layered, Route::Direct] {
            let report = with(Layout::Rows, Some(route));
            assert!(report.valid, "{name}");
            assert_eq!(
                codes(&report.warnings),
                codes(&with(Layout::Rows, None).warnings),
                "{name}: rows takes route {route:?}"
            );
        }
        for layout in [Layout::Nested, Layout::Matrix, Layout::Lanes, Layout::Cards] {
            for route in [Route::Layered, Route::Direct] {
                let report = with(layout, Some(route));
                assert!(report.valid, "{name}");
                let ignored: Vec<_> = report
                    .warnings
                    .iter()
                    .filter(|w| w.code == IGNORED)
                    .collect();
                assert_eq!(ignored.len(), 1, "{name} {layout:?}: {:?}", report.warnings);
                assert_eq!(ignored[0].subject, subject, "{name}");
                assert!(
                    ignored[0].message.contains(layout.as_str()),
                    "{name}: {}",
                    ignored[0].message
                );
                assert_eq!(
                    codes(&with(layout, None).warnings),
                    codes(&report.warnings)
                        .into_iter()
                        .filter(|c| *c != IGNORED)
                        .collect::<Vec<_>>(),
                    "{name} {layout:?}: route adds that warning and no other"
                );
            }
        }
    }
}
