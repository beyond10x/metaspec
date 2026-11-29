//! Figures per subject (`tool.verbs.simulate.subjects`): a simulation that answers KPI values per
//! subject of an axis the manifest names gives the score `figures`, one entry per axis, subject
//! and KPI id, and the order of candidates reads them beside the KPI values.
//!
//! The runs use the fixture packs with the stub `fixtures/search/stub-simulate-figures.sh` and
//! its adapter `fixtures/search/simulate-figures.yaml`: the stub answers no KPI value of the whole
//! document, and the check adapter is changed to read none, so only a figure tells candidates
//! apart. The KPI id of the figures is one of the pack's own catalogue, found at run time. The
//! scores of the order cases are written by hand with invented ids. No word of a pack is written
//! here.

use super::common::{load_changed, packs, schema_errors};
use super::search_simulate::{marked, stub, trusted};
use metaspec_core::Pack;
use metaspec_core::adapter::{self, Exit, Simulated};
use metaspec_core::manifest::{self, SimulateAdapter};
use metaspec_core::search::order;
use metaspec_core::search::result::{self, SearchResult};
use metaspec_core::search::run::{self, Options};
use metaspec_core::search::score::{self, Direction, Score};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// The adapter of the figures stub, `fixtures/search/simulate-figures.yaml`, as written.
fn adapter_text() -> String {
    std::fs::read_to_string(super::common::repo().join("fixtures/search/simulate-figures.yaml"))
        .unwrap()
}

/// The adapter of the figures stub, the stub and `id` before its arguments; without `subjects`
/// when `figures` is false.
fn adapter(id: &str, figures: bool) -> SimulateAdapter {
    let mut value: Value = serde_yaml_ng::from_str(&adapter_text()).unwrap();
    if !figures {
        value.as_object_mut().unwrap().remove("subjects");
    }
    let mut a: SimulateAdapter = serde_json::from_value(value)
        .unwrap_or_else(|e| panic!("the adapter of the figures stub: {e}"));
    a.args.insert(0, id.to_string());
    a.args.insert(0, stub("stub-simulate-figures.sh"));
    a
}

/// The first KPI id of the pack's catalogue that reads higher and does not gate.
fn higher_id(pack: &Pack) -> String {
    pack.kpis
        .iter()
        .filter_map(|r| r.get("id").and_then(Value::as_str))
        .find(|id| {
            let k = score::kpi(pack, id, &Number::from(0));
            k.direction == Direction::Higher && !k.gate
        })
        .expect("a KPI that reads higher and does not gate")
        .to_string()
}

/// A fixture pack whose check reads no KPI value and whose simulation is the figures stub.
fn figured(name: &str, dir: &Path, id: &str, figures: bool) -> Pack {
    let check = stub(&format!("stub-check-{name}.sh"));
    let (report, pack) = load_changed(dir, |m| {
        let tool = m.tool.as_mut().expect("a tool");
        tool.run = vec![String::from("sh")];
        let c = tool.verbs.check.as_mut().expect("a check adapter");
        c.args.insert(0, check);
        c.kpis = None;
        tool.verbs.simulate = Some(adapter(id, figures));
    });
    assert!(report.valid, "{:?}", report.errors);
    pack.expect("the pack loads")
}

/// The figures the stub answers for `file`, read apart from metaspec through the pointers of
/// its adapter's `lane` axis: (subject, id) to the number.
fn stub_figures(id: &str, root: &Path, file: &str) -> BTreeMap<(String, String), Number> {
    let a: Value = serde_yaml_ng::from_str(&adapter_text()).unwrap();
    let out = std::process::Command::new("sh")
        .arg(stub("stub-simulate-figures.sh"))
        .arg(id)
        .arg(file)
        .current_dir(root)
        .output()
        .unwrap();
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    let lane = &a["subjects"]["lane"];
    let at = answer.pointer(lane["at"].as_str().unwrap()).unwrap();
    let value = lane["value"].as_str().unwrap();
    let mut figures = BTreeMap::new();
    for (subject, map) in at.as_object().unwrap() {
        for (kpi, entry) in map.as_object().unwrap() {
            let n = match entry {
                Value::Number(n) => n.clone(),
                other => other.pointer(value).unwrap().as_number().unwrap().clone(),
            };
            figures.insert((subject.clone(), kpi.clone()), n);
        }
    }
    figures
}

