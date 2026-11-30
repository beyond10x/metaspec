//! `layering`: the dependency edges between blocks that point to a higher layer, plus the edges
//! on a cycle inside one layer, from the compiled model of the blocks.
//!
//! The recorded compile answer `fixtures/ess/layering/compile.json` is the compiled model of one
//! fixture pack with one upward edge and one cycle of two blocks inside one layer added; the
//! tests load that pack with it in place of `ess specify compile`, so no test runs ess for it.
//! The goldens are `fixtures/expected/<pack>/quality/layering.json`, one measurement each, on
//! the fixture packs as they are; `METASPEC_BLESS=1` rewrites them. No word of a pack is written
//! here: names come from the recorded answer and the loaded pack.

use super::super::common::{copy_dir, load_pack, manifest_of, packs, repo, scratch};
use metaspec_core::pack::{Block, read_manifest};
use metaspec_core::quality::catalogue;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::{self, Measurement, Outcome, Question, Reading};
use metaspec_core::quality::spec::layering::{self, Dependency};
use metaspec_core::quality::spec::static_measures::ess_answer::{self, Ess};
use metaspec_core::{Pack, load_with};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

const LAYERING: &str = "layering";

/// The recorded compile answer of the tests.
fn recorded() -> Value {
    let path = repo().join("fixtures/ess/layering/compile.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).expect("the recorded answer is JSON")
}

/// The pack in `dir` (a fixture pack or a copy of one) loaded with the recorded compile answer,
/// if it loads.
fn try_recorded(dir: &Path) -> (metaspec_core::Report, Option<Pack>) {
    let answer = recorded();
    let manifest = read_manifest(&manifest_of(dir)).expect("the manifest");
    load_with(dir, manifest, &|_: &Path| Ok(answer.clone()))
}

/// Loads the pack in `dir` with the recorded compile answer.
fn load_recorded(dir: &Path) -> Pack {
    let (report, pack) = try_recorded(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

/// The fixture pack the recorded answer is of: the one whose blocks all take a layer from it.
fn recorded_pack() -> (String, PathBuf) {
    let found: Vec<(String, PathBuf)> = packs()
        .into_iter()
        .filter(|(_, dir)| {
            try_recorded(dir).1.is_some_and(|pack| {
                !pack.blocks.is_empty() && pack.blocks.iter().all(|b| b.layer.is_some())
            })
        })
        .collect();
    assert_eq!(found.len(), 1, "the recorded answer is of one fixture pack");
    found.into_iter().next().unwrap()
}

fn measure(pack: &Pack) -> Outcome {
    let module = registry::entry(LAYERING).expect("layering is registered");
    (module.measure)(LAYERING, &Input::new(pack, None, Duration::from_secs(5)))
}

fn value_and_behind(outcome: Outcome) -> (u64, Vec<(String, String)>) {
    match outcome {
        Outcome::Value { value, behind } => (
            value.as_u64().expect("a count"),
            behind.into_iter().map(|b| (b.kind, b.name)).collect(),
        ),
        Outcome::Gap { gap, .. } => panic!("layering is a gap: {gap}"),
    }
}

fn block<'a>(pack: &'a Pack, name: &str) -> &'a Block {
    pack.blocks
        .iter()
        .find(|b| b.name == name)
        .unwrap_or_else(|| panic!("a block {name}"))
}

fn layer(pack: &Pack, name: &str) -> u32 {
    block(pack, name).layer.as_ref().expect("a layer").number
}

/// `<from>-><to>` split in two.
fn ends(name: &str) -> (String, String) {
    let (from, to) = name.split_once("->").expect("<from>-><to>");
    (from.to_string(), to.to_string())
}

/// Compares `text` with a committed file byte for byte, or writes it when `METASPEC_BLESS=1`.
fn golden(path: &Path, text: &str) {
    if std::env::var("METASPEC_BLESS").as_deref() == Ok("1") {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        return;
    }
    let want = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e} (METASPEC_BLESS=1 writes it)", path.display()));
    assert!(
        want == text,
        "{} differs from the measurement (METASPEC_BLESS=1 rewrites it):\n{text}",
        path.display()
    );
}

#[test]
fn layering_is_built_in_its_own_file() {
    let module = registry::entry(LAYERING).expect("layering is registered");
    assert!((module.built)(LAYERING));
    assert_eq!(module.file, "spec/layering.rs");
}

