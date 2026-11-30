//! Whether a pack carries meaningful metadata (`story:spec-quality-metadata`): seven shares of
//! the question `specification`, `metadata.blocks`, `metadata.declarations`, `metadata.fields`,
//! `metadata.documents`, `metadata.parts`, `metadata.links` and `metadata.kpis`.
//!
//! The wants are read here apart from metaspec: the compiled model the pack loading holds
//! (`naming.summary`), the documents (`summary`, and for parts and links the class's `describe`,
//! `summary` and `description` without it) and the KPI rows (`summary` and `how`). A text is a
//! description when it is not blank and its ASCII letters and digits, lower case, are not those
//! of the item's own short name (P2), or that name has none (D577). The classes whose `expect`
//! is `invalid` take no part (D570). No tool runs; `ess` compiles the test's copies once per
//! digest. The goldens are `fixtures/expected/<pack>/quality/metadata.<measure>.json`;
//! `METASPEC_BLESS=1` rewrites them.
//! No word of a pack is written here: names come from the loaded pack, and the texts the copies
//! add are invented `zz_` words.

use super::super::common::{compiled, copy_dir, load_changed, load_pack, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::{DocumentClass, Expect, Shape};
use metaspec_core::pack::{BaseArgs, load_extending, read_manifest};
use metaspec_core::quality::catalogue;
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::{self, Outcome, Question};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

const BLOCKS: &str = "metadata.blocks";
const DECLARATIONS: &str = "metadata.declarations";
const FIELDS: &str = "metadata.fields";
const DOCUMENTS: &str = "metadata.documents";
const PARTS: &str = "metadata.parts";
const LINKS: &str = "metadata.links";
const KPIS: &str = "metadata.kpis";

/// The measures this story builds, in the order of metaspec's catalogue.
const BUILT_HERE: [&str; 7] = [BLOCKS, DECLARATIONS, FIELDS, DOCUMENTS, PARTS, LINKS, KPIS];

fn pack_of(dir: &Path) -> Pack {
    let (report, pack) = load_pack(dir);
    pack.unwrap_or_else(|| panic!("{} loads: {:?}", dir.display(), report.errors))
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
    (module.measure)(id, &Input::new(pack, None, Duration::from_secs(5)))
}

/// The share and the names behind it, `(kind, name)`, sorted.
fn value(id: &str, pack: &Pack) -> (f64, Vec<(String, String)>) {
    match measure(id, pack) {
        Outcome::Value { value, behind } => (
            value.as_f64().unwrap(),
            sorted(behind.into_iter().map(|b| (b.kind, b.name)).collect()),
        ),
        Outcome::Gap { gap, needs } => panic!("{id} is the gap {gap} ({needs:?})"),
    }
}

fn gap(id: &str, pack: &Pack) -> (String, Option<String>) {
    match measure(id, pack) {
        Outcome::Gap { gap, needs } => (gap, needs),
        other => panic!("{id} is no gap: {other:?}"),
    }
}

fn sorted(mut v: Vec<(String, String)>) -> Vec<(String, String)> {
    v.sort();
    v
}

/// The ASCII letters and digits of a text, lower case, as the acceptance's
/// `ascii_downcase | gsub("[^a-z0-9]"; "")` reads them.
fn letters(text: &str) -> String {
    text.to_ascii_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// P2: a text that is not blank and does not repeat the name; a name without an ASCII letter or
/// digit matches no text (D577).
fn meaningful(text: Option<&Value>, name: &str) -> bool {
    text.and_then(Value::as_str).is_some_and(|t| {
        !t.trim().is_empty() && (letters(name).is_empty() || letters(t) != letters(name))
    })
}

/// The last segment of a qualified name.
fn short(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The items of one measure as the test reads them: `(kind, name, described)`.
type Items = Vec<(String, String, bool)>;

/// What a share of items reads: described over all, and the undescribed, sorted.
fn reading(items: &Items) -> (f64, Vec<(String, String)>) {
    let described = items.iter().filter(|(_, _, d)| *d).count();
    let behind = items
        .iter()
        .filter(|(_, _, d)| !*d)
        .map(|(k, n, _)| (k.clone(), n.clone()))
        .collect();
    (described as f64 / items.len() as f64, sorted(behind))
}

fn table<'a>(model: &'a Value, key: &str) -> Vec<(&'a str, &'a Value)> {
    model
        .get(key)
        .and_then(Value::as_object)
        .map(|o| o.iter().map(|(k, v)| (k.as_str(), v)).collect())
        .unwrap_or_default()
}

fn summary(member: &Value) -> Option<&Value> {
    member.pointer("/naming/summary")
}

fn want_blocks(pack: &Pack) -> Items {
    table(&pack.model, "domains")
        .into_iter()
        .map(|(domain, value)| {
            let name = pack
                .blocks
                .iter()
                .find(|b| b.domain == domain)
                .map_or(domain, |b| b.name.as_str());
            (
                "block".to_string(),
                name.to_string(),
                meaningful(summary(value), short(domain)),
            )
        })
        .collect()
}

fn state_types(model: &Value) -> BTreeSet<&str> {
    table(model, "entities")
        .into_iter()
        .filter_map(|(_, e)| e.get("state_type").and_then(Value::as_str))
        .collect()
}

fn want_declarations(pack: &Pack) -> Items {
    let states = state_types(&pack.model);
    ["entities", "commands", "events", "types"]
        .into_iter()
        .flat_map(|kind| table(&pack.model, kind))
        .filter(|(key, _)| !states.contains(key))
        .map(|(key, value)| {
            (
                "declaration".to_string(),
                key.to_string(),
                meaningful(summary(value), short(key)),
            )
        })
        .collect()
}

fn want_fields(pack: &Pack) -> Items {
    table(&pack.model, "entities")
        .into_iter()
        .flat_map(|(entity, value)| {
            value
                .get("fields")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(move |f| {
                    let name = f["name"].as_str().unwrap();
                    (
                        "field".to_string(),
                        format!("{entity}.{name}"),
                        meaningful(summary(f), name),
                    )
                })
        })
        .collect()
}

/// The classes the measures read, with their documents whose value is a mapping.
fn classes(pack: &Pack) -> Vec<(&DocumentClass, Vec<(String, Value)>)> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.expect != Some(Expect::Invalid))
        .map(|(class, docs)| {
            let docs = docs
                .iter()
                .filter_map(|d| match &d.value {
                    Some(v @ Value::Object(_)) => Some((d.path.clone(), v.clone())),
                    _ => None,
                })
                .collect();
            (class, docs)
        })
        .collect()
}

