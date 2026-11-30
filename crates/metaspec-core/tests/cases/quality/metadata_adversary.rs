//! Adversarial cases of `story:spec-quality-metadata`: the seven `metadata.*` shares driven on
//! the harbor fixture pack, changed in memory after it loads (the compiled model, the documents'
//! values, the KPI rows, the manifest's classes), so no case compiles more than the pack's own
//! blocks once per digest. The texts the cases add are invented `zz_` words.

use super::super::common::{load_pack, packs};
use metaspec_core::Pack;
use metaspec_core::manifest::{Expect, Shape};
use metaspec_core::quality::registry::{self, Input};
use metaspec_core::quality::report::Outcome;
use serde_json::{Value, json};
use std::time::Duration;

const BLOCKS: &str = "metadata.blocks";
const DECLARATIONS: &str = "metadata.declarations";
const FIELDS: &str = "metadata.fields";
const DOCUMENTS: &str = "metadata.documents";
const PARTS: &str = "metadata.parts";
const LINKS: &str = "metadata.links";
const KPIS: &str = "metadata.kpis";

const COVE: &str = "harbors/cove.yaml";

fn harbor() -> Pack {
    let dir = packs()
        .into_iter()
        .find(|(n, _)| n == "harbor")
        .expect("the harbor fixture pack")
        .1;
    let (report, pack) = load_pack(&dir);
    pack.unwrap_or_else(|| panic!("harbor loads: {:?}", report.errors))
}

fn measure(id: &str, pack: &Pack) -> Outcome {
    let module = registry::entry(id).unwrap_or_else(|| panic!("{id} is registered"));
    (module.measure)(id, &Input::new(pack, None, Duration::from_secs(5)))
}