/// The acceptance: 3 on the recorded answer, its one upward edge and the two edges of its cycle.
#[test]
fn layering_is_3_on_the_recorded_compile_answer_naming_its_upward_edge_and_the_two_edges_of_its_cycle()
 {
    let (_, dir) = recorded_pack();
    let pack = load_recorded(&dir);
    let (value, behind) = value_and_behind(measure(&pack));
    assert_eq!(value, 3, "{behind:?}");
    assert_eq!(behind.len(), 3, "{behind:?}");
    assert!(behind.iter().all(|(kind, _)| kind == "edge"), "{behind:?}");
    let edges: Vec<(String, String)> = behind.iter().map(|(_, name)| ends(name)).collect();
    let upward: Vec<&(String, String)> = edges
        .iter()
        .filter(|(from, to)| layer(&pack, to) > layer(&pack, from))
        .collect();
    assert_eq!(upward.len(), 1, "one upward edge: {edges:?}");
    let inside: Vec<&(String, String)> = edges
        .iter()
        .filter(|(from, to)| layer(&pack, to) == layer(&pack, from))
        .collect();
    assert_eq!(inside.len(), 2, "two edges inside one layer: {edges:?}");
    let (a, b) = inside[0];
    assert!(
        inside.contains(&&(b.clone(), a.clone())),
        "the two edges inside one layer are one cycle of two blocks: {edges:?}"
    );
    assert_ne!(a, b);
}

/// Every dependency of the recorded answer is between two blocks of the pack, never of a block
/// on itself, with one reference behind it at least; the edges behind layering are among them.
#[test]
fn layering_reads_one_dependency_per_pair_of_blocks_with_its_references_counted() {
    let (_, dir) = recorded_pack();
    let pack = load_recorded(&dir);
    let deps: Vec<Dependency> = layering::dependencies(&pack.model);
    assert!(!deps.is_empty());
    let domains: BTreeSet<&str> = pack.blocks.iter().map(|b| b.domain.as_str()).collect();
    let mut pairs = BTreeSet::new();
    for d in &deps {
        assert!(domains.contains(d.from.as_str()), "{d:?}");
        assert!(domains.contains(d.to.as_str()), "{d:?}");
        assert_ne!(d.from, d.to, "{d:?}");
        assert!(d.count >= 1, "{d:?}");
        assert!(
            pairs.insert((d.from.clone(), d.to.clone())),
            "one per pair: {d:?}"
        );
    }
    let name_of = |domain: &str| {
        pack.blocks
            .iter()
            .find(|b| b.domain == domain)
            .unwrap()
            .name
            .clone()
    };
    let named: BTreeSet<String> = deps
        .iter()
        .map(|d| format!("{}->{}", name_of(&d.from), name_of(&d.to)))
        .collect();
    let (_, behind) = value_and_behind(measure(&pack));
    for (_, name) in behind {
        assert!(named.contains(&name), "{name} is a dependency");
    }
}

/// An edge inside one layer on no cycle is not counted: each fixture pack has one, and its
/// layering is 0.
#[test]
fn layering_is_0_on_each_fixture_pack_and_counts_no_edge_inside_a_layer_that_is_on_no_cycle() {
    for (name, dir) in packs() {
        let (report, pack) = load_pack(&dir);
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let layer_of = |domain: &str| {
            pack.blocks
                .iter()
                .find(|b| b.domain == domain)
                .and_then(|b| b.layer.as_ref())
                .map(|l| l.number)
        };
        let inside = layering::dependencies(&pack.model)
            .into_iter()
            .filter(|d| layer_of(&d.from).is_some() && layer_of(&d.from) == layer_of(&d.to))
            .count();
        assert!(inside >= 1, "{name}: an edge inside one layer");
        let (value, behind) = value_and_behind(measure(&pack));
        assert_eq!((value, behind), (0, Vec::new()), "{name}");
    }
}

/// The measurement in the report of the specification question equals its golden on both
/// fixture packs; `ess` is the stub, for the other measures of the question.
#[test]
fn layering_in_the_report_equals_its_golden_on_both_fixture_packs() {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    for (name, dir) in packs() {
        let (report, pack) = load_pack(&dir);
        let pack = pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors));
        let input = Input::new(&pack, None, Duration::from_secs(5));
        let ess = Ess::new(
            repo().join("fixtures/ess/ess"),
            Some(scratch(&format!("layering-golden-{name}")).join("cache")),
        );
        let report = ess_answer::scoped(ess, || {
            registry::run(Question::Specification, &catalogue, &input)
        })
        .unwrap_or_else(|issues| panic!("{name}: {issues:?}"));
        assert_eq!(
            report::validate(&serde_json::to_value(&report).unwrap()),
            Ok(()),
            "{name}"
        );
        let m: &Measurement = report
            .measurements
            .iter()
            .find(|m| m.measure == LAYERING)
            .expect("the report holds layering");
        assert!(matches!(m.reading, Reading::Value { .. }), "{name}: {m:?}");
        let text = serde_json::to_string_pretty(m).unwrap() + "\n";
        golden(
            &repo().join(format!("fixtures/expected/{name}/quality/layering.json")),
            &text,
        );
    }
}

