//! The manifest of a cards view (story:region-overview, D232, D234): `layout: cards` with
//! `cards: { summary?, entries? }` parses, the schema and the decoder refuse anything else in
//! `cards`, and `metaspec pack check` warns of an `entries` block the blocks do not have (or an
//! alias word there) and of `cards` on another layout. Invented words only: the block
//! `gatehouse`, the part field `note`.

use super::common::{
    codes, compiled, load_changed, load_pack, load_with_aliases_and, manifest_of, packs, scratch,
};
use metaspec_core::load;
use metaspec_core::manifest::{Cards, Layout, parse};

const HEAD: &str = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\n";

/// A manifest of one `parts-links/1` class whose only view is `view`.
fn manifest(view: &str) -> String {
    format!(
        "{HEAD}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{view}] }}\n"
    )
}

#[test]
fn overview_manifest_takes_cards() {
    let m = parse(&manifest(
        "{ id: v, title: V, layout: cards, collapse: all, cards: { summary: note, entries: [gatehouse] } }",
    ))
    .unwrap_or_else(|e| panic!("{e:?}"));
    let view = &m.documents[0].views[0];
    assert_eq!(view.layout, Layout::Cards);
    assert_eq!(view.layout.as_str(), "cards");
    assert_eq!(
        view.cards,
        Some(Cards {
            summary: Some(String::from("note")),
            entries: vec![String::from("gatehouse")],
        })
    );
    // Both keys are optional; a cards view without `cards` draws no summary and no entries.
    for text in [
        "{ id: v, title: V, layout: cards }",
        "{ id: v, title: V, layout: cards, cards: {} }",
        "{ id: v, title: V, layout: cards, cards: { summary: note } }",
    ] {
        let m = parse(&manifest(text)).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert_eq!(m.documents[0].views[0].layout, Layout::Cards, "{text}");
    }
    // A key `cards` does not know, an empty `entries` and `outside` (D234) are refused.
    for text in [
        "{ id: v, title: V, layout: cards, cards: { zz_other: 1 } }",
        "{ id: v, title: V, layout: cards, cards: { entries: [] } }",
        "{ id: v, title: V, layout: cards, cards: { summary: \"\" } }",
        "{ id: v, title: V, layout: cards, outside: { blocks: [gatehouse] } }",
    ] {
        let issues = parse(&manifest(text)).expect_err(text);
        assert!(
            issues.iter().all(|i| i.code == "manifest_invalid"),
            "{text}: {issues:?}"
        );
    }
}

/// A fixture pack whose first `parts-links/1` class gains a cards view loads; the same view
/// with a key `cards` does not know is refused by the manifest's schema (D252).
#[test]
fn overview_pack_with_a_cards_view_loads_and_an_unknown_key_is_refused() {
    for (name, dir) in packs() {
        let text = std::fs::read_to_string(manifest_of(&dir)).expect("the manifest");
        let with = |cards: serde_json::Value| {
            let mut value: serde_json::Value = serde_yaml_ng::from_str(&text).expect("YAML");
            let class = value["documents"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|c| c["shape"] == "parts-links/1")
                .expect("a parts-links/1 class");
            class["views"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!({
                    "id": "zz_cards", "title": "Cards", "layout": "cards", "collapse": "all",
                    "cards": cards,
                }));
            let path = scratch(&format!("cards-schema-{name}")).join("manifest.yaml");
            std::fs::write(&path, serde_yaml_ng::to_string(&value).unwrap()).unwrap();
            load(&dir, &path, &compiled).0
        };
        let report = with(serde_json::json!({"summary": "note"}));
        assert!(report.valid, "{name}: {:?}", report.errors);
        let report = with(serde_json::json!({"summary": "note", "zz_other": 1}));
        assert!(!report.valid, "{name}");
        assert_eq!(
            codes(&report.errors),
            ["manifest_invalid"],
            "{name}: {:?}",
            report.errors
        );
        assert!(
            report.errors[0].message.contains("zz_other"),
            "{name}: {:?}",
            report.errors
        );
    }
}

#[test]
fn overview_pack_check_names_unknown_entries_and_cards_elsewhere() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        let subject = format!("view:{}/{}", class.class, class.views[0].id);
        let block = pack.blocks[0].name.clone();
        let with = |layout: Layout, entries: Vec<String>| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.blocks.clear();
                view.wrap = None;
                view.hubs = None;
                view.collapse = None;
                view.targets = None;
                view.cards = Some(Cards {
                    summary: Some(String::from("note")),
                    entries,
                });
            })
            .0
        };

        let report = with(Layout::Cards, vec![block.clone()]);
        assert!(report.valid, "{name}");
        assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);

        let report = with(
            Layout::Cards,
            vec![block.clone(), String::from("gatehouse")],
        );
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            ["view_unknown_block"],
            "{name}: {:?}",
            report.warnings
        );
        assert_eq!(report.warnings[0].subject, subject, "{name}");
        assert!(report.warnings[0].message.contains("gatehouse"), "{name}");

        for layout in [Layout::Rows, Layout::Nested, Layout::Matrix] {
            let report = with(layout, vec![block.clone()]);
            assert!(report.valid, "{name}");
            assert_eq!(
                codes(&report.warnings),
                ["view_cards_not_cards"],
                "{name}: {:?}",
                report.warnings
            );
            assert_eq!(report.warnings[0].subject, subject, "{name}");
        }

        // A cards view draws no badge: `hubs` there are named, as on a matrix (D249).
        let report = load_changed(&dir, |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.layout = Layout::Cards;
            view.blocks.clear();
            view.wrap = None;
            view.collapse = None;
            view.targets = None;
            view.cards = None;
            view.hubs = Some(metaspec_core::manifest::Hubs {
                in_degree: Some(1),
                ..Default::default()
            });
        })
        .0;
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            ["view_hubs_cards"],
            "{name}: {:?}",
            report.warnings
        );
        assert_eq!(report.warnings[0].subject, subject, "{name}");

        // An alias word among the entries is named as in any other place of a view.
        let report = load_with_aliases_and(&dir, &[("gatehouse", block.as_str())], |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.layout = Layout::Cards;
            view.blocks.clear();
            view.wrap = None;
            view.hubs = None;
            view.collapse = None;
            view.targets = None;
            view.cards = Some(Cards {
                summary: None,
                entries: vec![String::from("gatehouse")],
            });
        })
        .0;
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            ["view_alias_block"],
            "{name}: {:?}",
            report.warnings
        );
    }
}
