//! The simulate adapter (`tool.verbs.simulate`): the KPI values of a document from the pack's
//! simulation, through `metaspec_core::search::simulate` (`metaspec score --simulate`) and a
//! search with `Options::simulate` (`metaspec search --simulate`).
//!
//! Every run is on the marked document of a fixture pack, with a copy of the fixture manifest
//! whose `tool` is the stubs of `fixtures/search/`: `tool.run` is `sh`, the check adapter's
//! arguments start with `stub-check-<pack>.sh`, and the simulate adapter is
//! `fixtures/search/simulate-<pack>.yaml` with `stub-simulate-<pack>.sh` before its arguments.
//! What a test expects of a KPI value it reads from the stub's own answer. No word of a pack is
//! written here.

use super::common::{load_changed, packs, repo, schema_errors, scratch};
use metaspec_core::Pack;
use metaspec_core::adapter::{self, Exit, Simulated};
use metaspec_core::manifest::{self, SimulateAdapter};
use metaspec_core::search::result::{self, SearchResult};
use metaspec_core::search::run::{self, Options, Run};
use metaspec_core::search::score::{self, Direction, Score, Source};
use metaspec_core::search::simulate;
use metaspec_core::tool::{self, CheckState};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The marked document of a fixture pack, as `fixtures/expected/space/<name>.json` names it.
pub(super) fn marked(name: &str) -> String {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    let space: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    space["document"].as_str().unwrap().to_string()
}

/// The simulate adapter of a fixture pack's stub, `fixtures/search/simulate-<name>.yaml`.
pub(super) fn adapter_of(name: &str) -> SimulateAdapter {
    let path = repo().join(format!("fixtures/search/simulate-{name}.yaml"));
    serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub(super) fn stub(file: &str) -> String {
    repo()
        .join("fixtures/search")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

/// A fixture pack whose tool is the stubs: `sh` runs `stub-check-<name>.sh` for the check and
/// `simulate_stub` for the simulation, with the arguments of `fixtures/search/simulate-<name>.yaml`.
fn stubbed(name: &str, dir: &Path, simulate_stub: &str) -> Pack {
    let check_stub = stub(&format!("stub-check-{name}.sh"));
    let mut simulate = adapter_of(name);
    simulate.args.insert(0, stub(simulate_stub));
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        tool.verbs
            .check
            .as_mut()
            .expect("a check adapter")
            .args
            .insert(0, check_stub);
        tool.verbs.simulate = Some(simulate);
    });
    assert!(report.valid, "{name}: {:?}", report.errors);
    pack.expect("the pack loads")
}

/// The pack of [`stubbed`] with its own simulate stub.
fn with_stubs(name: &str, dir: &Path) -> Pack {
    stubbed(name, dir, &format!("stub-simulate-{name}.sh"))
}