/// A block whose file is in no numbered layer directory makes layering a gap that names it.
#[test]
fn layering_is_a_gap_naming_a_block_in_no_numbered_directory() {
    let (name, dir) = recorded_pack();
    let copy = scratch("layering-no-layer").join(&name);
    copy_dir(&dir, &copy);
    let pack = load_recorded(&copy);
    let moved = pack.blocks.last().expect("a block").clone();
    let blocks = copy.join(&pack.manifest.blocks().path);
    let inputs_path = blocks.join("ess-inputs.yaml");
    let mut inputs: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&inputs_path).unwrap()).unwrap();
    let list = inputs["specification"].as_array_mut().unwrap();
    let mut done = false;
    for entry in list.iter_mut() {
        let file = entry.as_str().unwrap().to_string();
        let text = std::fs::read_to_string(blocks.join(&file)).unwrap();
        let doc: Value = serde_yaml_ng::from_str(&text).unwrap();
        if doc["domain"].as_str() == Some(moved.domain.as_str()) {
            let base = file.rsplit('/').next().unwrap().to_string();
            std::fs::rename(blocks.join(&file), blocks.join(&base)).unwrap();
            *entry = Value::String(base);
            done = true;
        }
    }
    assert!(done, "the file of {}", moved.name);
    std::fs::write(&inputs_path, serde_yaml_ng::to_string(&inputs).unwrap()).unwrap();
    let pack = load_recorded(&copy);
    assert!(block(&pack, &moved.name).layer.is_none());
    match measure(&pack) {
        Outcome::Gap { gap, needs } => {
            assert!(gap.contains(&moved.name), "{gap}");
            assert_eq!(needs.as_deref(), Some("L0"));
        }
        other => panic!("layering is a gap, not {other:?}"),
    }
}

/// The kinds of members of a domain, as the compiled model names its tables and a domain's
/// lists.
const KINDS: [&str; 6] = ["entities", "commands", "events", "views", "errors", "types"];

/// One way the compiled model can differ from what ess writes, and what it is named.
type Breakage = (String, Box<dyn Fn(&mut Value)>);

fn remove(value: &mut Value, key: &str) {
    value.as_object_mut().expect("a map").remove(key);
}

/// Every table and list layering reads from the compiled model, missing where the model needs
/// it or of another shape (D424): the domains, a domain and its member lists, each of the six
/// member tables, a member a domain lists and its table lacks, a member that is no map, the
/// relations of an entity and one relation.
fn breakages(model: &Value) -> Vec<Breakage> {
    let domains = model["domains"].as_object().expect("domains");
    let first = domains.keys().next().expect("a domain").clone();
    let mut out: Vec<Breakage> = vec![
        ("no domains".into(), Box::new(|m| remove(m, "domains"))),
        (
            "domains a list".into(),
            Box::new(|m| m["domains"] = Value::Array(Vec::new())),
        ),
        (
            "a domain a number".into(),
            Box::new(move |m| m["domains"][&first] = Value::from(1)),
        ),
    ];
    for kind in KINDS {
        let (d, name) = domains
            .iter()
            .find_map(|(d, v)| {
                v[kind]
                    .as_array()
                    .and_then(|l| l.first())
                    .and_then(Value::as_str)
                    .map(|n| (d.clone(), n.to_string()))
            })
            .unwrap_or_else(|| panic!("a domain lists one of its {kind}"));
        out.push((
            format!("{kind} a list"),
            Box::new(move |m| m[kind] = Value::Array(Vec::new())),
        ));
        out.push((format!("no {kind}"), Box::new(move |m| remove(m, kind))));
        let n = name.clone();
        out.push((
            format!("a listed member of {kind} absent from its table"),
            Box::new(move |m| remove(&mut m[kind], &n)),
        ));
        out.push((
            format!("a member of {kind} a number"),
            Box::new(move |m| m[kind][&name] = Value::from(1)),
        ));
        let e = d.clone();
        out.push((
            format!("the {kind} of a domain a map"),
            Box::new(move |m| m["domains"][&e][kind] = Value::Object(Default::default())),
        ));
        out.push((
            format!("the {kind} of a domain holding a number"),
            Box::new(move |m| {
                m["domains"][&d][kind]
                    .as_array_mut()
                    .expect("a list")
                    .push(Value::from(1))
            }),
        ));
    }
    let related = model["entities"]
        .as_object()
        .expect("entities")
        .iter()
        .find(|(_, e)| e["relations"].as_array().is_some_and(|r| !r.is_empty()))
        .map(|(k, _)| k.clone())
        .expect("an entity with a relation");
    let (r1, r2, r3) = (related.clone(), related.clone(), related);
    out.push((
        "the relations of an entity a map".into(),
        Box::new(move |m| m["entities"][&r1]["relations"] = Value::Object(Default::default())),
    ));
    out.push((
        "a relation a number".into(),
        Box::new(move |m| m["entities"][&r2]["relations"][0] = Value::from(1)),
    ));
    out.push((
        "a relation without its target".into(),
        Box::new(move |m| remove(&mut m["entities"][&r3]["relations"][0], "target")),
    ));
    out
}

