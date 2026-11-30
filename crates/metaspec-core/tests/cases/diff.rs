//! Two variants of a document (story:graph-variant-diff, D490 to D499): what differs between two
//! graphs, part by part and link by link, into the documents their parts nest. Hand-built graphs
//! of invented `zz_` words with stub digests; no pack and no tool.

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
        "views": [{ "id": "v", "title": "V", "layout": "nested" }]
    }))
    .unwrap()
}

fn stub(n: u8) -> String {
    format!("sha256:{}", format!("{n:02x}").repeat(32))
}

fn read(path: &str, parts: Value, links: Value) -> Graph {
    graph::read(
        &class(),
        path,
        &json!({ "name": path, "parts": parts, "links": links }),
    )
}

/// An outer document: `zz_outer` nests `holds`, `zz_side` links to it.
fn outer(path: &str, holds: &str) -> Graph {
    read(
        path,
        json!({ "zz_outer": { "block": "zz_x", "zz_holds": holds }, "zz_side": { "block": "zz_y" } }),
        json!([{ "from": "zz_side", "to": "zz_outer", "carries": "zz_op" }]),
    )
}

/// An inner document: `zz_p` of size `size`, `zz_q` linking to it.
fn inner(path: &str, size: i64) -> Graph {
    read(
        path,
        json!({ "zz_p": { "block": "zz_x", "zz_size": size }, "zz_q": { "block": "zz_y" } }),
        json!([{ "from": "zz_q", "to": "zz_p", "carries": "zz_op" }]),
    )
}

fn run(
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

#[test]
fn vdiff_one_nested_marks_the_inner_part_changed_and_the_nesting_part_inside() {
    let (d1, d2) = (stub(1), stub(2));
    let docs: BTreeMap<String, Graph> = [
        (d1.clone(), inner("zz/inner-a.yaml", 1)),
        (d2.clone(), inner("zz/inner-b.yaml", 2)),
    ]
    .into();
    let a = outer("zz/a.yaml", &d1);
    let b = outer("zz/b.yaml", &d2);
    let found = run((&a, &stub(90)), (&b, &stub(91)), &docs);
    assert_eq!(
        found,
        vec![
            entry(Kind::Part, &["zz_outer"], Change::Inside, &[]),
            entry(
                Kind::Part,
                &["zz_outer", "zz_p"],
                Change::Changed,
                &["zz_size"]
            ),
        ]
    );
    // Exactly one changed part; the nesting part is inside; nothing else is named.
    let changed: Vec<&Entry> = found
        .iter()
        .filter(|e| e.change == Change::Changed)
        .collect();
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].path, ["zz_outer", "zz_p"]);
    assert_eq!(
        Summary::of(&found),
        Summary {
            added: 0,
            removed: 0,
            changed: 1,
            inside: 1
        }
    );
}

#[test]
fn vdiff_equal_the_same_graph_against_itself_gives_no_change_and_a_zero_summary() {
    let d1 = stub(1);
    let docs: BTreeMap<String, Graph> = [(d1.clone(), inner("zz/inner.yaml", 1))].into();
    let a = outer("zz/a.yaml", &d1);
    let found = run((&a, &stub(90)), (&a, &stub(90)), &docs);
    assert_eq!(found, Vec::<Entry>::new());
    let summary = Summary::of(&found);
    assert_eq!(
        summary,
        Summary {
            added: 0,
            removed: 0,
            changed: 0,
            inside: 0
        }
    );
    assert_eq!(
        serde_json::to_value(summary).unwrap(),
        json!({ "added": 0, "removed": 0, "changed": 0, "inside": 0 })
    );
    // The same document under another path and name is no change either.
    let moved = outer("zz/elsewhere.yaml", &d1);
    assert_eq!(
        run((&a, &stub(90)), (&moved, &stub(92)), &docs),
        Vec::<Entry>::new()
    );
}

#[test]
fn vdiff_added_removed_parts_and_links_are_named_with_their_side() {
    let base = read(
        "zz/base.yaml",
        json!({ "zz_a": { "block": "zz_x" }, "zz_b": { "block": "zz_y" } }),
        json!([{ "from": "zz_b", "to": "zz_a", "carries": "zz_op" }]),
    );
    let other = read(
        "zz/other.yaml",
        json!({ "zz_a": { "block": "zz_x" }, "zz_c": { "block": "zz_y" } }),
        json!([{ "from": "zz_c", "to": "zz_a", "carries": "zz_op" }]),
    );
    let found = run((&base, &stub(90)), (&other, &stub(91)), &BTreeMap::new());
    assert_eq!(
        found,
        vec![
            entry(Kind::Part, &["zz_b"], Change::Removed, &[]),
            entry(Kind::Part, &["zz_c"], Change::Added, &[]),
            entry(Kind::Link, &["zz_b->zz_a:zz_op"], Change::Removed, &[]),
            entry(Kind::Link, &["zz_c->zz_a:zz_op"], Change::Added, &[]),
        ]
    );
}

