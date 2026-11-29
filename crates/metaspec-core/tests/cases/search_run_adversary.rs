//! Adversarial cases of the search run (`metaspec_core::search::run`), driven from the story's
//! own words: one seed on one document gives one result byte for byte; when the space fits the
//! budget the seed changes nothing; a tool run never runs past the time limit; the budget is the
//! number of scored candidates. Every run is on the marked document of a fixture pack
//! (`fixtures/expected/space/<pack>.json`) with a stub tool; no word of a pack is written here.

use super::common::{compiled, copy_dir, load_changed, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::search::result::{self, Edit, SearchResult};
use metaspec_core::search::run::{self, Options};
use metaspec_core::tool::{self, CheckState};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn space_of(name: &str) -> Value {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::from_str(&text).expect("the space golden is JSON")
}

/// The values of the one place other than its original, in range order.
fn other_values(space: &Value) -> Vec<Value> {
    let place = &space["places"][0];
    let original = &place["value"];
    place["range"]
        .as_array()
        .expect("a range")
        .iter()
        .filter(|v| *v != original)
        .cloned()
        .collect()
}

/// A fixture pack whose `tool.run` is `sh <script>`.
fn with_tool(dir: &Path, script: &Path) -> Pack {
    let script = script.to_string_lossy().into_owned();
    let (report, pack) = load_changed(dir, |m| {
        m.tool.as_mut().expect("a tool").run = vec![String::from("sh"), script];
    });
    assert!(report.valid, "{:?}", report.errors);
    pack.expect("the pack loads")
}

fn stub(file: &str) -> PathBuf {
    repo().join("fixtures/search").join(file)
}

fn pack_stub(name: &str) -> PathBuf {
    stub(&format!("stub-check-{name}.sh"))
}

fn slow_stub() -> PathBuf {
    let names: Vec<String> = std::fs::read_dir(repo().join("fixtures/search"))
        .expect("fixtures/search")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("stub-check-slow-") && n.ends_with(".sh"))
        .collect();
    assert_eq!(names.len(), 1, "one slow stub: {names:?}");
    stub(&names[0])
}

fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-run-adv-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

fn options(change: impl FnOnce(&mut Options)) -> Options {
    let mut o = Options::default();
    change(&mut o);
    o
}

fn searched(pack: &Pack, document: &str, state: &Path, o: &Options) -> (SearchResult, String) {
    let found = run::enumerate(pack, document, Some(state), o)
        .unwrap_or_else(|why| panic!("{document}: the search runs: {why}"));
    let text = result::write(&found).unwrap_or_else(|i| panic!("{document}: {i:?}"));
    (found, text)
}

fn set_value(edits: &[Edit]) -> Value {
    match edits {
        [Edit::SetField { value, .. }] => value.clone(),
        other => panic!("one set_field, not {other:?}"),
    }
}

/// The story: "one seed on one document gives one result byte for byte". A search stopped by
/// its time limit over the same slow stub, twice with the same seed, writes the same bytes.
#[test]
fn search_run_adv_a_time_limited_search_writes_the_same_bytes_twice() {
    let (name, dir) = packs().remove(0);
    let space = space_of(&name);
    let document = space["document"].as_str().unwrap();
    let pack = with_tool(&dir, &slow_stub());
    let state = trusted(&pack, "limit-bytes");
    let o = options(|o| o.time_limit_seconds = 1);
    let (first, a) = searched(&pack, document, &state, &o);
    let (second, b) = searched(&pack, document, &state, &o);
    assert_eq!(first.stop.reason, "deadline", "{name}: the limit is hit");
    let messages = |r: &SearchResult| -> Vec<Option<String>> {
        r.variants.iter().map(|v| v.score.message.clone()).collect()
    };
    assert!(
        a == b,
        "{name}: the same seed on the same document gives different bytes; messages {:?} vs {:?}",
        messages(&first),
        messages(&second)
    );
}

/// The story: "when the space fits, the seed changes nothing"; the result schema: `seed` is
/// "null for a search that draws none". Bounded enumeration of a space within the budget draws
/// nothing, so two seeds give the same bytes.
#[test]
fn search_run_adv_a_space_within_the_budget_gives_the_same_bytes_for_any_seed() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let pack = with_tool(&dir, &pack_stub(&name));
        let state = trusted(&pack, &format!("seeds-{name}"));
        let (_, seven) = searched(&pack, document, &state, &options(|o| o.seed = 7));
        let (_, eight) = searched(&pack, document, &state, &options(|o| o.seed = 8));
        assert!(
            seven == eight,
            "{name}: a space within the budget draws nothing, yet seed 7 and seed 8 differ"
        );
    }
}