/// The `figures` of a score as JSON, an empty list without them.
fn figures_of(s: &Score) -> Vec<Value> {
    let value = serde_json::to_value(s).unwrap();
    value
        .get("figures")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// The figures a score must carry for the stub's answer, in the order of axis, subject and id.
fn wanted(figures: &BTreeMap<(String, String), Number>) -> Vec<Value> {
    figures
        .iter()
        .map(|((subject, id), n)| {
            json!({"id": id, "axis": "lane", "subject": subject, "value": n,
                   "direction": "higher", "gate": false, "source": "simulate"})
        })
        .collect()
}

#[test]
fn search_figures_a_candidate_that_changes_only_a_figure_changes_the_front() {
    for (name, dir) in packs() {
        let document = marked(&name);
        let id = higher_id(&load_changed(&dir, |_| {}).1.unwrap());
        let o = Options {
            simulate: true,
            ..Options::default()
        };
        let plain = figured(&name, &dir, &id, false);
        let state = trusted(&plain, &format!("figures-none-{name}"));
        let before: SearchResult = run::enumerate(&plain, &document, Some(&state), &o)
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let pack = figured(&name, &dir, &id, true);
        let state = trusted(&pack, &format!("figures-{name}"));
        let after: SearchResult = run::enumerate(&pack, &document, Some(&state), &o)
            .unwrap_or_else(|why| panic!("{name}: {why}"));
        let text = result::write(&after).unwrap_or_else(|i| panic!("{name}: {i:?}"));
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            schema_errors("metaspec-result-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        // Read back: the verdicts of the figures are recomputed, and a changed one is refused.
        assert_eq!(result::read(&text).as_ref(), Ok(&after), "{name}");
        let v1 = &value["variants"][0]["score"]["verdicts"];
        let figure = v1
            .as_object()
            .unwrap()
            .keys()
            .find(|k| k.contains(" of "))
            .unwrap_or_else(|| panic!("{name}: a verdict of a figure: {v1}"))
            .clone();
        let mut tampered = value.clone();
        let word = if v1[&figure] == json!("better") {
            "worse"
        } else {
            "better"
        };
        tampered["variants"][0]["score"]["verdicts"][&figure] = json!(word);
        let refused = result::read(&tampered.to_string()).unwrap_err();
        assert!(
            refused.iter().any(|i| i.subject.contains("verdicts")),
            "{name}: {refused:?}"
        );

        // No KPI value in any score of either search: the candidates differ by figures alone.
        let scores = |r: &SearchResult| -> Vec<Score> {
            std::iter::once(r.baseline.score.clone())
                .chain(r.variants.iter().map(|v| v.score.clone()))
                .collect()
        };
        for s in scores(&before).iter().chain(&scores(&after)) {
            assert!(
                s.kpis.iter().flatten().next().is_none(),
                "{name}: {:?}",
                s.kpis
            );
        }
        assert!(
            scores(&before).iter().all(|s| figures_of(s).is_empty()),
            "{name}: an adapter without subjects reads no figure"
        );
        assert_eq!(before.variants.len(), after.variants.len(), "{name}");
        assert!(after.variants.len() >= 2, "{name}");

        // Each score's figures equal the stub's answer for its candidate.
        let probe = run::Run::start(&pack, &document, Some(&state), &o).unwrap();
        let mut answered = vec![stub_figures(&id, &dir, &document)];
        for (n, v) in after.variants.iter().enumerate() {
            let candidate = probe.space.candidate(n as u64 + 1).unwrap();
            assert_eq!(candidate.edits, v.edits, "{name} {}", v.id);
            let written = candidate.write(&state, &document).unwrap();
            answered.push(stub_figures(&id, &dir, &written.path().to_string_lossy()));
        }
        for (s, figures) in scores(&after).iter().zip(&answered) {
            if s.state == metaspec_core::tool::CheckState::Ran {
                assert_eq!(figures_of(s), wanted(figures), "{name} {}", s.document);
            }
        }

        // The front: the feasible candidates with the highest figure of the subject that moves.
        let lane = |f: &BTreeMap<(String, String), Number>| {
            f.get(&(String::from("lane-a"), id.clone()))
                .and_then(Number::as_f64)
                .unwrap()
        };
        let ids: Vec<String> = std::iter::once(String::from(order::BASELINE))
            .chain(after.variants.iter().map(|v| v.id.clone()))
            .collect();
        let feasible: Vec<usize> = scores(&after)
            .iter()
            .enumerate()
            .filter(|(_, s)| score::feasible(s))
            .map(|(n, _)| n)
            .collect();
        let top = feasible
            .iter()
            .map(|&n| lane(&answered[n]))
            .fold(f64::MIN, f64::max);
        let want: Vec<String> = feasible
            .iter()
            .filter(|&&n| lane(&answered[n]) == top)
            .map(|&n| ids[n].clone())
            .collect();
        let all: Vec<String> = feasible.iter().map(|&n| ids[n].clone()).collect();
        assert_eq!(before.front.clone().unwrap_or_default(), all, "{name}");
        assert_eq!(after.front.clone().unwrap_or_default(), want, "{name}");
        assert_ne!(
            before.front, after.front,
            "{name}: the figure moves the front"
        );
    }
}

/// A valid score that ran, with no KPI value and the figures `(id, axis, subject, value,
/// direction, gate)`.
fn with_figures(figures: &[(&str, &str, &str, i64, &str, bool)]) -> Score {
    let figures: Vec<Value> = figures
        .iter()
        .map(|(id, axis, subject, value, direction, gate)| {
            json!({"id": id, "axis": axis, "subject": subject, "value": value,
                   "direction": direction, "gate": gate, "source": "simulate"})
        })
        .collect();
    serde_json::from_value(json!({
        "format": "metaspec-score/1", "pack": "zz", "document": "zz.yaml", "state": "ran",
        "valid": true, "gated": 0,
        "findings": {"format": "metaspec-findings/1", "valid": true, "findings": []},
        "kpis": [], "figures": figures
    }))
    .unwrap()
}

#[test]
fn search_figures_written_names_keep_every_key_apart() {
    use score::Key;
    let figure = |id: &str, axis: &str, subject: &str| Key::Figure {
        id: id.to_string(),
        axis: axis.to_string(),
        subject: subject.to_string(),
    };
    assert_eq!(Key::Kpi(String::from("zz_k")).name(), "zz_k");
    assert_eq!(Key::Kpi(String::new()).name(), "");
    assert_eq!(figure("zz_k", "zz_a", "zz_s").name(), "zz_k of zz_a zz_s");
    let keys = [
        Key::Kpi(String::from("zz_k of zz_a zz_s")),
        Key::Kpi(String::from("zz_k~sof")),
        figure("zz_k", "zz_a", "zz_s"),
        figure("zz_k", "zz_a", "zz_b zz_c"),
        figure("zz_k", "zz_a zz_b", "zz_c"),
        figure("zz_k of zz_a", "zz_b", "zz_c"),
        figure("zz_k", "zz_a", "zz_b~szz_c"),
    ];
    let names: std::collections::BTreeSet<String> = keys.iter().map(Key::name).collect();
    assert_eq!(names.len(), keys.len(), "{names:?}");
    for k in &keys {
        let spaces = k.name().matches(' ').count();
        match k {
            Key::Kpi(_) => assert_eq!(spaces, 0, "{k:?}"),
            Key::Figure { .. } => assert_eq!(spaces, 3, "{k:?}"),
        }
    }
}

#[test]
fn search_figures_order_and_gate_read_each_figure_by_id_axis_and_subject() {
    let base = with_figures(&[
        ("zz_up", "zz_axis", "zz_s", 5, "higher", false),
        ("zz_up", "zz_other", "zz_s", 5, "higher", false),
    ]);
    // Better on one figure, the same on the other: dominates, and not the other way.
    let better = with_figures(&[
        ("zz_up", "zz_axis", "zz_s", 6, "higher", false),
        ("zz_up", "zz_other", "zz_s", 5, "higher", false),
    ]);
    assert!(order::dominates(&better, &base));
    assert!(!order::dominates(&base, &better));
    let verdicts = score::verdicts(&base, &better);
    assert_eq!(
        verdicts.get("zz_up of zz_axis zz_s"),
        Some(&score::Verdict::Better),
        "{verdicts:?}"
    );
    assert_eq!(
        verdicts.get("zz_up of zz_other zz_s"),
        Some(&score::Verdict::Same),
        "{verdicts:?}"
    );

    // The same id and subject on two axes are two figures: better on one, worse on the other.
    let mixed = with_figures(&[
        ("zz_up", "zz_axis", "zz_s", 6, "higher", false),
        ("zz_up", "zz_other", "zz_s", 4, "higher", false),
    ]);
    assert!(!order::dominates(&mixed, &base));
    assert!(!order::dominates(&base, &mixed));

    // A figure the other answers with a direction and this one does not: no dominance.
    let missing = with_figures(&[("zz_up", "zz_axis", "zz_s", 9, "higher", false)]);
    assert!(!order::dominates(&missing, &base));

    // A gated figure that is worse, or missing, fails the gate test; one that is better does not.
    let gated_base = with_figures(&[("zz_down", "zz_axis", "zz_s", 5, "lower", true)]);
    let worse = with_figures(&[("zz_down", "zz_axis", "zz_s", 6, "lower", true)]);
    assert_eq!(
        score::gate_failed(&gated_base, &worse),
        vec![String::from("zz_down of zz_axis zz_s")]
    );
    let mut judged = worse.clone();
    score::gate(&gated_base, &mut judged);
    assert_eq!(judged.feasible, Some(false));
    let none = with_figures(&[]);
    assert_eq!(
        score::gate_failed(&gated_base, &none),
        vec![String::from("zz_down of zz_axis zz_s")]
    );
    let fine = with_figures(&[("zz_down", "zz_axis", "zz_s", 4, "lower", true)]);
    assert!(score::gate_failed(&gated_base, &fine).is_empty());
}

#[test]
fn search_figures_schemas_take_subjects_and_figures() {
    // The score schema takes figures, each with its source, and none in a score that did not run.
    let s = with_figures(&[("zz_up", "zz_axis", "zz_s", 5, "higher", false)]);
    let value = serde_json::to_value(&s).unwrap();
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &value),
        Vec::<String>::new()
    );
    assert_eq!(figures_of(&s).len(), 1, "a score keeps its figures");
    let mut bad = value.clone();
    bad["figures"][0].as_object_mut().unwrap().remove("source");
    assert!(!schema_errors("metaspec-score-1.schema.json", &bad).is_empty());
    let mut bad = value.clone();
    bad["figures"][0]["value"] = json!("zz");
    assert!(!schema_errors("metaspec-score-1.schema.json", &bad).is_empty());
    let mut failed = value.clone();
    failed["state"] = json!("failed");
    failed["message"] = json!("zz");
    failed.as_object_mut().unwrap().remove("kpis");
    assert!(
        !schema_errors("metaspec-score-1.schema.json", &failed).is_empty(),
        "a simulation that did not answer leaves no figure"
    );
    failed.as_object_mut().unwrap().remove("figures");
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &failed),
        Vec::<String>::new()
    );

    // The pack schema takes subjects, each axis with its pointer, and refuses an axis without.
    for (name, dir) in packs() {
        let text = std::fs::read_to_string(super::common::manifest_of(&dir)).unwrap();
        let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
        let mut a: Value = serde_yaml_ng::from_str(&adapter_text()).unwrap();
        a["args"] = json!(["zz"]);
        m["tool"]["verbs"]["simulate"] = a.clone();
        let parsed = manifest::parse(&serde_yaml_ng::to_string(&m).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let read = serde_json::to_value(parsed.tool.unwrap().verbs.simulate.unwrap()).unwrap();
        let ats = |v: &Value| -> BTreeMap<String, Value> {
            v.as_object()
                .unwrap()
                .iter()
                .map(|(axis, m)| (axis.clone(), m["at"].clone()))
                .collect()
        };
        assert_eq!(ats(&read["subjects"]), ats(&a["subjects"]), "{name}");
        m["tool"]["verbs"]["simulate"]["subjects"]["lane"] = json!({"value": "/mean"});
        assert!(
            manifest::parse(&serde_yaml_ng::to_string(&m).unwrap()).is_err(),
            "{name}: an axis without at"
        );
        m["tool"]["verbs"]["simulate"]["subjects"] = json!({"zz a": {"at": "/zz"}});
        assert!(
            manifest::parse(&serde_yaml_ng::to_string(&m).unwrap()).is_err(),
            "{name}: an axis that is no key"
        );
    }
}

