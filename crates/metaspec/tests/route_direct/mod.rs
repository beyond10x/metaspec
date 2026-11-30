//! The focus view takes no route (story:rows-route-direct, D360): a focus page draws its
//! neighbourhood layered whatever `route` the document's first view says.

use metaspec_core::manifest::{Route, parse};
use metaspec_docs::document::focus_view;
use metaspec_layout::ViewSpec;

#[test]
fn route_is_not_taken_by_the_focus_view() {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{ id: v, title: V, layout: rows, wrap: 3, route: direct }] }\n";
    let m = parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let first = ViewSpec::from(&m.documents[0].views[0]);
    assert_eq!(first.route, Route::Direct, "the view keeps its route");
    let focus = focus_view(&first, "p");
    assert_eq!(
        focus.wrap,
        Some(3),
        "the focus view takes the first view's wrap"
    );
    assert_eq!(focus.route, Route::Layered);
}
