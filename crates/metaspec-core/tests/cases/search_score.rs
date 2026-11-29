//! The score of one document (`metaspec-score/1`): what the pack's tool answered to `check`,
//! read by the adapter, with each KPI value's direction and gate from the pack's KPI catalogue,
//! the catalogue's word mapped through the manifest's `kpis.directions`; and the verdict per KPI
//! of a candidate's score against a reference's (`search::score::compare`).
//!
//! The fixture packs run their stub tools. The known packs run no tool of their own: each
//! recorded case under `fixtures/answers/<pack>/<class>/` is replayed by
//! `scripts/replay-answers.sh`, set as `tool.run` of a copy of `packs/<pack>.yaml`, and its score
//! is compared with the committed `<case>.score.json`. No word of a pack is written here.

use super::common::{compiled, copy_dir, load_changed, load_pack, packs, repo, schema_errors};
use super::common::{manifest_of, scratch};
use metaspec_core::known;
use metaspec_core::manifest::{self, KpiDirections, Shape};
use metaspec_core::pack::{Pack, load_with};
use metaspec_core::search::score::{
    self, Direction, KpiScore, KpiVerdict, Score, Verdict, compare,
};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Trusts the pack's tool in a state directory of the test's own.
fn trusted(pack: &Pack, name: &str) -> PathBuf {
    let state = scratch(&format!("search-score-state-{name}"));
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    state
}

/// The paths of the documents of the `parts-links/1` classes of a loaded pack.
fn drawn(pack: &Pack) -> Vec<String> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(c, _)| c.shape == Shape::PartsLinks)
        .flat_map(|(_, d)| d.iter().map(|d| d.path.clone()))
        .collect()
}

/// The score as JSON, after it is checked against `schema/metaspec-score-1.schema.json` and its
/// findings against `schema/metaspec-findings-1.schema.json`.
fn valid_json(s: &Score, at: &str) -> Value {
    let value = serde_json::to_value(s).unwrap();
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &value),
        Vec::<String>::new(),
        "{at}: {value}"
    );
    if let Some(findings) = value.get("findings") {
        assert_eq!(
            schema_errors("metaspec-findings-1.schema.json", findings),
            Vec::<String>::new(),
            "{at}"
        );
    }
    value
}

/// The catalogue row of a KPI id.
fn row<'a>(pack: &'a Pack, id: &str) -> Option<&'a Value> {
    pack.kpis
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some(id))
}

/// The direction a catalogue word stands for under the given word lists.
fn mapped(higher: &[String], lower: &[String], word: Option<&str>) -> Direction {
    match word {
        Some(w) if higher.iter().any(|h| h == w) => Direction::Higher,
        Some(w) if lower.iter().any(|l| l == w) => Direction::Lower,
        _ => Direction::Unordered,
    }
}

#[test]
fn search_score_every_fixture_document_scores_by_the_schema() {
    let (mut valid, mut invalid) = (0, 0);
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let state = trusted(&pack, &name);
        let documents = drawn(&pack);
        assert!(!documents.is_empty(), "{name}");
        for document in &documents {
            let at = format!("{name} {document}");
            let s = score::score(&pack, document, Some(&state), tool::DEADLINE)
                .unwrap_or_else(|e| panic!("{at}: {e}"));
            let value = valid_json(&s, &at);
            assert_eq!(value["format"], score::FORMAT, "{at}");
            assert_eq!(value["pack"], pack.manifest.pack.as_str(), "{at}");
            assert_eq!(value["document"], document.as_str(), "{at}");
            assert_eq!(s.state, CheckState::Ran, "{at}: {:?}", s.message);

            // The same check as the pages run, with the graph of the document.
            let check = tool::check(&pack, document, None, Some(&state), tool::DEADLINE);
            let findings = s.findings.as_ref().unwrap();
            assert_eq!(s.valid, Some(findings.valid), "{at}");
            assert_eq!(
                s.gated,
                Some(findings.findings.iter().filter(|f| f.gate).count()),
                "{at}"
            );
            assert_eq!(
                findings.findings.len(),
                check.findings().len(),
                "{at}: the findings of the check"
            );
            let answered = findings.kpis.clone().unwrap_or_default();
            let kpis = s.kpis.as_ref().unwrap();
            let ids: Vec<&str> = kpis.iter().map(|k| k.id.as_str()).collect();
            let want: Vec<&str> = answered.keys().map(String::as_str).collect();
            assert_eq!(ids, want, "{at}: one entry per KPI value, in id order");
            for k in kpis {
                assert_eq!(Some(&k.value), answered.get(&k.id), "{at}");
                let gate = row(&pack, &k.id).and_then(|r| r.get("gate")) == Some(&json!(true));
                assert_eq!(k.gate, gate, "{at} {}: the gate of the row", k.id);
            }
            if findings.valid {
                valid += 1;
            } else {
                invalid += 1;
            }
        }
    }
    assert!(valid > 0 && invalid > 0, "a valid and an invalid document");
}

