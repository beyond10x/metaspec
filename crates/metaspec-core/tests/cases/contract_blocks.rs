//! Contract blocks: `blocks.contracts: { path, layer? }` names a directory of the pack whose YAML
//! files are the pack's contracts, each a block named after the file's stem. The schema holds
//! the form, a path that is no directory of the pack refuses it, a view may name a contract
//! block, and the section is inherited with `blocks`, read in the base pack's directory. No test
//! names a word of a pack: the contracts are invented here.

use super::common::{codes, compiled, copy_dir, manifest_of, packs, repo, scratch};
use metaspec_core::manifest::{self, Manifest};
use metaspec_core::pack::{BaseArgs, load_extending, read_manifest};
use metaspec_core::{Report, load_with};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const DIR: &str = "zz_contracts";

/// The manifest of a fixture pack as JSON.
fn manifest_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).expect("the manifest");
    serde_yaml_ng::from_str(&text).expect("the manifest is YAML")
}

fn parse(value: &Value) -> Result<Manifest, Vec<metaspec_core::Issue>> {
    manifest::parse(&value.to_string())
}

/// Writes the invented contracts under `<dir>/zz_contracts`.
fn write_contracts(dir: &Path) {
    let contracts = dir.join(DIR);
    std::fs::create_dir_all(contracts.join("zz_sub")).unwrap();
    std::fs::write(contracts.join("zz_contract_one.yaml"), "summary: one\n").unwrap();
    std::fs::write(
        contracts.join("zz_sub/zz_contract_two.yml"),
        "summary: two\n",
    )
    .unwrap();
}

/// A copy of the fixture pack `name` with the invented contracts.
fn pack_copy(name: &str, dir: &Path, case: &str) -> PathBuf {
    let copy = scratch(&format!("contract-blocks-{case}")).join(name);
    copy_dir(dir, &copy);
    write_contracts(&copy);
    copy
}

/// A view of the first `parts-links/1` class that names `blocks`.
fn add_view(value: &mut Value, blocks: &[&str]) {
    let class = value["documents"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["shape"] == "parts-links/1")
        .expect("a class of drawn documents");
    let views = class
        .as_object_mut()
        .unwrap()
        .entry("views")
        .or_insert(json!([]));
    views
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "zz_v", "title": "V", "layout": "rows", "blocks": blocks }));
}

/// The warnings `view_unknown_block` of the view `zz_v`, by message.
fn unknown_in_view(report: &Report) -> Vec<String> {
    report
        .warnings
        .iter()
        .filter(|w| w.code == "view_unknown_block" && w.subject.ends_with("/zz_v"))
        .map(|w| w.message.clone())
        .collect()
}

#[test]
fn contract_blocks_schema_holds_the_form() {
    let (_, dir) = &packs()[0];
    let base = manifest_json(&manifest_of(dir));
    let with = |contracts: Value| {
        let mut v = base.clone();
        v["blocks"]["contracts"] = contracts;
        parse(&v)
    };
    assert!(with(json!({ "path": DIR })).is_ok(), "a path alone");
    assert!(
        with(json!({ "path": DIR, "layer": { "number": 1, "name": "zz_l" } })).is_ok(),
        "a path and a layer"
    );
    for (case, contracts) in [
        ("no path", json!({})),
        ("a path that is no text", json!({ "path": 1 })),
        ("an unknown member", json!({ "path": DIR, "zz": 1 })),
        (
            "a layer without name",
            json!({ "path": DIR, "layer": { "number": 1 } }),
        ),
        (
            "a layer without number",
            json!({ "path": DIR, "layer": { "name": "zz_l" } }),
        ),
        (
            "a negative layer",
            json!({ "path": DIR, "layer": { "number": -1, "name": "zz_l" } }),
        ),
        (
            "an empty layer name",
            json!({ "path": DIR, "layer": { "number": 1, "name": "" } }),
        ),
        ("a text", json!(DIR)),
    ] {
        let issues = with(contracts).expect_err(case);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "manifest_invalid" && i.message.contains("/blocks/contracts")),
            "{case}: {issues:?}"
        );
    }
}

