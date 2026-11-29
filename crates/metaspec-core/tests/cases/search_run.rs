//! The search run (`metaspec_core::search::run`), the function `metaspec search` calls: bounded
//! enumeration of the marked values of a document, each candidate scored by one `check` run of
//! the pack's tool, written as `metaspec-result/1`; the stop reasons and their precedence; and
//! the random stream (`metaspec_core::search::rng`).
//!
//! Every run is on the marked document of a fixture pack (`fixtures/expected/space/<pack>.json`
//! names it and its places), with a copy of the fixture manifest whose `tool.run` is a stub of
//! `fixtures/search/`, trusted in a state directory of the test's own. No word of a pack is
//! written here; every value a test expects comes from those files.

use super::common::{compiled, copy_dir, load_changed, packs, repo, scratch};
use metaspec_core::Pack;
use metaspec_core::manifest::Shape;
use metaspec_core::search::result::{self, Edit, SearchResult};
use metaspec_core::search::rng::{self, Rng};
use metaspec_core::search::run::{self, Options, StopReason, stop_reason};
use metaspec_core::tool::{self, CheckState};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The marked document of a fixture pack and its space, `fixtures/expected/space/<name>.json`.
fn space_of(name: &str) -> Value {
    let path = repo().join(format!("fixtures/expected/space/{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::from_str(&text).expect("the space golden is JSON")
}

/// The values of the one place of a space other than its original, in range order: the value
/// of point 1, then of point 2.
fn other_values(space: &Value) -> Vec<Value> {
    let places = space["places"].as_array().expect("places");
    assert_eq!(places.len(), 1, "the marked document has one place");
    let original = &places[0]["value"];
    places[0]["range"]
        .as_array()
        .expect("a range")
        .iter()
        .filter(|v| *v != original)
        .cloned()
        .collect()
}

/// A fixture pack whose `tool.run` is the stub `fixtures/search/<stub>`, run by `sh`.
fn with_stub(dir: &Path, stub: &str) -> Pack {
    let stub = repo().join("fixtures/search").join(stub);
    let (report, pack) = load_changed(dir, |m| {
        m.tool.as_mut().expect("a tool").run =
            vec![String::from("sh"), stub.to_string_lossy().into_owned()];
    });
    assert!(report.valid, "{:?}", report.errors);
    pack.expect("the pack loads")
}

/// The stub of a fixture pack, `stub-check-<name>.sh`.
fn stub_of(name: &str) -> String {
    format!("stub-check-{name}.sh")
}

/// The one slow stub, `fixtures/search/stub-check-slow-*.sh`, which serves both packs.
fn slow_stub() -> String {
    let names: Vec<String> = std::fs::read_dir(repo().join("fixtures/search"))
        .expect("fixtures/search")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("stub-check-slow-") && n.ends_with(".sh"))
        .collect();
    assert_eq!(names.len(), 1, "one slow stub: {names:?}");
    names[0].clone()
}

/// A state directory of the test's own that trusts the pack's tool.
fn trusted(pack: &Pack, tag: &str) -> PathBuf {
    let state = scratch(&format!("search-run-{tag}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// The options of `metaspec search` without flags, changed by `change`.
fn options(change: impl FnOnce(&mut Options)) -> Options {
    let mut o = Options::default();
    change(&mut o);
    o
}

/// Runs the search and writes its result, which `result::write` validates first.
fn searched(
    pack: &Pack,
    document: &str,
    state: &Path,
    options: &Options,
) -> (SearchResult, String) {
    let found = run::enumerate(pack, document, Some(state), options)
        .unwrap_or_else(|why| panic!("{document}: the search runs: {why}"));
    let text = result::write(&found).unwrap_or_else(|i| panic!("{document}: {i:?}"));
    (found, text)
}

/// The scratch directory of the candidates is empty after a run.
fn no_candidates_left(state: &Path, at: &str) {
    let left: Vec<PathBuf> = std::fs::read_dir(state.join("search"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert!(left.is_empty(), "{at}: candidates left behind: {left:?}");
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
        "{} differs from the search (METASPEC_BLESS=1 rewrites it):\n{text}",
        path.display()
    );
}

/// The one `set_field` of a variant's edits: its subject, path and value.
fn set_field(edits: &[Edit]) -> (String, String, Value) {
    match edits {
        [
            Edit::SetField {
                subject,
                path,
                value,
            },
        ] => (subject.clone(), path.clone(), value.clone()),
        other => panic!("one set_field, not {other:?}"),
    }
}

#[test]
fn search_run_enumerates_every_point_and_writes_the_same_bytes_for_the_same_seed() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let place = &space["places"][0];
        let pack = with_stub(&dir, &stub_of(&name));
        let state = trusted(&pack, &format!("seed-7-{name}"));
        let before = std::fs::read(dir.join(document)).unwrap();
        let seven = options(|o| o.seed = 7);
        let (first, text) = searched(&pack, document, &state, &seven);
        let (_, again) = searched(&pack, document, &state, &seven);
        assert_eq!(
            std::fs::read(dir.join(document)).unwrap(),
            before,
            "{name}: the original document is not changed"
        );
        no_candidates_left(&state, &name);

        let values = other_values(&space);
        let candidates = space["size"].as_u64().unwrap() - 1;
        assert_eq!(values.len() as u64, candidates, "{name}");
        assert_eq!(
            first.variants.len() as u64,
            candidates,
            "{name}: one per point"
        );
        for (n, (variant, value)) in first.variants.iter().zip(&values).enumerate() {
            assert_eq!(variant.id, format!("v{}", n + 1), "{name}");
            assert_eq!(
                set_field(&variant.edits.edits),
                (
                    place["subject"].as_str().unwrap().to_string(),
                    place["path"].as_str().unwrap().to_string(),
                    value.clone()
                ),
                "{name}: v{} sets point {}",
                n + 1,
                n + 1
            );
            assert_eq!(variant.score.state, CheckState::Ran, "{name}: {variant:?}");
            assert_eq!(first.trace[n].eval, n as u64 + 1, "{name}");
            assert_eq!(first.trace[n].variant, variant.id, "{name}");
        }
        assert_eq!(first.baseline.score.state, CheckState::Ran, "{name}");
        assert_eq!(first.baseline.score.document, document, "{name}");
        assert_eq!(first.stop.reason, "exhausted", "{name}");
        assert_eq!(first.stop.evaluated, candidates, "{name}");
        assert_eq!(
            first.runs,
            candidates + 1,
            "{name}: the baseline and each point"
        );
        assert_eq!(
            first.seed, None,
            "{name}: a space within the budget draws nothing"
        );
        assert_eq!(
            (
                first.budget,
                first.deadline_seconds,
                first.time_limit_seconds
            ),
            (50, 30, Some(300)),
            "{name}: the defaults"
        );
        assert_eq!(text, again, "{name}: the same seed gives the same bytes");
        golden(
            &repo().join(format!("fixtures/expected/search/{name}.json")),
            &text,
        );
    }
}

#[test]
fn search_run_a_budget_below_the_space_scores_the_shuffled_points() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let pack = with_stub(&dir, &stub_of(&name));
        let state = trusted(&pack, &format!("budget-1-{name}"));
        let o = options(|o| {
            o.seed = 1;
            o.budget = 1;
        });
        let (found, _) = searched(&pack, document, &state, &o);
        assert_eq!(found.variants.len(), 1, "{name}: {:?}", found.variants);
        let (_, _, value) = set_field(&found.variants[0].edits.edits);
        assert_eq!(
            value,
            other_values(&space)[1],
            "{name}: the first output of seed 1 is odd, so v1 is point 2"
        );
        assert_eq!(found.runs, 2, "{name}");
        assert_eq!(found.stop.evaluated, 1, "{name}");
        assert_eq!(found.stop.reason, "budget", "{name}");
        assert_eq!((found.seed, found.budget), (Some(1), 1), "{name}");
    }
}

#[test]
fn search_run_a_time_limit_kills_the_slow_candidate_and_stops_on_deadline() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let pack = with_stub(&dir, &slow_stub());
        let state = trusted(&pack, &format!("time-limit-{name}"));
        let started = Instant::now();
        let (found, _) = searched(
            &pack,
            document,
            &state,
            &options(|o| o.time_limit_seconds = 1),
        );
        let took = started.elapsed();
        assert!(took < Duration::from_secs(5), "{name}: took {took:?}");
        no_candidates_left(&state, &name);
        let states: Vec<CheckState> = found.variants.iter().map(|v| v.score.state).collect();
        assert_eq!(
            states,
            vec![CheckState::Ran, CheckState::TimedOut],
            "{name}: the candidate at the top of its range is killed and listed"
        );
        let (_, _, value) = set_field(&found.variants[1].edits.edits);
        assert_eq!(value, other_values(&space)[1], "{name}");
        assert!(found.variants[1].score.verdicts.is_none(), "{name}");
        assert_eq!(
            found.variants[1].score.message.as_deref(),
            Some("the check was killed at the time limit of 1 s"),
            "{name}: a fixed message, never the fraction of time left"
        );
        assert_eq!(found.time_limit_seconds, Some(1), "{name}");
        assert_eq!(found.stop.reason, "deadline", "{name}");
        assert_eq!(found.stop.evaluated, 2, "{name}");
        assert_eq!(found.runs, 3, "{name}");
    }
}