/// A document's name: the text of the key the class names, else the file's stem.
fn document_name(class: &DocumentClass, path: &str, doc: &Value) -> String {
    match doc.get(&class.name) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => {
            let file = path.rsplit('/').next().unwrap();
            file.rsplit_once('.').map_or(file, |(s, _)| s).to_string()
        }
    }
}

fn want_documents(pack: &Pack) -> Items {
    classes(pack)
        .into_iter()
        .flat_map(|(class, docs)| {
            docs.into_iter().map(move |(path, doc)| {
                let name = document_name(class, &path, &doc);
                let described = meaningful(doc.get("summary"), &name);
                ("document".to_string(), path, described)
            })
        })
        .collect()
}

/// The description of a part or a link: the first field of the list it holds as a text that is
/// not blank.
fn description<'a>(fields: &'a Value, describe: &[String]) -> Option<&'a Value> {
    describe.iter().find_map(|f| {
        fields
            .get(f)
            .filter(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
    })
}

fn describe_of(class: &DocumentClass) -> Vec<String> {
    class
        .describe
        .clone()
        .unwrap_or_else(|| vec!["summary".to_string(), "description".to_string()])
}

/// The parts of the `parts-links/1` documents, `<document>#<part>`.
fn want_parts(pack: &Pack) -> Items {
    classes(pack)
        .into_iter()
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .flat_map(|(class, docs)| {
            let describe = describe_of(class);
            docs.into_iter().flat_map(move |(path, doc)| {
                let describe = describe.clone();
                doc["parts"]
                    .as_object()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(move |(id, fields)| {
                        let described = meaningful(description(&fields, &describe), &id);
                        ("part".to_string(), format!("{path}#{id}"), described)
                    })
            })
        })
        .collect()
}

