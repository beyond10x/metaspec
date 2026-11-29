//! The formats a search writes: `metaspec-result/1` (`schema/metaspec-result-1.schema.json`)
//! and `metaspec-patch/1` (`schema/metaspec-patch-1.schema.json`), and the optional `verdicts`
//! of `metaspec-score/1`. The tests read only the recorded files under `fixtures/result/` and the
//! schemas: `valid-search.json` is valid, and each `refused-<member>.json` is the same search with
//! one member broken, refused with that member. No tool starts.

use super::common::{repo, schema_errors};
use metaspec_core::search::result::{self, Edit, Patch, SearchResult, Variant};
use metaspec_core::search::score::{self, Score, Verdict, compare};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Each recorded refusal and the member it is refused with, as a JSON pointer.
const REFUSED: &[(&str, &str)] = &[
    ("refused-format.json", "/format"),
    ("refused-verb.json", "/verb"),
    ("refused-digest.json", "/digest"),
    ("refused-seed.json", "/seed"),
    ("refused-runs.json", "/runs"),
    ("refused-budget.json", "/budget"),
    ("refused-stop-reason.json", "/stop/reason"),
    ("refused-variant-id.json", "/variants/0/id"),
    ("refused-trace-variant.json", "/trace/0/variant"),
    ("refused-baseline-verdicts.json", "/baseline/score/verdicts"),
    (
        "refused-verdicts-missing.json",
        "/variants/0/score/verdicts",
    ),
    (
        "refused-verdict-word.json",
        "/variants/0/score/verdicts/zz_cost",
    ),
    (
        "refused-unscored-verdicts.json",
        "/variants/1/score/verdicts",
    ),
    ("refused-score-state.json", "/variants/1/score/state"),
    (
        "refused-findings.json",
        "/baseline/score/findings/findings/0/rule",
    ),
    ("refused-patch-format.json", "/variants/0/edits/format"),
    ("refused-edit-op.json", "/variants/0/edits/edits/0/op"),
    (
        "refused-edit-member.json",
        "/variants/0/edits/edits/0/value",
    ),
    ("refused-edit-extra.json", "/variants/2/edits/edits/1/block"),
    ("refused-subject.json", "/variants/0/edits/edits/0/subject"),
    ("refused-path.json", "/variants/0/edits/edits/0/path"),
    ("refused-move-kind.json", "/variants/2/edits/edits/4/kind"),
    ("refused-beam-width-missing.json", "/beam_width"),
    ("refused-beam-width-climb.json", "/beam_width"),
    ("refused-beam-width-enumerate.json", "/beam_width"),
];

fn dir() -> PathBuf {
    repo().join("fixtures/result")
}