#[test]
fn search_run_refuses_an_untrusted_pack_no_check_a_document_of_no_drawn_class_and_no_mark() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let o = Options::default();
        let pack = with_stub(&dir, &stub_of(&name));

        let untrusted = scratch(&format!("search-run-untrusted-{name}"));
        let why = run::enumerate(&pack, document, Some(&untrusted), &o).unwrap_err();
        assert!(why.contains("not trusted"), "{name}: {why}");
        assert!(run::enumerate(&pack, document, None, &o).is_err(), "{name}");

        let state = trusted(&pack, &format!("refused-{name}"));
        let mut no_check = pack.clone();
        no_check.manifest.tool.as_mut().unwrap().verbs.check = None;
        let why = run::enumerate(&no_check, document, Some(&state), &o).unwrap_err();
        assert!(why.contains("check"), "{name}: {why}");

        let record = pack
            .manifest
            .documents
            .iter()
            .zip(&pack.documents)
            .find(|(c, d)| c.shape != Shape::PartsLinks && !d.is_empty())
            .map(|(_, d)| d[0].path.clone())
            .expect("a document of a class that is not drawn");
        let why = run::enumerate(&pack, &record, Some(&state), &o).unwrap_err();
        assert!(why.contains("parts-links/1"), "{name}: {why}");
        let why = run::enumerate(&pack, "zz_missing.yaml", Some(&state), &o).unwrap_err();
        assert!(why.contains("parts-links/1"), "{name}: {why}");

        // A copy of the pack with one more document of the marked one's class, without marks.
        let copy = scratch(&format!("search-run-unmarked-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let plain = Path::new(document).with_file_name("zz_plain.yaml");
        std::fs::write(copy.join(&plain), "parts: {}\nlinks: []\n").unwrap();
        let manifest = pack.manifest.clone();
        let copied = metaspec_core::load_with(&copy, manifest, &compiled)
            .1
            .expect("the copy loads");
        let state = trusted(&copied, &format!("unmarked-state-{name}"));
        let plain = plain.to_string_lossy().into_owned();
        let why = run::enumerate(&copied, &plain, Some(&state), &o).unwrap_err();
        assert!(why.contains("marked"), "{name}: {why}");
    }
}

