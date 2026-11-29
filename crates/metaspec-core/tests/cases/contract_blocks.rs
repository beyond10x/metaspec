//! Contract blocks: `blocks.contracts: { path, layer? }` names a directory of the pack whose YAML
//! files are the pack's contracts, each a block named after the file's stem. The schema holds
//! the form, a path that is no directory of the pack refuses it, a view may name a contract
//! block, and the section is inherited with `blocks`, read in the base pack's directory. No test
//! names a word of a pack: the contracts are invented here.

use super::common::{codes, compiled, copy_dir, load_pack, manifest_of, packs, repo, scratch};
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

// `blocks.contracts.also` and `strip` (story:contract-files-beside): contract files that lie
// beside the documents, outside `path`, matched by globs relative to the pack and named by their
// stem without `strip`.

const BESIDE: &str = "zz_beside";
const STRIP: &str = ".zz_c";

/// Writes files under `<dir>/zz_beside`: two contract files that the globs of [`also`] match,
/// one in a directory below that `*` does not reach, a document that is no contract file, and a
/// file that is no YAML file.
fn write_beside(dir: &Path) {
    let beside = dir.join(BESIDE);
    std::fs::create_dir_all(beside.join("zz_below")).unwrap();
    for (file, text) in [
        ("zz_contract_three.zz_c.yaml", "summary: three\n"),
        ("zz_contract_four.zz_c.yml", "summary: four\n"),
        ("zz_below/zz_contract_five.zz_c.yaml", "summary: five\n"),
        ("zz_document.yaml", "summary: a document\n"),
        ("zz_notes.zz_c.txt", "no contract\n"),
    ] {
        std::fs::write(beside.join(file), text).unwrap();
    }
}

/// `blocks.contracts` with the contracts under `zz_contracts`, the files beside the documents
/// (and a glob that matches a file that is no YAML file) and `strip`, in the layer `zz_l`
/// numbered 7.
fn also() -> Value {
    json!({
        "path": DIR,
        "also": [
            format!("{BESIDE}/*{STRIP}.yaml"),
            format!("{BESIDE}/*{STRIP}.yml"),
            format!("{BESIDE}/*.txt"),
        ],
        "strip": STRIP,
        "layer": { "number": 7, "name": "zz_l" },
    })
}

#[test]
fn contract_blocks_also_schema_holds_the_form() {
    let (_, dir) = &packs()[0];
    let base = manifest_json(&manifest_of(dir));
    let with = |contracts: Value| {
        let mut v = base.clone();
        v["blocks"]["contracts"] = contracts;
        parse(&v)
    };
    assert!(with(also()).is_ok(), "also and strip");
    assert!(
        with(json!({ "path": DIR, "also": [format!("{BESIDE}/*.yaml")] })).is_ok(),
        "also without strip"
    );
    for (case, contracts) in [
        (
            "also as one text",
            json!({ "path": DIR, "also": "zz/*.yaml" }),
        ),
        ("an empty also", json!({ "path": DIR, "also": [] })),
        ("an empty glob", json!({ "path": DIR, "also": [""] })),
        (
            "a glob up out of the pack",
            json!({ "path": DIR, "also": ["../zz/*.yaml"] }),
        ),
        (
            "an absolute glob",
            json!({ "path": DIR, "also": ["/zz/*.yaml"] }),
        ),
        (
            "an empty strip",
            json!({ "path": DIR, "also": ["zz/*.yaml"], "strip": "" }),
        ),
        (
            "a strip that is no text",
            json!({ "path": DIR, "also": ["zz/*.yaml"], "strip": 1 }),
        ),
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
fn contract_blocks_also_names_each_matched_yaml_file_by_its_stem_without_strip() {
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "also");
        write_beside(&copy);
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = also();
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let names: Vec<&str> = pack.contracts.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "zz_contract_four",
                "zz_contract_one",
                "zz_contract_three",
                "zz_contract_two"
            ],
            "{name}"
        );
        for b in &pack.contracts {
            assert_eq!(b.domain, b.name, "{name}");
            let layer = b.layer.as_ref().expect("the declared layer");
            assert_eq!((layer.number, layer.name.as_str()), (7, "zz_l"), "{name}");
        }
    }
}

#[test]
fn contract_blocks_also_without_strip_keeps_the_whole_stem() {
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "also-no-strip");
        write_beside(&copy);
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] =
            json!({ "path": DIR, "also": [format!("{BESIDE}/zz_contract_three*")] });
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let names: Vec<&str> = pack.contracts.iter().map(|b| b.name.as_str()).collect();
        assert!(
            names.contains(&"zz_contract_three.zz_c"),
            "{name}: {names:?}"
        );
    }
}

