//! Adversarial cases of the simulate adapter (`tool.verbs.simulate`, `metaspec score --simulate`,
//! `metaspec search --simulate`). Each case asserts a sentence of the story or of the documents
//! the change wrote, and fails while the code does not do what that sentence says. Invented
//! literals are `zz_*`; no word of a pack is written here.

use super::common::repo;
use metaspec_core::adapter::{self, Exit, Simulated};
use metaspec_core::manifest::{self, SimulateAdapter};
use serde_json::{Number, Value, json};
use std::path::PathBuf;

/// `leaf` placed at the JSON pointer `pointer` of an otherwise empty answer: an object per
/// token, an array for a token that is an index.
fn nest(pointer: &str, leaf: Value) -> Value {
    let tokens: Vec<&str> = pointer.split('/').skip(1).collect();
    tokens
        .iter()
        .rev()
        .fold(leaf, |inner, token| match token.parse::<usize>() {
            Ok(n) => {
                let mut items = vec![Value::Null; n];
                items.push(inner);
                Value::Array(items)
            }
            Err(_) => {
                let key = token.replace("~1", "/").replace("~0", "~");
                let mut map = serde_json::Map::new();
                map.insert(key, inner);
                Value::Object(map)
            }
        })
}

fn exit(code: i32, stdout: Vec<u8>) -> Exit {
    Exit {
        code: Some(code),
        stdout,
        stderr: String::new(),
    }
}

/// The story, on the simulate adapter of the shipped pack manifest: "`exit` mapping 0 to
/// answered, 3 to refused and 1 and 2 to failed runs" (and CHANGELOG.md: "exit 0 answered, 3
/// refused, 1 and 2 failed"). The tool it names exits 1 for fixed arguments it cannot read and
/// prints its error answer on stdout then, at the pointer the adapter's `error` names. That run
/// is a failed run of the pack, not a refusal of the document.
#[test]
fn search_simulate_adv_a_shipped_simulate_adapter_fails_the_exits_it_maps_to_failed_runs() {
    let mut files: Vec<PathBuf> = std::fs::read_dir(repo().join("packs"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();
    let mut seen = 0;
    for file in files {
        let shown = file.file_name().unwrap().to_string_lossy().into_owned();
        let Ok(m) = manifest::parse(&std::fs::read_to_string(&file).unwrap()) else {
            continue;
        };
        let Some(sim) = m.tool.as_ref().and_then(|t| t.verbs.simulate.clone()) else {
            continue;
        };
        let Some(error) = sim.error.clone() else {
            continue;
        };
        seen += 1;
        let answer = nest(
            &sim.at,
            nest(&error, json!("zz_fixed_arguments_unreadable")),
        );
        for code in [1, 2].into_iter().filter(|c| !sim.exit_codes().contains(c)) {
            let got = adapter::simulate(&sim, &exit(code, serde_json::to_vec(&answer).unwrap()));
            assert!(
                matches!(got, Simulated::Failed(_)),
                "{shown}: exit {code} with an error answer {answer} is a failed run, got {got:?}"
            );
        }
    }
    assert!(
        seen > 0,
        "a shipped pack manifest declares a simulate adapter with error"
    );
}

/// The story's Scope: "`kpis: { at, value }` (`at`: pointer to a mapping from a KPI id to a
/// number or to an object; `value`: pointer inside an object entry to the number)". A number
/// entry is the number; only an object entry is read at `value`.
#[test]
fn search_simulate_adv_a_kpi_mapping_takes_a_plain_number_beside_an_object_entry() {
    let a: SimulateAdapter =
        serde_yaml_ng::from_str("kpis: { at: /zz_kpis, value: /zz_mean }\n").unwrap();
    let answer = json!({"zz_kpis": {"zz_plain": 1, "zz_object": {"zz_mean": 2}}});
    match adapter::simulate(&a, &exit(0, serde_json::to_vec(&answer).unwrap())) {
        Simulated::Values(v) => {
            assert_eq!(v.kpis.get("zz_plain"), Some(&Number::from(1)));
            assert_eq!(v.kpis.get("zz_object"), Some(&Number::from(2)));
        }
        other => panic!("a number entry beside an object entry: {other:?}"),
    }
}