#[test]
fn search_run_refuses_a_space_whose_size_passes_u64() {
    for (name, dir) in packs() {
        let space = space_of(&name);
        let document = space["document"].as_str().unwrap();
        let place = &space["places"][0];
        let part = place["subject"]
            .as_str()
            .unwrap()
            .strip_prefix("part:")
            .expect("the place is on a part");
        let path = place["path"].as_str().unwrap();
        let range = place["range"].as_array().unwrap();
        // 64 more parts like the marked one, each with two values: 3 * 2^64 points.
        let copy = scratch(&format!("search-run-saturated-{name}")).join(&name);
        copy_dir(&dir, &copy);
        let text = std::fs::read_to_string(copy.join(document)).unwrap();
        let mut doc: Value = serde_yaml_ng::from_str(&text).unwrap();
        let mut template = doc["parts"][part].clone();
        template[path] = serde_json::json!({ "value": range[0], "vary": [range[0], range[1]] });
        let parts = doc["parts"].as_object_mut().expect("parts is a mapping");
        for n in 0..64 {
            parts.insert(format!("zz_p{n}"), template.clone());
        }
        let wide = Path::new(document).with_file_name("zz_saturated.yaml");
        std::fs::write(copy.join(&wide), serde_yaml_ng::to_string(&doc).unwrap()).unwrap();
        let pack = with_stub(&dir, &stub_of(&name));
        let copied = metaspec_core::load_with(&copy, pack.manifest.clone(), &compiled)
            .1
            .expect("the copy loads");
        let state = trusted(&copied, &format!("saturated-state-{name}"));
        let wide = wide.to_string_lossy().into_owned();
        let why = run::enumerate(&copied, &wide, Some(&state), &Options::default()).unwrap_err();
        assert!(why.contains("points"), "{name}: {why}");
    }
}

