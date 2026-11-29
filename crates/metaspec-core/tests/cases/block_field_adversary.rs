//! Adversarial cases of `blocks.field`: the boundaries of the word a listed field holds, the
//! pack check that reads the graph through the listed fields, and the graph format's own words
//! about `Part.fields`. Every field name and word is invented (`zz_*`); a pack's blocks and
//! views are read from its manifest at run time.

use super::common::{block_names, load_pack, load_with_block_field, packs, repo};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest::{Collapse, Shape};
use serde_json::Value;

const FIELD_A: &str = "zz_field_a";
const FIELD_B: &str = "zz_field_b";
const WORD_B: &str = "zz_word_b";

/// For each fixture pack: the graph of a document with the parts `parts` (YAML flow text), read
/// with `blocks.field` set to `field` and `blocks.aliases` from `aliases`, each alias word mapped
/// to the pack's first block; with the name of the pack and that block.
fn read(field: Value, aliases: &[&str], parts: &str) -> Vec<(String, Graph, String)> {
    let mut out = Vec::new();
    for (name, dir) in packs() {
        let target = block_names(&dir)[0].clone();
        let pairs: Vec<(&str, &str)> = aliases.iter().map(|w| (*w, target.as_str())).collect();
        let (report, pack) = load_with_block_field(&dir, field.clone(), &pairs);
        assert!(report.valid, "{name}: {:?}", report.errors);
        let pack = pack.expect("loads");
        let class = pack
            .manifest
            .documents
            .iter()
            .find(|c| c.shape == Shape::PartsLinks)
            .expect("a parts-links/1 class");
        let doc: Value =
            serde_yaml_ng::from_str(&format!("n: x\nparts: {parts}\nlinks: []\n")).unwrap();
        let blocks = pack.manifest.blocks();
        let g =
            graph::read_with_aliases(class, "d/x.yaml", &doc, &blocks.fields(), &blocks.aliases);
        out.push((name, g, target));
    }
    out
}

fn two_fields() -> Value {
    serde_json::json!([FIELD_A, FIELD_B])
}

/// An empty text is no word: the first listed field that holds `""` is passed over to the next,
/// as a mapping, a list or null is, and the part does not get the block `""` (which no view's
/// `blocks`, no `hubs.blocks` and no `collapse.blocks` can name, since each is a `$defs/key`).
#[test]
fn block_field_adv_empty_text_is_passed_over() {
    let parts = format!("{{ a: {{ {FIELD_A}: \"\", {FIELD_B}: {WORD_B} }} }}");
    for (name, g, _) in read(two_fields(), &[], &parts) {
        assert_eq!(
            g.part("a").unwrap().block.as_deref(),
            Some(WORD_B),
            "{name}: an empty text in the first listed field"
        );
    }
}

/// Null in the first listed field is no word: the next listed field gives it.
#[test]
fn block_field_adv_null_is_passed_over() {
    let parts = format!("{{ a: {{ {FIELD_A}: null, {FIELD_B}: {WORD_B} }} }}");
    for (name, g, _) in read(two_fields(), &[], &parts) {
        assert_eq!(
            g.part("a").unwrap().block.as_deref(),
            Some(WORD_B),
            "{name}"
        );
    }
}

/// A list in the first listed field is passed over (D73 names a mapping or a list).
#[test]
fn block_field_adv_list_is_passed_over() {
    let parts = format!("{{ a: {{ {FIELD_A}: [zz_word_a], {FIELD_B}: {WORD_B} }} }}");
    for (name, g, _) in read(two_fields(), &[], &parts) {
        assert_eq!(
            g.part("a").unwrap().block.as_deref(),
            Some(WORD_B),
            "{name}"
        );
    }
}

