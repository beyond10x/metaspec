//! Cases added by the adversarial pass on `story:spec-quality-layering`: the graphs the
//! recorded answer does not hold (a cycle of three blocks, a chord, a cycle through another
//! layer, a cycle across layers, the order of the blocks), a reference through the declared
//! types of another block, the count of references behind a dependency, and a compiled model
//! whose member tables are not maps.
//!
//! Each case takes a fixture pack as loaded and puts a small compiled model and blocks of its
//! own in place of the pack's, so no case runs ess for its graph. The names are invented.

use super::super::common::{load_pack, packs};
use metaspec_core::Pack;
use metaspec_core::pack::{Block, Layer};
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Outcome;
use metaspec_core::quality::spec::layering;
use serde_json::{Value, json};
use std::time::Duration;

const LAYERING: &str = "layering";
const SYSTEM: &str = "zq";

fn first_pack() -> Pack {
    let (_, dir) = &packs()[0];
    let (loaded, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), loaded.errors))
}

fn domain(name: &str) -> String {
    format!("{SYSTEM}.{name}")
}

fn entity(name: &str) -> String {
    format!("{SYSTEM}.{name}.E")
}

/// A compiled model of one entity per block, each with a relation to the entity of every block
/// it depends on.
fn model(blocks: &[(&str, u32)], edges: &[(&str, &str)]) -> Value {
    let mut domains = serde_json::Map::new();
    let mut entities = serde_json::Map::new();
    for (name, _) in blocks {
        domains.insert(
            domain(name),
            json!({ "name": domain(name), "entities": [entity(name)] }),
        );
        let relations: Vec<Value> = edges
            .iter()
            .filter(|(from, _)| from == name)
            .map(|(_, to)| json!({ "name": format!("to_{to}"), "kind": "references", "target": entity(to) }))
            .collect();
        entities.insert(
            entity(name),
            json!({ "name": entity(name), "domain": domain(name), "relations": relations }),
        );
    }
    json!({ "domains": domains, "entities": entities, "types": {} })
}

/// The first fixture pack with `blocks` (name and layer number, in the order of the
/// specification list) and the compiled `model` in place of its own.
fn pack_with(blocks: &[(&str, u32)], model: Value) -> Pack {
    let mut pack = first_pack();
    pack.model = model;
    pack.blocks = blocks
        .iter()
        .map(|(name, number)| Block {
            name: name.to_string(),
            domain: domain(name),
            layer: Some(Layer {
                number: *number,
                name: format!("l{number}"),
            }),
        })
        .collect();
    pack
}

fn measure(pack: &Pack) -> Outcome {
    let module = registry::entry(LAYERING).expect("layering is registered");
    (module.measure)(LAYERING, &Input::new(pack, None, Duration::from_secs(5)))
}

/// The value and the names behind it, in their order.
fn read(blocks: &[(&str, u32)], edges: &[(&str, &str)]) -> (u64, Vec<String>) {
    match measure(&pack_with(blocks, model(blocks, edges))) {
        Outcome::Value { value, behind } => (
            value.as_u64().expect("a count"),
            behind.into_iter().map(|b| b.name).collect(),
        ),
        Outcome::Gap { gap, .. } => panic!("layering is a gap: {gap}"),
    }
}

/// Every edge of a cycle of three blocks inside one layer is on it: 3. A measure that looks
/// only for the edge back (`b -> a` beside `a -> b`) reads 0 here and 3 on the recorded answer.
#[test]
fn adversary_layering_counts_every_edge_of_a_cycle_of_three_blocks_inside_one_layer() {
    let blocks = [("aa", 1), ("bb", 1), ("cc", 1)];
    let got = read(&blocks, &[("aa", "bb"), ("bb", "cc"), ("cc", "aa")]);
    assert_eq!(
        got,
        (3, vec!["aa->bb".into(), "bb->cc".into(), "cc->aa".into()])
    );
}

/// An edge inside a layer that leaves a cycle (a chord to a block that does not lead back) is
/// on no cycle: only the two edges of the cycle count.
#[test]
fn adversary_layering_does_not_count_an_edge_inside_a_layer_that_leaves_its_cycle() {
    let blocks = [("aa", 1), ("bb", 1), ("cc", 1)];
    let got = read(&blocks, &[("aa", "bb"), ("bb", "aa"), ("aa", "cc")]);
    assert_eq!(got, (2, vec!["aa->bb".into(), "bb->aa".into()]));
}

/// A cycle that passes through a lower layer is no cycle inside one layer: of
/// `aa -> bb -> cc -> aa` with `cc` one layer below, only the upward `cc -> aa` counts.
#[test]
fn adversary_layering_does_not_count_an_edge_inside_a_layer_whose_cycle_leaves_the_layer() {
    let blocks = [("cc", 0), ("aa", 1), ("bb", 1)];
    let got = read(&blocks, &[("aa", "bb"), ("bb", "cc"), ("cc", "aa")]);
    assert_eq!(got, (1, vec!["cc->aa".into()]));
}

/// A cycle across two layers counts its upward edge once and its downward edge not at all.
#[test]
fn adversary_layering_counts_the_upward_edge_of_a_cycle_across_layers_once() {
    let blocks = [("aa", 1), ("cc", 2)];
    let got = read(&blocks, &[("aa", "cc"), ("cc", "aa")]);
    assert_eq!(got, (1, vec!["aa->cc".into()]));
}

