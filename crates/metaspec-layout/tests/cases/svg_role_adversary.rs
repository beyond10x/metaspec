//! Adversary of story:scene-nested-interactive (D594, D595): the static svg of a scene with no
//! marks and no focus page, whose only link is a collapsed region's box, is `role="group"`; the
//! same scene with its collapsed boxes, focus pages and marks taken off is `role="img"` and draws
//! no `<a>`, nested parts or not. Every view of both fixture packs.

use super::common::drawn;
use metaspec_layout::{layout, svg};

fn role(drawn: &str) -> &str {
    let head = &drawn[..drawn.find('>').unwrap()];
    let at = head.find(" role=\"").unwrap() + 7;
    &head[at..at + head[at..].find('"').unwrap()]
}

#[test]
fn a_static_svg_linked_only_by_a_collapsed_box_is_a_group_and_one_with_no_link_an_image() {
    let (mut collapsed_only, mut bare_nested) = (0, 0);
    for d in drawn() {
        for view in &d.views {
            let mut s = layout(&d.graph, view, &d.style, &d.findings);
            s.marks.clear();
            for b in &mut s.boxes {
                b.focus = None;
            }
            let what = format!("{} {}", d.graph.document, view.id);
            if s.boxes.iter().any(|b| b.collapsed.is_some()) {
                let drawn = svg::svg(&s, "v");
                assert!(
                    drawn.contains("<a "),
                    "{what}: a collapsed box draws a link"
                );
                assert_eq!(role(&drawn), "group", "{what}: collapsed only");
                collapsed_only += 1;
            }
            for b in &mut s.boxes {
                b.collapsed = None;
            }
            let drawn = svg::svg(&s, "v");
            assert!(!drawn.contains("<a "), "{what}: no link left");
            assert_eq!(role(&drawn), "img", "{what}: no link");
            if s.boxes.iter().any(|b| b.nested.is_some()) {
                bare_nested += 1;
            }
        }
    }
    assert!(
        collapsed_only > 0,
        "no view of the packs has a collapsed box"
    );
    eprintln!("collapsed only: {collapsed_only}, no link with a nested part: {bare_nested}");
}
