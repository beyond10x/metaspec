//! The focus view takes no band order (story:rows-band-order, D342): a focus page draws its
//! neighbourhood in its own band order whatever `order` the document's first view says.

use metaspec_core::manifest::parse;
use metaspec_docs::document::focus_view;
use metaspec_layout::ViewSpec;

#[test]
fn band_order_is_not_taken_by_the_focus_view() {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{ id: v, title: V, layout: rows, wrap: 3, order: [lower, upper] }] }\n";
    let m = parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    let first = ViewSpec::from(&m.documents[0].views[0]);
    assert_eq!(first.order, ["lower", "upper"], "the view keeps its order");
    let focus = focus_view(&first, "p");
    assert_eq!(
        focus.wrap,
        Some(3),
        "the focus view takes the first view's wrap"
    );
    assert!(focus.order.is_empty(), "{:?}", focus.order);
}