#[test]
fn contract_blocks_also_follows_the_rules_of_path() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("the fixture pack loads");
        let first = pack.blocks[0].name.clone();
        let other = pack
            .blocks
            .iter()
            .find(|b| b.domain != b.name)
            .unwrap_or_else(|| panic!("{name}: a block whose domain is not its name"))
            .clone();
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = also();

        // A file named like a block adds nothing.
        let copy = pack_copy(&name, &dir, "also-dedupe");
        write_beside(&copy);
        std::fs::write(
            copy.join(BESIDE).join(format!("{first}{STRIP}.yaml")),
            "summary: a block\n",
        )
        .unwrap();
        let (report, loaded) = load_with(&copy, parse(&v).unwrap(), &compiled);
        let loaded = loaded.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        assert_eq!(
            loaded.contracts.len(),
            4,
            "{name}: a block is no contract block"
        );
        assert!(loaded.contracts.iter().all(|c| c.name != first), "{name}");

        // A file named like the domain of a block under another name refuses the pack.
        let copy = pack_copy(&name, &dir, "also-domain");
        write_beside(&copy);
        std::fs::write(
            copy.join(BESIDE)
                .join(format!("{}{STRIP}.yaml", other.domain)),
            "summary: a domain\n",
        )
        .unwrap();
        let (report, loaded) = load_with(&copy, parse(&v).unwrap(), &compiled);
        assert!(loaded.is_none(), "{name}: refused");
        assert!(
            report.errors.iter().any(|e| e.code == "manifest_invalid"
                && e.subject == format!("contract:{}", other.domain)),
            "{name}: {:?}",
            report.errors
        );
    }
}

#[test]
fn contract_blocks_also_a_glob_that_leaves_the_pack_refuses_it() {
    for (name, dir) in packs() {
        let root = scratch(&format!("contract-blocks-also-leaves-{name}"));
        let copy = root.join(&name);
        copy_dir(&dir, &copy);
        write_contracts(&copy);
        let outside = root.join("zz_outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("zz_far.zz_c.yaml"), "summary: far\n").unwrap();
        std::os::unix::fs::symlink(&outside, copy.join("zz_link")).unwrap();
        let glob = format!("zz_link/*{STRIP}.yaml");
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = json!({ "path": DIR, "also": [glob], "strip": STRIP });
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        assert!(pack.is_none(), "{name}: refused");
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.code == "path_leaves_pack" && e.subject == format!("path:{glob}")),
            "{name}: {:?}",
            report.errors
        );
    }
}

/// D208: a KPI row's block is known when it names a block or a contract block, of `path` or of
/// `also`; only the other words are planned.
#[test]
fn contract_blocks_a_kpi_row_of_a_contract_block_is_not_planned() {
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "planned");
        write_beside(&copy);
        let mut v = manifest_json(&manifest_of(&dir));
        let before = {
            let (report, _) = load_with(&copy, parse(&v).unwrap(), &compiled);
            report.counts.expect("counts").planned_blocks
        };
        let catalogue = copy.join(v["kpis"]["path"].as_str().unwrap());
        let mut c: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&catalogue).unwrap()).unwrap();
        let first = c["kpis"][0].clone();
        for (n, block) in ["zz_contract_one", "zz_contract_three", "zz_no_contract"]
            .into_iter()
            .enumerate()
        {
            let mut row = first.clone();
            row["id"] = json!(format!("zz_kpi_{n}"));
            row["block"] = json!(block);
            c["kpis"].as_array_mut().unwrap().push(row);
        }
        std::fs::write(&catalogue, serde_yaml_ng::to_string(&c).unwrap()).unwrap();
        v["blocks"]["contracts"] = also();
        let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
        assert!(pack.is_some(), "{name}: {:?}", report.errors);
        assert_eq!(
            report.counts.expect("counts").planned_blocks,
            before + 1,
            "{name}: only the word that is no block and no contract block is planned"
        );
    }
}

/// D212: the quality measure `planned` reads the contract blocks, so the source digest of a
/// quality report changes when a contract file is added, under `path` or beside, and stays when
/// nothing is.
#[test]
fn contract_blocks_a_new_contract_file_changes_the_quality_source_digest() {
    use metaspec_core::quality::registry::source_digest;
    for (name, dir) in packs() {
        let copy = pack_copy(&name, &dir, "digest");
        write_beside(&copy);
        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = also();
        let digest = || {
            let (report, pack) = load_with(&copy, parse(&v).unwrap(), &compiled);
            source_digest(&pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors)))
        };
        let first = digest();
        assert_eq!(digest(), first, "{name}: the same sources, the same digest");
        std::fs::write(
            copy.join(DIR).join("zz_contract_six.yaml"),
            "summary: six\n",
        )
        .unwrap();
        let under_path = digest();
        assert_ne!(under_path, first, "{name}: a contract file under path");
        std::fs::write(
            copy.join(BESIDE)
                .join(format!("zz_contract_seven{STRIP}.yaml")),
            "summary: seven\n",
        )
        .unwrap();
        assert_ne!(digest(), under_path, "{name}: a contract file beside");
    }
}