/// The story refuses a search for four reasons only, and `--budget` bounds the work: a document
/// with many marked places is searched within its budget. Its space here is far wider than any
/// list of its points, so this case fails while the run lists and shuffles every point before
/// it scores the first one.
#[test]
fn search_run_adv_a_space_too_wide_to_list_is_still_searched_within_the_budget() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let place = &space["places"][0];
        let part = place["subject"]
            .as_str()
            .unwrap()
            .strip_prefix("part:")
            .expect("the place is on a part")
            .to_string();
        let path = place["path"].as_str().unwrap().to_string();
        let range = place["range"].as_array().unwrap();

        let copy = scratch(&format!("search-run-adv-wide-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let text = std::fs::read_to_string(copy.join(document)).unwrap();
        let mut doc: serde_yaml_ng::Value = serde_yaml_ng::from_str(&text).unwrap();
        let to_yaml = |v: &Value| serde_yaml_ng::to_value(v).unwrap();
        let mut template = doc["parts"][part.as_str()].clone();
        let mut marker = serde_yaml_ng::Mapping::new();
        marker.insert("value".into(), to_yaml(&range[0]));
        marker.insert(
            "vary".into(),
            serde_yaml_ng::Value::Sequence(vec![to_yaml(&range[0]), to_yaml(&range[1])]),
        );
        template[path.as_str()] = serde_yaml_ng::Value::Mapping(marker);
        let parts = doc["parts"].as_mapping_mut().expect("parts is a mapping");
        for n in 0..62 {
            parts.insert(format!("zz_p{n}").into(), template.clone());
        }
        let wide = Path::new(document).with_file_name("zz_wide.yaml");
        std::fs::write(copy.join(&wide), serde_yaml_ng::to_string(&doc).unwrap()).unwrap();

        let pack = with_tool(&dir, &pack_stub(&name));
        let copied = metaspec_core::load_with(&copy, pack.manifest.clone(), &compiled)
            .1
            .expect("the copy loads");
        let state = trusted(&copied, &format!("wide-state-{name}"));
        let wide = wide.to_string_lossy().into_owned();
        let found = run::enumerate(&copied, &wide, Some(&state), &options(|o| o.budget = 1))
            .unwrap_or_else(|why| panic!("{name}: a search of budget 1 is refused: {why}"));
        assert_eq!(found.variants.len(), 1, "{name}");
        assert_eq!(found.runs, 2, "{name}");
        assert_eq!(found.stop.reason, "budget", "{name}");
    }
}

/// The story: "A tool run never runs past the time limit" and "a tool run over its deadline is
/// killed with everything it started". A tool that answers and exits while a process it started
/// keeps its output open does not hold the search past a time limit of 1 second.
#[test]
fn search_run_adv_a_tool_whose_child_keeps_its_output_open_stops_at_the_time_limit() {
    let (name, dir) = packs().remove(0);
    let space = space_of(&name);
    let document = space["document"].as_str().unwrap();
    let scripts = scratch("search-run-adv-lingering");
    let script = scripts.join("zz_lingering.sh");
    std::fs::write(
        &script,
        format!(
            "sleep 2 &\nexec sh '{}' \"$@\"\n",
            pack_stub(&name).to_string_lossy()
        ),
    )
    .unwrap();
    let pack = with_tool(&dir, &script);
    let state = trusted(&pack, "lingering-state");
    let started = Instant::now();
    let (found, _) = searched(
        &pack,
        document,
        &state,
        &options(|o| o.time_limit_seconds = 1),
    );
    let took = started.elapsed();
    assert!(
        took < Duration::from_millis(1500),
        "{name}: a time limit of 1 s, the search took {took:?}; baseline {:?}, stop {}",
        found.baseline.score.state,
        found.stop.reason
    );
}

/// Mutant `candidates > budget` to `>=`: a budget equal to the candidates fits the space, so the
/// order is the odometer order whatever the seed, and the stop is `budget`.
#[test]
fn search_run_adv_a_budget_equal_to_the_candidates_keeps_the_odometer_order() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let pack = with_tool(&dir, &pack_stub(&name));
        let state = trusted(&pack, &format!("budget-equal-{name}"));
        let values = other_values(&space);
        let o = options(|o| {
            o.seed = 2;
            o.budget = values.len() as u64;
        });
        let (found, _) = searched(&pack, document, &state, &o);
        let got: Vec<Value> = found
            .variants
            .iter()
            .map(|v| set_value(&v.edits.edits))
            .collect();
        assert_eq!(got, values, "{name}: odometer order");
        assert_eq!(found.stop.reason, "budget", "{name}");
        assert_eq!(found.runs, values.len() as u64 + 1, "{name}");
    }
}

/// Mutant "any timed-out run sets the deadline": a run killed at its own `--deadline`, well
/// inside the time limit, is listed as `timed_out` and the search goes on to `exhausted`.
#[test]
fn search_run_adv_a_run_killed_at_its_own_deadline_does_not_stop_the_search() {
    let (name, dir) = packs().remove(0);
    let space = space_of(&name);
    let document = space["document"].as_str().unwrap();
    let pack = with_tool(&dir, &slow_stub());
    let state = trusted(&pack, "own-deadline");
    let (found, _) = searched(
        &pack,
        document,
        &state,
        &options(|o| o.deadline_seconds = 1),
    );
    let states: Vec<CheckState> = found.variants.iter().map(|v| v.score.state).collect();
    assert_eq!(
        states,
        vec![CheckState::Ran, CheckState::TimedOut],
        "{name}"
    );
    assert_eq!(found.stop.reason, "exhausted", "{name}");
    assert_eq!(found.runs, 3, "{name}");
}