/// The fixture pack and document whose score holds KPI values of catalogue rows: its pack, the
/// document and the score.
fn scored_with_kpis(tag: &str) -> (Pack, String, Score) {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let state = trusted(&pack, &format!("{tag}-{name}"));
        for document in drawn(&pack) {
            let s = score::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
            let known = s
                .kpis
                .iter()
                .flatten()
                .filter(|k| row(&pack, &k.id).is_some())
                .count();
            if known > 0 {
                return (pack, document, s);
            }
        }
    }
    panic!("no fixture document scores a KPI of its catalogue");
}

#[test]
fn search_score_directions_come_from_the_catalogue_through_kpis_directions() {
    let (pack, document, s) = scored_with_kpis("directions");
    let directions = pack
        .manifest
        .kpis
        .as_ref()
        .and_then(|k| k.directions.clone())
        .expect("the fixture manifest declares kpis.directions");
    let mut seen = BTreeMap::new();
    for k in s.kpis.as_ref().unwrap() {
        let word = row(&pack, &k.id).and_then(|r| r.get("direction").and_then(Value::as_str));
        let want = mapped(&directions.higher, &directions.lower, word);
        assert_eq!(k.direction, want, "{document} {}", k.id);
        if row(&pack, &k.id).is_none() {
            assert_eq!(
                k.direction,
                Direction::Unordered,
                "{}: not in the catalogue",
                k.id
            );
            assert!(!k.gate, "{}: no row, no gate", k.id);
        }
        *seen.entry(format!("{:?}", k.direction)).or_insert(0) += 1;
    }
    assert!(
        seen.contains_key("Higher") && seen.contains_key("Lower"),
        "{document}: a KPI better when higher and one better when lower: {seen:?}"
    );
    assert!(
        seen.contains_key("Unordered"),
        "{document}: a KPI id the catalogue does not have: {seen:?}"
    );

    let dir = pack.root.clone();
    let rescore = |change: &dyn Fn(&mut manifest::Manifest)| {
        let changed = load_changed(&dir, |m| change(m)).1.expect("loads");
        let state = trusted(&changed, "directions-changed");
        score::score(&changed, &document, Some(&state), tool::DEADLINE).unwrap()
    };

    // The words swapped: every direction turns.
    let swapped = rescore(&|m| {
        let d = m.kpis.as_mut().unwrap().directions.as_mut().unwrap();
        std::mem::swap(&mut d.higher, &mut d.lower);
    });
    for (a, b) in s.kpis.iter().flatten().zip(swapped.kpis.iter().flatten()) {
        let want = match a.direction {
            Direction::Higher => Direction::Lower,
            Direction::Lower => Direction::Higher,
            Direction::Unordered => Direction::Unordered,
        };
        assert_eq!(b.direction, want, "{}: swapped words", a.id);
    }

    // Without kpis.directions the words are metaspec's own, which this catalogue does not write.
    let defaults = rescore(&|m| m.kpis.as_mut().unwrap().directions = None);
    let words = KpiDirections::default();
    for k in defaults.kpis.iter().flatten() {
        let word = row(&pack, &k.id).and_then(|r| r.get("direction").and_then(Value::as_str));
        assert_eq!(
            k.direction,
            mapped(&words.higher, &words.lower, word),
            "{}",
            k.id
        );
        assert_eq!(
            k.direction,
            Direction::Unordered,
            "{}: no default word",
            k.id
        );
    }
}