/// The links the documents write, `<document>#<from>-><to>:<carries>` (the fixtures write no
/// link twice and no link without its three keys), the name `carries`.
fn want_links(pack: &Pack) -> Items {
    classes(pack)
        .into_iter()
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .flat_map(|(class, docs)| {
            let describe = describe_of(class);
            docs.into_iter().flat_map(move |(path, doc)| {
                let describe = describe.clone();
                doc["links"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(move |link| {
                        let text = |k: &str| link[k].as_str().unwrap().to_string();
                        let carries = text("carries");
                        let id = format!("{}->{}:{carries}", text("from"), text("to"));
                        let described = meaningful(description(&link, &describe), &carries);
                        ("link".to_string(), format!("{path}#{id}"), described)
                    })
            })
        })
        .collect()
}

fn want_kpis(pack: &Pack) -> Items {
    pack.kpis
        .iter()
        .map(|row| {
            let id = row["id"].as_str().unwrap();
            let described = meaningful(row.get("summary"), id) && meaningful(row.get("how"), id);
            ("kpi".to_string(), id.to_string(), described)
        })
        .collect()
}

fn want(id: &str, pack: &Pack) -> Items {
    match id {
        BLOCKS => want_blocks(pack),
        DECLARATIONS => want_declarations(pack),
        FIELDS => want_fields(pack),
        DOCUMENTS => want_documents(pack),
        PARTS => want_parts(pack),
        LINKS => want_links(pack),
        _ => want_kpis(pack),
    }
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

fn read_yaml(path: &Path) -> Value {
    serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn write_yaml(path: &Path, value: &Value) {
    std::fs::write(path, serde_yaml_ng::to_string(value).unwrap()).unwrap();
}

fn yaml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            yaml_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "yaml") {
            out.push(path);
        }
    }
}

/// Changes the block file of a copy that holds `matches`: the first YAML file under `blocks`
/// where `find` finds a value, which `change` then changes.
fn edit_blocks(
    blocks: &Path,
    find: impl Fn(&mut Value) -> Option<&mut Value>,
    change: impl FnOnce(&mut Value),
) {
    let mut files = Vec::new();
    yaml_files(blocks, &mut files);
    for file in files {
        let mut value = read_yaml(&file);
        if let Some(found) = find(&mut value) {
            change(found);
            write_yaml(&file, &value);
            return;
        }
    }
    panic!("no block file under {} holds the member", blocks.display());
}

/// The member of `kind` named `name` in a block file.
fn member<'a>(file: &'a mut Value, kind: &str, name: &str) -> Option<&'a mut Value> {
    file.get_mut(kind)?
        .as_array_mut()?
        .iter_mut()
        .find(|m| m["name"] == name)
}

fn set_summary(member: &mut Value, text: &str) {
    if !member.get("naming").is_some_and(Value::is_object) {
        member["naming"] = json!({});
    }
    member["naming"]["summary"] = json!(text);
}

fn named(kind: &str, name: &str) -> (String, String) {
    (kind.to_string(), name.to_string())
}

// --- the layout ---

#[test]
fn metadata_builds_its_seven_shares_in_its_own_file_and_its_rows_are_measured() {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    for id in BUILT_HERE {
        let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
        assert!((module.built)(id), "{id} is built");
        assert_eq!(module.file, "spec/metadata.rs", "{id}");
        let row = catalogue
            .get(id)
            .unwrap_or_else(|| panic!("{id} has a row"));
        assert_eq!(row.status, "measured", "{id}");
        assert_eq!(row.measure, "specification", "{id}");
        assert_eq!(row.unit, "share", "{id}");
        assert_eq!(row.direction, catalogue::Direction::HigherIsBetter, "{id}");
        assert_eq!(row.gate, None, "{id}: no threshold is invented");
    }
}

