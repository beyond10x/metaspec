//! Adversarial cases of the score of one document (`metaspec-score/1`) and of
//! `search::score::compare`: KPI values and catalogue rows at their edges, answers of the tool
//! that are no answer, symbolic links around the pack and the document, and the words of
//! `kpis.directions`. The tool is a stub that prints a fixed answer; the KPI catalogue is a file
//! of the test. No word of a pack is written here.

use super::common::{compiled, copy_dir, manifest_of, packs, schema_errors, scratch};
use metaspec_core::manifest::{self, Shape};
use metaspec_core::pack::{Pack, load_with};
use metaspec_core::search::score::{self, Direction, KpiScore, Score, Verdict, compare};
use metaspec_core::tool::{self, CheckState};
use serde_json::{Number, Value, json};
use std::path::PathBuf;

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

/// A copy of the first fixture pack whose tool prints `answer` (and a line on stderr) and exits
/// with `code`, read by an adapter of the test's own words, with the KPI catalogue `rows` and
/// `kpis.directions` `directions`.
struct Stubbed {
    pack: Pack,
    state: PathBuf,
    document: String,
    manifest: String,
    base: PathBuf,
}

fn stubbed(tag: &str, answer: &str, code: i32, rows: Value, directions: Value) -> Stubbed {
    let (name, dir) = packs().remove(0);
    let base = scratch(&format!("search-score-adversary-{tag}"));
    let copy = base.join(&name);
    copy_dir(&dir, &copy);
    let answer_file = base.join("zz_answer.json");
    std::fs::write(&answer_file, answer).unwrap();
    std::fs::write(
        copy.join("zz_catalogue.yaml"),
        serde_yaml_ng::to_string(&json!({ "kpis": rows })).unwrap(),
    )
    .unwrap();
    let mut value: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap();
    value["kpis"] = json!({ "path": "zz_catalogue.yaml", "directions": directions });
    let script = format!(
        "cat '{}'; echo zz_said_on_stderr >&2; exit {code}",
        answer_file.display()
    );
    value["tool"] = json!({
        "run": ["sh", "-c", script],
        "verbs": { "check": {
            "args": [],
            "exit": [0, 1],
            "error": "/zz_error",
            "valid": { "at": "/zz_ok" },
            "kpis": "/zz_kpis",
            "findings": [{
                "at": "/zz_list",
                "rule": "{/zz_rule}",
                "gate": { "at": "/zz_gate" },
                "message": "{/zz_says}",
                "subject": { "id": "{/zz_where}", "link_when_contains": "->", "unknown": "document" }
            }]
        }}
    });
    let text = serde_yaml_ng::to_string(&value).unwrap();
    let parsed = manifest::parse(&text).expect("the stubbed manifest");
    let (report, pack) = load_with(&copy, parsed, &compiled);
    let pack = pack.unwrap_or_else(|| panic!("{:?}", report.errors));
    let state = base.join("state");
    tool::trust(&state, &pack.root, pack.manifest.tool.as_ref().unwrap()).unwrap();
    let document = drawn(&pack).remove(0);
    Stubbed {
        pack,
        state,
        document,
        manifest: text,
        base,
    }
}

fn plain_rows() -> Value {
    json!([{ "id": "zz_up", "direction": "zz_higher", "gate": false }])
}

fn plain_words() -> Value {
    json!({ "higher": ["zz_higher"], "lower": ["zz_lower"] })
}

fn as_json(s: &Score) -> Value {
    serde_json::to_value(s).unwrap()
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

fn kpi(id: &str, value: Number, direction: Direction) -> KpiScore {
    KpiScore {
        id: id.to_string(),
        value,
        direction,
        gate: false,
        source: None,
        per_part: None,
    }
}

/// Two integers a tool answers exactly (serde_json keeps a u64 or i64 as it is) that one f64
/// cannot tell apart: the candidate is lower, so in direction higher it is worse.
#[test]
fn search_score_adversary_compare_tells_integers_apart_beyond_f64() {
    for (before, after) in [
        (
            Number::from(9_007_199_254_740_993_u64),
            Number::from(9_007_199_254_740_992_u64),
        ),
        (Number::from(u64::MAX), Number::from(u64::MAX - 1)),
        (
            Number::from(-9_007_199_254_740_992_i64),
            Number::from(-9_007_199_254_740_993_i64),
        ),
    ] {
        let reference = ran(vec![kpi("zz_big", before.clone(), Direction::Higher)]);
        let candidate = ran(vec![kpi("zz_big", after.clone(), Direction::Higher)]);
        let got = compare(&reference, &candidate);
        assert_eq!(
            got[0].verdict,
            Verdict::Worse,
            "{before} -> {after}: the candidate is lower in direction higher"
        );
    }
}

/// The tool answers a KPI value under the empty id: the findings schema takes it (any key of
/// `kpis`), so the check runs; the score must still follow its own schema.
#[test]
fn search_score_adversary_an_empty_kpi_id_still_scores_by_the_schema() {
    let s = stubbed(
        "empty-id",
        r#"{"zz_ok": true, "zz_list": [], "zz_kpis": {"": 1, "zz_up": 2}}"#,
        0,
        plain_rows(),
        plain_words(),
    );
    let got = score::score(&s.pack, &s.document, Some(&s.state), tool::DEADLINE).unwrap();
    assert_eq!(got.state, CheckState::Ran, "{:?}", got.message);
    let value = as_json(&got);
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &value),
        Vec::<String>::new(),
        "{value}"
    );
}