/// The one slow simulate stub, `fixtures/search/stub-simulate-slow-*.sh`, which serves both packs.
fn slow_stub() -> String {
    let names: Vec<String> = std::fs::read_dir(repo().join("fixtures/search"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("stub-simulate-slow-") && n.ends_with(".sh"))
        .collect();
    assert_eq!(names.len(), 1, "one slow simulate stub: {names:?}");
    names[0].clone()
}

pub(super) fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-simulate-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// The KPI values a stub answers: by id, and per part by part and id.
pub(super) type Answer = (
    BTreeMap<String, Number>,
    BTreeMap<String, BTreeMap<String, Number>>,
);

/// What the stub answers for `file`, read apart from metaspec through the pointers of the
/// stub's adapter.
pub(super) fn stub_answer(name: &str, root: &Path, file: &str) -> Answer {
    let a = adapter_of(name);
    let out = std::process::Command::new("sh")
        .arg(stub(&format!("stub-simulate-{name}.sh")))
        .args(&a.args)
        .arg(file)
        .current_dir(root)
        .output()
        .unwrap();
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    let result = answer.pointer(&a.at).unwrap();
    let numbers = |map: &Value, value: &str| -> BTreeMap<String, Number> {
        map.as_object()
            .unwrap()
            .iter()
            .map(|(id, entry)| match entry.pointer(value) {
                Some(Value::Number(n)) => (id.clone(), n.clone()),
                other => panic!("{name}: {id}: {other:?}"),
            })
            .collect()
    };
    let kpis = numbers(result.pointer(&a.kpis.at).unwrap(), &a.kpis.value);
    let per_part = a
        .per_part
        .as_ref()
        .map(|p| {
            result
                .pointer(&p.at)
                .unwrap()
                .as_object()
                .unwrap()
                .iter()
                .map(|(part, map)| (part.clone(), numbers(map, &p.value)))
                .collect()
        })
        .unwrap_or_default();
    (kpis, per_part)
}

/// The simulated KPI values of a score equal what the stub answers, each with source
/// `simulate` and its values per part; every other KPI of the score is the check's.
fn simulated_as_answered(s: &Score, check: &Score, answer: &Answer, at: &str) {
    let (values, per_part) = answer;
    assert_eq!(s.state, CheckState::Ran, "{at}: {:?}", s.message);
    let kpis = s.kpis.as_ref().expect("KPI values");
    for (id, value) in values {
        let k = kpis
            .iter()
            .find(|k| &k.id == id)
            .unwrap_or_else(|| panic!("{at}: no KPI {id}"));
        assert_eq!(&k.value, value, "{at}: {id}");
        assert_eq!(k.source, Some(Source::Simulate), "{at}: {id}");
        let parts: BTreeMap<String, Number> = per_part
            .iter()
            .filter_map(|(part, m)| m.get(id).map(|n| (part.clone(), n.clone())))
            .collect();
        assert_eq!(
            k.per_part.clone().unwrap_or_default(),
            parts,
            "{at}: {id} per part"
        );
    }
    for k in kpis.iter().filter(|k| !values.contains_key(&k.id)) {
        assert_eq!(k.source, Some(Source::Check), "{at}: {}", k.id);
        let from_check = check
            .kpis
            .iter()
            .flatten()
            .find(|c| c.id == k.id)
            .unwrap_or_else(|| panic!("{at}: {} is no KPI of the check", k.id));
        assert_eq!(k.value, from_check.value, "{at}: {}", k.id);
    }
    assert_eq!(s.valid, check.valid, "{at}: validity comes from the check");
    assert_eq!(s.gated, check.gated, "{at}");
    assert_eq!(s.findings, check.findings, "{at}");
    let value = serde_json::to_value(s).unwrap();
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &value),
        Vec::<String>::new(),
        "{at}"
    );
}

#[test]
fn search_simulate_score_takes_each_simulated_value_with_source_simulate() {
    let mut unlisted = 0;
    let mut overridden = 0;
    for (name, dir) in packs() {
        let document = marked(&name);
        let pack = with_stubs(&name, &dir);
        let state = trusted(&pack, &format!("score-{name}"));
        let check = score::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        assert!(
            check
                .kpis
                .iter()
                .flatten()
                .all(|k| k.source.is_none() && k.per_part.is_none()),
            "{name}: a score without --simulate keeps its shape"
        );
        let s = simulate::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        let answer = stub_answer(&name, &dir, &document);
        simulated_as_answered(&s, &check, &answer, &name);
        for k in s.kpis.iter().flatten() {
            let row = pack
                .kpis
                .iter()
                .any(|r| r.get("id").and_then(Value::as_str) == Some(k.id.as_str()));
            if !row {
                assert_eq!(k.direction, Direction::Unordered, "{name}: {}", k.id);
                unlisted += 1;
            }
            if check.kpis.iter().flatten().any(|c| c.id == k.id) && answer.0.contains_key(&k.id) {
                overridden += 1;
            }
        }
    }
    assert!(
        unlisted > 0,
        "a simulated KPI id the catalogue does not list is reported"
    );
    assert!(
        overridden > 0,
        "a KPI id both the check and the simulation answered takes the simulated value"
    );
}

#[test]
fn search_simulate_search_scores_every_document_with_the_simulated_values_and_two_runs_each() {
    for (name, dir) in packs() {
        let document = marked(&name);
        let pack = with_stubs(&name, &dir);
        let state = trusted(&pack, &format!("search-{name}"));
        let o = Options {
            simulate: true,
            ..Options::default()
        };
        let found: SearchResult = run::enumerate(&pack, &document, Some(&state), &o)
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let text = result::write(&found).unwrap_or_else(|i| panic!("{name}: {i:?}"));
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            schema_errors("metaspec-result-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        assert_eq!(
            found.runs,
            2 * (found.variants.len() as u64 + 1),
            "{name}: one check and one simulate run per scored document"
        );
        let check = score::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        let answer = stub_answer(&name, &dir, &document);
        simulated_as_answered(&found.baseline.score, &check, &answer, &name);

        // Each variant against the stub's answer for its candidate, written as the search wrote
        // it: the points from 1 up, as the space fits the budget.
        // The scores of the check alone: the same search without the flag.
        let probe = Run::start(&pack, &document, Some(&state), &o).unwrap();
        let plain = run::enumerate(&pack, &document, Some(&state), &Options::default()).unwrap();
        assert!(!found.variants.is_empty(), "{name}");
        assert_eq!(plain.variants.len(), found.variants.len(), "{name}");
        for (n, v) in found.variants.iter().enumerate() {
            let at = format!("{name} {}", v.id);
            let candidate = probe.space.candidate(n as u64 + 1).unwrap();
            assert_eq!(candidate.edits, v.edits, "{at}");
            let written = candidate.write(&state, &document).unwrap();
            let file = written.path().to_string_lossy().into_owned();
            let answer = stub_answer(&name, &dir, &file);
            simulated_as_answered(&v.score, &plain.variants[n].score, &answer, &at);
            assert!(v.score.verdicts.is_some(), "{at}");
        }
    }
}