// --- both fixture packs as they are ---

#[test]
fn metadata_equals_the_texts_of_the_pack_and_its_golden_on_both_fixture_packs() {
    let catalogue = catalogue::embedded().expect("metaspec's catalogue loads");
    // The modules of every measured row: a hand-picked list fails the registry check as soon as
    // another story lands a measured row.
    let only: Vec<(&'static str, &'static registry::Module)> = registry::REGISTRY
        .iter()
        .copied()
        .filter(|(id, _)| {
            catalogue
                .get(id)
                .is_some_and(|row| row.status == "measured")
        })
        .collect();
    for id in BUILT_HERE {
        assert!(only.iter().any(|(i, _)| *i == id), "{id} is measured");
    }
    for (name, dir) in packs() {
        let pack = pack_of(&dir);
        for id in BUILT_HERE {
            let items = want(id, &pack);
            assert!(!items.is_empty(), "{name}: {id}: the fixture has items");
            assert_eq!(value(id, &pack), reading(&items), "{name}: {id}");
        }
        let input = Input::new(&pack, None, Duration::from_secs(5));
        let report = registry::run_with(Question::Specification, &catalogue, &only, &input)
            .unwrap_or_else(|issues| panic!("{name}: {issues:?}"));
        assert_eq!(
            report::validate(&serde_json::to_value(&report).unwrap()),
            Ok(()),
            "{name}"
        );
        for id in BUILT_HERE {
            let m = report
                .measurements
                .iter()
                .find(|m| m.measure == id)
                .unwrap();
            let text = serde_json::to_string_pretty(m).unwrap() + "\n";
            golden(
                &repo().join(format!("fixtures/expected/{name}/quality/{id}.json")),
                &text,
            );
        }
    }
}

// --- the test's own copy of each fixture pack ---

