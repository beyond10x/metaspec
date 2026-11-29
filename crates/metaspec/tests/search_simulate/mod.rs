//! `metaspec score --simulate` and `metaspec search --simulate`: the built binary on the marked
//! document of a fixture pack, with a copy of its manifest whose `tool` is the stubs of
//! `fixtures/search/` (`tool.run` is `sh`; the check adapter's arguments start with
//! `stub-check-<pack>.sh`; the simulate adapter is `fixtures/search/simulate-<pack>.yaml` with
//! `stub-simulate-<pack>.sh` before its arguments), trusted in a state directory of the test's
//! own. What a test expects of a KPI value it reads from the stub's own answer. No word of a pack
//! is written here.

use super::{copy, manifest_of, metaspec_with, packs, repo, schema, scratch, trust_with};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Output;

fn name_of(dir: &Path) -> String {
    dir.file_name().unwrap().to_string_lossy().into_owned()
}

fn stub(file: &str) -> String {
    repo()
        .join("fixtures/search")
        .join(file)
        .to_string_lossy()
        .into_owned()
}

/// The simulate adapter of the pack's stub, `fixtures/search/simulate-<name>.yaml`.
fn adapter_of(name: &str) -> Value {
    let text =
        std::fs::read_to_string(repo().join(format!("fixtures/search/simulate-{name}.yaml")))
            .unwrap();
    serde_yaml_ng::from_str(&text).unwrap()
}

/// A copy of the fixture manifest whose tool is the stubs, written under `at`.
fn stub_manifest(dir: &Path, at: &Path) -> PathBuf {
    let name = name_of(dir);
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    manifest["tool"]["run"] = json!(["sh"]);
    let check = &mut manifest["tool"]["verbs"]["check"];
    let mut args = vec![json!(stub(&format!("stub-check-{name}.sh")))];
    args.extend(check["args"].as_array().cloned().unwrap_or_default());
    check["args"] = json!(args);
    let mut simulate = adapter_of(&name);
    let mut args = vec![json!(stub(&format!("stub-simulate-{name}.sh")))];
    args.extend(simulate["args"].as_array().cloned().unwrap_or_default());
    simulate["args"] = json!(args);
    manifest["tool"]["verbs"]["simulate"] = simulate;
    let path = at.join(format!("{name}.yaml"));
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    path
}

/// The marked document of a fixture pack, as `fixtures/expected/space/<name>.json` names it.
fn marked(dir: &Path) -> String {
    let name = name_of(dir);
    let text = std::fs::read_to_string(repo().join(format!("fixtures/expected/space/{name}.json")))
        .unwrap();
    let space: Value = serde_json::from_str(&text).unwrap();
    space["document"].as_str().unwrap().to_string()
}