/// A finding on a part the document does not have is a finding of the document, as a page
/// shows it: the score checks with the graph of the document, not without one.
#[test]
fn search_score_adversary_a_finding_on_an_unknown_part_is_a_document_finding() {
    let s = stubbed(
        "unknown-part",
        r#"{"zz_ok": false, "zz_list": [{"zz_rule": "zz_r", "zz_gate": true, "zz_says": "zz_msg", "zz_where": "zz_nowhere"}], "zz_kpis": {}}"#,
        1,
        plain_rows(),
        plain_words(),
    );
    let got = score::score(&s.pack, &s.document, Some(&s.state), tool::DEADLINE).unwrap();
    assert_eq!(got.state, CheckState::Ran, "{:?}", got.message);
    let findings = got.findings.as_ref().unwrap();
    assert_eq!(findings.findings.len(), 1);
    assert_eq!(findings.findings[0].subject, "document");
    assert_eq!(findings.findings[0].message, "zz_nowhere: zz_msg");
    assert_eq!((got.valid, got.gated), (Some(false), Some(1)));
}

/// A word of whitespace alone is blank: it is refused like the empty word.
#[test]
fn search_score_adversary_a_blank_direction_word_is_refused() {
    let (_, dir) = packs().remove(0);
    let mut value: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(manifest_of(&dir)).unwrap()).unwrap();
    for directions in [
        json!({ "higher": [" "], "lower": ["zz_down"] }),
        json!({ "higher": ["zz_up"], "lower": ["\t"] }),
    ] {
        value["kpis"]["directions"] = directions.clone();
        let parsed = manifest::parse(&serde_yaml_ng::to_string(&value).unwrap());
        assert!(
            parsed.is_err(),
            "{directions}: a blank word is taken: {:?}",
            parsed.ok().and_then(|m| m.kpis).and_then(|k| k.directions)
        );
    }
}