#[test]
fn metadata_counts_each_text_added_and_names_every_item_without_one() {
    for (name, dir) in packs() {
        let before = pack_of(&dir);
        let copy = scratch(&format!("metadata-texts-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let blocks = copy.join(&before.manifest.blocks().path);
        let model = &before.model;
        let first = |kind: &str| table(model, kind)[0].0.to_string();
        let second = |kind: &str| table(model, kind)[1].0.to_string();
        let states = state_types(model);
        let entity = first("entities");
        let field = model["entities"][&entity]["fields"][0]["name"]
            .as_str()
            .unwrap()
            .to_string();
        let command = first("commands");
        let event = first("events");
        let ty = table(model, "types")
            .into_iter()
            .map(|(k, _)| k.to_string())
            .find(|k| !states.contains(k.as_str()))
            .expect("an authored type");
        // a blank summary, and one that repeats the name
        let blank = second("commands");
        let echo = second("events");
        let domain = first("domains");

        for (kind, member_name, text) in [
            ("entities", entity.as_str(), "zz_entity text"),
            ("commands", command.as_str(), "zz_command text"),
            ("events", event.as_str(), "zz_event text"),
            ("types", ty.as_str(), "zz_type text"),
            ("commands", blank.as_str(), "   "),
        ] {
            edit_blocks(
                &blocks,
                |f| member(f, kind, member_name),
                |m| set_summary(m, text),
            );
        }
        let repeated = format!("{}.", short(&echo));
        edit_blocks(
            &blocks,
            |f| member(f, "events", &echo),
            |m| set_summary(m, &repeated),
        );
        edit_blocks(
            &blocks,
            |f| member(f, "entities", &entity),
            |m| {
                let f = m["fields"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|f| f["name"] == field.as_str())
                    .unwrap();
                set_summary(f, "zz_field text");
            },
        );
        let domain_name = short(&domain).to_uppercase();
        edit_blocks(
            &blocks,
            |f| (f["domain"] == domain.as_str()).then_some(f),
            |f| f["summary"] = json!(domain_name),
        );

        // one KPI with both texts
        let kpis = copy.join(before.manifest.kpis.as_ref().unwrap().first());
        let mut catalogue = read_yaml(&kpis);
        let kpi = catalogue["kpis"][0]["id"].as_str().unwrap().to_string();
        catalogue["kpis"][0]["summary"] = json!("zz_kpi summary");
        catalogue["kpis"][0]["how"] = json!("zz_kpi how");
        write_yaml(&kpis, &catalogue);

        // one part and one link of the first parts-links document with a link
        let (path, mut doc) = classes(&before)
            .into_iter()
            .filter(|(c, _)| c.shape == Shape::PartsLinks && c.describe.is_none())
            .flat_map(|(_, docs)| docs)
            .find(|(_, d)| d["links"].as_array().is_some_and(|l| !l.is_empty()))
            .expect("a parts-links document with a link");
        let part = doc["parts"]
            .as_object()
            .unwrap()
            .keys()
            .next()
            .unwrap()
            .clone();
        doc["parts"][&part]["summary"] = json!("zz_part text");
        doc["links"][0]["description"] = json!("zz_link text");
        let l = &doc["links"][0];
        let link = format!(
            "{}->{}:{}",
            l["from"].as_str().unwrap(),
            l["to"].as_str().unwrap(),
            l["carries"].as_str().unwrap()
        );
        write_yaml(&copy.join(&path), &doc);

        let after = pack_of(&copy);
        let minus = |id: &str, gone: &[(String, String)]| -> Vec<(String, String)> {
            let mut v = value(id, &before).1;
            v.retain(|b| !gone.contains(b));
            v
        };
        let share = |id: &str, pack: &Pack| {
            let items = want(id, pack);
            let described = items.iter().filter(|(_, _, d)| *d).count();
            (described, items.len())
        };

        let (d0, n0) = share(DECLARATIONS, &before);
        let (d1, n1) = share(DECLARATIONS, &after);
        assert_eq!((d1, n1), (d0 + 4, n0), "{name}: four declarations more");
        let gone = [
            named("declaration", &entity),
            named("declaration", &command),
            named("declaration", &event),
            named("declaration", &ty),
        ];
        let (got, behind) = value(DECLARATIONS, &after);
        assert_eq!(got, d1 as f64 / n1 as f64, "{name}");
        assert_eq!(behind, minus(DECLARATIONS, &gone), "{name}");
        assert!(
            behind.contains(&named("declaration", &blank)),
            "{name}: a blank summary describes nothing"
        );
        assert!(
            behind.contains(&named("declaration", &echo)),
            "{name}: a summary that repeats the name describes nothing"
        );

        let (got, behind) = value(FIELDS, &after);
        let (d, n) = share(FIELDS, &after);
        assert_eq!(d, share(FIELDS, &before).0 + 1, "{name}");
        assert_eq!(got, d as f64 / n as f64, "{name}");
        assert_eq!(
            behind,
            minus(FIELDS, &[named("field", &format!("{entity}.{field}"))]),
            "{name}"
        );

        let block = after
            .blocks
            .iter()
            .find(|b| b.domain == domain)
            .map_or(domain.clone(), |b| b.name.clone());
        let (got, behind) = value(BLOCKS, &after);
        let (d, n) = share(BLOCKS, &after);
        assert_eq!(
            d + 1,
            share(BLOCKS, &before).0,
            "{name}: the block that repeats its name"
        );
        assert_eq!(got, d as f64 / n as f64, "{name}");
        assert!(
            behind.contains(&named("block", &block)),
            "{name}: {behind:?}"
        );

        let (_, behind) = value(KPIS, &after);
        assert_eq!(behind, minus(KPIS, &[named("kpi", &kpi)]), "{name}");
        let (_, behind) = value(PARTS, &after);
        assert_eq!(
            behind,
            minus(PARTS, &[named("part", &format!("{path}#{part}"))]),
            "{name}"
        );
        let (_, behind) = value(LINKS, &after);
        assert_eq!(
            behind,
            minus(LINKS, &[named("link", &format!("{path}#{link}"))]),
            "{name}"
        );

        for id in BUILT_HERE {
            assert_eq!(
                value(id, &after),
                reading(&want(id, &after)),
                "{name}: {id}"
            );
        }
    }
}

#[test]
fn metadata_of_parts_and_links_reads_the_fields_the_class_describes_with() {
    for (name, dir) in packs() {
        let before = pack_of(&dir);
        let copy = scratch(&format!("metadata-describe-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let (c, (path, mut doc)) = before
            .manifest
            .documents
            .iter()
            .enumerate()
            .filter(|(_, c)| c.shape == Shape::PartsLinks && c.expect.is_none())
            .flat_map(|(i, c)| {
                classes(&before)
                    .into_iter()
                    .find(|(k, _)| k.class == c.class)
                    .unwrap()
                    .1
                    .into_iter()
                    .map(move |d| (i, d))
            })
            .find(|(_, (_, d))| d["parts"].as_object().is_some_and(|p| p.len() >= 3))
            .expect("a parts-links document with three parts");
        let ids: Vec<String> = doc["parts"].as_object().unwrap().keys().cloned().collect();
        // a: only the pack's own field; b: that field blank, a summary; c: that field repeats
        // the part's name, a summary
        doc["parts"][&ids[0]]["zz_purpose"] = json!("zz_purpose of the first");
        doc["parts"][&ids[1]]["zz_purpose"] = json!(" ");
        doc["parts"][&ids[1]]["summary"] = json!("zz_summary of the second");
        doc["parts"][&ids[2]]["zz_purpose"] = json!(ids[2].to_uppercase());
        doc["parts"][&ids[2]]["summary"] = json!("zz_summary of the third");
        doc["links"][0]["zz_purpose"] = json!("zz_purpose of a link");
        write_yaml(&copy.join(&path), &doc);
        let part = |i: usize| named("part", &format!("{path}#{}", ids[i]));

        // without describe: summary, then description
        let plain = pack_of(&copy);
        let (_, behind) = value(PARTS, &plain);
        assert!(
            behind.contains(&part(0)),
            "{name}: its own field is no description"
        );
        assert!(!behind.contains(&part(1)), "{name}");
        assert!(!behind.contains(&part(2)), "{name}");
        let (links_plain, _) = value(LINKS, &plain);

        let set = |list: Vec<&str>| {
            let list: Vec<String> = list.into_iter().map(String::from).collect();
            let (report, pack) = load_changed(&copy, |m| m.documents[c].describe = Some(list));
            pack.unwrap_or_else(|| panic!("{name}: {:?}", report.errors))
        };
        let described = set(vec!["zz_purpose", "summary"]);
        let (_, behind) = value(PARTS, &described);
        assert!(
            !behind.contains(&part(0)),
            "{name}: the listed field describes"
        );
        assert!(
            !behind.contains(&part(1)),
            "{name}: a blank first field is passed over for the next"
        );
        assert!(
            behind.contains(&part(2)),
            "{name}: the first field held is the description, and it repeats the name"
        );
        let (links_described, _) = value(LINKS, &described);
        assert!(
            links_described > links_plain,
            "{name}: the link's own field describes it"
        );
        assert_ne!(value(PARTS, &plain), value(PARTS, &described), "{name}");
        for id in [PARTS, LINKS] {
            assert_eq!(
                value(id, &described),
                reading(&want(id, &described)),
                "{name}: {id}"
            );
        }
        let only = set(vec!["zz_purpose"]);
        let (_, behind) = value(PARTS, &only);
        assert!(behind.contains(&part(1)), "{name}: summary is not listed");
    }
}

#[test]
fn metadata_leaves_out_the_classes_of_broken_examples() {
    for (name, dir) in packs() {
        let pack = pack_of(&dir);
        let (_, all) = load_changed(&dir, |m| {
            m.documents.iter_mut().for_each(|c| c.expect = None);
        });
        let all = all.unwrap();
        let broken: usize = pack
            .manifest
            .documents
            .iter()
            .zip(&pack.documents)
            .filter(|(c, _)| c.expect == Some(Expect::Invalid))
            .map(|(_, d)| {
                d.iter()
                    .filter(|d| d.value.as_ref().is_some_and(Value::is_object))
                    .count()
            })
            .sum();
        assert_eq!(
            want(DOCUMENTS, &all).len(),
            want(DOCUMENTS, &pack).len() + broken,
            "{name}"
        );
        for id in [DOCUMENTS, PARTS, LINKS] {
            assert_eq!(value(id, &all), reading(&want(id, &all)), "{name}: {id}");
        }
        let (_, behind) = value(DOCUMENTS, &pack);
        for (class, docs) in pack.manifest.documents.iter().zip(&pack.documents) {
            if class.expect == Some(Expect::Invalid) {
                for d in docs {
                    assert!(
                        !behind.iter().any(|(_, n)| n == &d.path),
                        "{name}: {}",
                        d.path
                    );
                }
            }
        }
    }
}

// --- gaps, never a silent zero ---

#[test]
fn metadata_kpis_without_a_kpi_catalogue_is_a_gap_that_needs_l1() {
    for (name, dir) in packs() {
        let (_, pack) = load_changed(&dir, |m| m.kpis = None);
        let pack = pack.unwrap_or_else(|| panic!("{name} loads without kpis"));
        let (text, needs) = gap(KPIS, &pack);
        assert_eq!(needs.as_deref(), Some("L1"), "{name}");
        assert!(text.contains("kpis"), "{name}: {text}");
        for id in [BLOCKS, DECLARATIONS, FIELDS, DOCUMENTS, PARTS, LINKS] {
            assert!(
                matches!(measure(id, &pack), Outcome::Value { .. }),
                "{name}: {id} does not read the KPIs"
            );
        }
    }
}

#[test]
fn metadata_of_documents_parts_and_links_without_a_class_is_a_gap_that_needs_l2() {
    for (name, dir) in packs() {
        let (_, pack) = load_changed(&dir, |m| m.documents.clear());
        let pack = pack.unwrap_or_else(|| panic!("{name} loads without classes"));
        for id in [DOCUMENTS, PARTS, LINKS] {
            let (text, needs) = gap(id, &pack);
            assert_eq!(needs.as_deref(), Some("L2"), "{name}: {id}");
            assert!(text.contains("class"), "{name}: {id}: {text}");
        }
        for id in [BLOCKS, DECLARATIONS, FIELDS, KPIS] {
            assert!(
                matches!(measure(id, &pack), Outcome::Value { .. }),
                "{name}: {id} does not read the documents"
            );
        }
        // classes of records only: no part and no link, a share over nothing
        let (_, pack) = load_changed(&dir, |m| {
            m.documents.retain(|c| c.shape == Shape::Records);
        });
        let pack = pack.unwrap();
        assert!(
            matches!(measure(DOCUMENTS, &pack), Outcome::Value { .. }),
            "{name}"
        );
        for id in [PARTS, LINKS] {
            let (_, needs) = gap(id, &pack);
            assert_eq!(needs.as_deref(), Some("L2"), "{name}: {id}");
        }
    }
}

#[test]
fn metadata_links_of_documents_without_a_link_is_a_share_over_nothing() {
    for (name, dir) in packs() {
        let before = pack_of(&dir);
        let copy = scratch(&format!("metadata-nolinks-{name}")).join(&name);
        copy_dir(&dir, &copy);
        for (class, docs) in before.manifest.documents.iter().zip(&before.documents) {
            if class.shape != Shape::PartsLinks {
                continue;
            }
            for d in docs {
                if let Some(mut v @ Value::Object(_)) = d.value.clone() {
                    v.as_object_mut().unwrap().remove("links");
                    for (_, part) in v["parts"].as_object_mut().into_iter().flatten() {
                        for r in &class.refs {
                            let key = r.field.split(['.', '[']).next().unwrap();
                            part.as_object_mut().map(|p| p.remove(key));
                        }
                    }
                    write_yaml(&copy.join(&d.path), &v);
                }
            }
        }
        let pack = pack_of(&copy);
        let (text, needs) = gap(LINKS, &pack);
        assert_eq!(needs.as_deref(), Some("L2"), "{name}");
        assert!(text.contains("link"), "{name}: {text}");
        assert!(
            matches!(measure(PARTS, &pack), Outcome::Value { .. }),
            "{name}"
        );
    }
}

// --- a pack that inherits its KPI catalogues ---

/// The rows of the catalogues a manifest names at `kpis.path` (one path or a list), read in
/// `dir`, as `(kind, name, described)`: a row's id as written, `#<n>` without one (D575).
fn catalogue_rows(manifest: &Path, dir: &Path) -> Items {
    let paths = match &read_yaml(manifest)["kpis"]["path"] {
        Value::String(one) => vec![one.clone()],
        Value::Array(many) => many
            .iter()
            .map(|p| p.as_str().unwrap().to_string())
            .collect(),
        other => panic!("{}: kpis.path is {other}", manifest.display()),
    };
    let rows: Vec<Value> = paths
        .iter()
        .flat_map(|p| {
            read_yaml(&dir.join(p))["kpis"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .collect();
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let id = match &row["id"] {
                Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                Value::Bool(b) => Some(b.to_string()),
                _ => None,
            };
            let name = id.clone().unwrap_or_default();
            let described =
                meaningful(row.get("summary"), &name) && meaningful(row.get("how"), &name);
            (
                "kpi".to_string(),
                id.unwrap_or_else(|| format!("#{i}")),
                described,
            )
        })
        .collect()
}

/// D628: a manifest that `extends` its base and leaves out `kpis` is measured on the base's
/// catalogues, read in the base's directory (`kpis_root`), never on a catalogue in its own
/// directory that the manifest does not name.
#[test]
fn metadata_kpis_of_a_pack_that_inherits_its_catalogues_reads_the_base_rows() {
    let root = repo().join("fixtures/extends");
    let mut base = None;
    let mut extending = None;
    for entry in std::fs::read_dir(root.join("manifests")).unwrap() {
        let path = entry.unwrap().path();
        let manifest = read_manifest(&path).unwrap();
        let dir = root.join(&manifest.pack);
        if manifest.extends.is_some() {
            assert!(extending.replace((dir, path, manifest)).is_none());
        } else {
            assert!(base.replace((dir, path)).is_none());
        }
    }
    let (base_dir, base_manifest) = base.expect("a base pack");
    let (dir, manifest_file, manifest) = extending.expect("an extending pack");
    assert!(
        manifest.kpis.is_none(),
        "the extending manifest inherits kpis"
    );
    let (report, pack) = load_extending(
        &dir,
        manifest,
        BaseArgs {
            manifest: Some(&base_manifest),
            dir: Some(&base_dir),
        },
        &compiled,
    );
    let pack = pack.unwrap_or_else(|| panic!("{}: {:?}", manifest_file.display(), report.errors));
    assert_eq!(pack.kpis_root(), base_dir.canonicalize().unwrap().as_path());

    let want = catalogue_rows(&base_manifest, &base_dir);
    assert!(!want.is_empty(), "the base catalogue has rows");
    let (share, behind) = value(KPIS, &pack);
    assert_eq!((share, behind.clone()), reading(&want));

    // The catalogue in the extending pack's directory, which its manifest does not name.
    let mut own = Vec::new();
    yaml_files(&dir.join("kpis"), &mut own);
    let decoys: BTreeSet<String> = own
        .iter()
        .flat_map(|f| read_yaml(f)["kpis"].as_array().cloned().unwrap_or_default())
        .filter_map(|row| row["id"].as_str().map(str::to_string))
        .collect();
    assert!(!decoys.is_empty(), "the extending pack holds a catalogue");
    assert!(
        behind.iter().all(|(_, name)| !decoys.contains(name)),
        "{behind:?} names a row of {decoys:?}"
    );
}