#[test]
fn vdiff_digest_only_equal_inner_graphs_are_no_change_and_an_unknown_digest_is_text() {
    let (d1, d3) = (stub(1), stub(3));
    // Two digests whose documents read as equal graphs (another path and name).
    let docs: BTreeMap<String, Graph> = [
        (d1.clone(), inner("zz/inner.yaml", 1)),
        (d3.clone(), inner("zz/inner-copy.yaml", 1)),
    ]
    .into();
    let a = outer("zz/a.yaml", &d1);
    let b = outer("zz/b.yaml", &d3);
    assert_eq!(
        run((&a, &stub(90)), (&b, &stub(91)), &docs),
        Vec::<Entry>::new()
    );
    // A digest no document has, on either side: compared as text, the nesting part changed.
    let unknown = format!("sha256:{}", "0".repeat(64));
    let c = outer("zz/c.yaml", &unknown);
    let want = vec![entry(
        Kind::Part,
        &["zz_outer"],
        Change::Changed,
        &["zz_holds"],
    )];
    assert_eq!(run((&a, &stub(90)), (&c, &stub(91)), &docs), want);
    assert_eq!(run((&c, &stub(91)), (&a, &stub(90)), &docs), want);
    // The same unknown digest on both sides is the same text: no change.
    assert_eq!(
        run((&c, &stub(91)), (&c, &stub(91)), &docs),
        Vec::<Entry>::new()
    );
}

#[test]
fn vdiff_cycle_depth_a_chain_that_closes_or_passes_the_depth_is_cut() {
    // A chain past the depth on both sides, differing only at its far end: cut at the depth,
    // where the digests are compared as text.
    let n = DEPTH + 3;
    let left: Vec<String> = (0..n).map(|i| stub(10 + i as u8)).collect();
    let right: Vec<String> = (0..n).map(|i| stub(40 + i as u8)).collect();
    let mut docs = BTreeMap::new();
    for i in 0..n {
        let leaf = |size| inner(&format!("zz/leaf{i}-{size}.yaml"), size);
        let (l, r) = match (left.get(i + 1), right.get(i + 1)) {
            (Some(l), Some(r)) => (
                outer(&format!("zz/l{i}.yaml"), l),
                outer(&format!("zz/r{i}.yaml"), r),
            ),
            _ => (leaf(1), leaf(2)),
        };
        docs.insert(left[i].clone(), l);
        docs.insert(right[i].clone(), r);
    }
    let found = run(
        (&docs[&left[0]], &left[0]),
        (&docs[&right[0]], &right[0]),
        &docs,
    );
    let path: Vec<&str> = vec!["zz_outer"; DEPTH + 1];
    let mut want: Vec<Entry> = (1..=DEPTH)
        .map(|k| entry(Kind::Part, &path[..k], Change::Inside, &[]))
        .collect();
    want.push(entry(Kind::Part, &path, Change::Changed, &["zz_holds"]));
    assert_eq!(found, want);

    // A chain that closes: x nests y nests x, against x2 nests y2 nests x2. Cut where it closes.
    let (x, y, x2, y2) = (stub(1), stub(2), stub(3), stub(4));
    let docs: BTreeMap<String, Graph> = [
        (x.clone(), outer("zz/x.yaml", &y)),
        (y.clone(), outer("zz/y.yaml", &x)),
        (x2.clone(), outer("zz/x2.yaml", &y2)),
        (y2.clone(), outer("zz/y2.yaml", &x2)),
    ]
    .into();
    let found = run((&docs[&x], &x), (&docs[&x2], &x2), &docs);
    assert_eq!(
        found,
        vec![
            entry(Kind::Part, &["zz_outer"], Change::Inside, &[]),
            entry(
                Kind::Part,
                &["zz_outer", "zz_outer"],
                Change::Changed,
                &["zz_holds"]
            ),
        ]
    );
    // A document that nests itself, against one that nests itself: cut at once.
    let (s1, s2) = (stub(5), stub(6));
    let docs: BTreeMap<String, Graph> = [
        (s1.clone(), outer("zz/s1.yaml", &s1)),
        (s2.clone(), outer("zz/s2.yaml", &s2)),
    ]
    .into();
    assert_eq!(
        run((&docs[&s1], &s1), (&docs[&s2], &s2), &docs),
        vec![entry(
            Kind::Part,
            &["zz_outer"],
            Change::Changed,
            &["zz_holds"]
        )]
    );
}

