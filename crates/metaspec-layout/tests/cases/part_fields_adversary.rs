//! Adversarial cases of the links a class's `refs` add (story:part-structured-fields, D200: "each
//! scene draws them as added links"), on hand-written graphs of invented words.

use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{self, DocumentClass};
use metaspec_layout::{Style, layout, views_of};
use serde_json::json;

fn class(layout: &str) -> DocumentClass {
    let text = format!(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, refs: [{{ field: zz_to }}], views: [{{ id: v, title: V, layout: {layout}, collapse: {{ groups: [{{ block: zz_lima }}] }} }}] }}\n"
    );
    let m = manifest::parse(&text).unwrap_or_else(|e| panic!("{e:?}"));
    m.documents[0].clone()
}

fn graph_of(class: &DocumentClass) -> Graph {
    let doc = json!({
        "n": "x",
        "parts": {
            "zz_v1": { "block": "zz_lima", "zz_to": "zz_t" },
            "zz_v2": { "block": "zz_lima", "zz_to": "zz_t" },
            "zz_t": { "block": "zz_oscar" },
        },
        "links": [],
    });
    graph::read(class, "d/x.yaml", &doc)
}

/// Two members of a collapsed group each name the same part in a ref field: the one edge the
/// group's box draws for them is made of added links only, so it is drawn as an added link, as
/// each of them is without the group.
#[test]
fn part_fields_adversary_a_group_edge_of_added_links_only_is_drawn_as_added() {
    for l in ["rows", "nested"] {
        let c = class(l);
        let g = graph_of(&c);
        assert!(
            g.links
                .iter()
                .all(|k| k.added_by.as_deref() == Some("zz_to")),
            "{l}: both links are added by the ref"
        );
        let views = views_of(&c, &g);
        let v = views.iter().find(|v| v.id == "v").expect("the view v");
        let s = layout(&g, v, &Style::default(), &[]);
        let edges: Vec<(&str, Option<&str>)> = s
            .edges
            .iter()
            .map(|e| (e.id.as_str(), e.added_by.as_deref()))
            .collect();
        assert_eq!(
            edges.len(),
            1,
            "{l}: one edge from the group box: {edges:?}"
        );
        assert_eq!(
            edges[0].1,
            Some("zz_to"),
            "{l}: the folded edge {edges:?} lost added_by, so it is drawn as a link the document writes"
        );
    }
}
