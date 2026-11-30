//! The role of the static svg of a scene (story:scene-nested-interactive, D593 to D595): an
//! svg that draws a link (a box with a focus page, a collapsed region's box, a finding mark) is
//! `role="group"`, since an element of role `img` holds no interactive element; an svg that
//! draws no link keeps `role="img"`. Checked on every view of both fixture packs as laid out, with
//! the marks dropped, and with the marks dropped and a focus page on every part's box.

use super::common::drawn;
use metaspec_layout::{layout, svg};

fn role(drawn: &str) -> &str {
    let head = &drawn[..drawn.find('>').unwrap()];
    let at = head.find(" role=\"").unwrap() + 7;
    &head[at..at + head[at..].find('"').unwrap()]
}

#[test]
fn an_svg_that_draws_a_link_is_a_group_and_one_that_draws_none_an_image() {
    let (mut groups, mut images, mut focus_only) = (0, 0, 0);
    for d in drawn() {
        for view in &d.views {
            let laid = layout(&d.graph, view, &d.style, &d.findings);
            let mut bare = laid.clone();
            bare.marks.clear();
            let mut linked = bare.clone();
            linked.link_focus(&|id| Some(format!("{id}.html")));
            for (what, s) in [("laid out", &laid), ("no marks", &bare), ("focus", &linked)] {
                let drawn = svg::svg(s, "v");
                let links = drawn.contains("<a ");
                let want = if links { "group" } else { "img" };
                assert_eq!(
                    role(&drawn),
                    want,
                    "{} {} ({what}): draws a link: {links}",
                    d.graph.document,
                    view.id
                );
                if links {
                    groups += 1;
                } else {
                    images += 1;
                }
                if what == "focus"
                    && links
                    && s.boxes.iter().all(|b| b.collapsed.is_none())
                    && s.marks.is_empty()
                {
                    focus_only += 1;
                }
            }
        }
    }
    assert!(groups > 0 && images > 0, "{groups} groups, {images} images");
    assert!(focus_only > 0, "no scene links only by a focus page");
}
