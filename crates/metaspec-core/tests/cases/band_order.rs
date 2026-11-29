//! `order` of a view (story:rows-band-order, D340 to D343): the manifest takes a list of one
//! word or more, each once, and writes none when it is absent; `metaspec pack check` warns
//! `view_unknown_band` for a word of a rows view that is no layer name, family name or fixed
//! band word of the pack, and `view_order_ignored` on a view of layout nested, matrix, lanes or
//! cards.

use super::common::{codes, load_changed, packs, repo};
use metaspec_core::manifest::{Layout, parse};
use std::collections::BTreeSet;

const UNKNOWN: &str = "view_unknown_band";
const IGNORED: &str = "view_order_ignored";

/// The bands every pack may have besides its layers and families.
const FIXED: [&str; 5] = [
    "hubs",
    "names no part has",
    "no layer",
    "no block",
    "block the pack does not have",
];

fn manifest(keys: &str) -> String {
    format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{keys} }}] }}\n"
    )
}

#[test]
fn band_order_manifest_takes_unique_words() {
    let of = |keys: &str| {
        let m = parse(&manifest(keys)).unwrap_or_else(|e| panic!("{keys}: {e:?}"));
        m.documents[0].views[0].order.clone()
    };
    assert!(of("").is_empty(), "no order by default");
    assert_eq!(of(", order: [lower]"), ["lower"]);
    assert_eq!(
        of(", order: [hubs, 'names no part has', upper]"),
        ["hubs", "names no part has", "upper"]
    );
    assert_eq!(of(", wrap: 4, order: [b, a]"), ["b", "a"], "beside wrap");
    for bad in [
        ", order: []",
        ", order: [a, a]",
        ", order: ['']",
        ", order: [1]",
        ", order: a",
    ] {
        assert!(parse(&manifest(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&manifest("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("\"order\""),
        "a view without order writes none, so a manifest's digest stays"
    );
}

#[test]
fn band_order_names_an_unknown_word_and_an_ignoring_layout() {
    let schema = std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json"))
        .expect("the pack check schema");
    for code in [UNKNOWN, IGNORED] {
        assert!(schema.contains(code), "the schema names {code}");
    }
    for (name, dir) in packs() {
        let with = |layout: Layout, order: &[String]| {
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
                view.order = order.to_vec();
            })
            .0
        };
        let pack = load_changed(&dir, |_| {}).1.expect("loads");
        let class = pack.manifest.documents[0].clone();
        let subject = format!("view:{}/{}", class.class, class.views[0].id);
        // Every word of the pack: its layer names, its family names and the fixed words.
        let mut words: BTreeSet<String> = pack
            .blocks
            .iter()
            .chain(&pack.contracts)
            .filter_map(|b| b.layer.as_ref().map(|l| l.name.clone()))
            .collect();
        assert!(!words.is_empty(), "{name}: a layer");
        words.extend(
            pack.manifest
                .presentation
                .iter()
                .flat_map(|p| p.families.keys().cloned()),
        );
        words.extend(FIXED.map(String::from));
        let words: Vec<String> = words.into_iter().collect();
        let base = codes(&with(Layout::Rows, &[]).warnings)
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>();
        let report = with(Layout::Rows, &words);
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            base,
            "{name}: every word of the pack is a band word: {:?}",
            report.warnings
        );
        let strange = String::from("zz no band of any pack");
        let mut listed = words.clone();
        listed.insert(1, strange.clone());
        let report = with(Layout::Rows, &listed);
        let named: Vec<_> = report
            .warnings
            .iter()
            .filter(|w| w.code == UNKNOWN)
            .collect();
        assert_eq!(named.len(), 1, "{name}: {:?}", report.warnings);
        assert_eq!(
            named[0].subject, subject,
            "{name}: the warning names the view"
        );
        assert!(
            named[0].message.contains(&strange),
            "{name}: {}",
            named[0].message
        );
        // A layer's title is no word: the word is the title without its number.
        let numbered: Vec<String> = pack
            .blocks
            .iter()
            .filter_map(|b| b.layer.as_ref())
            .map(|l| format!("{} {}", l.number, l.name))
            .take(1)
            .collect();
        let report = with(Layout::Rows, &numbered);
        assert_eq!(
            report.warnings.iter().filter(|w| w.code == UNKNOWN).count(),
            1,
            "{name}: {numbered:?} is a title, not a word"
        );
        for layout in [Layout::Nested, Layout::Matrix, Layout::Lanes, Layout::Cards] {
            let report = with(layout, &listed);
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
                codes(&with(layout, &[]).warnings),
                codes(&report.warnings)
                    .into_iter()
                    .filter(|c| *c != IGNORED)
                    .collect::<Vec<_>>(),
                "{name} {layout:?}: order adds that warning and no other"
            );
        }
        assert!(
            !codes(&with(Layout::Rows, &words).warnings).contains(&IGNORED),
            "{name}: rows takes order"
        );
    }
}
