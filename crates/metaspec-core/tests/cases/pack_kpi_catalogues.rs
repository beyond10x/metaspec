//! A manifest names more than one KPI catalogue (`kpis.path` as a list) and the ids its tools
//! answer that are no KPI (`counts`): `story:pack-kpi-catalogues`.
//!
//! Every pack here is a scratch copy of a fixture pack whose second catalogue is written in the
//! copy: the last row of the first catalogue that the simulate stub answers moves there. The
//! count ids are the ids the stub answers that no catalogue row has. The recorded catalogues
//! under `fixtures/packs/` stay as they are. No word of a pack is written here.

use super::common::{codes, compiled, copy_dir, manifest_of, packs, repo, schema_errors, scratch};
use super::search_simulate::{adapter_of, marked, stub, stub_answer, trusted};
use metaspec_core::manifest::{self, KpiDirections};
use metaspec_core::pack::{BaseArgs, load_extending, read_manifest};
use metaspec_core::search::score::{self, Direction, Source};
use metaspec_core::search::simulate;
use metaspec_core::tool::{self, CheckState};
use metaspec_core::{Pack, Report, known, load_with};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The file of the second catalogue in a copy, relative to the pack.
const SECOND: &str = "kpis/second.yaml";

/// A scratch copy of a fixture pack with its catalogue split in two.
struct Split {
    name: String,
    dir: PathBuf,
    /// The fixture manifest as JSON, unchanged.
    manifest: Value,
    /// The path of the first catalogue, as the fixture manifest names it.
    first: String,
    /// The ids of the first catalogue of the copy, then of the second, in order.
    ids: Vec<String>,
    /// The id of the row moved to the second catalogue, and its `direction` word.
    moved: (String, String),
    /// The ids the simulate stub answers for the marked document that no row has.
    unlisted: Vec<String>,
}

fn ids_of(rows: &[Value]) -> Vec<String> {
    rows.iter()
        .filter_map(|r| r.get("id").and_then(Value::as_str).map(String::from))
        .collect()
}

fn split(name: &str, dir: &Path, tag: &str) -> Split {
    let copy = scratch(&format!("pack-kpi-catalogues-{tag}-{name}")).join(name);
    copy_dir(dir, &copy);
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let first = manifest["kpis"]["path"].as_str().unwrap().to_string();
    let file = copy.join(&first);
    let mut catalogue: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let (answered, _) = stub_answer(name, dir, &marked(name));
    let rows = catalogue["kpis"].as_array_mut().unwrap();
    let listed = ids_of(rows);
    let unlisted: Vec<String> = answered
        .keys()
        .filter(|id| !listed.contains(id))
        .cloned()
        .collect();
    assert!(
        !unlisted.is_empty(),
        "{name}: the stub answers an id no row has"
    );
    let at = rows
        .iter()
        .rposition(|r| {
            r.get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| answered.contains_key(id))
                && r.get("direction").and_then(Value::as_str).is_some()
        })
        .unwrap_or_else(|| panic!("{name}: a row the stub answers, with a direction"));
    let row = rows.remove(at);
    let moved = (
        row["id"].as_str().unwrap().to_string(),
        row["direction"].as_str().unwrap().to_string(),
    );
    let mut ids = ids_of(rows);
    ids.push(moved.0.clone());
    let second = json!({ "format": catalogue["format"].clone(), "kpis": [row] });
    std::fs::write(&file, serde_yaml_ng::to_string(&catalogue).unwrap()).unwrap();
    std::fs::write(
        copy.join(SECOND),
        serde_yaml_ng::to_string(&second).unwrap(),
    )
    .unwrap();
    Split {
        name: name.to_string(),
        dir: copy,
        manifest,
        first,
        ids,
        moved,
        unlisted,
    }
}

/// The fixture manifest of a split pack with `kpis.path` both catalogues and `counts` the given
/// ids (none: no key); its YAML text, after the schema accepted it.
fn manifest_text(s: &Split, counts: &[String]) -> String {
    let mut m = s.manifest.clone();
    m["kpis"]["path"] = json!([s.first, SECOND]);
    if !counts.is_empty() {
        m["counts"] = json!(counts);
    }
    assert_eq!(
        schema_errors("metaspec-pack-1.schema.json", &m),
        Vec::<String>::new(),
        "{}",
        s.name
    );
    serde_yaml_ng::to_string(&m).unwrap()
}

