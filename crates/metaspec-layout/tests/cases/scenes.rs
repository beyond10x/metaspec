//! The layouts on both fixture packs: every view of every drawn document is a scene that
//! follows `metaspec-scene/1`, the same bytes every time and equal to the committed scene; every
//! part a view shows has one box; boxes of one row do not overlap; every finding about a part
//! or a link of the document is marked in a scene.

use super::common::{drawn, golden, schema_errors};
use metaspec_core::manifest::Layout;
use metaspec_core::tool::Subject;
use metaspec_layout::{layout, scene, select, svg};
use std::collections::BTreeSet;

#[test]
fn every_scene_follows_the_schema_and_equals_the_committed_scene() {
    let mut n = 0;
    for d in drawn() {
        for view in &d.views {
            let one = layout(&d.graph, view, &d.style, &d.findings);
            let two = layout(&d.graph, view, &d.style, &d.findings);
            let text = serde_json::to_string_pretty(&one).unwrap() + "\n";
            assert_eq!(text, serde_json::to_string_pretty(&two).unwrap() + "\n");
            let value = serde_json::to_value(&one).unwrap();
            assert_eq!(
                schema_errors("metaspec-scene-1.schema.json", &value),
                Vec::<String>::new(),
                "{} {}",
                d.graph.document,
                view.id
            );
            let stem = d
                .graph
                .document
                .rsplit('/')
                .next()
                .unwrap()
                .trim_end_matches(".yaml");
            golden(
                &format!(
                    "{}/scenes/{}/{stem}.{}.json",
                    d.pack,
                    d.class,
                    view.id.replace('/', ".")
                ),
                &text,
            );
            n += 1;
        }
    }
    assert!(n >= 6, "{n} scenes");
}

#[test]
fn the_embedded_schema_is_the_file_in_schema() {
    let file =
        std::fs::read_to_string(super::common::repo().join("schema/metaspec-scene-1.schema.json"))
            .unwrap();
    assert_eq!(file, scene::SCHEMA);
}

#[test]
fn every_shown_part_has_one_box_and_every_shown_link_one_edge() {
    for d in drawn() {
        for view in &d.views {
            let s = layout(&d.graph, view, &d.style, &d.findings);
            let shown = select(&d.graph, view);
            if let Some(m) = &s.matrix {
                // A matrix has no box: every shown part is a head, every shown link in a cell or
                // listed, and a rolled-up link stands for `count` links.
                assert!(s.boxes.is_empty() && s.edges.is_empty() && s.badges.is_empty());
                let heads: Vec<&str> = m
                    .targets
                    .iter()
                    .chain(&m.callers)
                    .chain(&m.parts)
                    .map(|h| h.id.as_str())
                    .collect();
                let want: BTreeSet<&str> = shown
                    .parts
                    .iter()
                    .map(|&i| d.graph.parts[i].id.as_str())
                    .chain(
                        shown
                            .collapsed
                            .iter()
                            .filter(|r| r.is_group())
                            .map(|r| r.id.as_str()),
                    )
                    .collect();
                assert_eq!(heads.iter().copied().collect::<BTreeSet<_>>(), want);
                let axes: BTreeSet<&str> = m
                    .targets
                    .iter()
                    .chain(&m.callers)
                    .map(|h| h.id.as_str())
                    .collect();
                assert_eq!(axes.len() + m.parts.len(), want.len(), "a part listed once");
                let drawn: usize = m.cells.iter().map(|c| c.links.len()).sum::<usize>()
                    + m.links.iter().map(|l| l.count.unwrap_or(1)).sum::<usize>();
                assert_eq!(drawn, shown.links.len(), "{} {}", d.graph.document, view.id);
                continue;
            }
            let parts: Vec<&str> = s
                .boxes
                .iter()
                .filter(|b| !b.ghost)
                .map(|b| b.id.as_str())
                .collect();
            let want: Vec<&str> = shown
                .parts
                .iter()
                .map(|&i| d.graph.parts[i].id.as_str())
                // A group is no part: its box stands for its members.
                .chain(
                    shown
                        .collapsed
                        .iter()
                        .filter(|r| r.is_group())
                        .map(|r| r.id.as_str()),
                )
                .collect();
            assert_eq!(
                parts.iter().collect::<BTreeSet<_>>(),
                want.iter().collect::<BTreeSet<_>>(),
                "{} {}",
                d.graph.document,
                view.id
            );
            assert_eq!(parts.len(), want.len(), "one box per part");
            // A rolled-up edge or badge stands for `count` links.
            let drawn: usize = s.edges.iter().map(|e| e.count.unwrap_or(1)).sum::<usize>()
                + s.badges.iter().map(|b| b.count.unwrap_or(1)).sum::<usize>();
            assert_eq!(
                drawn,
                shown.links.len(),
                "every shown link is one edge or one badge, or one of the links a rolled-up one stands for"
            );
            let ghosts: Vec<&str> = s
                .boxes
                .iter()
                .filter(|b| b.ghost)
                .map(|b| b.id.as_str())
                .collect();
            assert_eq!(
                ghosts,
                shown.ghosts.iter().map(String::as_str).collect::<Vec<_>>()
            );
            for e in &s.edges {
                assert!(e.points.len() >= 2);
                assert!(
                    s.boxes.iter().any(|b| b.id == e.from) && s.boxes.iter().any(|b| b.id == e.to)
                );
            }
        }
    }
}