#[test]
fn search_score_default_words_are_those_of_the_catalogue_of_metaspec() {
    let words = KpiDirections::default();
    assert_eq!(words.higher, vec![String::from("higher_is_better")]);
    assert_eq!(words.lower, vec![String::from("lower_is_better")]);

    // A copy of the fixture pack whose catalogue writes metaspec's words, read without
    // kpis.directions: the same directions as the original read with its own words.
    let (pack, document, s) = scored_with_kpis("defaults");
    let directions = pack
        .manifest
        .kpis
        .as_ref()
        .unwrap()
        .directions
        .clone()
        .unwrap();
    let name = pack
        .root
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let copy = scratch("search-score-default-words").join(&name);
    copy_dir(&pack.root, &copy);
    let path = copy.join(pack.manifest.kpis.as_ref().unwrap().first());
    let mut catalogue: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for r in catalogue["kpis"].as_array_mut().unwrap() {
        let word = r.get("direction").and_then(Value::as_str).map(String::from);
        let new = match mapped(&directions.higher, &directions.lower, word.as_deref()) {
            Direction::Higher => "higher_is_better",
            Direction::Lower => "lower_is_better",
            Direction::Unordered => "zz_sideways",
        };
        r["direction"] = Value::from(new);
    }
    std::fs::write(&path, serde_yaml_ng::to_string(&catalogue).unwrap()).unwrap();
    let mut manifest = manifest::parse(&std::fs::read_to_string(manifest_of(&copy)).unwrap())
        .expect("the manifest");
    manifest.kpis.as_mut().unwrap().directions = None;
    let copied = load_with(&copy, manifest, &compiled).1.expect("loads");
    let state = trusted(&copied, "default-words");
    let again = score::score(&copied, &document, Some(&state), tool::DEADLINE).unwrap();
    let a: Vec<(String, Direction)> = s
        .kpis
        .iter()
        .flatten()
        .map(|k| (k.id.clone(), k.direction))
        .collect();
    let b: Vec<(String, Direction)> = again
        .kpis
        .iter()
        .flatten()
        .map(|k| (k.id.clone(), k.direction))
        .collect();
    assert_eq!(a, b);
}

#[test]
fn search_score_a_word_in_both_lists_refuses_the_manifest() {
    let (_, dir) = packs().remove(0);
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let mut value: Value = serde_yaml_ng::from_str(&text).unwrap();
    value["kpis"]["directions"] = json!({ "higher": ["zz_up", "zz_both"], "lower": ["zz_both"] });
    let errors = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap())
        .expect_err("a word in both lists");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code, "manifest_invalid");
    assert!(
        errors[0].message.contains("/kpis/directions") && errors[0].message.contains("zz_both"),
        "{}",
        errors[0].message
    );

    // Both lists are named; an unknown key is refused by the schema.
    for directions in [
        json!({ "higher": ["zz_up"] }),
        json!({ "higher": ["zz_up"], "lower": ["zz_down"], "zz_more": [] }),
        json!({ "higher": [""], "lower": ["zz_down"] }),
    ] {
        value["kpis"]["directions"] = directions.clone();
        let errors = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap())
            .expect_err("refused by the schema");
        assert!(
            errors.iter().all(|e| e.code == "manifest_invalid"),
            "{directions}: {errors:?}"
        );
    }

    value["kpis"]["directions"] = json!({ "higher": ["zz_up"], "lower": [] });
    let parsed = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap()).expect("valid");
    let d = parsed.kpis.unwrap().directions.unwrap();
    assert_eq!((d.higher, d.lower), (vec![String::from("zz_up")], vec![]));
}

#[test]
fn search_score_an_untrusted_pack_scores_its_check_state_only() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let document = drawn(&pack).remove(0);
        let state = scratch(&format!("search-score-untrusted-{name}"));
        let s = score::score(&pack, &document, Some(&state), tool::DEADLINE).unwrap();
        let value = valid_json(&s, &name);
        assert_eq!(s.state, CheckState::NotTrusted, "{name}");
        assert!(s.message.is_some(), "{name}");
        for key in ["valid", "gated", "findings", "kpis"] {
            assert!(value.get(key).is_none(), "{name}: {key} without a run");
        }
    }
}