fn text(name: &str) -> String {
    std::fs::read_to_string(dir().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn json(name: &str) -> Value {
    serde_json::from_str(&text(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn no_errors(schema: &str, value: &Value, at: &str) {
    assert_eq!(
        schema_errors(schema, value),
        Vec::<String>::new(),
        "{at} against {schema}"
    );
}

#[test]
fn search_result_the_constants_are_the_schema_files() {
    let file = |name: &str| std::fs::read_to_string(repo().join("schema").join(name)).unwrap();
    assert_eq!(file("metaspec-result-1.schema.json"), result::SCHEMA);
    assert_eq!(file("metaspec-patch-1.schema.json"), result::PATCH_SCHEMA);
    assert_eq!(result::FORMAT, "metaspec-result/1");
    assert_eq!(result::PATCH_FORMAT, "metaspec-patch/1");
}

#[test]
fn search_result_the_recorded_search_is_valid_and_so_is_every_patch_and_score() {
    let value = json("valid-search.json");
    no_errors("metaspec-result-1.schema.json", &value, "the search");
    let variants = value["variants"].as_array().unwrap();
    assert_eq!(variants.len(), 3);
    let mut scores = vec![("baseline", &value["baseline"]["score"])];
    for v in variants {
        no_errors(
            "metaspec-patch-1.schema.json",
            &v["edits"],
            v["id"].as_str().unwrap(),
        );
        scores.push((v["id"].as_str().unwrap(), &v["score"]));
    }
    for (at, s) in scores {
        no_errors("metaspec-score-1.schema.json", s, at);
        if let Some(findings) = s.get("findings") {
            no_errors("metaspec-findings-1.schema.json", findings, at);
        }
    }
    assert_eq!(result::validate(&value), Ok(()));
}

#[test]
fn search_result_every_refused_file_is_refused_with_the_member_the_schema_names() {
    for (name, member) in REFUSED {
        let value = json(name);
        let issues = result::validate(&value).expect_err(name);
        let subjects: BTreeSet<&str> = issues.iter().map(|i| i.subject.as_str()).collect();
        assert_eq!(subjects, BTreeSet::from([*member]), "{name}: {:#?}", issues);
        for i in &issues {
            assert!(
                i.message.starts_with(&format!("at {member}: ")),
                "{name}: {}",
                i.message
            );
        }
        assert!(result::read(&text(name)).is_err(), "{name} is read");
    }
}

#[test]
fn search_result_the_table_names_every_refused_file_and_no_other() {
    let files: BTreeSet<String> = std::fs::read_dir(dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("refused-"))
        .collect();
    let named: BTreeSet<String> = REFUSED.iter().map(|(n, _)| n.to_string()).collect();
    assert_eq!(files, named);
}

#[test]
fn search_result_reads_and_writes_the_recorded_search_byte_for_byte() {
    let recorded = text("valid-search.json");
    let read: SearchResult = result::read(&recorded).unwrap();
    assert_eq!(read.format, result::FORMAT);
    assert_eq!(read.seed, Some(7));
    assert_eq!(read.runs, 4);
    assert_eq!(read.stop.reason, "budget");
    let ids: Vec<&str> = read.variants.iter().map(|v| v.id.as_str()).collect();
    assert_eq!(ids, ["v1", "v2", "v3"]);
    let trace: Vec<(u64, &str)> = read
        .trace
        .iter()
        .map(|s| (s.eval, s.variant.as_str()))
        .collect();
    assert_eq!(trace, [(1, "v1"), (2, "v2"), (3, "v3")]);
    assert_eq!(result::write(&read).unwrap(), recorded);
}

#[test]
fn search_result_every_recorded_verdict_is_the_one_compare_gives() {
    let read = result::read(&text("valid-search.json")).unwrap();
    let baseline = &read.baseline.score;
    assert_eq!(baseline.verdicts, None);
    let mut words = BTreeSet::new();
    for v in &read.variants {
        let Some(recorded) = &v.score.verdicts else {
            assert_ne!(
                v.score.state,
                metaspec_core::tool::CheckState::Ran,
                "{}",
                v.id
            );
            continue;
        };
        let computed: BTreeMap<String, Verdict> = compare(baseline, &v.score)
            .into_iter()
            .map(|k| (k.id, k.verdict))
            .collect();
        assert_eq!(recorded, &computed, "{}", v.id);
        assert_eq!(&score::verdicts(baseline, &v.score), recorded, "{}", v.id);
        words.extend(recorded.values().copied().map(|w| format!("{w:?}")));
    }
    assert_eq!(words.len(), 4, "every verdict word is recorded: {words:?}");
}

#[test]
fn search_result_a_variant_carries_the_verdicts_of_compare_only_when_its_check_ran() {
    let read = result::read(&text("valid-search.json")).unwrap();
    let baseline = &read.baseline.score;
    for v in &read.variants {
        let mut bare: Score = v.score.clone();
        bare.verdicts = None;
        let made = Variant::new(&v.id, v.edits.clone(), baseline, bare);
        assert_eq!(made, *v, "{}", v.id);
    }
}

#[test]
fn search_result_the_writer_refuses_a_result_the_schema_refuses() {
    let mut read = result::read(&text("valid-search.json")).unwrap();
    read.variants[0].id = String::from("x1");
    read.stop.reason = String::from("converged");
    read.variants[2].edits.edits[0] = Edit::RemovePart {
        part: String::new(),
    };
    let issues = result::write(&read).expect_err("refused");
    let subjects: BTreeSet<&str> = issues.iter().map(|i| i.subject.as_str()).collect();
    assert_eq!(
        subjects,
        BTreeSet::from([
            "/stop/reason",
            "/variants/0/id",
            "/variants/2/edits/edits/0/part",
        ]),
        "{issues:#?}"
    );
}

#[test]
fn search_result_the_writer_refuses_a_patch_in_another_format() {
    let mut read = result::read(&text("valid-search.json")).unwrap();
    read.variants[1].edits = Patch {
        format: String::from("metaspec-patch/0"),
        edits: Vec::new(),
    };
    let issues = result::write(&read).expect_err("refused");
    let subjects: BTreeSet<&str> = issues.iter().map(|i| i.subject.as_str()).collect();
    assert_eq!(subjects, BTreeSet::from(["/variants/1/edits/format"]));
}

/// The ops and members of `metaspec.drafts.Edit` in `spec/domains/drafts.yaml`.
fn spec_edits() -> BTreeMap<String, BTreeSet<String>> {
    let text = std::fs::read_to_string(repo().join("spec/domains/drafts.yaml")).unwrap();
    let doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    let types = doc["types"].as_array().unwrap();
    let named = |name: &str| {
        types
            .iter()
            .find(|t| t["name"] == name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    named("metaspec.drafts.Edit")["variants"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(op, ty)| {
            let fields = named(ty.as_str().unwrap())["fields"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| f["name"].as_str().unwrap().to_string())
                .collect();
            (op.clone(), fields)
        })
        .collect()
}

#[test]
fn search_result_the_patch_schema_has_one_variant_per_edit_of_the_spec_with_its_members() {
    let schema: Value = serde_json::from_str(result::PATCH_SCHEMA).unwrap();
    let defs = schema["$defs"].as_object().unwrap();
    let ops: BTreeSet<String> = defs["edit"]["properties"]["op"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o.as_str().unwrap().to_string())
        .collect();
    let spec = spec_edits();
    assert_eq!(ops, spec.keys().cloned().collect::<BTreeSet<_>>());
    for (op, fields) in &spec {
        let members: BTreeSet<String> = defs[op.as_str()]["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{op}"))
            .keys()
            .filter(|k| *k != "op")
            .cloned()
            .collect();
        assert_eq!(&members, fields, "{op}");
    }
    let recorded: BTreeSet<String> = json("valid-search.json")["variants"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|v| v["edits"]["edits"].as_array().unwrap().clone())
        .map(|e| e["op"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(recorded, ops, "the recorded search uses every op");
}

#[test]
fn search_result_the_schema_owns_the_four_stop_reasons() {
    let schema: Value = serde_json::from_str(result::SCHEMA).unwrap();
    assert_eq!(
        schema["properties"]["stop"]["properties"]["reason"]["enum"],
        serde_json::json!(["deadline", "budget", "no_better_neighbour", "exhausted"])
    );
    for reason in ["deadline", "budget", "no_better_neighbour", "exhausted"] {
        let mut value = json("valid-search.json");
        value["stop"]["reason"] = Value::from(reason);
        assert_eq!(result::validate(&value), Ok(()), "{reason}");
    }
    let mut value = json("valid-search.json");
    value["seed"] = Value::Null;
    assert_eq!(result::validate(&value), Ok(()), "a null seed");
}

/// What `validate` answers for the recorded search with `strategy` and `beam_width` set as
/// given, `None` for an absent member.
fn with_strategy(
    strategy: Option<&str>,
    width: Option<u64>,
) -> Result<(), Vec<metaspec_core::Issue>> {
    let mut value = json("valid-search.json");
    let map = value.as_object_mut().unwrap();
    if let Some(s) = strategy {
        map.insert(String::from("strategy"), Value::from(s));
    }
    if let Some(w) = width {
        map.insert(String::from("beam_width"), Value::from(w));
    }
    result::validate(&value)
}

#[test]
fn search_result_beam_width_goes_with_strategy_beam_and_no_other() {
    for (strategy, width) in [
        (Some("beam"), None),
        (Some("hill_climb"), Some(2)),
        (Some("enumerate"), Some(2)),
        (None, Some(2)),
    ] {
        let issues = with_strategy(strategy, width)
            .expect_err(&format!("strategy {strategy:?} with beam_width {width:?}"));
        let subjects: BTreeSet<&str> = issues.iter().map(|i| i.subject.as_str()).collect();
        assert_eq!(subjects, BTreeSet::from(["/beam_width"]), "{issues:#?}");
        for i in &issues {
            assert_eq!(i.code, "result_invalid", "{i:?}");
            assert!(i.message.starts_with("at /beam_width: "), "{}", i.message);
        }
    }
    for (strategy, width) in [
        (Some("beam"), Some(1)),
        (Some("hill_climb"), None),
        (Some("enumerate"), None),
        (None, None),
    ] {
        assert_eq!(
            with_strategy(strategy, width),
            Ok(()),
            "strategy {strategy:?} with beam_width {width:?}"
        );
    }
}

#[test]
fn search_result_every_recorded_result_of_a_search_is_valid() {
    // Every file under `fixtures/expected/search/` is JSON in the format `metaspec-result/1`,
    // read by `result::read`, or `metaspec-score/1`, valid against its schema (the scores of
    // `gate/`). A file in any other format, or no JSON, fails the test by its path.
    fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else {
                out.push(path);
            }
        }
    }
    let root = repo().join("fixtures/expected/search");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    let (mut results, mut scores, mut other) = (0, 0, Vec::new());
    for path in &files {
        let at = path.strip_prefix(&root).unwrap().display().to_string();
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{at}: {e}"));
        let value = serde_json::from_str::<Value>(&text).unwrap_or(Value::Null);
        match value["format"].as_str() {
            Some(result::FORMAT) => {
                result::read(&text).unwrap_or_else(|i| panic!("{at}: {i:#?}"));
                results += 1;
            }
            Some("metaspec-score/1") => {
                no_errors("metaspec-score-1.schema.json", &value, &at);
                scores += 1;
            }
            _ => other.push(at),
        }
    }
    assert_eq!(
        other,
        Vec::<String>::new(),
        "files under fixtures/expected/search/ neither metaspec-result/1 nor metaspec-score/1"
    );
    assert_eq!(results, 21, "the recorded results of a search");
    assert_eq!(scores, 5, "the recorded scores of gate/");
}