#[test]
fn boxes_and_labels_stay_inside_the_scene_and_top_boxes_do_not_overlap() {
    for d in drawn() {
        for view in &d.views {
            let s = layout(&d.graph, view, &d.style, &d.findings);
            for b in &s.boxes {
                assert!(b.x >= 0.0 && b.y >= 0.0, "{}", b.id);
                assert!(b.x + b.w <= s.width && b.y + b.h <= s.height, "{}", b.id);
            }
            for e in &s.edges {
                let r = &e.label_at;
                assert!(r.x >= 0.0 && r.x + r.w <= s.width + 0.5, "{}", e.id);
            }
            let top: Vec<_> = s.boxes.iter().filter(|b| b.parent.is_none()).collect();
            for (i, a) in top.iter().enumerate() {
                for b in &top[i + 1..] {
                    let apart = a.x + a.w <= b.x
                        || b.x + b.w <= a.x
                        || a.y + a.h <= b.y
                        || b.y + b.h <= a.y;
                    assert!(
                        apart,
                        "{} {}: {} and {}",
                        d.graph.document, view.id, a.id, b.id
                    );
                }
            }
        }
    }
}

#[test]
fn every_finding_about_a_part_or_link_of_the_document_is_marked_and_numbered() {
    let mut marked = 0;
    let mut links = 0;
    for d in drawn() {
        let scenes: Vec<_> = d
            .views
            .iter()
            .map(|v| layout(&d.graph, v, &d.style, &d.findings))
            .collect();
        for (i, f) in d.findings.iter().enumerate() {
            let exists = match f.subject() {
                Subject::Part(id) => d.graph.part(id).is_some(),
                Subject::Link(id) => {
                    links += 1;
                    d.graph.link(id).is_some()
                }
                Subject::Document => false,
            };
            let marks = scenes
                .iter()
                .flat_map(|s| s.marks.iter())
                .filter(|m| m.finding == i + 1)
                .count();
            if exists {
                assert!(
                    marks > 0,
                    "{}: finding {} is marked",
                    d.graph.document,
                    i + 1
                );
                marked += 1;
            } else {
                assert_eq!(marks, 0);
            }
        }
        for s in &scenes {
            let drawn = svg::svg(s, "v");
            for m in &s.marks {
                assert!(
                    drawn.contains(&format!(">!{}</text>", m.finding)),
                    "readable without colour"
                );
                assert!(drawn.contains(&format!("href=\"#finding-{}\"", m.finding)));
            }
        }
    }
    assert!(marked >= 4, "{marked}");
    assert!(links >= 2, "a link finding in each fixture pack");
}

#[test]
fn contain_both_nested_draws_the_part_inside_its_in_container_and_notes_its_per() {
    let mut drawn_inside = 0;
    for d in drawn() {
        for view in d.views.iter().filter(|v| v.layout == Layout::Nested) {
            let s = layout(&d.graph, view, &d.style, &d.findings);
            for b in s.boxes.iter().filter(|b| !b.ghost) {
                let part = d.graph.part(&b.id).unwrap();
                let (Some(inside), Some(per)) = (&part.inside, &part.per) else {
                    continue;
                };
                if !s.boxes.iter().any(|o| &o.id == inside) {
                    continue;
                }
                assert_eq!(
                    b.parent.as_deref(),
                    Some(inside.as_str()),
                    "{} {}: {}",
                    d.graph.document,
                    view.id,
                    b.id
                );
                assert!(
                    b.lines.contains(&format!("per {per}")),
                    "{} {}: {} {:?}",
                    d.graph.document,
                    view.id,
                    b.id,
                    b.lines
                );
                drawn_inside += 1;
            }
        }
    }
    assert!(
        drawn_inside >= 1,
        "a nested view of a fixture document shows a part both in and per another"
    );
}

#[test]
fn contain_both_rows_draws_the_part_inside_its_per_host_and_notes_its_in() {
    let mut hosted = 0;
    for d in drawn() {
        for view in d.views.iter().filter(|v| v.layout == Layout::Rows) {
            let s = layout(&d.graph, view, &d.style, &d.findings);
            for b in s.boxes.iter().filter(|b| !b.ghost && b.parent.is_some()) {
                let part = d.graph.part(&b.id).unwrap();
                let (Some(inside), Some(per)) = (&part.inside, &part.per) else {
                    continue;
                };
                assert_eq!(b.parent.as_deref(), Some(per.as_str()), "{}", b.id);
                assert!(
                    b.label.ends_with(&format!(" · in {inside}")),
                    "{} {}: {}",
                    d.graph.document,
                    view.id,
                    b.label
                );
                hosted += 1;
            }
        }
    }
    assert!(
        hosted >= 1,
        "a rows view of a fixture document shows a part both in and per another"
    );
}

#[test]
fn an_implicit_view_is_added_only_when_the_declared_views_leave_something_out() {
    for d in drawn() {
        let declared: Vec<_> = d.views.iter().filter(|v| !v.implicit).collect();
        let implicit = d.views.iter().filter(|v| v.implicit).count();
        let mut parts = BTreeSet::new();
        let mut links = BTreeSet::new();
        for v in &declared {
            let s = select(&d.graph, v);
            parts.extend(s.parts);
            links.extend(s.links);
        }
        let complete = !declared.is_empty()
            && parts.len() == d.graph.parts.len()
            && links.len() == d.graph.links.len();
        assert_eq!(implicit, usize::from(!complete), "{}", d.graph.document);
    }
}
