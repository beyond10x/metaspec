//! Part fields that name parts and part fields that hold records (story:part-structured-fields,
//! D200, D201): `refs` of a `parts-links/1` class turn each value of a part field into a link
//! the reader adds, its `added_by` the declaration's field; `tables` are allowed on such a class.
//! No word of a pack is written here: the manifests are made in the test, and the fixture
//! documents are read through the refs their manifest declares.

use super::common::{load_pack, packs, schema_errors};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{Shape, parse};
use serde_json::{Value, json};

fn minimal() -> String {
    String::from(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\n",
    )
}

/// A manifest with one class of `shape` and `extra` after its `name`.
fn manifest(shape: &str, extra: &str) -> String {
    format!(
        "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: {shape}, name: n{extra} }}\n",
        minimal()
    )
}

fn graph_class(extra: &str) -> String {
    manifest("parts-links/1", extra)
}

/// The graph of `doc` (YAML) read with a `parts-links/1` class with `extra`.
fn read(extra: &str, doc: &str) -> Graph {
    let m = parse(&graph_class(extra)).unwrap_or_else(|e| panic!("{extra}: {e:?}"));
    let doc: Value = serde_yaml_ng::from_str(doc).unwrap();
    graph::read(&m.documents[0], "d/x.yaml", &doc)
}

