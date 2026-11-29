//! Adversary cases of `story:pack-kpi-catalogues`: `extends` with `kpis` and `counts` in the
//! combinations the story's tests leave out, the digest of every shape of `kpis.path` and
//! `counts`, a second catalogue that cannot be read, one file named twice, and a count id that is
//! a gated catalogue row in the gate test and the order. No word of a pack is written here.

use super::common::{codes, compiled, copy_dir, load_pack, manifest_of, packs, repo, scratch};
use metaspec_core::manifest;
use metaspec_core::pack::{BaseArgs, load_extending, read_manifest};
use metaspec_core::quality::registry::source_digest;
use metaspec_core::search::{order, score, simulate};
use metaspec_core::tool::{self, CheckState};
use metaspec_core::{Pack, load_with};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The extends fixtures copied to a scratch directory: (base directory, base manifest as JSON,
/// extending directory, extending manifest as JSON, scratch root).
fn extends_copy(tag: &str) -> (PathBuf, Value, PathBuf, Value, PathBuf) {
    let root = scratch(&format!("pack-kpi-catalogues-adversary-{tag}"));
    copy_dir(&repo().join("fixtures/extends"), &root);
    let mut base = None;
    let mut extending = None;
    for entry in std::fs::read_dir(root.join("manifests")).unwrap() {
        let path = entry.unwrap().path();
        let m = read_manifest(&path).unwrap();
        let value: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        if m.extends.is_some() {
            extending = Some((root.join(&m.pack), value));
        } else {
            base = Some((root.join(&m.pack), value));
        }
    }
    let (base_dir, base_value) = base.unwrap();
    let (dir, own) = extending.unwrap();
    assert!(own.get("kpis").is_none() && own.get("counts").is_none());
    assert!(base_value.get("kpis").is_some());
    (base_dir, base_value, dir, own, root)
}

/// Loads the extending manifest `own` against the base manifest `base` written in `root`.
fn load_child(
    root: &std::path::Path,
    base_dir: &std::path::Path,
    base: &Value,
    dir: &std::path::Path,
    own: &Value,
) -> Pack {
    let file = root.join("base-adversary.yaml");
    std::fs::write(&file, serde_yaml_ng::to_string(base).unwrap()).unwrap();
    let args = BaseArgs {
        manifest: Some(&file),
        dir: Some(base_dir),
    };
    let m = manifest::parse(&serde_yaml_ng::to_string(own).unwrap())
        .unwrap_or_else(|e| panic!("the extending manifest parses: {e:?}"));
    let (report, pack) = load_extending(dir, m, args, &compiled);
    pack.unwrap_or_else(|| panic!("{:?}", report.errors))
}

#[test]
fn pack_kpi_catalogues_adversary_an_extending_manifest_that_declares_counts_and_no_kpis_keeps_its_own_counts()
 {
    let (base_dir, mut base, dir, mut own, root) = extends_copy("own-counts");
    base["counts"] = json!(["base_count"]);
    own["counts"] = json!(["own_count"]);
    let pack = load_child(&root, &base_dir, &base, &dir, &own);
    assert!(pack.manifest.kpis.is_some(), "the catalogue is inherited");
    assert_eq!(
        pack.manifest.counts,
        vec![String::from("own_count")],
        "the extending manifest declares counts; the base's do not replace them"
    );
}

#[test]
fn pack_kpi_catalogues_adversary_an_extending_manifest_that_declares_neither_inherits_the_counts_of_a_base_without_kpis()
 {
    // The schema's description of `counts`, and design/metaspec.md: "A manifest that extends a
    // pack and declares neither kpis nor counts inherits the base pack's." The base's tool,
    // which answers these ids, is inherited with them.
    let (base_dir, mut base, dir, own, root) = extends_copy("base-no-kpis");
    base.as_object_mut().unwrap().remove("kpis");
    base["counts"] = json!(["base_count"]);
    let pack = load_child(&root, &base_dir, &base, &dir, &own);
    assert!(pack.manifest.tool.is_some(), "the base's tool is inherited");
    assert_eq!(
        pack.manifest.counts,
        vec![String::from("base_count")],
        "declares neither kpis nor counts: inherits the base's counts"
    );
}

#[test]
fn pack_kpi_catalogues_adversary_the_digest_of_one_path_is_the_same_in_every_shape_and_counts_change_it()
 {
    for (name, dir) in packs() {
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let given: Value = serde_yaml_ng::from_str(&text).unwrap();
        let path = given["kpis"]["path"].as_str().unwrap().to_string();
        let digest_of = |value: &Value| {
            let m = manifest::parse(&serde_yaml_ng::to_string(value).unwrap())
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
            // what is written decodes again to what was read
            let written = serde_json::to_value(&m).unwrap();
            let again: manifest::Manifest = serde_json::from_value(written.clone()).unwrap();
            assert_eq!(
                serde_json::to_value(&again).unwrap(),
                written,
                "{name}: a written manifest reads back the same"
            );
            let (report, pack) = load_with(&dir, m, &compiled);
            source_digest(&pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors)))
        };
        let plain = digest_of(&given);
        let (_, recorded) = load_pack(&dir);
        assert_eq!(plain, source_digest(&recorded.unwrap()), "{name}");

        let mut one_list = given.clone();
        one_list["kpis"]["path"] = json!([path]);
        assert_eq!(digest_of(&one_list), plain, "{name}: [path] is path");

        let mut empty_counts = given.clone();
        empty_counts["counts"] = json!([]);
        assert_eq!(
            digest_of(&empty_counts),
            plain,
            "{name}: counts [] is no counts"
        );

        let mut both = one_list.clone();
        both["counts"] = json!([]);
        assert_eq!(digest_of(&both), plain, "{name}: [path] and counts []");

        let mut counted = given.clone();
        counted["counts"] = json!(["a_count"]);
        assert_ne!(digest_of(&counted), plain, "{name}: counts are a source");
    }
}