#[test]
fn contract_blocks_a_path_that_is_no_directory_refuses_the_pack() {
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "refused");
        std::fs::write(copy.join("zz_file.yaml"), "summary: a file\n").unwrap();
        for (path, code) in [
            ("zz_missing", "path_missing"),
            ("zz_file.yaml", "contracts_missing"),
        ] {
            let mut v = manifest_json(&manifest_of(&dir));
            v["blocks"]["contracts"] = json!({ "path": path });
            let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
            assert!(pack.is_none(), "{name} {path}: refused");
            assert!(
                report
                    .errors
                    .iter()
                    .any(|e| e.code == code && e.subject == format!("path:{path}")),
                "{name} {path}: {:?}",
                report.errors
            );
        }
    }
}

#[test]
fn contract_blocks_a_view_may_name_a_contract_block() {
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "view");
        let mut v = manifest_json(&manifest_of(&dir));
        add_view(
            &mut v,
            &["zz_contract_one", "zz_contract_two", "zz_no_contract"],
        );
        let without = {
            let (report, _) = load_with(&copy, parse(&v).unwrap(), &compiled);
            unknown_in_view(&report)
        };
        assert_eq!(without.len(), 3, "{name}: without contracts: {without:?}");
        v["blocks"]["contracts"] = json!({ "path": DIR });
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        assert!(pack.is_some(), "{name}: {:?}", report.errors);
        let unknown = unknown_in_view(&report);
        assert_eq!(unknown.len(), 1, "{name}: {unknown:?}");
        assert!(unknown[0].contains("zz_no_contract"), "{name}: {unknown:?}");
    }
}

#[test]
fn contract_blocks_an_alias_may_map_a_word_to_a_contract_block() {
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "alias");
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = json!({ "path": DIR });
        v["blocks"]["aliases"] = json!({ "zz_word": "zz_contract_one" });
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        assert!(pack.is_some(), "{name}: {:?}", report.errors);
        v["blocks"]["aliases"] = json!({ "zz_word": "zz_no_contract" });
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        assert!(pack.is_none(), "{name}: an alias of no block is refused");
        assert!(
            codes(&report.errors).contains(&"manifest_invalid"),
            "{name}"
        );
    }
}

#[test]
fn contract_blocks_are_inherited_with_blocks_from_the_base_directory() {
    let root = scratch("contract-blocks-inherit");
    copy_dir(&repo().join("fixtures/extends"), &root);
    let mut base = None;
    let mut extending = None;
    for entry in std::fs::read_dir(root.join("manifests")).unwrap() {
        let path = entry.unwrap().path();
        let m = read_manifest(&path).unwrap();
        let dir = root.join(&m.pack);
        if m.extends.is_some() {
            extending = Some((dir, path));
        } else {
            base = Some((dir, path));
        }
    }
    let (base_dir, base_manifest) = base.unwrap();
    let (dir, manifest) = extending.unwrap();
    let mut b = manifest_json(&base_manifest);
    b["blocks"]["contracts"] = json!({ "path": DIR });
    std::fs::write(&base_manifest, b.to_string()).unwrap();
    let mut e = manifest_json(&manifest);
    add_view(&mut e, &["zz_contract_one", "zz_no_contract"]);
    let load = || {
        let args = BaseArgs {
            manifest: Some(&base_manifest),
            dir: Some(&base_dir),
        };
        load_extending(&dir, parse(&e).unwrap(), args, &compiled)
    };

    // The contracts lie in the extending pack's directory only: the base's is read, and lacks it.
    write_contracts(&dir);
    let (report, pack) = load();
    assert!(pack.is_none(), "{:?}", report.warnings);
    assert!(
        codes(&report.errors).contains(&"path_missing"),
        "{report:?}"
    );

    write_contracts(&base_dir);
    let (report, pack) = load();
    assert!(pack.is_some(), "{:?}", report.errors);
    let unknown = unknown_in_view(&report);
    assert_eq!(unknown.len(), 1, "{unknown:?}");
    assert!(unknown[0].contains("zz_no_contract"), "{unknown:?}");
}