/// `(id, from, to, carries, added_by)` of a link.
type Row = (
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// `(id, from, to, carries, added_by)` of each link.
fn links(g: &Graph) -> Vec<Row> {
    g.links
        .iter()
        .map(|l| {
            (
                l.id.clone(),
                l.from.clone(),
                l.to.clone(),
                l.carries.clone(),
                l.added_by.clone(),
            )
        })
        .collect()
}

fn s(text: &str) -> Option<String> {
    Some(text.to_string())
}

#[test]
fn refs_take_a_field_name_or_a_list_key_on_a_graph_class() {
    for good in [
        ", refs: [{ field: zz_a }]",
        ", refs: [{ field: zz_a, carries: zz_c }]",
        ", refs: [{ field: 'zz_a[].zz_b', carries: zz_c, split: '.' }]",
        ", refs: [{ field: 'zz-a[].zz_b' }, { field: zz_d, split: ':' }]",
    ] {
        let m = parse(&graph_class(good)).unwrap_or_else(|e| panic!("{good}: {e:?}"));
        assert!(!m.documents[0].refs.is_empty(), "{good}");
    }
    let plain = parse(&graph_class("")).unwrap();
    assert!(plain.documents[0].refs.is_empty());
    assert_eq!(
        serde_json::to_value(&plain).unwrap()["documents"][0].get("refs"),
        None,
        "a class without refs writes none, so its digest stays as it was"
    );
    for bad in [
        ", refs: [{ field: 'zz_a.zz_b' }]",
        ", refs: [{ field: 'zz_a[]' }]",
        ", refs: [{ field: 'zz_a[].' }]",
        ", refs: [{ field: 'zz_a[].zz_b.zz_c' }]",
        ", refs: [{ field: 'zz_a[].zz_b[].zz_c' }]",
        ", refs: [{ field: '[].zz_b' }]",
        ", refs: [{ field: 'zz_a[0].zz_b' }]",
        ", refs: [{ field: '' }]",
        ", refs: [{ carries: zz_c }]",
        ", refs: [{ field: zz_a, split: '' }]",
        ", refs: [{ field: zz_a, carries: 'zz c' }]",
        ", refs: [{ field: zz_a, zz_other: 1 }]",
        ", refs: [zz_a]",
        ", refs: { field: zz_a }",
    ] {
        assert!(parse(&graph_class(bad)).is_err(), "{bad} is refused");
    }
    assert!(
        parse(&manifest("records/1", ", refs: [{ field: zz_a }]")).is_err(),
        "a records/1 class takes no refs"
    );
}

#[test]
fn tables_name_a_part_field_on_a_graph_class() {
    let m = parse(&graph_class(
        ", tables: [{ title: T, at: zz_list, key: zz_k, columns: [zz_a, zz_b] }]",
    ))
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(m.documents[0].shape, Shape::PartsLinks);
    assert_eq!(m.documents[0].tables.len(), 1);
    assert_eq!(m.documents[0].tables[0].at, "zz_list");
}

const LIST_REF: &str = ", refs: [{ field: 'zz_list[].zz_to', carries: zz_name, split: '.' }]";

#[test]
fn a_list_ref_makes_one_link_per_record_from_the_holder_to_the_text_before_split() {
    let g = read(
        LIST_REF,
        "parts:\n  zz_h:\n    block: b\n    zz_list:\n      - { zz_to: zz_t.zz_port, zz_name: zz_c, zz_w: 3 }\n      - { zz_to: zz_t }\n      - { zz_to: zz_gone.zz_port, zz_name: zz_c }\n      - { zz_other: 1 }\n      - 7\n  zz_t: { block: b }\nlinks:\n  - { from: zz_t, to: zz_h, carries: zz_back }\n",
    );
    let field = s("zz_list[].zz_to");
    assert_eq!(
        links(&g),
        vec![
            (
                String::from("zz_t->zz_h:zz_back"),
                s("zz_t"),
                s("zz_h"),
                s("zz_back"),
                None
            ),
            (
                String::from("zz_h->zz_t:zz_c"),
                s("zz_h"),
                s("zz_t"),
                s("zz_c"),
                field.clone()
            ),
            (
                String::from("zz_h->zz_t:?"),
                s("zz_h"),
                s("zz_t"),
                None,
                field.clone()
            ),
            (
                String::from("zz_h->zz_gone:zz_c"),
                s("zz_h"),
                s("zz_gone"),
                s("zz_c"),
                field.clone()
            ),
        ],
        "a record without the key, and an item that is no record, make none"
    );
    assert_eq!(
        Value::Object(g.links[1].fields.clone()),
        json!({"zz_to": "zz_t.zz_port", "zz_w": 3}),
        "the record's keys but the carries key"
    );
    assert_eq!(
        Value::Object(g.links[2].fields.clone()),
        json!({"zz_to": "zz_t"})
    );
    assert!(g.part("zz_gone").is_none(), "a ghost end adds no part");
    assert_eq!(g.parts.len(), 2);
    let value = serde_json::to_value(&g).unwrap();
    assert_eq!(
        schema_errors("metaspec-graph-1.schema.json", &value),
        Vec::<String>::new()
    );
}

#[test]
fn a_name_ref_makes_a_link_per_text_without_split_the_whole_text() {
    let g = read(
        ", refs: [{ field: zz_one, carries: zz_name }]",
        "parts:\n  zz_h: { block: b, zz_one: zz_t.zz_port, zz_name: zz_c }\n  zz_k: { block: b, zz_one: [zz_t, zz_h, { zz_x: 1 }] }\n  zz_t: { block: b, zz_one: '' }\n  zz_u: { block: b, zz_one: { zz_x: zz_t } }\n",
    );
    let field = s("zz_one");
    assert_eq!(
        links(&g),
        vec![
            (
                String::from("zz_h->zz_t.zz_port:zz_c"),
                s("zz_h"),
                s("zz_t.zz_port"),
                s("zz_c"),
                field.clone()
            ),
            (
                String::from("zz_k->zz_t:?"),
                s("zz_k"),
                s("zz_t"),
                None,
                field.clone()
            ),
            (
                String::from("zz_k->zz_h:?"),
                s("zz_k"),
                s("zz_h"),
                None,
                field.clone()
            ),
        ],
        "a list of texts gives one link each; an empty text, a mapping and a record in the list none"
    );
    assert!(g.links.iter().all(|l| l.fields.is_empty()));
}

#[test]
fn a_marked_target_is_read_as_its_value_and_stays_a_marker_of_its_part() {
    let g = read(
        LIST_REF,
        "parts:\n  zz_h:\n    block: b\n    zz_list:\n      - { zz_to: { value: zz_t.zz_port, vary: [zz_t.zz_port, zz_u.zz_port] }, zz_name: { value: zz_c, vary: [zz_c, zz_d] } }\n  zz_t: { block: b }\n  zz_u: { block: b }\n",
    );
    assert_eq!(
        links(&g),
        vec![(
            String::from("zz_h->zz_t:zz_c"),
            s("zz_h"),
            s("zz_t"),
            s("zz_c"),
            s("zz_list[].zz_to")
        )]
    );
    assert_eq!(
        Value::Object(g.links[0].fields.clone()),
        json!({"zz_to": "zz_t.zz_port"})
    );
    assert!(
        g.links[0].markers.is_empty(),
        "the marker stays on its part"
    );
    let paths: Vec<&str> = g
        .part("zz_h")
        .unwrap()
        .markers
        .iter()
        .map(|m| m.path.as_str())
        .collect();
    assert_eq!(paths, ["zz_list.0.zz_to", "zz_list.0.zz_name"]);
}

#[test]
fn a_derived_link_that_repeats_an_id_gets_the_next_number() {
    let g = read(
        LIST_REF,
        "parts:\n  zz_h: { block: b, zz_list: [{ zz_to: zz_t, zz_name: zz_c }, { zz_to: zz_t.zz_q, zz_name: zz_c }] }\n  zz_t: { block: b }\nlinks:\n  - { from: zz_h, to: zz_t, carries: zz_c }\n",
    );
    let ids: Vec<&str> = g.links.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(
        ids,
        ["zz_h->zz_t:zz_c", "zz_h->zz_t:zz_c#2", "zz_h->zz_t:zz_c#3"]
    );
}

#[test]
fn refs_in_declared_order_per_part_in_document_order() {
    let g = read(
        ", refs: [{ field: zz_b }, { field: zz_a }]",
        "parts:\n  zz_h: { block: b, zz_a: zz_t, zz_b: zz_t }\n  zz_t: { block: b, zz_a: zz_h }\n",
    );
    let ids: Vec<(&str, Option<&str>)> = g
        .links
        .iter()
        .map(|l| (l.id.as_str(), l.added_by.as_deref()))
        .collect();
    assert_eq!(
        ids,
        [
            ("zz_h->zz_t:?", Some("zz_b")),
            ("zz_h->zz_t:?#2", Some("zz_a")),
            ("zz_t->zz_h:?", Some("zz_a")),
        ]
    );
}

/// The values a ref of a fixture class names in a raw document, per holder: `(holder, text)`.
fn ref_values(field: &str, doc: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let Some(Value::Object(parts)) = doc.get("parts") else {
        return out;
    };
    let (name, key) = match field.split_once("[].") {
        Some((n, k)) => (n, Some(k)),
        None => (field, None),
    };
    for (id, part) in parts {
        let texts: Vec<&Value> = match (part.get(name), key) {
            (Some(Value::Array(items)), Some(k)) => items.iter().filter_map(|i| i.get(k)).collect(),
            (Some(Value::Array(items)), None) => items.iter().collect(),
            (Some(v), None) => vec![v],
            _ => Vec::new(),
        };
        for t in texts {
            let t = graph::marked(t).map_or_else(|| t.clone(), |m| m.value);
            if let Some(text) = t.as_str().filter(|x| !x.is_empty()) {
                out.push((id.clone(), text.to_string()));
            }
        }
    }
    out
}

#[test]
fn every_fixture_document_adds_one_link_per_ref_value_and_keeps_its_own_links() {
    let mut derived = 0;
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        for (class, documents) in pack.manifest.documents.iter().zip(&pack.documents) {
            if class.shape != Shape::PartsLinks {
                continue;
            }
            for document in documents {
                let doc = document.value.clone().expect("YAML");
                let g = graph::read(class, &document.path, &doc);
                let own = doc["links"].as_array().map_or(0, Vec::len);
                let (added, kept): (Vec<_>, Vec<_>) =
                    g.links.iter().partition(|l| l.added_by.is_some());
                assert_eq!(kept.len(), own, "{name} {}", document.path);
                let mut want = Vec::new();
                for r in &class.refs {
                    for (holder, text) in ref_values(&r.field, &doc) {
                        let to = match &r.split {
                            Some(sp) => text.split(sp.as_str()).next().unwrap_or("").to_string(),
                            None => text,
                        };
                        want.push((holder, to, r.field.clone()));
                    }
                }
                want.sort();
                let mut got: Vec<(String, String, String)> = added
                    .iter()
                    .map(|l| {
                        (
                            l.from.clone().unwrap(),
                            l.to.clone().unwrap(),
                            l.added_by.clone().unwrap(),
                        )
                    })
                    .collect();
                got.sort();
                assert_eq!(got, want, "{name} {}", document.path);
                derived += added.len();
            }
        }
    }
    assert!(
        derived >= 3,
        "a fixture class declares refs: {derived} links added"
    );
}