/// The pack directory given as a link, a folder of the pack reached through a link inside it,
/// and a link to a folder outside it.
#[test]
fn search_score_adversary_symbolic_links_around_the_pack_and_the_document() {
    let s = stubbed(
        "links",
        r#"{"zz_ok": true, "zz_list": [], "zz_kpis": {"zz_up": 1}}"#,
        0,
        plain_rows(),
        plain_words(),
    );

    // The pack directory is a link: the same pack, the same document.
    let link = s.base.join("zz_pack_link");
    std::os::unix::fs::symlink(&s.pack.root, &link).unwrap();
    let (report, linked) = load_with(&link, manifest::parse(&s.manifest).unwrap(), &compiled);
    let linked = linked.unwrap_or_else(|| panic!("{:?}", report.errors));
    let got = score::score(&linked, &s.document, Some(&s.state), tool::DEADLINE).unwrap();
    assert_eq!(got.state, CheckState::Ran, "{:?}", got.message);
    assert_eq!(got.document, s.document);

    // A folder of the pack reached through a link inside the pack.
    let (folder, file) = s.document.rsplit_once('/').unwrap();
    std::os::unix::fs::symlink(s.pack.root.join(folder), s.pack.root.join("zz_alias")).unwrap();
    let got = score::score(
        &s.pack,
        &format!("zz_alias/{file}"),
        Some(&s.state),
        tool::DEADLINE,
    )
    .unwrap();
    assert_eq!(got.state, CheckState::Ran, "{:?}", got.message);
    assert_eq!(got.document, s.document);

    // A link inside the pack to a folder outside it.
    let outside = s.base.join("zz_outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("zz_away.yaml"), "zz: 1\n").unwrap();
    std::os::unix::fs::symlink(&outside, s.pack.root.join("zz_out")).unwrap();
    let refused = score::score(
        &s.pack,
        "zz_out/zz_away.yaml",
        Some(&s.state),
        tool::DEADLINE,
    );
    assert!(refused.is_err(), "{refused:?}");
}

/// KPI values at their edges keep their value, and catalogue rows without a usable direction
/// or gate give none and false; the tool writes on stderr and exits 1 (an answer).
#[test]
fn search_score_adversary_values_and_rows_at_their_edges() {
    let rows = json!([
        { "id": "zz_up", "direction": "zz_higher", "gate": true },
        { "id": "zz_down", "direction": "zz_lower", "gate": "true" },
        { "id": "zz_side", "direction": 7 },
        { "id": "zz_nulldir", "direction": null },
        { "id": "zz_unlisted", "direction": "zz_other", "gate": true }
    ]);
    let answer = r#"{"zz_ok": true, "zz_list": [{"zz_rule": "zz_r", "zz_gate": true, "zz_says": "zz_msg", "zz_where": ""}], "zz_kpis": {"zz_up": 18446744073709551615, "zz_down": -3, "zz_side": 1.5e300, "zz_nulldir": 0, "zz_unlisted": 2, "zz_orphan": 0.25}}"#;
    let s = stubbed("edges", answer, 1, rows, plain_words());
    let got = score::score(&s.pack, &s.document, Some(&s.state), tool::DEADLINE).unwrap();
    assert_eq!(got.state, CheckState::Ran, "{:?}", got.message);
    let value = as_json(&got);
    assert_eq!(
        schema_errors("metaspec-score-1.schema.json", &value),
        Vec::<String>::new(),
        "{value}"
    );
    // The tool's validity stands beside its gated finding.
    assert_eq!((got.valid, got.gated), (Some(true), Some(1)));
    let answered: Value = serde_json::from_str(answer).unwrap();
    let want = json!([
        { "id": "zz_down", "value": answered["zz_kpis"]["zz_down"], "direction": "lower", "gate": false },
        { "id": "zz_nulldir", "value": answered["zz_kpis"]["zz_nulldir"], "direction": "none", "gate": false },
        { "id": "zz_orphan", "value": answered["zz_kpis"]["zz_orphan"], "direction": "none", "gate": false },
        { "id": "zz_side", "value": answered["zz_kpis"]["zz_side"], "direction": "none", "gate": false },
        { "id": "zz_unlisted", "value": answered["zz_kpis"]["zz_unlisted"], "direction": "none", "gate": true },
        { "id": "zz_up", "value": answered["zz_kpis"]["zz_up"], "direction": "higher", "gate": true }
    ]);
    assert_eq!(value["kpis"], want);
}

/// Answers that are no answer: not JSON, JSON cut short, JSON with text after it, nothing, a
/// KPI value that is no number; and a refusal. Each scores its state with a message, by the
/// schema.
#[test]
fn search_score_adversary_answers_that_are_no_answer_score_their_state() {
    for (tag, answer, code, want) in [
        (
            "cut",
            r#"{"zz_ok": true, "zz_list": ["#,
            0,
            CheckState::Failed,
        ),
        (
            "trailing",
            r#"{"zz_ok": true, "zz_list": []} zz_more"#,
            0,
            CheckState::Failed,
        ),
        ("empty", "", 0, CheckState::Failed),
        ("text", "zz_not_json\n", 0, CheckState::Failed),
        (
            "string-value",
            r#"{"zz_ok": true, "zz_list": [], "zz_kpis": {"zz_up": "3"}}"#,
            0,
            CheckState::Failed,
        ),
        (
            "null-value",
            r#"{"zz_ok": true, "zz_list": [], "zz_kpis": {"zz_up": null}}"#,
            0,
            CheckState::Failed,
        ),
        (
            "exit-2",
            r#"{"zz_ok": true, "zz_list": []}"#,
            2,
            CheckState::Failed,
        ),
        (
            "refused",
            r#"{"zz_error": "zz_no"}"#,
            1,
            CheckState::Refused,
        ),
    ] {
        let s = stubbed(
            &format!("no-answer-{tag}"),
            answer,
            code,
            plain_rows(),
            plain_words(),
        );
        let got = score::score(&s.pack, &s.document, Some(&s.state), tool::DEADLINE).unwrap();
        assert_eq!(got.state, want, "{tag}: {:?}", got.message);
        let value = as_json(&got);
        assert_eq!(
            schema_errors("metaspec-score-1.schema.json", &value),
            Vec::<String>::new(),
            "{tag}: {value}"
        );
        assert!(
            got.message.as_deref().is_some_and(|m| !m.is_empty()),
            "{tag}"
        );
        if want == CheckState::Refused {
            assert_eq!(got.message.as_deref(), Some("zz_no"));
        }
    }
}