/// Loads a split pack with the manifest of [`manifest_text`], its tool the stubs of
/// `fixtures/search/`, as the tests of the simulate adapter run them.
fn load_split(s: &Split, counts: &[String]) -> (Report, Pack) {
    let text = manifest_text(s, counts);
    let mut m = manifest::parse(&text).unwrap_or_else(|e| panic!("{}: {e:?}", s.name));
    let tool = m.tool.as_mut().expect("a tool");
    tool.run = vec![String::from("sh")];
    tool.verbs
        .check
        .as_mut()
        .expect("a check adapter")
        .args
        .insert(0, stub(&format!("stub-check-{}.sh", s.name)));
    let mut simulate = adapter_of(&s.name);
    simulate
        .args
        .insert(0, stub(&format!("stub-simulate-{}.sh", s.name)));
    tool.verbs.simulate = Some(simulate);
    let (report, pack) = load_with(&s.dir, m, &compiled);
    let pack = pack.unwrap_or_else(|| panic!("{}: {:?}", s.name, report.errors));
    (report, pack)
}

fn mapped(words: &KpiDirections, word: &str) -> Direction {
    if words.higher.iter().any(|w| w == word) {
        Direction::Higher
    } else if words.lower.iter().any(|w| w == word) {
        Direction::Lower
    } else {
        Direction::Unordered
    }
}

#[test]
fn pack_kpi_catalogues_two_catalogues_and_counts_load_and_one_path_stays_a_string() {
    for (name, dir) in packs() {
        let s = split(&name, &dir, "load");
        let text = manifest_text(&s, &s.unlisted);
        let (report, pack) = load_split(&s, &s.unlisted);
        assert!(report.valid, "{name}: {:?}", report.errors);
        assert_eq!(
            ids_of(&pack.kpis),
            s.ids,
            "{name}: the rows of both catalogues"
        );
        assert_eq!(report.counts.as_ref().unwrap().kpis, s.ids.len(), "{name}");
        assert!(
            !codes(&report.warnings).contains(&"count_is_kpi"),
            "{name}: {:?}",
            report.warnings
        );
        let written = serde_json::to_value(&pack.manifest).unwrap();
        assert_eq!(written["kpis"]["path"], json!([s.first, SECOND]), "{name}");
        assert_eq!(written["counts"], json!(s.unlisted), "{name}");
        // what parse reads is written back as the manifest wrote it
        let parsed = serde_json::to_value(manifest::parse(&text).unwrap()).unwrap();
        let given: Value = serde_yaml_ng::from_str(&text).unwrap();
        assert_eq!(parsed["kpis"]["path"], given["kpis"]["path"], "{name}");
        assert_eq!(parsed["counts"], given["counts"], "{name}");

        // One path: a string, read and written as the same string, and no `counts` written.
        let own = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let one = serde_json::to_value(manifest::parse(&own).unwrap()).unwrap();
        assert_eq!(one["kpis"]["path"], json!(s.first), "{name}");
        assert!(one.get("counts").is_none(), "{name}: {one}");
        let (report, pack) = super::common::load_pack(&dir);
        assert!(report.valid, "{name}");
        let pack = pack.unwrap();
        let catalogue: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(dir.join(&s.first)).unwrap()).unwrap();
        assert_eq!(Value::Array(pack.kpis), catalogue["kpis"], "{name}");
    }
}

#[test]
fn pack_kpi_catalogues_the_schema_and_parse_refuse_an_empty_or_repeated_list_and_a_repeated_count()
{
    let (name, dir) = packs().remove(0);
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let base: Value = serde_yaml_ng::from_str(&text).unwrap();
    let first = base["kpis"]["path"].clone();
    // (what, the section, the key in it or none for a top-level key, the value written there)
    let cases = [
        ("an empty list", "kpis", Some("path"), json!([])),
        (
            "a repeated path",
            "kpis",
            Some("path"),
            json!([first, first]),
        ),
        (
            "a repeated count",
            "counts",
            None,
            json!(["a_count", "a_count"]),
        ),
        ("an empty count", "counts", None, json!([""])),
    ];
    for (what, section, key, value) in cases {
        let mut m = base.clone();
        match key {
            Some(key) => m[section][key] = value,
            None => m[section] = value,
        }
        assert!(
            !schema_errors("metaspec-pack-1.schema.json", &m).is_empty(),
            "{name}: the schema takes {what}"
        );
        let errors = manifest::parse(&serde_yaml_ng::to_string(&m).unwrap())
            .expect_err(&format!("{name}: parse takes {what}"));
        let found: BTreeSet<&str> = codes(&errors).into_iter().collect();
        assert_eq!(
            found,
            BTreeSet::from(["manifest_invalid"]),
            "{name}: {what}"
        );
    }
}