/// The edges behind are in the order of the blocks (the specification list), not of their
/// names.
#[test]
fn adversary_layering_names_its_edges_in_the_order_of_the_blocks() {
    let blocks = [("cc", 0), ("bb", 0), ("aa", 1)];
    let got = read(&blocks, &[("bb", "aa"), ("cc", "aa")]);
    assert_eq!(got, (2, vec!["cc->aa".into(), "bb->aa".into()]));
}

fn declared(name: &str) -> Value {
    json!({ "kind": "declared", "name": name })
}

/// A member of `aa` names a struct of `bb` whose field names a type of `cc`: `aa` depends on
/// `cc` through it ("directly or through the declared types it names", the module's doc and
/// D-text of the story). No fixture pack and no recorded answer holds such a chain, so a
/// measure without the walk through the declared types reads the same on all of them.
#[test]
fn adversary_a_dependency_through_the_declared_types_of_another_block_is_an_edge() {
    let (aa, bb, cc) = (domain("aa"), domain("bb"), domain("cc"));
    let model = json!({
        "domains": {
            aa.clone(): { "name": aa, "entities": [entity("aa")] },
            bb.clone(): { "name": bb, "types": [format!("{bb}.Box")] },
            cc.clone(): { "name": cc, "types": [format!("{cc}.Item")] },
        },
        "entities": {
            entity("aa"): {
                "name": entity("aa"), "domain": aa,
                "fields": [{ "name": "box", "type_ref": declared(&format!("{bb}.Box")) }],
                "relations": [],
            },
        },
        "types": {
            format!("{bb}.Box"): {
                "name": format!("{bb}.Box"),
                "body": { "kind": "struct", "fields": [{ "name": "item", "type_ref": { "kind": "optional", "of": declared(&format!("{cc}.Item")) } }] },
            },
            format!("{cc}.Item"): { "name": format!("{cc}.Item"), "body": { "kind": "newtype", "of": { "kind": "primitive", "name": "String" } } },
        },
    });
    let pairs: Vec<(String, String)> = layering::dependencies(&model)
        .into_iter()
        .map(|d| (d.from, d.to))
        .collect();
    assert_eq!(
        pairs,
        vec![(aa.clone(), bb.clone()), (aa, cc.clone()), (bb, cc)],
        "aa -> bb directly, aa -> cc through bb's struct, bb -> cc"
    );
}

/// The references behind a dependency: one per member that names a type of the other block
/// (however often it names it) and one per relation. `aa` has an entity that names a type of
/// `bb` twice and relates to the entity of `bb`, and a command and an event that each name the
/// type once: 4.
#[test]
fn adversary_a_dependency_counts_one_reference_per_member_and_one_per_relation() {
    let (aa, bb) = (domain("aa"), domain("bb"));
    let ty = format!("{bb}.Code");
    let model = json!({
        "domains": {
            aa.clone(): { "name": aa, "entities": [entity("aa")], "commands": [format!("{aa}.Do")], "events": [format!("{aa}.Done")] },
            bb.clone(): { "name": bb, "entities": [entity("bb")], "types": [ty.clone()] },
        },
        "entities": {
            entity("aa"): {
                "name": entity("aa"), "domain": aa,
                "fields": [{ "name": "one", "type_ref": declared(&ty) }, { "name": "two", "type_ref": { "kind": "list", "of": declared(&ty) } }],
                "relations": [{ "name": "peer", "kind": "references", "target": entity("bb") }],
            },
            entity("bb"): { "name": entity("bb"), "domain": bb, "relations": [] },
        },
        "commands": { format!("{aa}.Do"): { "name": format!("{aa}.Do"), "domain": aa, "input": [{ "name": "code", "type_ref": declared(&ty) }] } },
        "events": { format!("{aa}.Done"): { "name": format!("{aa}.Done"), "domain": aa, "fields": [{ "name": "code", "type_ref": declared(&ty) }] } },
        "types": { ty.clone(): { "name": ty, "body": { "kind": "newtype", "of": { "kind": "primitive", "name": "String" } } } },
    });
    let deps: Vec<(String, String, usize)> = layering::dependencies(&model)
        .into_iter()
        .map(|d| (d.from, d.to, d.count))
        .collect();
    assert_eq!(deps, vec![(aa, bb, 4)]);
}

/// A compiled model whose member tables are not maps (`entities` a list) carries no
/// dependency metaspec can read; the constraint of the story is "a gap reading naming the
/// missing input, never a silent zero". The measure reads 0 with an upward relation in it.
#[test]
fn adversary_layering_is_no_silent_zero_when_the_entities_of_the_model_are_no_map() {
    let blocks = [("aa", 1), ("bb", 2)];
    let mut model = model(&blocks, &[("aa", "bb")]);
    let list: Vec<Value> = model["entities"]
        .as_object()
        .unwrap()
        .values()
        .cloned()
        .collect();
    model["entities"] = Value::Array(list);
    match measure(&pack_with(&blocks, model)) {
        Outcome::Gap { .. } => {}
        Outcome::Value { value, behind } => panic!(
            "layering is a gap when the model's entities are no map, not the value {value} ({} behind)",
            behind.len()
        ),
    }
}