/// A compiled model layering cannot read in full is a gap naming what it lacks, never a value
/// (D424): each breakage of the recorded answer, which reads 3 as it is.
#[test]
fn layering_is_a_gap_when_a_table_or_list_of_the_compiled_model_is_missing_or_of_another_shape() {
    let (_, dir) = recorded_pack();
    let pack = load_recorded(&dir);
    assert_eq!(value_and_behind(measure(&pack)).0, 3);
    let all = breakages(&pack.model);
    assert_eq!(all.len(), 3 + 6 * 6 + 3);
    let mut wrong = Vec::new();
    for (what, apply) in &all {
        let mut broken = pack.clone();
        apply(&mut broken.model);
        match measure(&broken) {
            Outcome::Gap { gap, needs } => {
                if needs.as_deref() != Some("L0") || !gap.contains("compiled model") {
                    wrong.push(format!("{what}: gap {gap:?}, needs {needs:?}"));
                }
            }
            Outcome::Value { value, .. } => wrong.push(format!("{what}: the value {value}")),
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {} not a gap naming the compiled model:\n{}",
        wrong.len(),
        all.len(),
        wrong.join("\n")
    );
}

/// A table of a kind no domain lists a member of may be missing: the recorded answer without
/// views, in its domains and as a table, is read as a value.
#[test]
fn layering_reads_a_model_without_a_kind_of_member_no_domain_lists() {
    let (_, dir) = recorded_pack();
    let mut pack = load_recorded(&dir);
    let kind = KINDS[3];
    remove(&mut pack.model, kind);
    for (_, domain) in pack.model["domains"].as_object_mut().expect("domains") {
        remove(domain, kind);
    }
    let outcome = measure(&pack);
    assert!(matches!(outcome, Outcome::Value { .. }), "{outcome:?}");
}

/// The digests of the sources of the recorded compile answer (D425), each `<sha256>  <path>`
/// from the repository root, as `sha256sum` writes them.
const SOURCES: &str = "fixtures/ess/layering/sources.sha256";

/// The recorded compile answer is held to what it was compiled from (D425): the blocks of the
/// fixture pack, the patch that adds its upward edge and its cycle, and the script that applies
/// the one to the other and runs ess. Every file of those blocks is listed, and each listed
/// file, the answer itself among them, has the digest recorded beside it. The slow lane compiles
/// the sources again and compares the bytes (`task check:layering:slow`).
#[test]
fn the_recorded_compile_answer_is_held_to_the_digests_of_its_sources() {
    use sha2::{Digest, Sha256};
    let root = repo();
    let text = std::fs::read_to_string(root.join(SOURCES))
        .unwrap_or_else(|e| panic!("{SOURCES}: {e} (scripts/record-layering.sh writes it)"));
    let mut listed = BTreeSet::new();
    let mut changed = Vec::new();
    for line in text.lines() {
        let (digest, path) = line.split_once("  ").expect("<sha256>  <path>");
        let bytes = std::fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let hex: String = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if hex != digest {
            changed.push(path.to_string());
        }
        assert!(listed.insert(path.to_string()), "{path} is listed once");
    }
    assert!(
        changed.is_empty(),
        "changed since fixtures/ess/layering/compile.json was recorded: {changed:?}; record it again with scripts/record-layering.sh"
    );
    for path in [
        "fixtures/ess/layering/compile.json",
        "fixtures/ess/layering/source.patch",
        "scripts/record-layering.sh",
    ] {
        assert!(listed.contains(path), "{SOURCES} lists {path}");
    }
    let dirs: BTreeSet<String> = listed
        .iter()
        .filter(|p| p.starts_with("fixtures/packs/"))
        .map(|p| p.splitn(4, '/').take(3).collect::<Vec<_>>().join("/") + "/blocks")
        .collect();
    assert_eq!(dirs.len(), 1, "the blocks of one fixture pack: {dirs:?}");
    let blocks = dirs.into_iter().next().expect("one");
    let mut files = Vec::new();
    let mut next = vec![root.join(&blocks)];
    while let Some(dir) = next.pop() {
        for entry in std::fs::read_dir(&dir).expect("a directory").flatten() {
            let path = entry.path();
            if path.is_dir() {
                next.push(path);
            } else {
                let rel = path.strip_prefix(&root).expect("under the root");
                files.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    assert!(!files.is_empty(), "{blocks} holds files");
    let missing: Vec<&String> = files.iter().filter(|f| !listed.contains(*f)).collect();
    assert!(missing.is_empty(), "{SOURCES} does not list {missing:?}");
}
