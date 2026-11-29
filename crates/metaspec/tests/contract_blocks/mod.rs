//! Contract blocks through the command line (story:contract-blocks): a copy of each fixture pack
//! with a directory of invented contracts, a manifest that names it in `blocks.contracts` with a
//! layer, and one more document whose parts name a contract and a word that is none. `render`
//! draws the first in the declared layer and the second in a block the pack does not have; the
//! site's presentation table has a row for each contract block, without a route.

use super::{copy, files, manifest_of, metaspec, packs, page_data, render_with, scratch};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const UNKNOWN: &str = "block the pack does not have";
const LAYER_NAME: &str = "zz_contract_layer";

/// A copy of the fixture pack with contracts under `zz_contracts/` and the document
/// `zz_contract_doc` in the first class of drawn documents, and the manifest that names them;
/// the class, the layer number given to the contracts and the manifest's path.
struct Case {
    dir: PathBuf,
    manifest: PathBuf,
    class: String,
    number: u64,
}

fn case(fixture: &Path, root: &Path) -> Case {
    let name = fixture.file_name().unwrap().to_string_lossy().into_owned();
    let dir = root.join(&name);
    copy(fixture, &dir);
    std::fs::create_dir_all(dir.join("zz_contracts/zz_sub")).unwrap();
    std::fs::write(
        dir.join("zz_contracts/zz_contract_one.yaml"),
        "summary: one\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("zz_contracts/zz_sub/zz_contract_two.yml"),
        "summary: two\n",
    )
    .unwrap();

    let check = metaspec(&[
        OsString::from("pack"),
        "check".into(),
        "--manifest".into(),
        manifest_of(fixture).into(),
        "--pack".into(),
        fixture.into(),
        "--json".into(),
    ]);
    let report: Value = serde_json::from_slice(&check.stdout).unwrap();
    let number = report["layers"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["number"].as_u64())
        .max()
        .unwrap_or(0)
        + 1;

    let text = std::fs::read_to_string(manifest_of(fixture)).unwrap();
    let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
    m["blocks"]["contracts"] =
        json!({ "path": "zz_contracts", "layer": { "number": number, "name": LAYER_NAME } });
    let class = m["documents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["shape"] == "parts-links/1")
        .unwrap()
        .clone();
    let glob = class["paths"][0].as_str().unwrap();
    let path = glob.replacen('*', "zz_contract_doc", 1);
    let doc = json!({
        class["name"].as_str().unwrap(): "zz_contract_doc",
        "parts": {
            "zz_a": { "block": "zz_contract_one" },
            "zz_b": { "block": "zz_contract_two" },
            "zz_c": { "block": "zz_no_contract" },
        },
        "links": [],
    });
    std::fs::write(dir.join(&path), serde_yaml_ng::to_string(&doc).unwrap()).unwrap();
    let manifest = root.join(format!("{name}.yaml"));
    std::fs::write(&manifest, serde_yaml_ng::to_string(&m).unwrap()).unwrap();
    Case {
        dir,
        manifest,
        class: class["class"].as_str().unwrap().to_string(),
        number,
    }
}

#[test]
fn contract_blocks_render_draws_a_contract_part_in_the_declared_layer() {
    for fixture in packs() {
        let name = fixture.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("contract-blocks-render-{name}"));
        let c = case(&fixture, &root);
        let state = root.join("state");
        let out = root.join("pages");
        let run = render_with(&state, &c.dir, &c.manifest, &out, &[]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let page = out.join(&c.class).join("zz_contract_doc.html");
        let data = page_data(&std::fs::read_to_string(&page).unwrap());
        // Every scene that shows the part: a view may select some blocks only.
        let boxes: Vec<&Value> = data["scenes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["boxes"].as_array().unwrap())
            .collect();
        let group = |id: &str| {
            boxes
                .iter()
                .find(|b| b["id"] == id && b["ghost"] != true)
                .unwrap_or_else(|| panic!("{name}: a box {id}"))["group"]
                .as_str()
                .unwrap()
                .to_string()
        };
        let declared = format!("{} {LAYER_NAME}", c.number);
        assert_eq!(group("zz_a"), declared, "{name}");
        assert_eq!(group("zz_b"), declared, "{name}");
        assert_eq!(group("zz_c"), UNKNOWN, "{name}");
    }
}

#[test]
fn contract_blocks_the_site_has_a_row_per_contract_block_without_a_route() {
    for fixture in packs() {
        let name = fixture.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("contract-blocks-docs-{name}"));
        let c = case(&fixture, &root);
        let out = root.join("site");
        let mut spec = OsString::from(&c.manifest);
        spec.push("=");
        spec.push(&c.dir);
        let run = super::metaspec_with(
            &root.join("state"),
            &[
                "docs".into(),
                "build".into(),
                "--pack".into(),
                spec,
                "--out".into(),
                out.clone().into(),
            ],
        );
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let site = files(&out)
            .into_iter()
            .find(|f| f.ends_with("site.json"))
            .unwrap_or_else(|| panic!("{name}: a site.json"));
        let site: Value =
            serde_json::from_str(&std::fs::read_to_string(out.join(site)).unwrap()).unwrap();
        let blocks = &site["presentation"]["blocks"];
        for contract in ["zz_contract_one", "zz_contract_two"] {
            let row = &blocks[contract];
            assert_eq!(
                row["group"],
                format!("{} {LAYER_NAME}", c.number),
                "{name} {contract}: {row}"
            );
            assert_eq!(row["layer"], c.number, "{name} {contract}");
            assert!(row["route"].is_null(), "{name} {contract}: no page");
        }
        assert!(blocks.get("zz_no_contract").is_none(), "{name}");
    }
}

/// The JSON file of the built site whose path ends with `end`.
fn built(out: &Path, end: &str) -> Value {
    let file = files(out)
        .into_iter()
        .find(|f| f.ends_with(end))
        .unwrap_or_else(|| panic!("a file {end}"));
    serde_json::from_str(&std::fs::read_to_string(out.join(file)).unwrap()).unwrap()
}

/// story:contract-files-beside (D207, D208): a contract file beside the documents that
/// `blocks.contracts.also` matches is a contract block, and a KPI row that names a contract block
/// is no planned block. The case adds to the catalogue a row of a contract of `path`, one of a
/// contract file beside, and one of a word that is neither; the site's presentation table draws
/// the first two in the contract layer's group with its colour and the third in `planned`, the
/// site counts one planned block more than the fixture, and the KPI catalogue marks only the
/// third row planned, the others with the contract layer.
#[test]
fn contract_blocks_a_kpi_row_of_a_contract_file_beside_is_drawn_in_the_contract_layer() {
    for fixture in packs() {
        let name = fixture.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("contract-blocks-beside-{name}"));
        let c = case(&fixture, &root);
        std::fs::create_dir_all(c.dir.join("zz_beside/zz_below")).unwrap();
        std::fs::write(
            c.dir.join("zz_beside/zz_contract_three.zz_c.yaml"),
            "summary: three\n",
        )
        .unwrap();
        std::fs::write(
            c.dir.join("zz_beside/zz_below/zz_contract_five.zz_c.yaml"),
            "summary: five\n",
        )
        .unwrap();
        let mut m: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&c.manifest).unwrap()).unwrap();
        m["blocks"]["contracts"]["also"] = json!(["zz_beside/*.zz_c.yaml"]);
        m["blocks"]["contracts"]["strip"] = json!(".zz_c");
        std::fs::write(&c.manifest, serde_yaml_ng::to_string(&m).unwrap()).unwrap();
        let catalogue = c.dir.join(m["kpis"]["path"].as_str().unwrap());
        let mut k: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&catalogue).unwrap()).unwrap();
        let first = k["kpis"][0].clone();
        let rows = [
            ("zz_kpi_one", "zz_contract_one"),
            ("zz_kpi_three", "zz_contract_three"),
            ("zz_kpi_five", "zz_contract_five"),
        ];
        for (id, block) in rows {
            let mut row = first.clone();
            row["id"] = json!(id);
            row["block"] = json!(block);
            k["kpis"].as_array_mut().unwrap().push(row);
        }
        std::fs::write(&catalogue, serde_yaml_ng::to_string(&k).unwrap()).unwrap();

        let out = root.join("site");
        let mut spec = OsString::from(&c.manifest);
        spec.push("=");
        spec.push(&c.dir);
        let run = super::metaspec_with(
            &root.join("state"),
            &[
                "docs".into(),
                "build".into(),
                "--pack".into(),
                spec,
                "--out".into(),
                out.clone().into(),
            ],
        );
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let site = built(&out, "site.json");
        let group = format!("{} {LAYER_NAME}", c.number);
        let colour = site["presentation"]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["label"] == group.as_str())
            .unwrap_or_else(|| panic!("{name}: the group {group}"))["colour"]
            .clone();
        let blocks = &site["presentation"]["blocks"];
        for contract in ["zz_contract_one", "zz_contract_three"] {
            let row = &blocks[contract];
            assert_eq!(row["group"], group.as_str(), "{name} {contract}: {row}");
            assert_eq!(row["colour"], colour, "{name} {contract}: {row}");
            assert_eq!(row["layer"], c.number, "{name} {contract}");
            assert!(row["route"].is_null(), "{name} {contract}: no page");
        }
        assert_eq!(
            blocks["zz_contract_five"]["group"], "planned",
            "{name}: a file below the glob is no contract block"
        );
        let expected: Value = serde_json::from_str(
            &std::fs::read_to_string(super::repo().join(format!("fixtures/expected/{name}.json")))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            site["counts"]["planned_blocks"].as_u64(),
            expected["counts"]["planned_blocks"].as_u64().map(|n| n + 1),
            "{name}"
        );

        let kpis = built(&out, "pages/kpis.json");
        let kpi = |id: &str| {
            kpis["data"]["catalogue"]["kpis"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|r| r["id"] == id)
                .cloned()
                .unwrap_or_else(|| panic!("{name}: the KPI row {id}"))
        };
        for id in ["zz_kpi_one", "zz_kpi_three"] {
            let row = kpi(id);
            assert_eq!(row["planned"], false, "{name} {id}: {row}");
            assert_eq!(row["layer"], c.number, "{name} {id}: {row}");
        }
        assert_eq!(kpi("zz_kpi_five")["planned"], true, "{name}");
    }
}
