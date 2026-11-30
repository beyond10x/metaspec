//! Adversary pass 1 on story:graph-variant-diff (D490 to D499): the comparison of two graphs on
//! the edges the unit's own cases leave out. Hand-built graphs of invented `zz_` words with stub
//! digests; no pack and no tool.

use metaspec_core::diff::{self, Change, Entry, Kind, Summary, Variant};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::DocumentClass;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const DEPTH: usize = 3;

fn class() -> DocumentClass {
    serde_json::from_value(json!({
        "class": "zz_c",
        "title": "ZZ",
        "paths": ["*.yaml"],
        "shape": "parts-links/1",
        "name": "name",
        "contain": { "in": "zz_in" },
        "nests": { "field": "zz_holds" },
        "refs": [{ "field": "zz_to" }],
        "views": [{ "id": "v", "title": "V", "layout": "nested" }]
    }))
    .unwrap()
}

fn stub(n: u8) -> String {
    format!("sha256:{}", format!("{n:02x}").repeat(32))
}

fn doc(path: &str, body: Value) -> Graph {
    let mut value = body;
    value["name"] = Value::from(path);
    graph::read(&class(), path, &value)
}

fn read(path: &str, parts: Value, links: Value) -> Graph {
    doc(path, json!({ "parts": parts, "links": links }))
}

fn outer(path: &str, holds: &str) -> Graph {
    read(
        path,
        json!({ "zz_outer": { "block": "zz_x", "zz_holds": holds }, "zz_side": { "block": "zz_y" } }),
        json!([{ "from": "zz_side", "to": "zz_outer", "carries": "zz_op" }]),
    )
}

fn inner(path: &str, size: i64) -> Graph {
    read(
        path,
        json!({ "zz_p": { "block": "zz_x", "zz_size": size }, "zz_q": { "block": "zz_y" } }),
        json!([{ "from": "zz_q", "to": "zz_p", "carries": "zz_op" }]),
    )
}

fn run(base: &Graph, other: &Graph, documents: &BTreeMap<String, Graph>) -> Vec<Entry> {
    let resolve = |d: &str| documents.get(d);
    diff::compare(
        Variant {
            graph: base,
            digest: Some("sha256:base"),
        },
        Variant {
            graph: other,
            digest: Some("sha256:other"),
        },
        &resolve,
        DEPTH,
    )
}

fn run_from(
    base: (&Graph, &str),
    other: (&Graph, &str),
    documents: &BTreeMap<String, Graph>,
) -> Vec<Entry> {
    let resolve = |d: &str| documents.get(d);
    diff::compare(
        Variant {
            graph: base.0,
            digest: Some(base.1),
        },
        Variant {
            graph: other.0,
            digest: Some(other.1),
        },
        &resolve,
        DEPTH,
    )
}

fn entry(kind: Kind, path: &[&str], change: Change, fields: &[&str]) -> Entry {
    Entry {
        kind,
        path: path.iter().map(|s| s.to_string()).collect(),
        change,
        fields: fields.iter().map(|s| s.to_string()).collect(),
    }
}

/// Equal content written in another order: the parts' mapping, the keys inside a field and the
/// list of links reordered. No entry.
#[test]
fn vdiff_adv_reordered_keys_parts_and_links_are_no_change() {
    let a = read(
        "zz/a.yaml",
        json!({
            "zz_a": { "block": "zz_x", "zz_cfg": { "zz_k1": 1, "zz_k2": [1, 2] } },
            "zz_b": { "block": "zz_y" }
        }),
        json!([
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op" },
            { "from": "zz_b", "to": "zz_a", "carries": "zz_back" }
        ]),
    );
    let b = read(
        "zz/b.yaml",
        json!({
            "zz_b": { "block": "zz_y" },
            "zz_a": { "zz_cfg": { "zz_k2": [1, 2], "zz_k1": 1 }, "block": "zz_x" }
        }),
        json!([
            { "carries": "zz_back", "to": "zz_a", "from": "zz_b" },
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op" }
        ]),
    );
    assert_eq!(run(&a, &b, &BTreeMap::new()), Vec::<Entry>::new());
}

/// Two links with the same ends and name (the second is `#2`), written in the other order in the
/// other document: the same two links, so no entry. D493 b identifies a link by its id as it is,
/// and the id of a repeat is its position among the repeats.
#[test]
fn vdiff_adv_swapped_repeats_of_one_link_are_no_change() {
    let parts = json!({ "zz_a": { "block": "zz_x" }, "zz_b": { "block": "zz_y" } });
    let a = read(
        "zz/a.yaml",
        parts.clone(),
        json!([
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op", "zz_rate": 1 },
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op", "zz_rate": 2 }
        ]),
    );
    let b = read(
        "zz/b.yaml",
        parts,
        json!([
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op", "zz_rate": 2 },
            { "from": "zz_a", "to": "zz_b", "carries": "zz_op", "zz_rate": 1 }
        ]),
    );
    assert_eq!(run(&a, &b, &BTreeMap::new()), Vec::<Entry>::new());
}

