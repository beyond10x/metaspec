//! Adversary cases for contract blocks (story:contract-blocks). On a scratch copy of each fixture
//! pack with invented contracts; no word of a pack is named.

use super::common::{codes, compiled, copy_dir, manifest_of, packs, scratch};
use metaspec_core::load_with;
use metaspec_core::manifest;
use metaspec_core::words::{Kind, words};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const DIR: &str = "zz_contracts";
const LAYER: &str = "zz_contract_layer";

fn manifest_json(path: &Path) -> Value {
    serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn copy_of(name: &str, dir: &Path, case: &str) -> PathBuf {
    let copy = scratch(&format!("contract-blocks-adversary-{case}")).join(name);
    copy_dir(dir, &copy);
    copy
}

fn load(
    copy: &Path,
    dir: &Path,
    contracts: Value,
) -> (metaspec_core::Report, Option<metaspec_core::Pack>) {
    let mut v = manifest_json(&manifest_of(dir));
    v["blocks"]["contracts"] = contracts;
    let m = manifest::parse(&v.to_string()).expect("the schema takes blocks.contracts");
    load_with(copy, m, &compiled)
}

/// `metaspec pack words` is the list `scripts/check-vocabulary.sh` keeps out of metaspec's code;
/// its doc says it holds the block names and the layer names. A contract block is a block of the
/// pack (schema: "a block of the pack named after the file's stem") that is drawn, coloured and
/// listed in the site's presentation table, and its layer is a layer of the legend: both are words
/// of the pack, and without them a `"zz_contract_one"` table in metaspec's code passes the check.
#[test]
fn contract_blocks_adversary_pack_words_name_the_contract_blocks_and_their_layer() {
    for (name, dir) in packs() {
        let copy = copy_of(&name, &dir, "words");
        std::fs::create_dir_all(copy.join(DIR)).unwrap();
        std::fs::write(
            copy.join(DIR).join("zz_contract_one.yaml"),
            "summary: one\n",
        )
        .unwrap();
        let (report, pack) = load(
            &copy,
            &dir,
            json!({ "path": DIR, "layer": { "number": 99, "name": LAYER } }),
        );
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        assert_eq!(pack.contracts.len(), 1, "{name}");
        let w = words(&pack);
        assert!(
            w.contains(&(Kind::Block, String::from("zz_contract_one"))),
            "{name}: the contract block is no word of the pack"
        );
        assert!(
            w.contains(&(Kind::Layer, String::from(LAYER))),
            "{name}: the contract layer is no word of the pack"
        );
    }
}

/// An alias whose key is the domain of a block (its name before `strip_prefix`) is refused,
/// "an alias is no block". A contract file named after that domain makes a second block whose
/// name is the first block's domain; a stem that names a block adds nothing, so a stem that
/// names a block's domain should add nothing too (or refuse the pack, as the alias does).
#[test]
fn contract_blocks_adversary_a_stem_that_is_the_domain_of_a_block_adds_no_block() {
    for (name, dir) in packs() {
        let copy = copy_of(&name, &dir, "domain");
        let mut v = manifest_json(&manifest_of(&dir));
        if let Some(b) = v["blocks"].as_object_mut() {
            b.remove("contracts");
        }
        let (_, base) = load_with(&copy, manifest::parse(&v.to_string()).unwrap(), &compiled);
        let base = base.unwrap();
        let block = base
            .blocks
            .iter()
            .find(|b| b.domain != b.name)
            .unwrap_or_else(|| panic!("{name}: a block whose domain is not its name"));
        std::fs::create_dir_all(copy.join(DIR)).unwrap();
        std::fs::write(
            copy.join(DIR).join(format!("{}.yaml", block.domain)),
            "summary: x\n",
        )
        .unwrap();
        let (report, pack) = load(&copy, &dir, json!({ "path": DIR }));
        match pack {
            None => assert!(
                codes(&report.errors).contains(&"manifest_invalid"),
                "{name}"
            ),
            Some(pack) => assert!(
                pack.contracts.iter().all(|c| c.name != block.domain),
                "{name}: the contract block {} is the domain of the block {}",
                block.domain,
                block.name
            ),
        }
    }
}

/// Probes of the path and the names; expected green.
#[test]
fn contract_blocks_adversary_paths_and_names() {
    for (name, dir) in packs() {
        let copy = copy_of(&name, &dir, "paths");
        // a path that leaves the pack, by `..` and through a link to a directory outside
        let outside = copy.parent().unwrap().join("zz_outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("zz_far.yaml"), "summary: far\n").unwrap();
        std::os::unix::fs::symlink(&outside, copy.join("zz_link")).unwrap();
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = json!({ "path": "../zz_outside" });
        assert!(
            manifest::parse(&v.to_string()).is_err(),
            "{name}: the schema refuses .."
        );
        let (report, pack) = load(&copy, &dir, json!({ "path": "zz_link" }));
        assert!(pack.is_none(), "{name} zz_link: refused");
        assert!(
            codes(&report.errors).contains(&"path_leaves_pack"),
            "{name} zz_link: {report:?}"
        );
        // an empty directory: no contract, the pack loads
        std::fs::create_dir_all(copy.join("zz_empty")).unwrap();
        let (report, pack) = load(&copy, &dir, json!({ "path": "zz_empty" }));
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        assert!(pack.contracts.is_empty(), "{name}");
        // one stem twice, a dotted stem, a hidden file, a link to a directory inside
        let c = copy.join(DIR);
        std::fs::create_dir_all(c.join("a")).unwrap();
        std::fs::create_dir_all(c.join("b")).unwrap();
        std::fs::write(c.join("a/zz_twice.yaml"), "x: 1\n").unwrap();
        std::fs::write(c.join("b/zz_twice.yml"), "x: 1\n").unwrap();
        std::fs::write(c.join("zz.dotted.yaml"), "x: 1\n").unwrap();
        std::fs::write(c.join(".zz_hidden.yaml"), "x: 1\n").unwrap();
        std::os::unix::fs::symlink(&outside, c.join("zz_dirlink")).unwrap();
        let (report, pack) = load(&copy, &dir, json!({ "path": DIR }));
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let names: Vec<&str> = pack.contracts.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["zz.dotted", "zz_twice"], "{name}");
    }
}