#[test]
fn vdiff_determinism_changes_follow_the_stated_order() {
    // Parts of the base in its order (removed, changed), then added parts in the other's order;
    // then links the same way. A nesting part's inner entries follow it at once.
    let d1 = stub(1);
    let d2 = stub(2);
    let docs: BTreeMap<String, Graph> = [
        (d1.clone(), inner("zz/i1.yaml", 1)),
        (d2.clone(), inner("zz/i2.yaml", 2)),
    ]
    .into();
    let base = read(
        "zz/base.yaml",
        json!({
            "zz_m": { "block": "zz_x", "zz_size": 1 },
            "zz_gone": { "block": "zz_x" },
            "zz_outer": { "block": "zz_x", "zz_holds": d1 },
            "zz_a": { "block": "zz_y" }
        }),
        json!([
            { "from": "zz_a", "to": "zz_m", "carries": "zz_op", "zz_rate": 1 },
            { "from": "zz_a", "to": "zz_gone", "carries": "zz_op" }
        ]),
    );
    let other = read(
        "zz/other.yaml",
        json!({
            "zz_new2": { "block": "zz_y" },
            "zz_m": { "block": "zz_w", "zz_size": 2 },
            "zz_outer": { "block": "zz_x", "zz_holds": d2 },
            "zz_a": { "block": "zz_y" },
            "zz_new1": { "block": "zz_y" }
        }),
        json!([
            { "from": "zz_new1", "to": "zz_m", "carries": "zz_op" },
            { "from": "zz_a", "to": "zz_m", "carries": "zz_op", "zz_rate": 2 }
        ]),
    );
    let one = run((&base, &stub(90)), (&other, &stub(91)), &docs);
    let two = run((&base, &stub(90)), (&other, &stub(91)), &docs);
    assert_eq!(
        serde_json::to_string(&one).unwrap(),
        serde_json::to_string(&two).unwrap()
    );
    assert_eq!(
        one,
        vec![
            entry(
                Kind::Part,
                &["zz_m"],
                Change::Changed,
                &["block", "zz_size"]
            ),
            entry(Kind::Part, &["zz_gone"], Change::Removed, &[]),
            entry(Kind::Part, &["zz_outer"], Change::Inside, &[]),
            entry(
                Kind::Part,
                &["zz_outer", "zz_p"],
                Change::Changed,
                &["zz_size"]
            ),
            entry(Kind::Part, &["zz_new2"], Change::Added, &[]),
            entry(Kind::Part, &["zz_new1"], Change::Added, &[]),
            entry(
                Kind::Link,
                &["zz_a->zz_m:zz_op"],
                Change::Changed,
                &["zz_rate"]
            ),
            entry(Kind::Link, &["zz_a->zz_gone:zz_op"], Change::Removed, &[]),
            entry(Kind::Link, &["zz_new1->zz_m:zz_op"], Change::Added, &[]),
        ]
    );
    assert_eq!(
        serde_json::to_value(&one[0]).unwrap(),
        json!({ "kind": "part", "path": ["zz_m"], "change": "changed", "fields": ["block", "zz_size"] })
    );
}

#[test]
fn vdiff_markers_count_by_their_value_and_not_by_their_range() {
    let one = |vary: Value, value: i64| {
        read(
            "zz/m.yaml",
            json!({ "zz_a": { "block": "zz_x", "zz_size": { "value": value, "vary": vary } } }),
            json!([]),
        )
    };
    let a = one(json!([1, 2]), 1);
    let b = one(json!([1, 2, 3]), 1);
    let c = one(json!([1, 2]), 2);
    let none = BTreeMap::new();
    assert_eq!(
        run((&a, &stub(1)), (&b, &stub(2)), &none),
        Vec::<Entry>::new()
    );
    assert_eq!(
        run((&a, &stub(1)), (&c, &stub(3)), &none),
        vec![entry(Kind::Part, &["zz_a"], Change::Changed, &["zz_size"])]
    );
}

/// A class whose parts make links from records (`zz_calls[].zz_to`, carrying `zz_how`).
fn class_with_records() -> DocumentClass {
    serde_json::from_value(json!({
        "class": "zz_r",
        "title": "ZZ",
        "paths": ["*.yaml"],
        "shape": "parts-links/1",
        "name": "name",
        "refs": [{ "field": "zz_calls[].zz_to", "carries": "zz_how" }],
        "views": [{ "id": "v", "title": "V", "layout": "nested" }]
    }))
    .unwrap()
}

