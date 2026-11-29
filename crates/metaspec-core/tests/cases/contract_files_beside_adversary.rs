//! Adversary cases for story:contract-files-beside (D207, D208). On a scratch copy of each
//! fixture pack with invented contracts; no word of a pack is named.

use super::common::{compiled, copy_dir, manifest_of, packs, scratch};
use metaspec_core::load_with;
use metaspec_core::manifest;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Outcome;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

fn manifest_json(path: &Path) -> Value {
    serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// D208: "a KPI row's `block:` is known when it names a block or a contract block: planned
/// blocks are counted against both". `metaspec pack check` (`planned_blocks`) and the site do;
/// the quality measure `planned` of `metaspec quality kpis` ("KPIs that name a block the pack
/// does not have") still reads the rows against `pack.blocks` alone, so a KPI row of a contract
/// block of `path` or of `also` is a planned KPI there while `pack check` counts no planned block
/// for it. On cloudspec 7cc0c24: `planned_blocks` 0, the measure `planned` 25.
#[test]
fn contract_files_beside_adversary_the_planned_measure_counts_no_kpi_of_a_contract_block() {
    for (name, dir) in packs() {
        let copy = scratch(&format!("contract-files-beside-adversary-planned-{name}")).join(&name);
        copy_dir(&dir, &copy);
        std::fs::create_dir_all(copy.join("zz_contracts")).unwrap();
        std::fs::write(
            copy.join("zz_contracts/zz_contract_path.yaml"),
            "summary: path\n",
        )
        .unwrap();
        std::fs::create_dir_all(copy.join("zz_beside")).unwrap();
        std::fs::write(
            copy.join("zz_beside/zz_contract_beside.zz_c.yaml"),
            "summary: beside\n",
        )
        .unwrap();

        let mut v = manifest_json(&manifest_of(&dir));
        v["blocks"]["contracts"] = json!({
            "path": "zz_contracts",
            "also": ["zz_beside/*.zz_c.yaml"],
            "strip": ".zz_c",
        });
        let catalogue = copy.join(v["kpis"]["path"].as_str().unwrap());
        let mut c: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&catalogue).unwrap()).unwrap();
        let first = c["kpis"][0].clone();
        for (id, block) in [
            ("zz_kpi_path", "zz_contract_path"),
            ("zz_kpi_beside", "zz_contract_beside"),
            ("zz_kpi_none", "zz_no_block"),
        ] {
            let mut row = first.clone();
            row["id"] = json!(id);
            row["block"] = json!(block);
            c["kpis"].as_array_mut().unwrap().push(row);
        }
        std::fs::write(&catalogue, serde_yaml_ng::to_string(&c).unwrap()).unwrap();

        let m = manifest::parse(&v.to_string()).expect("the schema takes also and strip");
        let (report, pack) = load_with(&copy, m, &compiled);
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let names: Vec<&str> = pack.contracts.iter().map(|b| b.name.as_str()).collect();
        assert!(
            names.contains(&"zz_contract_path") && names.contains(&"zz_contract_beside"),
            "{name}: {names:?}"
        );

        let input = Input::new(&pack, None, Duration::from_secs(5));
        let module = registry::entry("planned").expect("planned is in the registry");
        let outcome = (module.measure)("planned", &input);
        let Outcome::Value { behind, .. } = &outcome else {
            panic!("{name}: a value: {outcome:?}");
        };
        let ours: Vec<&str> = behind
            .iter()
            .filter(|b| b.name.starts_with("zz_"))
            .map(|b| b.name.as_str())
            .collect();
        assert_eq!(
            ours,
            ["zz_kpi_none"],
            "{name}: only the KPI of a word that is neither a block nor a contract block is planned (D208), as pack check counts it"
        );
    }
}
