//! Contract blocks: `blocks.contracts` names a directory of the pack whose YAML files are the
//! pack's contracts. A part whose block word is the stem of one of them is drawn in a block for
//! that contract, in the layer the manifest declares (in no layer without one); a word that is no
//! block, no alias and no contract is still drawn in a block the pack does not have. On a scratch
//! pack per fixture pack: a copy of its blocks beside a directory of invented contracts.

use super::common::{compiled, packs};
use metaspec_core::graph::{self, Graph};
use metaspec_core::manifest;
use metaspec_core::pack::Pack;
use metaspec_layout::scene::Scene;
use metaspec_layout::{Style, layer_title, layout, views_of};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The group of a part drawn in a block the pack does not have.
const UNKNOWN: &str = "block the pack does not have";
const DIR: &str = "zz_contracts";
const LAYER_NAME: &str = "zz_contract_layer";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// A scratch pack for the fixture pack `base`: its blocks, and under `zz_contracts/` the
/// contracts `zz_contract_one` (`.yaml`), `zz_contract_two` (`.yml`, one directory down), a
/// file named after the pack's first block, and a file that is no YAML file.
fn scratch_pack(name: &str, base: &Pack, case: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("metaspec-layout-contract-blocks")
        .join(case)
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let blocks_path = &base.manifest.blocks().path;
    copy_dir(&base.root.join(blocks_path), &dir.join(blocks_path));
    let contracts = dir.join(DIR);
    std::fs::create_dir_all(contracts.join("zz_sub")).unwrap();
    std::fs::write(contracts.join("zz_contract_one.yaml"), "summary: one\n").unwrap();
    std::fs::write(
        contracts.join("zz_sub/zz_contract_two.yml"),
        "summary: two\n",
    )
    .unwrap();
    std::fs::write(
        contracts.join(format!("{}.yaml", base.blocks[0].name)),
        "summary: named like a block\n",
    )
    .unwrap();
    std::fs::write(contracts.join("zz_notes.txt"), "no contract\n").unwrap();
    dir
}

/// The fixture pack's manifest with `blocks.contracts` set to `contracts`, without KPIs, counts
/// and tool, and with one class of drawn documents, parsed again so the schema reads it.
fn manifest_with(base: &Pack, contracts: Value) -> Result<manifest::Manifest, String> {
    let mut value = serde_json::to_value(&base.manifest).unwrap();
    let map = value.as_object_mut().unwrap();
    for key in ["kpis", "counts", "tool", "extends"] {
        map.remove(key);
    }
    map.insert(
        String::from("documents"),
        json!([{ "class": "zz_c", "title": "C", "paths": ["zz_d/*.yaml"], "shape": "parts-links/1",
                 "name": "n", "views": [{ "id": "zz_v", "title": "V", "layout": "rows" }] }]),
    );
    value["blocks"]["contracts"] = contracts;
    drop_nulls(&mut value);
    manifest::parse(&value.to_string()).map_err(|e| format!("{e:?}"))
}

/// One part per word, `p<i>` with the word in `block`.
fn graph_of(pack: &Pack, words: &[&str]) -> Graph {
    let parts: serde_json::Map<String, Value> = words
        .iter()
        .enumerate()
        .map(|(i, w)| (format!("p{i}"), json!({ "block": w })))
        .collect();
    let doc = json!({ "n": "x", "parts": parts, "links": [] });
    let class = &pack.manifest.documents[0];
    let fields = [String::from(manifest::DEFAULT_BLOCK_FIELD)];
    graph::read_with_aliases(
        class,
        "zz_d/x.yaml",
        &doc,
        &fields,
        &pack.manifest.blocks().aliases,
    )
}

fn scene_of(pack: &Pack, graph: &Graph) -> Scene {
    let views = views_of(&pack.manifest.documents[0], graph);
    layout(graph, &views[0], &Style::of_pack(pack), &[])
}