#[test]
fn search_simulate_a_simulation_over_its_deadline_lists_the_candidate_timed_out_with_the_check() {
    for (name, dir) in packs() {
        let document = marked(&name);
        let pack = stubbed(&name, &dir, &slow_stub());
        let state = trusted(&pack, &format!("deadline-{name}"));
        let o = Options {
            simulate: true,
            deadline_seconds: 1,
            ..Options::default()
        };
        let started = Instant::now();
        let found = run::enumerate(&pack, &document, Some(&state), &o).unwrap();
        let took = started.elapsed();
        assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
        result::write(&found).unwrap_or_else(|i| panic!("{name}: {i:?}"));
        let states: Vec<CheckState> = found.variants.iter().map(|v| v.score.state).collect();
        assert_eq!(
            states,
            vec![CheckState::Ran, CheckState::TimedOut],
            "{name}: the candidate at the top of its range is killed and listed"
        );
        let slow = &found.variants[1].score;
        let plain = run::enumerate(&pack, &document, Some(&state), &Options::default()).unwrap();
        let checked = &plain.variants[1].score;
        assert_eq!(checked.state, CheckState::Ran, "{name}");
        assert_eq!(slow.valid, checked.valid, "{name}: the validity of check");
        assert_eq!(slow.gated, checked.gated, "{name}");
        assert_eq!(
            slow.findings, checked.findings,
            "{name}: the findings of check"
        );
        assert!(slow.valid.is_some(), "{name}");
        assert!(slow.kpis.is_none(), "{name}: no KPI values");
        assert!(slow.verdicts.is_none(), "{name}");
        assert_eq!(
            slow.message.as_deref(),
            Some("the simulation ran over its deadline of 1 s and was killed"),
            "{name}"
        );
        assert_eq!(found.runs, 6, "{name}: three checks, three simulations");
        assert_eq!(found.stop.reason, "exhausted", "{name}");
    }
}

#[test]
fn search_simulate_without_the_flag_never_runs_simulate_and_a_manifest_without_it_refuses_it() {
    for (name, dir) in packs() {
        let document = marked(&name);
        // The slow simulate stub would take 10 s at the top of the range: it is never run.
        let pack = stubbed(&name, &dir, &slow_stub());
        let state = trusted(&pack, &format!("no-flag-{name}"));
        let started = Instant::now();
        let found = run::enumerate(&pack, &document, Some(&state), &Options::default()).unwrap();
        assert!(started.elapsed() < Duration::from_secs(5), "{name}");
        assert_eq!(found.runs, found.variants.len() as u64 + 1, "{name}");
        for s in
            std::iter::once(&found.baseline.score).chain(found.variants.iter().map(|v| &v.score))
        {
            assert_eq!(s.state, CheckState::Ran, "{name}");
            assert!(
                s.kpis.iter().flatten().all(|k| k.source.is_none()),
                "{name}"
            );
        }

        let mut plain = pack.clone();
        plain.manifest.tool.as_mut().unwrap().verbs.simulate = None;
        let o = Options {
            simulate: true,
            ..Options::default()
        };
        let why = run::enumerate(&plain, &document, Some(&state), &o).unwrap_err();
        assert!(why.contains("simulate"), "{name}: {why}");
    }
}