fn exit(stdout: Value) -> Exit {
    Exit {
        code: Some(0),
        stdout: serde_json::to_vec(&stdout).unwrap(),
        stderr: String::new(),
    }
}

#[test]
fn search_figures_adapter_reads_each_axis_and_fails_what_is_no_mapping() {
    let a: SimulateAdapter = serde_yaml_ng::from_str(&adapter_text()).unwrap();
    let answered = exit(json!({"whole": {"zz_a": 1},
        "by_lane": {"zz_s": {"zz_a": {"mean": 2}}, "zz_t": {"zz_a": 3, "zz_b": 0.5}}}));
    let Simulated::Values(values) = adapter::simulate(&a, &answered) else {
        panic!("{:?}", adapter::simulate(&a, &answered));
    };
    assert_eq!(values.kpis["zz_a"], Number::from(1));
    assert_eq!(values.figures["lane"]["zz_s"]["zz_a"], Number::from(2));
    assert_eq!(values.figures["lane"]["zz_t"]["zz_a"], Number::from(3));
    assert_eq!(
        values.figures["lane"]["zz_t"]["zz_b"],
        Number::from_f64(0.5).unwrap()
    );
    assert!(
        !values.figures.contains_key("dock"),
        "an axis the answer does not hold gives no figure"
    );

    let null = exit(json!({"whole": {}, "by_lane": null}));
    let Simulated::Values(values) = adapter::simulate(&a, &null) else {
        panic!("a null axis");
    };
    assert!(values.figures.is_empty());

    for (label, answer) in [
        (
            "an axis that is no mapping",
            json!({"whole": {}, "by_lane": [1]}),
        ),
        (
            "a subject that is no mapping",
            json!({"whole": {}, "by_lane": {"zz_s": 1}}),
        ),
        (
            "a figure that is no number",
            json!({"whole": {}, "by_lane": {"zz_s": {"zz_a": "zz"}}}),
        ),
    ] {
        match adapter::simulate(&a, &exit(answer)) {
            Simulated::Failed(why) => assert!(why.contains("lane"), "{label}: {why}"),
            other => panic!("{label}: {other:?}"),
        }
    }
}