/// The KPI values the simulate stub answers for the document, through its adapter's pointers.
fn stub_values(dir: &Path, document: &str) -> BTreeMap<String, Value> {
    let name = name_of(dir);
    let adapter = adapter_of(&name);
    let mut args: Vec<String> = adapter["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a.as_str().unwrap().to_string())
        .collect();
    args.push(document.to_string());
    let out = std::process::Command::new("sh")
        .arg(stub(&format!("stub-simulate-{name}.sh")))
        .args(&args)
        .current_dir(dir)
        .output()
        .unwrap();
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    let at = adapter["at"].as_str().unwrap_or("");
    let kpis = answer
        .pointer(at)
        .and_then(|r| r.pointer(adapter["kpis"]["at"].as_str().unwrap()))
        .and_then(Value::as_object)
        .unwrap();
    let value = adapter["kpis"]["value"].as_str().unwrap_or("");
    kpis.iter()
        .map(|(id, entry)| (id.clone(), entry.pointer(value).unwrap().clone()))
        .collect()
}

fn run(state: &Path, verb: &str, manifest: &Path, dir: &Path, doc: &str, extra: &[&str]) -> Output {
    let mut args: Vec<OsString> = vec![
        verb.into(),
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        doc.into(),
    ];
    args.extend(extra.iter().map(OsString::from));
    metaspec_with(state, &args)
}

fn json_of(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

/// Each KPI value the stub answers is a KPI of the score with that value and source `simulate`.
fn simulated(score: &Value, want: &BTreeMap<String, Value>, at: &str) {
    let kpis = score["kpis"]
        .as_array()
        .unwrap_or_else(|| panic!("{at}: {score}"));
    for (id, value) in want {
        let k = kpis
            .iter()
            .find(|k| k["id"] == id.as_str())
            .unwrap_or_else(|| panic!("{at}: no KPI {id}"));
        assert_eq!(&k["value"], value, "{at}: {id}");
        assert_eq!(k["source"], "simulate", "{at}: {id}");
    }
}

#[test]
fn search_simulate_cli_score_json_prints_the_simulated_values_with_source_simulate() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-simulate-score-{name}"));
        let state = at.join("state");
        let manifest = stub_manifest(&dir, &at);
        assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
        let document = marked(&dir);
        let out = run(
            &state,
            "score",
            &manifest,
            &dir,
            &document,
            &["--simulate", "--json"],
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let score = json_of(&out);
        assert_eq!(
            schema("metaspec-score-1.schema.json", &score),
            Vec::<String>::new(),
            "{name}"
        );
        assert_eq!(score["state"], "ran", "{name}");
        let want = stub_values(&dir, &document);
        assert!(!want.is_empty(), "{name}");
        simulated(&score, &want, &name);

        let plain = run(&state, "score", &manifest, &dir, &document, &["--json"]);
        assert_eq!(plain.status.code(), Some(0), "{name}");
        let plain = json_of(&plain);
        assert!(
            plain["kpis"]
                .as_array()
                .unwrap()
                .iter()
                .all(|k| k.get("source").is_none()),
            "{name}: without --simulate no source"
        );
    }
}

#[test]
fn search_simulate_cli_search_writes_a_valid_result_with_a_check_and_a_simulate_run_per_document() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-simulate-search-{name}"));
        let state = at.join("state");
        let manifest = stub_manifest(&dir, &at);
        assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
        let document = marked(&dir);
        let out = at.join("result.json");
        let ran = run(
            &state,
            "search",
            &manifest,
            &dir,
            &document,
            &["--simulate", "--out", out.to_str().unwrap()],
        );
        assert_eq!(
            ran.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        let result: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
        assert_eq!(
            schema("metaspec-result-1.schema.json", &result),
            Vec::<String>::new(),
            "{name}"
        );
        let variants = result["variants"].as_array().unwrap();
        assert!(!variants.is_empty(), "{name}");
        assert_eq!(
            result["runs"],
            2 * (variants.len() + 1),
            "{name}: twice the scored documents"
        );
        let baseline = &result["baseline"]["score"];
        assert_eq!(
            schema("metaspec-score-1.schema.json", baseline),
            Vec::<String>::new(),
            "{name}"
        );
        simulated(baseline, &stub_values(&dir, &document), &name);
        for v in variants {
            let score = &v["score"];
            assert_eq!(
                schema("metaspec-score-1.schema.json", score),
                Vec::<String>::new(),
                "{name} {}",
                v["id"]
            );
            assert_eq!(score["state"], "ran", "{name} {}", v["id"]);
            assert!(
                score["kpis"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|k| k["source"] == "simulate"),
                "{name} {}: simulated values",
                v["id"]
            );
        }
    }
}

#[test]
fn search_simulate_cli_refuses_the_flag_for_a_manifest_without_simulate_with_1() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-simulate-refused-{name}"));
        let state = at.join("state");
        let manifest = manifest_of(&dir);
        assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
        let document = marked(&dir);
        for verb in ["score", "search"] {
            let out = run(&state, verb, &manifest, &dir, &document, &["--simulate"]);
            assert_eq!(
                out.status.code(),
                Some(1),
                "{name} {verb}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("simulate"),
                "{name} {verb}"
            );
            assert!(out.stdout.is_empty(), "{name} {verb}");
        }
    }
}

/// The first KPI id of the fixture pack's catalogue (`kpis.path` of its manifest).
fn first_kpi(dir: &Path) -> String {
    let text = std::fs::read_to_string(manifest_of(dir)).unwrap();
    let manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let path = dir.join(manifest["kpis"]["path"].as_str().unwrap());
    let catalogue: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    catalogue["kpis"][0]["id"].as_str().unwrap().to_string()
}