#[test]
fn search_simulate_manifest_declares_the_verb_at_l4_needs_check_and_asks_for_trust_again() {
    for (name, dir) in packs() {
        let plain = load_changed(&dir, |_| {}).1.unwrap();
        let pack = with_stubs(&name, &dir);
        assert_eq!(pack.manifest.level(), "L4", "{name}");
        assert_eq!(
            pack.manifest.tool.as_ref().unwrap().verbs.names(),
            vec!["check", "simulate"],
            "{name}"
        );

        // The pack check report names L4, and its schema takes it.
        let (report, _) = load_changed(&dir, |m| {
            m.tool.as_mut().unwrap().verbs.simulate = Some(adapter_of(&name));
        });
        assert_eq!(report.level, Some("L4"), "{name}");
        let value = serde_json::to_value(&report).unwrap();
        assert_eq!(
            schema_errors("metaspec-pack-check-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        assert_eq!(
            value["tool"]["verbs"],
            json!(["check", "simulate"]),
            "{name}"
        );

        // A manifest with simulate follows the schema; without check it is refused.
        let text = std::fs::read_to_string(super::common::manifest_of(&dir)).unwrap();
        let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
        manifest["tool"]["verbs"]["simulate"] = serde_json::to_value(adapter_of(&name)).unwrap();
        let with = serde_yaml_ng::to_string(&manifest).unwrap();
        assert_eq!(
            manifest::parse(&with).map(|m| m.level()),
            Ok("L4"),
            "{name}"
        );
        manifest["tool"]["verbs"]
            .as_object_mut()
            .unwrap()
            .remove("check");
        let without = serde_yaml_ng::to_string(&manifest).unwrap();
        let refused = manifest::parse(&without).unwrap_err();
        assert!(
            refused.iter().any(|i| i.message.contains("/tool/verbs")),
            "{name}: {refused:?}"
        );

        // The digest covers the verb: a pack trusted without it is asked for trust again.
        let state = scratch(&format!("search-simulate-digest-{name}"));
        let mut before = plain.manifest.tool.clone().unwrap();
        tool::trust(&state, &plain.root, &before).unwrap();
        before.verbs.simulate = Some(adapter_of(&name));
        assert!(!tool::trusted(&state, &plain.root, &before), "{name}");
        assert_ne!(
            tool::digest(plain.manifest.tool.as_ref().unwrap()),
            tool::digest(&before),
            "{name}"
        );
    }
}

fn exit(code: i32, stdout: Value) -> Exit {
    Exit {
        code: Some(code),
        stdout: serde_json::to_vec(&stdout).unwrap(),
        stderr: String::new(),
    }
}

fn zz_adapter(value: &str) -> SimulateAdapter {
    serde_yaml_ng::from_str(&format!(
        "args: []\nexit: [0, 3]\nat: /zz_result\nerror: /zz_error\nvalid: {{ at: /zz_ok }}\nkpis: {{ at: /zz_kpis, value: \"{value}\" }}\nper_part: {{ at: /zz_parts, value: \"{value}\" }}\n"
    ))
    .unwrap()
}

#[test]
fn search_simulate_adapter_reads_numbers_and_objects_and_refuses_or_fails_the_rest() {
    let plain = zz_adapter("");
    let answered = exit(
        0,
        json!({"zz_result": {"zz_ok": true, "zz_kpis": {"zz_a": 1, "zz_b": 0.5}, "zz_parts": {"zz_p": {"zz_a": 2}}}}),
    );
    let Simulated::Values(values) = adapter::simulate(&plain, &answered) else {
        panic!("{:?}", adapter::simulate(&plain, &answered));
    };
    assert_eq!(values.kpis["zz_a"], Number::from(1));
    assert_eq!(values.kpis["zz_b"], Number::from_f64(0.5).unwrap());
    assert_eq!(values.per_part["zz_p"]["zz_a"], Number::from(2));

    let nested = zz_adapter("/zz_mean");
    let objects = exit(
        3,
        json!({"zz_result": {"zz_ok": true, "zz_kpis": {"zz_a": {"zz_mean": 4}}, "zz_parts": {}}}),
    );
    let Simulated::Values(values) = adapter::simulate(&nested, &objects) else {
        panic!("an exit the adapter lists, objects read at value");
    };
    assert_eq!(values.kpis["zz_a"], Number::from(4));

    let cases = [
        (
            "no number",
            exit(
                0,
                json!({"zz_result": {"zz_ok": true, "zz_kpis": {"zz_a": "zz"}}}),
            ),
            "failed",
        ),
        (
            "an object without value",
            exit(
                0,
                json!({"zz_result": {"zz_ok": true, "zz_kpis": {"zz_a": {"zz_mean": 1}}}}),
            ),
            "failed",
        ),
        (
            "no KPI mapping",
            exit(0, json!({"zz_result": {"zz_ok": true}})),
            "failed",
        ),
        (
            "an exit not listed",
            exit(1, json!({"zz_result": {"zz_ok": true, "zz_kpis": {}}})),
            "failed",
        ),
        (
            "a refusal with an exit the adapter lists",
            exit(3, json!({"zz_result": {"zz_error": "zz refused"}})),
            "refused",
        ),
        (
            "an error text with an exit not listed",
            exit(1, json!({"zz_result": {"zz_error": "zz unreadable"}})),
            "failed",
        ),
        (
            "an object beside a plain number, value empty",
            exit(
                0,
                json!({"zz_result": {"zz_ok": true, "zz_kpis": {"zz_a": 1, "zz_b": {"zz_mean": 1}}}}),
            ),
            "failed",
        ),
        (
            "not valid",
            exit(0, json!({"zz_result": {"zz_ok": false, "zz_kpis": {}}})),
            "refused",
        ),
    ];
    for (label, run, want) in cases {
        let got = match adapter::simulate(&plain, &run) {
            Simulated::Values(_) => "values",
            Simulated::Refused(_) => "refused",
            Simulated::Failed(_) => "failed",
        };
        assert_eq!(got, want, "{label}");
    }
    match adapter::simulate(
        &plain,
        &exit(3, json!({"zz_result": {"zz_error": "zz refused"}})),
    ) {
        Simulated::Refused(text) => assert_eq!(text, "zz refused"),
        other => panic!("{other:?}"),
    }
    match adapter::simulate(
        &plain,
        &exit(1, json!({"zz_result": {"zz_error": "zz unreadable"}})),
    ) {
        Simulated::Failed(why) => assert!(why.contains("zz unreadable"), "{why}"),
        other => panic!("{other:?}"),
    }
    // With `value`, a plain number is read as it is and an object at `value`.
    let mixed = exit(
        0,
        json!({"zz_result": {"zz_ok": true, "zz_kpis": {"zz_a": 5, "zz_b": {"zz_mean": 6}}}}),
    );
    let Simulated::Values(values) = adapter::simulate(&nested, &mixed) else {
        panic!("a plain number beside an object entry");
    };
    assert_eq!(values.kpis["zz_a"], Number::from(5));
    assert_eq!(values.kpis["zz_b"], Number::from(6));
}

#[test]
fn search_simulate_score_schema_takes_source_per_part_and_a_timed_out_simulation_with_its_check() {
    let findings = json!({"format": "metaspec-findings/1", "valid": false, "findings": []});
    let base = |state: &str| json!({"format": "metaspec-score/1", "pack": "zz", "document": "zz.yaml", "state": state});
    let mut ran = base("ran");
    ran["valid"] = json!(true);
    ran["gated"] = json!(0);
    ran["findings"] = findings.clone();
    ran["kpis"] = json!([
        {"id": "zz_a", "value": 1, "direction": "none", "gate": false, "source": "simulate", "per_part": {"zz_p": 0.5}},
        {"id": "zz_b", "value": 2, "direction": "none", "gate": false, "source": "check"}
    ]);
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &ran),
        Vec::<String>::new()
    );
    let mut bad = ran.clone();
    bad["kpis"][0]["source"] = json!("zz");
    assert!(!schema_errors("metaspec-score-1.schema.json", &bad).is_empty());
    let mut bad = ran.clone();
    bad["kpis"][0]["per_part"] = json!({"zz_p": "zz"});
    assert!(!schema_errors("metaspec-score-1.schema.json", &bad).is_empty());

    for state in ["timed_out", "refused", "failed"] {
        let mut kept = base(state);
        kept["message"] = json!("zz");
        kept["valid"] = json!(false);
        kept["gated"] = json!(0);
        kept["findings"] = findings.clone();
        assert_eq!(
            schema_errors("metaspec-score-1.schema.json", &kept),
            Vec::<String>::new(),
            "{state}: the check's answer kept beside the simulation's state"
        );
        let mut with_kpis = kept.clone();
        with_kpis["kpis"] = json!([]);
        assert!(
            !schema_errors("metaspec-score-1.schema.json", &with_kpis).is_empty(),
            "{state}: no KPI values"
        );
        let mut half = kept.clone();
        half.as_object_mut().unwrap().remove("gated");
        assert!(
            !schema_errors("metaspec-score-1.schema.json", &half).is_empty(),
            "{state}: the check's answer whole or not at all"
        );
    }
    for state in ["not_trusted", "no_tool", "no_check"] {
        let mut never = base(state);
        never["message"] = json!("zz");
        never["valid"] = json!(false);
        never["gated"] = json!(0);
        never["findings"] = findings.clone();
        assert!(
            !schema_errors("metaspec-score-1.schema.json", &never).is_empty(),
            "{state}: no tool ran, so no check answered"
        );
    }
}