#[test]
fn search_score_a_timed_out_and_a_failed_check_score_their_state() {
    let (name, dir) = packs().remove(0);
    let document = drawn(&load_pack(&dir).1.unwrap()).remove(0);
    for (run, want) in [
        (vec!["sh", "-c", "sleep 5"], CheckState::TimedOut),
        (vec!["sh", "-c", "echo zz_no_json"], CheckState::Failed),
    ] {
        let pack = load_changed(&dir, |m| {
            m.tool.as_mut().unwrap().run = run.iter().map(|s| s.to_string()).collect();
        })
        .1
        .unwrap();
        let state = trusted(&pack, &format!("{name}-{want:?}"));
        let s = score::score(
            &pack,
            &document,
            Some(&state),
            std::time::Duration::from_millis(300),
        )
        .unwrap();
        valid_json(&s, &name);
        assert_eq!(s.state, want, "{run:?}: {:?}", s.message);
    }
}

#[test]
fn search_score_a_document_must_be_a_file_inside_the_pack() {
    let (name, dir) = packs().remove(0);
    let pack = load_pack(&dir).1.unwrap();
    let state = trusted(&pack, &format!("inside-{name}"));
    let outside = scratch("search-score-outside");
    std::fs::write(outside.join("zz_away.yaml"), "zz: 1\n").unwrap();
    let link = scratch("search-score-link").join(&name);
    copy_dir(&dir, &link);
    std::os::unix::fs::symlink(outside.join("zz_away.yaml"), link.join("zz_link.yaml")).unwrap();
    let linked = load_with(
        &link,
        manifest::parse(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap(),
        &compiled,
    )
    .1
    .unwrap();
    let linked_state = trusted(&linked, &format!("inside-link-{name}"));
    let away = outside.join("zz_away.yaml").to_string_lossy().into_owned();
    for (pack, state, document) in [
        (&pack, &state, String::from("../zz_away.yaml")),
        (&pack, &state, away),
        (&pack, &state, String::from("zz_none.yaml")),
        (&pack, &state, String::new()),
        (&linked, &linked_state, String::from("zz_link.yaml")),
    ] {
        let refused = score::score(pack, &document, Some(state), tool::DEADLINE);
        assert!(refused.is_err(), "{document:?}: {refused:?}");
    }
    // A path inside the pack written with `./` is the same document.
    let document = drawn(&pack).remove(0);
    let s = score::score(
        &pack,
        &format!("./{document}"),
        Some(&state),
        tool::DEADLINE,
    )
    .unwrap();
    assert_eq!(s.document, document);
    assert_eq!(s.state, CheckState::Ran);
}

/// Every recorded case of a known pack: its pack, its class and its document.
fn recorded() -> Vec<(String, String, PathBuf)> {
    let mut cases = Vec::new();
    let root = repo().join("fixtures/answers");
    for pack in sorted(&root) {
        for class in sorted(&pack) {
            for file in sorted(&class) {
                if file.extension().is_some_and(|e| e == "yaml") {
                    cases.push((base(&pack), base(&class), file));
                }
            }
        }
    }
    cases
}

fn sorted(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries
}

fn base(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// A pack directory of the test with the recorded cases of one class of a known pack as its
/// documents, no block and an empty KPI catalogue (the catalogue of a known pack is not
/// committed here), loaded with a copy of `packs/<pack>.yaml` whose `tool.run` replays the
/// recorded answers.
fn replayed(pack: &str, class: &str) -> (Pack, String) {
    let text = known::manifest(pack).unwrap_or_else(|| panic!("{pack} is no known pack"));
    let mut value: Value = serde_yaml_ng::from_str(text).unwrap();
    let answers = repo().join("fixtures/answers").join(pack).join(class);
    value["tool"]["run"] = json!(["sh", repo().join("scripts/replay-answers.sh"), answers]);
    let manifest = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap()).expect("the copy");
    let spec = manifest
        .documents
        .iter()
        .find(|c| c.class == class)
        .unwrap_or_else(|| panic!("{pack}: no class {class}"));
    let glob = &spec.paths[0];
    let folder = glob.rsplit_once('/').map_or("", |(d, _)| d).to_string();
    let dir = scratch(&format!("search-score-replay-{pack}-{class}"));
    std::fs::create_dir_all(dir.join(&folder)).unwrap();
    for file in sorted(&answers) {
        if file.extension().is_some_and(|e| e == "yaml") {
            std::fs::copy(&file, dir.join(&folder).join(base(&file))).unwrap();
        }
    }
    std::fs::create_dir_all(dir.join(&manifest.blocks().path)).unwrap();
    for path in manifest.kpis.iter().flat_map(|k| k.path.iter()) {
        let catalogue = dir.join(path);
        std::fs::create_dir_all(catalogue.parent().unwrap()).unwrap();
        std::fs::write(&catalogue, "kpis: []\n").unwrap();
    }
    let no_blocks = |_: &Path| Ok(json!({ "domains": {} }));
    let (report, loaded) = load_with(&dir, manifest, &no_blocks);
    let loaded = loaded.unwrap_or_else(|| panic!("{pack}: {:?}", report.errors));
    (loaded, folder)
}

#[test]
fn search_score_recorded_answers_of_known_packs_score_as_committed() {
    let cases = recorded();
    assert!(!cases.is_empty(), "fixtures/answers holds a recorded case");
    let mut packs: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    for (pack, class, file) in &cases {
        let (loaded, folder) = replayed(pack, class);
        let state = trusted(&loaded, &format!("replay-{pack}-{class}"));
        let document = format!("{folder}/{}", base(file));
        let at = file.strip_prefix(repo()).unwrap().display().to_string();
        let s = score::score(&loaded, &document, Some(&state), tool::DEADLINE)
            .unwrap_or_else(|e| panic!("{at}: {e}"));
        let value = valid_json(&s, &at);
        assert_eq!(s.state, CheckState::Ran, "{at}: {:?}", s.message);

        // The findings are what the adapter reads from the recorded answer.
        let stem = file.file_stem().unwrap().to_string_lossy();
        let read: Value = serde_json::from_str(
            &std::fs::read_to_string(file.with_file_name(format!("{stem}.findings.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(value["findings"], read, "{at}");

        // The committed score of the case.
        let committed = file.with_file_name(format!("{stem}.score.json"));
        let want: Value = serde_json::from_str(
            &std::fs::read_to_string(&committed)
                .unwrap_or_else(|e| panic!("{}: {e}", committed.display())),
        )
        .unwrap();
        assert_eq!(value, want, "{at}: differs from {}", committed.display());

        let tally = packs.entry(pack.clone()).or_default();
        tally[if s.valid == Some(true) { 0 } else { 1 }] += 1;
        tally[2] += s.kpis.as_ref().unwrap().len();
        for k in s.kpis.as_ref().unwrap() {
            assert_eq!(k.direction, Direction::Unordered, "{at}: no catalogue here");
        }
    }
    for (pack, [valid, refused, kpis]) in packs {
        assert!(valid > 0, "{pack}: a recorded case the tool accepts");
        assert!(refused > 0, "{pack}: a recorded case the tool refuses");
        assert!(kpis > 0, "{pack}: a recorded KPI value");
    }
}

fn kpi(id: &str, value: f64, direction: Direction) -> KpiScore {
    KpiScore {
        id: id.to_string(),
        value: serde_json::Number::from_f64(value).unwrap(),
        direction,
        gate: false,
        source: None,
        per_part: None,
    }
}

fn ran(kpis: Vec<KpiScore>) -> Score {
    Score {
        format: score::FORMAT.to_string(),
        pack: String::from("zz_pack"),
        document: String::from("zz_doc.yaml"),
        state: CheckState::Ran,
        message: None,
        valid: Some(true),
        gated: Some(0),
        findings: Some(tool::Findings {
            format: tool::FINDINGS_FORMAT.to_string(),
            valid: true,
            findings: Vec::new(),
            counts: None,
            kpis: None,
        }),
        kpis: Some(kpis),
        figures: None,
        distance: None,
        verdicts: None,
        gate_failed: None,
        feasible: None,
    }
}

fn verdicts(v: &[KpiVerdict]) -> Vec<(&str, Verdict)> {
    v.iter().map(|k| (k.id.as_str(), k.verdict)).collect()
}

#[test]
fn search_score_compare_gives_one_verdict_per_kpi_in_its_direction() {
    use Direction::{Higher, Lower, Unordered};
    let reference = ran(vec![
        kpi("zz_a_up", 2.0, Higher),
        kpi("zz_b_up", 2.0, Higher),
        kpi("zz_c_up", 2.0, Higher),
        kpi("zz_d_down", 2.0, Lower),
        kpi("zz_e_down", 2.0, Lower),
        kpi("zz_f_down", 2.0, Lower),
        kpi("zz_g_none", 2.0, Unordered),
        kpi("zz_h_ref_only", 2.0, Higher),
        kpi("zz_j_turned", 2.0, Higher),
        kpi("zz_k_none_equal", 2.0, Unordered),
    ]);
    let candidate = ran(vec![
        kpi("zz_a_up", 3.0, Higher),
        kpi("zz_b_up", 1.0, Higher),
        kpi("zz_c_up", 2.0, Higher),
        kpi("zz_d_down", 1.0, Lower),
        kpi("zz_e_down", 3.0, Lower),
        kpi("zz_f_down", 2.0, Lower),
        kpi("zz_g_none", 9.0, Unordered),
        kpi("zz_i_cand_only", 2.0, Lower),
        kpi("zz_j_turned", 3.0, Lower),
        kpi("zz_k_none_equal", 2.0, Unordered),
    ]);
    let got = compare(&reference, &candidate);
    assert_eq!(
        verdicts(&got),
        vec![
            ("zz_a_up", Verdict::Better),
            ("zz_b_up", Verdict::Worse),
            ("zz_c_up", Verdict::Same),
            ("zz_d_down", Verdict::Better),
            ("zz_e_down", Verdict::Worse),
            ("zz_f_down", Verdict::Same),
            ("zz_g_none", Verdict::NotOrdered),
            ("zz_h_ref_only", Verdict::NotOrdered),
            ("zz_i_cand_only", Verdict::NotOrdered),
            ("zz_j_turned", Verdict::NotOrdered),
            ("zz_k_none_equal", Verdict::NotOrdered),
        ]
    );
    assert_eq!(
        serde_json::to_value(&got[6]).unwrap(),
        json!({ "id": "zz_g_none", "verdict": "not_ordered" })
    );
    // The reverse is the mirror.
    let back = compare(&candidate, &reference);
    let mirror = |v: Verdict| match v {
        Verdict::Better => Verdict::Worse,
        Verdict::Worse => Verdict::Better,
        other => other,
    };
    for (a, b) in got.iter().zip(&back) {
        assert_eq!(
            (a.id.as_str(), mirror(a.verdict)),
            (b.id.as_str(), b.verdict)
        );
    }
    // A score whose check did not run has no KPI value: nothing is ordered.
    let mut untrusted = ran(Vec::new());
    untrusted.state = CheckState::NotTrusted;
    untrusted.kpis = None;
    assert!(
        compare(&reference, &untrusted)
            .iter()
            .all(|k| k.verdict == Verdict::NotOrdered)
    );
    assert_eq!(compare(&untrusted, &untrusted), Vec::<KpiVerdict>::new());
}

#[test]
fn search_score_compare_reads_integers_and_fractions_alike() {
    let reference = ran(vec![KpiScore {
        id: String::from("zz_n"),
        value: serde_json::Number::from(1),
        direction: Direction::Higher,
        gate: true,
        source: None,
        per_part: None,
    }]);
    let candidate = ran(vec![kpi("zz_n", 1.5, Direction::Higher)]);
    assert_eq!(
        verdicts(&compare(&reference, &candidate)),
        vec![("zz_n", Verdict::Better)]
    );
    let same = ran(vec![kpi("zz_n", 1.0, Direction::Higher)]);
    assert_eq!(
        verdicts(&compare(&reference, &same)),
        vec![("zz_n", Verdict::Same)]
    );
}