#[test]
fn search_simulate_cli_score_text_prints_one_line_per_figure() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-simulate-figures-{name}"));
        let state = at.join("state");
        let manifest = stub_manifest(&dir, &at);
        let text = std::fs::read_to_string(&manifest).unwrap();
        let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
        let adapter = repo().join("fixtures/search/simulate-figures.yaml");
        let mut simulate: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(adapter).unwrap()).unwrap();
        simulate["args"] = json!([stub("stub-simulate-figures.sh"), first_kpi(&dir)]);
        m["tool"]["verbs"]["simulate"] = simulate;
        std::fs::write(&manifest, serde_yaml_ng::to_string(&m).unwrap()).unwrap();
        assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
        let document = marked(&dir);

        let json = run(
            &state,
            "score",
            &manifest,
            &dir,
            &document,
            &["--simulate", "--json"],
        );
        assert_eq!(json.status.code(), Some(0), "{name}");
        let score = json_of(&json);
        let figures = score["figures"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: {score}"));
        assert!(!figures.is_empty(), "{name}");
        let want: Vec<String> = figures
            .iter()
            .map(|f| {
                let s = |k: &str| f[k].as_str().unwrap().to_string();
                let mut line = format!(
                    "figure {} of {} {} {} {}",
                    s("id"),
                    s("axis"),
                    s("subject"),
                    f["value"],
                    s("direction")
                );
                if f["gate"] == json!(true) {
                    line.push_str(" gate");
                }
                line
            })
            .collect();

        let out = run(&state, "score", &manifest, &dir, &document, &["--simulate"]);
        assert_eq!(out.status.code(), Some(0), "{name}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let got: Vec<String> = stdout
            .lines()
            .filter(|l| l.starts_with("figure "))
            .map(String::from)
            .collect();
        assert_eq!(got, want, "{name}: {stdout}");
    }
}

// --- a reference (tool.verbs.compare) ---

/// The path of the reference inside a copy of a pack.
const SHEET: &str = "zz-measured/sheet.txt";

/// A copy of the fixture pack under `at`, with a reference sheet of the compare stub
/// (`fixtures/search/stub-compare-distance.sh`): the first KPI the simulate stub answers for the
/// marked document, measured as simulated, and an id it does not answer; and a stub manifest
/// whose compare adapter is `fixtures/search/compare-distance.yaml` with the stub before its
/// arguments.
fn with_reference(dir: &Path, at: &Path) -> (PathBuf, PathBuf) {
    let name = name_of(dir);
    let copied = at.join("pack").join(&name);
    copy(dir, &copied);
    let document = marked(dir);
    let (id, value) = stub_values(dir, &document).into_iter().next().unwrap();
    let sheet = format!("whole - {id} {value} zz-unit\nwhole - zz_not_answered 1 zz-unit\n");
    std::fs::create_dir_all(copied.join("zz-measured")).unwrap();
    std::fs::write(copied.join(SHEET), sheet).unwrap();
    let manifest = stub_manifest(dir, at);
    let text = std::fs::read_to_string(&manifest).unwrap();
    let mut m: Value = serde_yaml_ng::from_str(&text).unwrap();
    let mut compare: Value = serde_yaml_ng::from_str(
        &std::fs::read_to_string(repo().join("fixtures/search/compare-distance.yaml")).unwrap(),
    )
    .unwrap();
    let mut args = vec![json!(stub("stub-compare-distance.sh"))];
    args.extend(compare["args"].as_array().cloned().unwrap_or_default());
    compare["args"] = json!(args);
    m["tool"]["verbs"]["compare"] = compare;
    std::fs::write(&manifest, serde_yaml_ng::to_string(&m).unwrap()).unwrap();
    (copied, manifest)
}