/// The share and the names behind it, `(kind, name)`, in the order measured.
fn value(id: &str, pack: &Pack) -> (f64, Vec<(String, String)>) {
    match measure(id, pack) {
        Outcome::Value { value, behind } => (
            value.as_f64().unwrap(),
            behind.into_iter().map(|b| (b.kind, b.name)).collect(),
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

fn named(kind: &str, name: &str) -> (String, String) {
    (kind.to_string(), name.to_string())
}

/// The value of the document at `path` of the first class that holds it.
fn doc<'a>(pack: &'a mut Pack, path: &str) -> &'a mut Value {
    pack.documents
        .iter_mut()
        .flatten()
        .find(|d| d.path == path)
        .unwrap_or_else(|| panic!("{path} is a document"))
        .value
        .as_mut()
        .unwrap_or_else(|| panic!("{path} is YAML"))
}

fn class_of(pack: &Pack, path: &str) -> usize {
    pack.documents
        .iter()
        .position(|docs| docs.iter().any(|d| d.path == path))
        .unwrap()
}

// --- the unit's own acceptance script, read as the contract (D571) ---

/// `scripts/acceptance.d/spec-quality-metadata.sh` reads a KPI's id with `nm` (a number as its
/// text) and holds `summary` and `how` against it; D571: "a KPI's id as written". A row whose
/// id is the number 7 and whose texts are "7" repeats its id.
#[test]
fn adversary_metadata_kpis_hold_a_number_id_as_written() {
    let mut pack = harbor();
    let row = pack.kpis[0].as_object_mut().unwrap();
    row.insert("id".into(), json!(7));
    row.insert("summary".into(), json!("7"));
    row.insert("how".into(), json!("7."));
    let (_, behind) = value(KPIS, &pack);
    assert!(
        behind.contains(&named("kpi", "7")),
        "a KPI whose summary and how repeat its id 7 describes nothing, and is named 7: {behind:?}"
    );
}

/// The measure follows the graph (D576): a mapping of exactly `value` and `vary` whose `vary` is
/// in neither form of `range` is no marker, the graph keeps it as a mapping, and a mapping is no
/// text, so it describes nothing. The acceptance's `unmark` reads a marker by the same rule as
/// `graph::marked`.
#[test]
fn adversary_metadata_parts_read_a_value_vary_mapping_as_the_acceptance_does() {
    let mut pack = harbor();
    let d = doc(&mut pack, COVE);
    d["parts"]["north_quay"]["summary"] = json!({ "value": "zz_quay text", "vary": [] });
    d["parts"]["berth_a"]["summary"] = json!({ "value": "zz_berth text", "vary": ["zz_other"] });
    let (_, behind) = value(PARTS, &pack);
    assert!(
        !behind.contains(&named("part", &format!("{COVE}#berth_a"))),
        "a marked place is read as its value (D572): {behind:?}"
    );
    assert!(
        behind.contains(&named("part", &format!("{COVE}#north_quay"))),
        "{{value, vary: []}} is no marker, so no text: the part is not described (D576): {behind:?}"
    );
}

/// P2 holds the ASCII letters and digits only: a text with none of them is taken to repeat a
/// name with none of them, though it shares no character with it.
#[test]
fn adversary_metadata_a_text_without_ascii_letters_is_no_echo_of_a_name_without_them() {
    let mut pack = harbor();
    let d = doc(&mut pack, COVE);
    let link = d["links"][2].as_object_mut().unwrap();
    link.remove("carries");
    link.insert("summary".into(), json!("Буксир ведёт лодку"));
    let (_, behind) = value(LINKS, &pack);
    assert!(
        !behind.contains(&named("link", &format!("{COVE}#tug_one->skiff:?"))),
        "a link without carries has the empty name; a Cyrillic text does not repeat it: {behind:?}"
    );
}

// --- the rule of P2 on every kind, exact readings ---

#[test]
fn adversary_metadata_blank_empty_non_text_and_echo_summaries_describe_no_declaration() {
    let mut pack = harbor();
    let commands: Vec<String> = pack.model["commands"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert!(commands.len() >= 7, "{commands:?}");
    let texts = [
        json!(""),
        json!("\u{a0}\t \n"),
        json!(42),
        Value::Null,
        json!(["zz_list text"]),
        json!(format!(
            "{}!",
            commands[5].rsplit('.').next().unwrap().to_uppercase()
        )),
        json!("zz_command text"),
    ];
    for (key, text) in commands.iter().zip(texts) {
        pack.model["commands"][key]["naming"]["summary"] = text;
    }
    let (got, behind) = value(DECLARATIONS, &pack);
    for key in &commands[..6] {
        assert!(
            behind.contains(&named("declaration", key)),
            "{key}: {behind:?}"
        );
    }
    assert!(!behind.contains(&named("declaration", &commands[6])));
    assert_eq!(got, 1.0 / 24.0, "harbor has 24 declarations");
    // the qualified name is not the short name: it describes (D571)
    let first = commands[0].clone();
    pack.model["commands"][&first]["naming"]["summary"] = json!(first.clone());
    let (got, _) = value(DECLARATIONS, &pack);
    assert_eq!(got, 2.0 / 24.0);
}

#[test]
fn adversary_metadata_a_field_summary_that_repeats_the_field_name_describes_nothing() {
    let mut pack = harbor();
    let entity = "harbor.berth.Berth";
    let fields = pack.model["entities"][entity]["fields"]
        .as_array_mut()
        .unwrap();
    let first = fields[0]["name"].as_str().unwrap().to_string();
    let second = fields[1]["name"].as_str().unwrap().to_string();
    // the field's name in another case with spaces: no description
    fields[0]["naming"]["summary"] = json!(first.replace('_', " ").to_uppercase());
    fields[1]["naming"]["summary"] = json!("zz_field text");
    let (got, behind) = value(FIELDS, &pack);
    assert!(
        behind.contains(&named("field", &format!("{entity}.{first}"))),
        "{behind:?}"
    );
    assert!(!behind.contains(&named("field", &format!("{entity}.{second}"))));
    assert_eq!(got, 1.0 / 7.0, "harbor has 7 fields");
}

#[test]
fn adversary_metadata_a_document_summary_is_held_against_its_name_key_then_its_stem() {
    let mut pack = harbor();
    // the name key's text, in another case with punctuation
    doc(&mut pack, COVE)["summary"] = json!("COVE!");
    // no name key: the file's stem
    let inlet = doc(&mut pack, "harbors/inlet.yaml")
        .as_object_mut()
        .unwrap();
    inlet.remove("harbor");
    inlet.insert("summary".into(), json!("Inlet"));
    // a number as the name: its text
    let reef = doc(&mut pack, "harbors/reef.yaml");
    reef["harbor"] = json!(7);
    reef["summary"] = json!("7");
    // a boolean as the name: its text
    let lagoon = doc(&mut pack, "harbors/lagoon.yaml");
    lagoon["harbor"] = json!(true);
    lagoon["summary"] = json!("True.");
    // a name key holding a mapping: the stem
    let marina = doc(&mut pack, "harbors/marina.yaml");
    marina["harbor"] = json!({ "zz_key": "zz_value" });
    marina["summary"] = json!("marina");
    let (got, behind) = value(DOCUMENTS, &pack);
    let want: Vec<(String, String)> = [
        COVE,
        "harbors/inlet.yaml",
        "harbors/lagoon.yaml",
        "harbors/marina.yaml",
        "harbors/reef.yaml",
    ]
    .iter()
    .map(|p| named("document", p))
    .collect();
    let mut sorted = behind.clone();
    sorted.sort();
    assert_eq!(sorted, want);
    assert_eq!(got, 2.0 / 7.0, "harbor has 7 documents");
}

#[test]
fn adversary_metadata_a_link_is_held_against_its_carries_and_a_repeat_is_named_with_its_count() {
    let mut pack = harbor();
    let d = doc(&mut pack, COVE);
    // the link's name as the document writes it, `<from>-><to>:<carries>`
    let id = |l: &Value| {
        let text = |key: &str| l[key].as_str().unwrap().to_string();
        format!("{}->{}:{}", text("from"), text("to"), text("carries"))
    };
    let first = id(&d["links"][0]);
    let second = id(&d["links"][1]);
    assert_ne!(first, second);
    // carries in another case with spaces and punctuation: no description
    let carries = d["links"][0]["carries"].as_str().unwrap().replace('_', " ");
    let mut echo = carries[..1].to_uppercase();
    echo.push_str(&carries[1..]);
    echo.push('.');
    d["links"][0]["description"] = json!(echo);
    d["links"][1]["summary"] = json!("zz_link text");
    let repeat = d["links"][1].clone();
    d["links"].as_array_mut().unwrap().push(repeat);
    let (got, behind) = value(LINKS, &pack);
    assert!(
        behind.contains(&named("link", &format!("{COVE}#{first}"))),
        "a description that repeats carries: {behind:?}"
    );
    assert!(!behind.contains(&named("link", &format!("{COVE}#{second}"))));
    assert!(!behind.contains(&named("link", &format!("{COVE}#{second}#2"))));
    assert_eq!(got, 2.0 / 18.0, "harbor writes 17 links, one more repeated");
    // the repeat without its text is named with its count
    doc(&mut pack, COVE)["links"][3]
        .as_object_mut()
        .unwrap()
        .remove("summary");
    let (_, behind) = value(LINKS, &pack);
    assert!(
        behind.contains(&named("link", &format!("{COVE}#{second}#2"))),
        "{behind:?}"
    );
}

#[test]
fn adversary_metadata_describe_passes_over_a_missing_or_list_field_and_reads_no_unlisted_one() {
    let mut pack = harbor();
    let c = class_of(&pack, COVE);
    pack.manifest.documents[c].describe = Some(vec![
        "zz_missing".into(),
        "zz_list".into(),
        "summary".into(),
    ]);
    let d = doc(&mut pack, COVE);
    d["parts"]["north_quay"]["zz_list"] = json!(["zz_list text"]);
    d["parts"]["north_quay"]["summary"] = json!("zz_quay text");
    d["parts"]["berth_a"]["zz_list"] = json!(["zz_list text"]);
    d["parts"]["berth_b"]["description"] = json!("zz_berth text");
    let (_, behind) = value(PARTS, &pack);
    let part = |id: &str| named("part", &format!("{COVE}#{id}"));
    assert!(!behind.contains(&part("north_quay")), "{behind:?}");
    assert!(behind.contains(&part("berth_a")), "a list is no text");
    assert!(
        behind.contains(&part("berth_b")),
        "description is not listed"
    );
}

#[test]
fn adversary_metadata_kpis_need_both_texts_and_name_a_row_without_id_by_its_index() {
    let mut pack = harbor();
    assert_eq!(pack.kpis.len(), 4);
    let ids: Vec<String> = pack
        .kpis
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    pack.kpis[0]["summary"] = json!("zz_kpi summary");
    pack.kpis[0]["how"] = json!("zz_kpi how");
    // summary only
    pack.kpis[1]["summary"] = json!("zz_kpi summary");
    pack.kpis[1].as_object_mut().unwrap().remove("how");
    // how repeats the id
    pack.kpis[2]["summary"] = json!("zz_kpi summary");
    pack.kpis[2]["how"] = json!(ids[2].to_uppercase());
    // no id, no texts
    let row = pack.kpis[3].as_object_mut().unwrap();
    row.remove("id");
    row.remove("summary");
    row.remove("how");
    let (got, behind) = value(KPIS, &pack);
    assert_eq!(
        behind,
        vec![
            named("kpi", &ids[1]),
            named("kpi", &ids[2]),
            named("kpi", "#3")
        ]
    );
    assert_eq!(got, 0.25);
}

#[test]
fn adversary_metadata_blocks_name_a_block_without_a_name_by_its_domain() {
    let mut pack = harbor();
    let domain = pack.blocks[0].domain.clone();
    pack.blocks[0].name = String::from(" ");
    pack.model["domains"][&domain]["naming"]["summary"] = json!(" ");
    let (got, behind) = value(BLOCKS, &pack);
    assert_eq!(behind, vec![named("block", &domain)]);
    assert_eq!(got, 4.0 / 5.0);
}

// --- a share over nothing: a gap at the level of its input (D573, P5) ---

#[test]
fn adversary_metadata_of_a_model_without_domains_declarations_or_fields_is_a_gap_at_l0() {
    let mut pack = harbor();
    for (_, e) in pack.model["entities"].as_object_mut().unwrap() {
        e["fields"] = json!([]);
    }
    let (text, needs) = gap(FIELDS, &pack);
    assert_eq!(needs.as_deref(), Some("L0"), "{text}");
    assert!(text.contains("field"), "{text}");
    for kind in ["entities", "commands", "events", "types"] {
        pack.model.as_object_mut().unwrap().remove(kind);
    }
    let (text, needs) = gap(DECLARATIONS, &pack);
    assert_eq!(needs.as_deref(), Some("L0"), "{text}");
    pack.model["domains"] = json!({});
    let (text, needs) = gap(BLOCKS, &pack);
    assert_eq!(needs.as_deref(), Some("L0"), "{text}");
    assert!(text.contains("domain"), "{text}");
    for id in [DOCUMENTS, PARTS, LINKS, KPIS] {
        assert!(
            matches!(measure(id, &pack), Outcome::Value { .. }),
            "{id} does not read the model"
        );
    }
}

#[test]
fn adversary_metadata_of_documents_without_parts_or_without_a_mapping_is_a_gap_at_l2() {
    let mut pack = harbor();
    for (class, docs) in pack
        .manifest
        .documents
        .iter()
        .zip(pack.documents.iter_mut())
    {
        if class.shape != Shape::PartsLinks {
            continue;
        }
        for d in docs {
            if let Some(Value::Object(v)) = d.value.as_mut() {
                v.remove("parts");
                v.remove("links");
            }
        }
    }
    for id in [PARTS, LINKS] {
        let (text, needs) = gap(id, &pack);
        assert_eq!(needs.as_deref(), Some("L2"), "{id}: {text}");
    }
    assert!(matches!(measure(DOCUMENTS, &pack), Outcome::Value { .. }));
    for docs in &mut pack.documents {
        for d in docs {
            d.value = Some(json!(["zz_not a mapping"]));
        }
    }
    for id in [DOCUMENTS, PARTS, LINKS] {
        let (text, needs) = gap(id, &pack);
        assert_eq!(needs.as_deref(), Some("L2"), "{id}: {text}");
    }
}

#[test]
fn adversary_metadata_kpis_of_a_catalogue_without_rows_is_a_gap_at_l1() {
    let mut pack = harbor();
    assert!(pack.manifest.kpis.is_some());
    pack.kpis.clear();
    let (text, needs) = gap(KPIS, &pack);
    assert_eq!(needs.as_deref(), Some("L1"), "{text}");
    assert!(text.contains("rows"), "{text}");
}

#[test]
fn adversary_metadata_parts_and_links_of_a_records_document_take_no_part() {
    let mut pack = harbor();
    let path = "bylaws/mooring.yaml";
    let c = class_of(&pack, path);
    assert_eq!(pack.manifest.documents[c].shape, Shape::Records);
    let d = doc(&mut pack, path);
    d["parts"] = json!({ "zz_part": { "summary": "zz_part text" } });
    d["links"] = json!([{ "from": "zz_part", "to": "zz_part", "carries": "zz_link" }]);
    let (parts, behind) = value(PARTS, &pack);
    assert_eq!(parts, 0.0, "harbor has 30 parts, none described");
    assert_eq!(behind.len(), 30, "{behind:?}");
    let (_, behind) = value(LINKS, &pack);
    assert_eq!(behind.len(), 17, "{behind:?}");
}

#[test]
fn adversary_metadata_of_a_manifest_whose_classes_are_all_broken_examples_is_a_gap_at_l2() {
    let mut pack = harbor();
    for class in &mut pack.manifest.documents {
        class.expect = Some(Expect::Invalid);
    }
    for id in [DOCUMENTS, PARTS, LINKS] {
        let (text, needs) = gap(id, &pack);
        assert_eq!(needs.as_deref(), Some("L2"), "{id}: {text}");
        assert!(text.contains("class"), "{id}: {text}");
    }
}