#[test]
fn pack_kpi_catalogues_a_simulated_score_holds_no_count_and_the_second_catalogue_gives_its_direction()
 {
    for (name, dir) in packs() {
        let s = split(&name, &dir, "score");
        let (_, pack) = load_split(&s, &s.unlisted);
        let document = marked(&name);
        let state = trusted(&pack, &format!("kpi-catalogues-{name}"));
        let check = score::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        let sim = simulate::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        assert_eq!(sim.state, CheckState::Ran, "{name}: {:?}", sim.message);
        let (answered, per_part) = stub_answer(&name, &s.dir, &document);
        let kpis = sim.kpis.as_ref().expect("KPI values");
        for id in &s.unlisted {
            assert!(
                kpis.iter().all(|k| &k.id != id),
                "{name}: the count {id} enters the score"
            );
        }
        for id in answered.keys().filter(|id| !s.unlisted.contains(id)) {
            let k = kpis
                .iter()
                .find(|k| &k.id == id)
                .unwrap_or_else(|| panic!("{name}: the simulated {id} is left out"));
            assert_eq!(k.source, Some(Source::Simulate), "{name}: {id}");
            let parts: BTreeSet<&String> = per_part
                .iter()
                .filter(|(_, m)| m.contains_key(id))
                .map(|(p, _)| p)
                .collect();
            let have: BTreeSet<&String> = k.per_part.iter().flat_map(|m| m.keys()).collect();
            assert_eq!(have, parts, "{name}: {id} per part");
        }
        for c in check.kpis.iter().flatten() {
            assert!(
                kpis.iter().any(|k| k.id == c.id),
                "{name}: the KPI {} of the check is left out",
                c.id
            );
        }
        let words = pack.manifest.kpis.as_ref().unwrap().direction_words();
        let (moved, word) = &s.moved;
        let want = mapped(&words, word);
        assert_ne!(want, Direction::Unordered, "{name}: {moved} {word}");
        let k = kpis.iter().find(|k| &k.id == moved).unwrap();
        assert_eq!(k.direction, want, "{name}: {moved} of the second catalogue");
        assert_eq!(
            schema_errors(
                "metaspec-score-1.schema.json",
                &serde_json::to_value(&sim).unwrap()
            ),
            Vec::<String>::new(),
            "{name}"
        );
    }
}

#[test]
fn pack_kpi_catalogues_a_count_that_is_a_row_is_warned_and_dropped_from_both_sources_with_its_parts()
 {
    let mut from_check = 0;
    for (name, dir) in packs() {
        let s = split(&name, &dir, "row");
        let document = marked(&name);
        let (answered, per_part) = stub_answer(&name, &s.dir, &document);
        // an id the simulation answers per part and a row of the first catalogue has
        let id = answered
            .keys()
            .find(|id| {
                per_part.values().any(|m| m.contains_key(*id))
                    && s.ids.contains(id)
                    && **id != s.moved.0
            })
            .unwrap_or_else(|| panic!("{name}: an id with values per part"))
            .clone();
        let (_, plain) = load_split(&s, &[]);
        let state = trusted(&plain, &format!("kpi-catalogues-row-plain-{name}"));
        let before = score::score(&plain, &document, Some(&state), tool::DEADLINE).unwrap();
        if before.kpis.iter().flatten().any(|k| k.id == id) {
            from_check += 1;
        }

        let mut counts = s.unlisted.clone();
        counts.push(id.clone());
        let (report, pack) = load_split(&s, &counts);
        assert!(report.valid, "{name}");
        let warned: Vec<&str> = report
            .warnings
            .iter()
            .filter(|w| w.code == "count_is_kpi")
            .map(|w| w.subject.as_str())
            .collect();
        assert_eq!(warned, vec![format!("kpi:{id}")], "{name}");
        let state = trusted(&pack, &format!("kpi-catalogues-row-{name}"));
        let check = score::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        assert!(
            check.kpis.iter().flatten().all(|k| k.id != id),
            "{name}: {id} from the check"
        );
        let sim = simulate::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        let kpis = sim.kpis.as_ref().expect("KPI values");
        // the KPI and with it its values per part are gone; every other simulated value stays
        assert!(kpis.iter().all(|k| k.id != id), "{name}: {id} simulated");
        for other in answered.keys().filter(|o| !counts.contains(o)) {
            assert!(kpis.iter().any(|k| &k.id == other), "{name}: {other}");
        }
    }
    assert!(
        from_check > 0,
        "a count the check answers is dropped from it"
    );
}