/// A number and a boolean in a listed field are words, read as their text, and an alias of that
/// text names their block.
#[test]
fn block_field_adv_number_and_boolean_take_their_alias() {
    let parts =
        format!("{{ a: {{ {FIELD_A}: 7 }}, b: {{ {FIELD_A}: true }}, c: {{ {FIELD_A}: 8 }} }}");
    for (name, g, target) in read(Value::from(FIELD_A), &["7", "true"], &parts) {
        assert_eq!(
            g.part("a").unwrap().block.as_deref(),
            Some(target.as_str()),
            "{name}"
        );
        assert_eq!(
            g.part("b").unwrap().block.as_deref(),
            Some(target.as_str()),
            "{name}"
        );
        assert_eq!(g.part("c").unwrap().block.as_deref(), Some("8"), "{name}");
    }
}

/// A listed field whose name is also an alias word: field names and words do not mix.
#[test]
fn block_field_adv_field_named_like_an_alias_word() {
    let parts = "{ a: { zz_word_a: zz_word_a }, b: { zz_word_a: zz_other } }";
    for (name, g, target) in read(Value::from("zz_word_a"), &["zz_word_a"], parts) {
        assert_eq!(
            g.part("a").unwrap().block.as_deref(),
            Some(target.as_str()),
            "{name}"
        );
        assert_eq!(
            g.part("b").unwrap().block.as_deref(),
            Some("zz_other"),
            "{name}"
        );
    }
}

/// An alias of an alias is refused: an alias target is a block, and an alias word is none.
#[test]
fn block_field_adv_alias_of_an_alias_is_refused() {
    for (name, dir) in packs() {
        let target = block_names(&dir)[0].clone();
        let (report, _) = load_with_block_field(
            &dir,
            serde_json::json!(["block", "kind"]),
            &[("zz_word_a", target.as_str()), ("zz_word_b", "zz_word_a")],
        );
        assert!(!report.valid, "{name}");
        assert!(
            report
                .errors
                .iter()
                .any(|i| i.code == "manifest_invalid" && i.subject == "alias:zz_word_b"),
            "{name}: {:?}",
            report.errors
        );
    }
}

/// `metaspec pack check` reads each document's graph through the listed fields: with
/// `blocks.field: zz_field_a`, which no part of a fixture document writes, no part has a block,
/// so every `collapse.groups` entry with `by` names a field that no part of its block has
/// (`view_unknown_group_field`); with the fixture's own manifest none does.
#[test]
fn block_field_adv_pack_check_reads_the_listed_field() {
    let mut views = 0;
    for (name, dir) in packs() {
        let (plain, pack) = load_pack(&dir);
        let pack = pack.expect("loads");
        let mut subjects = Vec::new();
        for class in &pack.manifest.documents {
            for view in &class.views {
                if let Some(Collapse::Blocks(c)) = &view.collapse
                    && c.groups.iter().any(|g| g.by.is_some())
                {
                    subjects.push(format!("view:{}/{}", class.class, view.id));
                }
            }
        }
        let (moved, _) = load_with_block_field(&dir, Value::from(FIELD_A), &[]);
        let unknown = |r: &metaspec_core::Report, s: &str| {
            r.warnings
                .iter()
                .any(|i| i.code == "view_unknown_group_field" && i.subject == s)
        };
        for s in &subjects {
            assert!(
                !unknown(&plain, s),
                "{name}: {s} warns with the fixture's manifest"
            );
            assert!(
                unknown(&moved, s),
                "{name}: {s} does not warn with blocks.field {FIELD_A}: {:?}",
                moved.warnings
            );
            views += 1;
        }
    }
    assert!(views >= 1, "a fixture view with collapse.groups and by");
}

/// The graph format says what `Part.fields` holds; since `blocks.field`, a part's key `block` is
/// in it when `block` is not listed (`block_field_unlisted_block_key_is_a_field`). The schema of
/// `metaspec-graph/1` still says "Every field but `block`", which a consumer of the graph reads
/// as the contract.
#[test]
fn block_field_adv_graph_schema_names_blocks_field_for_fields() {
    let text = std::fs::read_to_string(repo().join("schema/metaspec-graph-1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let said = schema["properties"]["parts"]["items"]["properties"]["fields"]["description"]
        .as_str()
        .expect("a description of fields");
    assert!(
        said.contains("blocks.field"),
        "the graph schema says of Part.fields: {said}"
    );
}