#[test]
fn search_run_stop_reason_follows_the_precedence() {
    assert_eq!(
        stop_reason(true, 1, 50, true, 5),
        Some(StopReason::Deadline)
    );
    assert_eq!(
        stop_reason(false, 50, 50, true, 0),
        Some(StopReason::Budget),
        "the budget equals the candidates"
    );
    assert_eq!(
        stop_reason(false, 3, 50, false, 9),
        Some(StopReason::NoBetterNeighbour)
    );
    assert_eq!(
        stop_reason(false, 3, 50, false, 0),
        Some(StopReason::Exhausted)
    );
    assert_eq!(stop_reason(false, 3, 50, true, 9), None);
}

#[test]
fn search_run_stop_reason_words_are_the_enum_of_the_result_schema() {
    let text =
        std::fs::read_to_string(repo().join("schema/metaspec-result-1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let words: Vec<String> = schema["properties"]["stop"]["properties"]["reason"]["enum"]
        .as_array()
        .expect("the enum of stop.reason")
        .iter()
        .map(|w| w.as_str().unwrap().to_string())
        .collect();
    let reasons = [
        (StopReason::Deadline, "deadline"),
        (StopReason::Budget, "budget"),
        (StopReason::NoBetterNeighbour, "no_better_neighbour"),
        (StopReason::Exhausted, "exhausted"),
    ];
    let mut serialised = BTreeSet::new();
    for (reason, word) in reasons {
        let value = serde_json::to_value(reason).unwrap();
        assert_eq!(value, Value::from(word), "{reason:?}");
        assert!(words.iter().any(|w| w == word), "{word} is in the schema");
        assert_eq!(reason.word(), word, "{reason:?}");
        serialised.insert(word.to_string());
    }
    let schema_set: BTreeSet<String> = words.into_iter().collect();
    assert_eq!(
        serialised, schema_set,
        "the four reasons are the whole enum"
    );
}

#[test]
fn search_run_the_stream_is_splitmix64_and_sample_is_a_partial_fisher_yates_from_the_front() {
    let mut one = Rng::new(1);
    assert_eq!(
        [one.next_u64(), one.next_u64(), one.next_u64()],
        [
            10451216379200822465,
            13757245211066428519,
            17911839290282890590
        ]
    );
    assert_eq!(
        rng::sample(&mut Rng::new(1), 2, 1),
        vec![2],
        "an odd first output gives j = 1: point 2"
    );

    // The sample against the whole list: for k from 0, j = k + r mod (n - k), swap k and j,
    // take item k; item i is point i + 1. One stream serves two samples in a row.
    let dense = |rng: &mut Rng, n: u64, k: u64| -> Vec<u64> {
        let mut list: Vec<u64> = (1..=n).collect();
        for i in 0..k {
            let j = i + rng.next_u64() % (n - i);
            list.swap(i as usize, j as usize);
        }
        list.truncate(k as usize);
        list
    };
    let mut a = Rng::new(9);
    let got = (rng::sample(&mut a, 10, 4), rng::sample(&mut a, 7, 7));
    let mut b = Rng::new(9);
    let want = (dense(&mut b, 10, 4), dense(&mut b, 7, 7));
    assert_eq!(got, want);
    assert_eq!(a.next_u64(), b.next_u64(), "both drew 11 outputs");

    // A space too wide to list is sampled in the memory of its sample.
    let n = u64::MAX - 1;
    let wide = rng::sample(&mut Rng::new(3), n, 3);
    assert_eq!(wide.len(), 3);
    assert!(wide.iter().all(|p| (1..=n).contains(p)), "{wide:?}");
    let distinct: BTreeSet<u64> = wide.iter().copied().collect();
    assert_eq!(distinct.len(), 3, "{wide:?}");
}