#[test]
fn pack_kpi_catalogues_adversary_a_second_catalogue_that_is_missing_or_holds_no_list_refuses_the_pack_by_its_path()
 {
    let (name, dir) = packs().remove(0);
    let copy = scratch(&format!("pack-kpi-catalogues-adversary-unreadable-{name}")).join(&name);
    copy_dir(&dir, &copy);
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let first = serde_yaml_ng::from_str::<Value>(&text).unwrap()["kpis"]["path"]
        .as_str()
        .unwrap()
        .to_string();
    std::fs::write(copy.join("kpis/no-list.yaml"), "kpis: 3\n").unwrap();
    for (second, code) in [
        ("kpis/missing.yaml", "path_missing"),
        ("kpis/no-list.yaml", "kpis_unreadable"),
    ] {
        let mut m = manifest::parse(&text).unwrap();
        m.kpis.as_mut().unwrap().path = vec![first.clone(), String::from(second)];
        let (report, pack) = load_with(&copy, m, &compiled);
        assert!(pack.is_none(), "{name}: {second} refuses the pack");
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.code == code && e.subject == format!("path:{second}")),
            "{name}: {second}: {:?}",
            report.errors
        );
    }
}

#[test]
fn pack_kpi_catalogues_adversary_one_catalogue_file_named_twice_is_not_read_twice() {
    // `kpis.path` is "a non-empty list of unique paths" (D153). Two spellings of one file pass
    // `uniqueItems`.
    let (name, dir) = packs().remove(0);
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let mut value: Value = serde_yaml_ng::from_str(&text).unwrap();
    let first = value["kpis"]["path"].as_str().unwrap().to_string();
    value["kpis"]["path"] = json!([first, format!("./{first}")]);
    let m = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap())
        .unwrap_or_else(|e| panic!("{name}: the schema takes both: {e:?}"));
    let (_, plain) = load_pack(&dir);
    let rows = plain.unwrap().kpis.len();
    let (report, pack) = load_with(&dir, m, &compiled);
    if pack.is_some() {
        assert_eq!(
            report.counts.as_ref().unwrap().kpis,
            rows,
            "{name}: one file read once; warnings {:?}",
            codes(&report.warnings)
        );
    }
}

fn check_with(id: &str, value: u64) -> tool::Check {
    tool::Check {
        state: CheckState::Ran,
        message: None,
        result: Some(tool::Findings {
            format: tool::FINDINGS_FORMAT.to_string(),
            valid: true,
            findings: Vec::new(),
            counts: None,
            kpis: Some(BTreeMap::from([(id.to_string(), Number::from(value))])),
        }),
    }
}

#[test]
fn pack_kpi_catalogues_adversary_a_gated_row_listed_in_counts_fails_no_gate_and_orders_nothing() {
    for (name, dir) in packs() {
        let (_, pack) = load_pack(&dir);
        let mut pack = pack.unwrap();
        let words = pack.manifest.kpis.as_ref().unwrap().direction_words();
        let (id, lower) = pack
            .kpis
            .iter()
            .find_map(|r| {
                let word = r.get("direction")?.as_str()?;
                let lower = words.lower.iter().any(|w| w == word);
                let higher = words.higher.iter().any(|w| w == word);
                (r.get("gate") == Some(&Value::Bool(true)) && (lower || higher))
                    .then(|| (r["id"].as_str().unwrap().to_string(), lower))
            })
            .unwrap_or_else(|| panic!("{name}: a gated row with a direction"));
        let (good, bad) = if lower { (1, 9) } else { (9, 1) };
        let document = String::from("doc.yaml");

        // Without counts the worse value fails the gate: the case can fail.
        let base = score::of_check(&pack, &document, check_with(&id, good));
        let mut worse = score::of_check(&pack, &document, check_with(&id, bad));
        assert_eq!(
            score::gate_failed(&base, &worse),
            vec![id.clone()],
            "{name}"
        );
        score::gate(&base, &mut worse);
        assert!(order::better(&base, &worse), "{name}");

        pack.manifest.counts = vec![id.clone()];
        let base = score::of_check(&pack, &document, check_with(&id, good));
        let mut worse = score::of_check(&pack, &document, check_with(&id, bad));
        for s in [&base, &worse] {
            assert_eq!(s.kpis.as_deref().map(<[_]>::len), Some(0), "{name}: {s:?}");
        }
        assert_eq!(
            score::gate_failed(&base, &worse),
            Vec::<String>::new(),
            "{name}"
        );
        score::gate(&base, &mut worse);
        assert_eq!(worse.feasible, Some(true), "{name}");
        assert!(!order::better(&base, &worse), "{name}");
        assert!(!order::better(&worse, &base), "{name}");

        // the simulation: the value and its values per part go
        let joined = simulate::join(
            &pack,
            score::of_check(&pack, &document, check_with(&id, good)),
            tool::Simulation {
                state: CheckState::Ran,
                message: None,
                values: Some(metaspec_core::adapter::Values {
                    kpis: BTreeMap::from([(id.clone(), Number::from(bad))]),
                    per_part: BTreeMap::from([(
                        String::from("a_part"),
                        BTreeMap::from([(id.clone(), Number::from(bad))]),
                    )]),
                    figures: BTreeMap::new(),
                }),
                answer: None,
            },
        );
        assert_eq!(joined.kpis.as_deref().map(<[_]>::len), Some(0), "{name}");
        assert_eq!(
            score::gate_failed(&base, &joined),
            Vec::<String>::new(),
            "{name}"
        );
    }
}