#[test]
fn search_reference_cli_score_prints_the_distance_of_each_figure_as_json_and_as_text() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-reference-score-{name}"));
        let state = at.join("state");
        let (pack, manifest) = with_reference(&dir, &at);
        assert_eq!(trust_with(&state, &pack, &manifest).status.code(), Some(0));
        let document = marked(&dir);
        let flags = ["--simulate", "--reference", SHEET];
        let out = run(
            &state,
            "score",
            &manifest,
            &pack,
            &document,
            &[&flags[..], &["--json"]].concat(),
        );
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let score = json_of(&out);
        assert_eq!(
            schema("metaspec-score-1.schema.json", &score),
            Vec::<String>::new(),
            "{name}"
        );
        let (id, _) = stub_values(&dir, &document).into_iter().next().unwrap();
        assert_eq!(
            score["distance"],
            json!([
                {"group": "whole", "id": id, "measured": score["distance"][0]["measured"],
                 "simulated": score["distance"][0]["measured"], "difference": 0, "distance": 0,
                 "unit": "zz-unit", "verdict": "near"},
                {"group": "whole", "id": "zz_not_answered", "verdict": "unknown",
                 "reason": "the answer holds no zz_not_answered"}
            ]),
            "{name}"
        );
        let text = run(&state, "score", &manifest, &pack, &document, &flags);
        assert_eq!(text.status.code(), Some(0), "{name}");
        let stdout = String::from_utf8_lossy(&text.stdout);
        let got: Vec<&str> = stdout
            .lines()
            .filter(|l| l.starts_with("distance "))
            .collect();
        assert_eq!(
            got,
            vec![
                format!("distance whole {id} 0 near"),
                String::from(
                    "distance whole zz_not_answered not comparable unknown: the answer holds no zz_not_answered"
                ),
            ],
            "{name}: {stdout}"
        );
    }
}

#[test]
fn search_reference_cli_search_writes_the_distance_of_every_candidate_with_a_compare_run_each() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-reference-search-{name}"));
        let state = at.join("state");
        let (pack, manifest) = with_reference(&dir, &at);
        assert_eq!(trust_with(&state, &pack, &manifest).status.code(), Some(0));
        let document = marked(&dir);
        let out = at.join("result.json");
        let ran = run(
            &state,
            "search",
            &manifest,
            &pack,
            &document,
            &[
                "--simulate",
                "--reference",
                SHEET,
                "--out",
                out.to_str().unwrap(),
            ],
        );
        assert_eq!(
            ran.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&ran.stderr)
        );
        let result: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
        assert_eq!(
            schema("metaspec-result-1.schema.json", &result),
            Vec::<String>::new(),
            "{name}"
        );
        let variants = result["variants"].as_array().unwrap();
        assert!(!variants.is_empty(), "{name}");
        assert_eq!(
            result["runs"],
            3 * (variants.len() + 1),
            "{name}: a check, a simulate and a compare run per scored document"
        );
        for score in std::iter::once(&result["baseline"]["score"])
            .chain(variants.iter().map(|v| &v["score"]))
        {
            assert_eq!(
                schema("metaspec-score-1.schema.json", score),
                Vec::<String>::new(),
                "{name}"
            );
            assert_eq!(
                score["distance"].as_array().map(Vec::len),
                Some(2),
                "{name}: {score}"
            );
        }
    }
}

/// A case of a refused `--reference`: what it is, the state directory, the manifest, the flags and
/// the exit of `score` and of `search`.
type Refusal<'a> = (&'a str, &'a Path, &'a Path, Vec<&'a str>, i32, i32);

#[test]
fn search_reference_cli_refuses_the_flag_without_simulate_a_compare_adapter_or_a_file_inside() {
    for dir in packs() {
        let name = name_of(&dir);
        let at = scratch(&format!("search-reference-refused-{name}"));
        let state = at.join("state");
        let (pack, manifest) = with_reference(&dir, &at);
        assert_eq!(trust_with(&state, &pack, &manifest).status.code(), Some(0));
        let document = marked(&dir);
        let plain = at.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        let without = stub_manifest(&dir, &plain);
        let plain_state = at.join("plain-state");
        assert_eq!(
            trust_with(&plain_state, &pack, &without).status.code(),
            Some(0)
        );
        let cases: [Refusal; 3] = [
            (
                "without --simulate",
                &state,
                &manifest,
                vec!["--reference", SHEET],
                2,
                2,
            ),
            (
                "without compare",
                &plain_state,
                &without,
                vec!["--simulate", "--reference", SHEET],
                1,
                1,
            ),
            (
                "outside the pack",
                &state,
                &manifest,
                vec!["--simulate", "--reference", "../zz.txt"],
                2,
                1,
            ),
        ];
        for (what, state, manifest, flags, score_code, search_code) in cases {
            for (verb, code) in [("score", score_code), ("search", search_code)] {
                let out = run(state, verb, manifest, &pack, &document, &flags);
                assert_eq!(
                    out.status.code(),
                    Some(code),
                    "{name} {verb} {what}: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
                assert!(out.stdout.is_empty(), "{name} {verb} {what}");
            }
        }
    }
}