/// The group of the box of part `id`.
fn group<'a>(scene: &'a Scene, id: &str) -> &'a str {
    let found: Vec<_> = scene
        .boxes
        .iter()
        .filter(|b| b.id == id && !b.ghost)
        .collect();
    assert_eq!(found.len(), 1, "one box {id}");
    &found[0].group
}

/// A layer number no block of the pack has.
fn free_layer(pack: &Pack) -> u32 {
    pack.blocks
        .iter()
        .filter_map(|b| b.layer.as_ref().map(|l| l.number))
        .max()
        .unwrap_or(0)
        + 1
}

#[test]
fn contract_blocks_a_contract_word_is_drawn_in_the_declared_layer() {
    for (name, base) in packs() {
        let number = free_layer(&base);
        let dir = scratch_pack(&name, &base, "declared");
        let m = manifest_with(
            &base,
            json!({ "path": DIR, "layer": { "number": number, "name": LAYER_NAME } }),
        )
        .unwrap_or_else(|e| panic!("{name}: the schema refuses blocks.contracts: {e}"));
        let (report, pack) = metaspec_core::load_with(&dir, m, &compiled);
        let pack = pack.unwrap_or_else(|| panic!("{name}: refused: {:?}", report.errors));
        let block = base.blocks[0].name.as_str();
        let g = graph_of(
            &pack,
            &[
                "zz_contract_one",
                "zz_contract_two",
                "zz_no_contract",
                block,
                "zz_notes",
            ],
        );
        assert_eq!(
            g.parts[0].block.as_deref(),
            Some("zz_contract_one"),
            "{name}: the graph keeps the contract word as the block"
        );
        let s = scene_of(&pack, &g);
        let declared = layer_title(number, LAYER_NAME);
        assert_eq!(group(&s, "p0"), declared, "{name}: a .yaml contract");
        assert_eq!(
            group(&s, "p1"),
            declared,
            "{name}: a .yml contract one level down"
        );
        assert_eq!(
            group(&s, "p2"),
            UNKNOWN,
            "{name}: no contract stays unknown"
        );
        assert_eq!(
            group(&s, "p4"),
            UNKNOWN,
            "{name}: a file that is no YAML file is no contract"
        );
        let plain = scene_of(&base_with_class(&base), &g);
        assert_eq!(
            group(&s, "p3"),
            group(&plain, "p3"),
            "{name}: a contract named like a block leaves the block as it is"
        );
        assert_ne!(group(&s, "p3"), declared, "{name}: the block wins");
        assert!(
            s.legend
                .iter()
                .any(|l| l.label == declared && l.blocks.iter().any(|b| b == "zz_contract_one")),
            "{name}: the legend names the contract block in its layer: {:?}",
            s.legend
        );
    }
}

#[test]
fn contract_blocks_without_a_layer_are_known_blocks_in_no_layer() {
    for (name, base) in packs() {
        let dir = scratch_pack(&name, &base, "no-layer");
        let m = manifest_with(&base, json!({ "path": DIR }))
            .unwrap_or_else(|e| panic!("{name}: the schema refuses blocks.contracts: {e}"));
        let (report, pack) = metaspec_core::load_with(&dir, m, &compiled);
        let pack = pack.unwrap_or_else(|| panic!("{name}: refused: {:?}", report.errors));
        let g = graph_of(&pack, &["zz_contract_one", "zz_no_contract"]);
        let s = scene_of(&pack, &g);
        assert_eq!(group(&s, "p0"), "no layer", "{name}");
        assert_eq!(group(&s, "p1"), UNKNOWN, "{name}");
    }
}