/// A part that nests a document compared by its graph: only the field that holds the digest
/// (the class's `nests.field`) is left out (D493). Another field of the part that happens to hold
/// the same digest text, and changes with it, is a field that differs.
#[test]
fn vdiff_adv_a_second_field_with_the_nested_digest_text_still_counts() {
    let (d1, d2) = (stub(1), stub(2));
    let docs: BTreeMap<String, Graph> = [
        (d1.clone(), inner("zz/inner-a.yaml", 1)),
        (d2.clone(), inner("zz/inner-b.yaml", 1)),
    ]
    .into();
    let one = |d: &str| {
        read(
            "zz/a.yaml",
            json!({ "zz_outer": { "block": "zz_x", "zz_holds": d, "zz_pin": d } }),
            json!([]),
        )
    };
    assert_eq!(
        run(&one(&d1), &one(&d2), &docs),
        vec![entry(
            Kind::Part,
            &["zz_outer"],
            Change::Changed,
            &["zz_pin"]
        )]
    );
}

/// A chain that closes on the base side only: base x nests y nests x, other x2 nests y2 nests a
/// plain document. Cut where the base's chain closes, the digest's text compared (D492).
#[test]
fn vdiff_adv_a_chain_that_closes_on_one_side_only_is_cut_there() {
    let (x, y, x2, y2, z) = (stub(1), stub(2), stub(3), stub(4), stub(5));
    let docs: BTreeMap<String, Graph> = [
        (x.clone(), outer("zz/x.yaml", &y)),
        (y.clone(), outer("zz/y.yaml", &x)),
        (x2.clone(), outer("zz/x2.yaml", &y2)),
        (y2.clone(), outer("zz/y2.yaml", &z)),
        (z.clone(), inner("zz/z.yaml", 1)),
    ]
    .into();
    let want = vec![
        entry(Kind::Part, &["zz_outer"], Change::Inside, &[]),
        entry(
            Kind::Part,
            &["zz_outer", "zz_outer"],
            Change::Changed,
            &["zz_holds"],
        ),
    ];
    assert_eq!(run_from((&docs[&x], &x), (&docs[&x2], &x2), &docs), want);
    // And on the other side only.
    assert_eq!(run_from((&docs[&x2], &x2), (&docs[&x], &x), &docs), want);
}

/// `border` for a part on the border of one document only, `added_by` for a link the other
/// writes in `links` instead of making it from a refs field (D493).
#[test]
fn vdiff_adv_border_and_added_by_are_named_fields() {
    let a = doc(
        "zz/a.yaml",
        json!({
            "parts": { "zz_a": { "block": "zz_x", "zz_to": "zz_b" }, "zz_b": { "block": "zz_y" } },
            "links": [],
            "border": ["zz_b"]
        }),
    );
    let b = doc(
        "zz/b.yaml",
        json!({
            "parts": { "zz_a": { "block": "zz_x" }, "zz_b": { "block": "zz_y" } },
            "links": [{ "from": "zz_a", "to": "zz_b" }]
        }),
    );
    assert_eq!(a.links.len(), 1);
    assert_eq!(a.links[0].added_by.as_deref(), Some("zz_to"));
    assert_eq!(b.links[0].id, a.links[0].id);
    assert_eq!(
        run(&a, &b, &BTreeMap::new()),
        vec![
            entry(Kind::Part, &["zz_a"], Change::Changed, &["zz_to"]),
            entry(Kind::Part, &["zz_b"], Change::Changed, &["border"]),
            entry(
                Kind::Link,
                &[a.links[0].id.as_str()],
                Change::Changed,
                &["added_by"]
            ),
        ]
    );
}

/// `summary` counts each change in its own place: 3 added, 2 removed, 1 changed, 0 inside.
#[test]
fn vdiff_adv_summary_counts_each_change_in_its_own_place() {
    let a = read(
        "zz/a.yaml",
        json!({
            "zz_keep": { "block": "zz_x", "zz_size": 1 },
            "zz_gone1": { "block": "zz_x" },
            "zz_gone2": { "block": "zz_x" }
        }),
        json!([]),
    );
    let b = read(
        "zz/b.yaml",
        json!({
            "zz_keep": { "block": "zz_x", "zz_size": 2 },
            "zz_new1": { "block": "zz_x" },
            "zz_new2": { "block": "zz_x" },
            "zz_new3": { "block": "zz_x" }
        }),
        json!([]),
    );
    let found = run(&a, &b, &BTreeMap::new());
    assert_eq!(found.len(), 6);
    assert_eq!(
        serde_json::to_value(Summary::of(&found)).unwrap(),
        json!({ "added": 3, "removed": 2, "changed": 1, "inside": 0 })
    );
}