/// D543: repeats of one link text made from refs records are paired by equal fields first.
/// Swapping two records changes the part's list (`zz_calls`), and no link.
#[test]
fn vdiff_repeats_from_refs_records_are_paired_by_their_fields() {
    let one = |rates: [i64; 2]| {
        let calls: Vec<Value> = rates
            .iter()
            .map(|r| json!({ "zz_to": "zz_b", "zz_how": "zz_op", "zz_rate": r }))
            .collect();
        graph::read(
            &class_with_records(),
            "zz/r.yaml",
            &json!({
                "name": "zz_r",
                "parts": { "zz_a": { "block": "zz_x", "zz_calls": calls }, "zz_b": { "block": "zz_y" } },
                "links": []
            }),
        )
    };
    let (a, b) = (one([1, 2]), one([2, 1]));
    assert_eq!(
        a.links.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
        ["zz_a->zz_b:zz_op", "zz_a->zz_b:zz_op#2"]
    );
    let none = BTreeMap::new();
    assert_eq!(
        run((&a, &stub(1)), (&b, &stub(2)), &none),
        vec![entry(Kind::Part, &["zz_a"], Change::Changed, &["zz_calls"])]
    );
    // One record changed and the two swapped: the equal one pairs across, the rest by its id.
    let c = one([3, 1]);
    assert_eq!(
        run((&a, &stub(1)), (&c, &stub(3)), &none),
        vec![
            entry(Kind::Part, &["zz_a"], Change::Changed, &["zz_calls"]),
            entry(Kind::Link, &["zz_a->zz_b:zz_op#2"], Change::Removed, &[]),
            entry(Kind::Link, &["zz_a->zz_b:zz_op"], Change::Added, &[]),
        ]
    );
}

/// D543: after the pairs by equal fields, a repeat pairs with the one of the same id, so a
/// changed pair has one id in both documents and each scene marks its own edge; a repeat whose
/// id the other document has paired already is removed, or added.
#[test]
fn vdiff_repeats_left_after_the_equal_pairs_pair_by_their_id() {
    let one = |rates: &[i64]| {
        let links: Vec<Value> = rates
            .iter()
            .map(|r| json!({ "from": "zz_a", "to": "zz_b", "carries": "zz_op", "zz_rate": r }))
            .collect();
        read(
            "zz/l.yaml",
            json!({ "zz_a": { "block": "zz_x" }, "zz_b": { "block": "zz_y" } }),
            Value::from(links),
        )
    };
    let none = BTreeMap::new();
    let (x, x2) = ("zz_a->zz_b:zz_op", "zz_a->zz_b:zz_op#2");
    // The second changed: one changed link, its id.
    assert_eq!(
        run((&one(&[1, 2]), &stub(1)), (&one(&[1, 3]), &stub(2)), &none),
        vec![entry(Kind::Link, &[x2], Change::Changed, &["zz_rate"])]
    );
    // The first dropped: the base's second pairs with the other's first, the base's first is
    // removed.
    assert_eq!(
        run((&one(&[1, 2]), &stub(1)), (&one(&[2]), &stub(2)), &none),
        vec![entry(Kind::Link, &[x], Change::Removed, &[])]
    );
    // Three repeats rotated: no change.
    assert_eq!(
        run(
            (&one(&[1, 2, 3]), &stub(1)),
            (&one(&[3, 1, 2]), &stub(2)),
            &none
        ),
        Vec::<Entry>::new()
    );
}

/// D544: the nesting field is the one the class's `nests.field` names, by its name: with equal
/// inner graphs the nesting field is left out and a field that holds the old digest text and
/// does not change is no change; with one digest, a field that moves to another digest text is
/// a field that changed.
#[test]
fn vdiff_the_nesting_field_is_named_by_the_class() {
    let (d1, d2) = (stub(1), stub(2));
    let docs: BTreeMap<String, Graph> = [
        (d1.clone(), inner("zz/inner-a.yaml", 1)),
        (d2.clone(), inner("zz/inner-b.yaml", 1)),
    ]
    .into();
    let one = |holds: &str, pin: &str| {
        read(
            "zz/a.yaml",
            json!({ "zz_outer": { "block": "zz_x", "zz_holds": holds, "zz_pin": pin } }),
            json!([]),
        )
    };
    assert_eq!(
        run(
            (&one(&d1, &d1), &stub(9)),
            (&one(&d2, &d1), &stub(8)),
            &docs
        ),
        Vec::<Entry>::new()
    );
    assert_eq!(
        run(
            (&one(&d1, &d1), &stub(9)),
            (&one(&d1, &d2), &stub(8)),
            &docs
        ),
        vec![entry(
            Kind::Part,
            &["zz_outer"],
            Change::Changed,
            &["zz_pin"]
        )]
    );
}