#[test]
fn pack_kpi_catalogues_every_path_stays_inside_and_a_row_in_two_catalogues_is_a_duplicate() {
    let (name, dir) = packs().remove(0);
    let s = split(&name, &dir, "paths");
    let text = manifest_text(&s, &[]);

    let mut m = manifest::parse(&text).unwrap();
    let mut value = serde_json::to_value(&m).unwrap();
    value["kpis"]["path"][1] = json!("../outside.yaml");
    m = serde_json::from_value(value).unwrap();
    let (report, pack) = load_with(&s.dir, m, &compiled);
    assert!(pack.is_none(), "{name}");
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.code == "path_leaves_pack" && e.subject == "path:../outside.yaml"),
        "{name}: {:?}",
        report.errors
    );

    // the moved row written back into the first catalogue: one id in two catalogues
    let file = s.dir.join(&s.first);
    let mut first: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let second: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(s.dir.join(SECOND)).unwrap()).unwrap();
    first["kpis"]
        .as_array_mut()
        .unwrap()
        .push(second["kpis"][0].clone());
    std::fs::write(&file, serde_yaml_ng::to_string(&first).unwrap()).unwrap();
    let (report, pack) = load_with(&s.dir, manifest::parse(&text).unwrap(), &compiled);
    assert!(pack.is_some(), "{name}: {:?}", report.errors);
    let duplicates: Vec<&str> = report
        .warnings
        .iter()
        .filter(|w| w.code == "kpi_duplicate")
        .map(|w| w.subject.as_str())
        .collect();
    assert_eq!(duplicates, vec![format!("kpi:{}", s.moved.0)], "{name}");
}

#[test]
fn pack_kpi_catalogues_counts_are_inherited_with_kpis_when_the_manifest_declares_neither() {
    let root = scratch("pack-kpi-catalogues-inherit");
    copy_dir(&repo().join("fixtures/extends"), &root);
    let mut base = None;
    let mut extending = None;
    for entry in std::fs::read_dir(root.join("manifests")).unwrap() {
        let path = entry.unwrap().path();
        let m = read_manifest(&path).unwrap();
        if m.extends.is_some() {
            extending = Some((root.join(&m.pack), path));
        } else {
            base = Some((root.join(&m.pack), path));
        }
    }
    let (base_dir, base_manifest) = base.unwrap();
    let (dir, own_manifest) = extending.unwrap();
    let mut value: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&base_manifest).unwrap()).unwrap();
    value["counts"] = json!(["a_count", "b_count"]);
    let with_counts = root.join("base-with-counts.yaml");
    std::fs::write(&with_counts, serde_yaml_ng::to_string(&value).unwrap()).unwrap();
    let args = BaseArgs {
        manifest: Some(&with_counts),
        dir: Some(&base_dir),
    };
    let own = read_manifest(&own_manifest).unwrap();
    let own_value = serde_json::to_value(&own).unwrap();
    assert!(own_value.get("kpis").is_none_or(Value::is_null));
    assert!(own_value.get("counts").is_none());
    let (report, pack) = load_extending(&dir, own.clone(), args, &compiled);
    let pack = pack.unwrap_or_else(|| panic!("{:?}", report.errors));
    let written = serde_json::to_value(&pack.manifest).unwrap();
    assert_eq!(written["counts"], json!(["a_count", "b_count"]));

    // a manifest that declares its own kpis keeps its own counts: none
    let catalogue = std::fs::read_dir(dir.join("kpis"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|f| f.ends_with(".yaml"))
        .expect("a catalogue of the extending pack");
    let mut declared = own_value.clone();
    declared["kpis"] = json!({ "path": format!("kpis/{catalogue}") });
    let m: metaspec_core::Manifest = serde_json::from_value(declared).unwrap();
    let (report, pack) = load_extending(&dir, m, args, &compiled);
    let pack = pack.unwrap_or_else(|| panic!("{:?}", report.errors));
    let written = serde_json::to_value(&pack.manifest).unwrap();
    assert!(written.get("counts").is_none(), "{written}");
}

#[test]
fn pack_kpi_catalogues_a_known_manifest_with_two_catalogues_validates_and_lists_its_counts_once() {
    let mut found = 0;
    for name in known::names() {
        let text = known::manifest(name).unwrap();
        let value: Value = serde_yaml_ng::from_str(text).unwrap();
        let Some(paths) = value["kpis"]["path"].as_array() else {
            continue;
        };
        found += 1;
        assert_eq!(
            schema_errors("metaspec-pack-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        manifest::parse(text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(paths.len(), 2, "{name}: two catalogue paths");
        let counts: Vec<&str> = value["counts"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: counts"))
            .iter()
            .map(|c| c.as_str().unwrap())
            .collect();
        let once: BTreeSet<&str> = counts.iter().copied().collect();
        assert_eq!(counts.len(), 14, "{name}: the count ids of its tools");
        assert_eq!(once.len(), counts.len(), "{name}: no count id repeated");
    }
    assert_eq!(found, 1, "one known manifest names two catalogues");
}