#[test]
fn contract_blocks_an_alias_of_a_contract_word_wins() {
    for (name, base) in packs() {
        let number = free_layer(&base);
        let dir = scratch_pack(&name, &base, "alias");
        let block = base.blocks[0].name.clone();
        let mut m = manifest_with(
            &base,
            json!({ "path": DIR, "layer": { "number": number, "name": LAYER_NAME } }),
        )
        .unwrap_or_else(|e| panic!("{name}: the schema refuses blocks.contracts: {e}"));
        let blocks = m.blocks.as_mut().unwrap();
        blocks
            .aliases
            .insert(String::from("zz_contract_one"), block.clone());
        blocks
            .aliases
            .insert(String::from("zz_word"), String::from("zz_contract_two"));
        let (report, pack) = metaspec_core::load_with(&dir, m, &compiled);
        let pack = pack.unwrap_or_else(|| panic!("{name}: refused: {:?}", report.errors));
        let g = graph_of(&pack, &["zz_contract_one", "zz_word"]);
        assert_eq!(g.parts[0].block.as_deref(), Some(block.as_str()), "{name}");
        assert_eq!(
            g.parts[1].block.as_deref(),
            Some("zz_contract_two"),
            "{name}: an alias may name a contract block"
        );
        let s = scene_of(&pack, &g);
        assert_eq!(
            group(&s, "p1"),
            layer_title(number, LAYER_NAME),
            "{name}: the aliased word is drawn in the contract block"
        );
    }
}

/// A pack with more layers than the palette has colours, a contract layer among them: no block
/// it has takes the colour of a block it does not have, so a reader tells the two apart. On each
/// fixture pack with its blocks replaced by one invented block per layer, without families.
#[test]
fn contract_blocks_no_known_block_takes_the_unknown_colour() {
    use metaspec_core::pack::{Block, Layer};
    use metaspec_layout::palette;
    for (name, base) in packs() {
        let mut pack = base.clone();
        pack.manifest.presentation = None;
        let block = |n: u32| Block {
            name: format!("zz_block_{n}"),
            domain: format!("zz_block_{n}"),
            layer: Some(Layer {
                number: n,
                name: format!("zz_layer_{n}"),
            }),
        };
        let layers = palette::NAMES.len() as u32 + 2;
        pack.blocks = (0..layers).filter(|n| *n != 1).map(block).collect();
        pack.contracts = vec![Block {
            name: String::from("zz_contract_one"),
            ..block(1)
        }];
        let style = Style::of_pack(&pack);
        // The first twelve layers, the contract layer among them, take twelve colours.
        let mut by_layer: Vec<(u32, String)> = pack
            .blocks
            .iter()
            .chain(&pack.contracts)
            .map(|b| {
                (
                    b.layer.as_ref().unwrap().number,
                    style.block(Some(&b.name)).colour,
                )
            })
            .collect();
        by_layer.sort();
        let first: std::collections::BTreeSet<&str> =
            by_layer[..12].iter().map(|(_, c)| c.as_str()).collect();
        assert_eq!(first.len(), 12, "{name}: {by_layer:?}");
        let unknown = style.block(Some("zz_no_block")).colour;
        assert_eq!(unknown, style.block(None).colour, "{name}");
        for b in pack.blocks.iter().chain(&pack.contracts) {
            let s = style.block(Some(&b.name));
            assert_ne!(
                s.colour, unknown,
                "{name}: {} ({}) takes the colour of a block the pack does not have",
                b.name, s.group
            );
        }
    }
}

/// The fixture pack with the one class of `manifest_with` and no contracts, to compare with.
fn base_with_class(base: &Pack) -> Pack {
    let mut pack = base.clone();
    let mut value = serde_json::to_value(&base.manifest).unwrap();
    value["documents"] = json!([{ "class": "zz_c", "title": "C", "paths": ["zz_d/*.yaml"], "shape": "parts-links/1",
                 "name": "n", "views": [{ "id": "zz_v", "title": "V", "layout": "rows" }] }]);
    drop_nulls(&mut value);
    pack.manifest = manifest::parse(&value.to_string()).unwrap();
    pack
}

/// The members that are null, dropped: a manifest written back from its type writes a member
/// it has not as null, which the schema refuses.
fn drop_nulls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|_, v| !v.is_null());
            map.values_mut().for_each(drop_nulls);
        }
        Value::Array(items) => items.iter_mut().for_each(drop_nulls),
        _ => {}
    }
}
