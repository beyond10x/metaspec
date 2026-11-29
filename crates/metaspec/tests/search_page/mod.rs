//! `metaspec docs build ... --result <FILE>`: the hand-written results under
//! `fixtures/expected/search/page/` given to the docs build of both trusted fixture packs. The
//! page of the result's document draws it in the section "Run"; a result for another pack or
//! another document, an invalid result and a result whose digest differs from the document as
//! read are refused with exit 1, naming the file. No word of a pack is written here: the pack,
//! the document and the places come from the fixture files.

use super::{docs, files, packs, repo, schema, scratch, trusted_state};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn page_fixture(name: &str) -> PathBuf {
    repo().join(format!("fixtures/expected/search/page/{name}.json"))
}

/// Every hand-written result, by its file name without `.json`, sorted.
fn page_fixtures() -> Vec<String> {
    let mut names: Vec<String> = files(&repo().join("fixtures/expected/search/page"))
        .into_iter()
        .filter_map(|f| f.strip_suffix(".json").map(String::from))
        .collect();
    names.sort();
    names
}

/// The hand-written result with a better, a worse and a failed variant: the one result of
/// `fixtures/expected/search/page/` that is no `stop-<reason>` result.
fn failed_fixture() -> PathBuf {
    let names: Vec<String> = page_fixtures()
        .into_iter()
        .filter(|n| !n.starts_with("stop-"))
        .collect();
    assert_eq!(
        names.len(),
        1,
        "one result besides the stop results: {names:?}"
    );
    page_fixture(&names[0])
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A change of a valid result that the build refuses.
type Change = fn(&mut Value);

/// The page data, `metaspec-page/1`, of the document page whose source is `document`.
fn document_page(out: &Path, pack: &str, document: &str) -> Value {
    let pages = out.join(pack).join("pages");
    let found: Vec<Value> = files(&pages)
        .into_iter()
        .map(|rel| read_json(&pages.join(rel)))
        .filter(|p| p["kind"] == "document" && p["front_matter"]["source"] == document)
        .collect();
    assert_eq!(found.len(), 1, "one page of {pack} {document}");
    found.into_iter().next().unwrap()
}

#[test]
fn search_page_fixtures_are_valid_results_with_one_variant_per_stop_reason() {
    let mut reasons = Vec::new();
    let names = page_fixtures();
    assert_eq!(names.len(), 5, "{names:?}");
    for name in &names {
        let result = read_json(&page_fixture(name));
        assert_eq!(
            schema("metaspec-result-1.schema.json", &result),
            Vec::<String>::new(),
            "{name}"
        );
        let mut scores = vec![&result["baseline"]["score"]];
        scores.extend(
            result["variants"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| &v["score"]),
        );
        for score in scores {
            assert_eq!(
                schema("metaspec-score-1.schema.json", score),
                Vec::<String>::new(),
                "{name}"
            );
        }
        if let Some(reason) = name.strip_prefix("stop-") {
            assert_eq!(result["variants"].as_array().unwrap().len(), 1, "{name}");
            assert_eq!(result["stop"]["reason"], reason.replace('-', "_"), "{name}");
            reasons.push(reason.replace('-', "_"));
        }
    }
    let schema_text = std::fs::read_to_string(repo().join("schema/metaspec-result-1.schema.json"));
    let schema_value: Value = serde_json::from_str(&schema_text.unwrap()).unwrap();
    let mut listed: Vec<String> =
        schema_value["properties"]["stop"]["properties"]["reason"]["enum"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap().to_string())
            .collect();
    listed.sort();
    reasons.sort();
    assert_eq!(reasons, listed, "one fixture per stop reason of the schema");
}

#[test]
fn search_page_docs_build_with_a_result_draws_it_on_the_page_of_its_document() {
    let fixture = failed_fixture();
    let result = read_json(&fixture);
    let pack = result["pack"].as_str().unwrap();
    let document = result["document"].as_str().unwrap();
    let state = trusted_state("search-page");
    let out = scratch("search-page-site");
    let run = docs(
        &state,
        &packs(),
        &out,
        &["--result", fixture.to_str().unwrap()],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );

    let page = document_page(&out, pack, document);
    let markdown = page["markdown"].as_str().unwrap();
    assert!(markdown.contains("## Run\n"), "{markdown}");
    assert!(
        markdown.contains("<ResultSections data={page.data[\"result\"]}"),
        "{markdown}"
    );
    assert!(
        page["components"]
            .as_array()
            .unwrap()
            .contains(&Value::from("ResultSections"))
    );
    let data = &page["data"]["result"];
    // The result as given: the variants, their edits, scores and verdicts, and the stop reason.
    assert_eq!(
        data["result"], result,
        "the page carries the result as given"
    );
    let variants = data["result"]["variants"].as_array().unwrap();
    let verdicts: Vec<&str> = variants
        .iter()
        .filter_map(|v| v["score"]["verdicts"].as_object())
        .flat_map(|v| v.values().filter_map(Value::as_str))
        .collect();
    assert!(verdicts.contains(&"better") && verdicts.contains(&"worse"));
    let failed: Vec<&Value> = variants
        .iter()
        .filter(|v| v["score"]["state"] == "failed")
        .collect();
    assert_eq!(failed.len(), 1, "one failed variant");
    for key in ["kpis", "valid", "gated", "verdicts"] {
        assert!(
            failed[0]["score"].get(key).is_none(),
            "the failed variant has no {key}"
        );
    }
    assert_eq!(data["result"]["stop"], result["stop"]);

    // The unit of each KPI the result names, from the catalogue row.
    let units = data["units"].as_object().unwrap();
    for k in result["baseline"]["score"]["kpis"].as_array().unwrap() {
        let id = k["id"].as_str().unwrap();
        assert!(
            units
                .get(id)
                .and_then(Value::as_str)
                .is_some_and(|u| !u.is_empty()),
            "a unit of {id}"
        );
    }

    // The value as written of each place an edit names, from the document.
    let space = read_json(&repo().join(format!("fixtures/expected/space/{pack}.json")));
    let written = data["written"].as_array().unwrap();
    let mut named = 0;
    for v in variants {
        for e in v["edits"]["edits"].as_array().unwrap() {
            let place = space["places"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["subject"] == e["subject"] && p["path"] == e["path"])
                .unwrap();
            let entry = written
                .iter()
                .find(|w| w["subject"] == e["subject"] && w["path"] == e["path"])
                .unwrap_or_else(|| panic!("{e} is written on the page"));
            assert_eq!(entry["value"], place["value"], "{e}");
            named += 1;
        }
    }
    assert!(named > 2, "the result names its edits");

    // A document of the site without a result has no result on its page.
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let pages = out.join(&name).join("pages");
        for rel in files(&pages) {
            let other = read_json(&pages.join(&rel));
            if other["front_matter"]["source"] == document && name == pack {
                continue;
            }
            let none = other["data"].get("result").is_none_or(|r| r.is_null());
            assert!(none, "{name} {rel} has no result");
        }
    }
}

#[test]
fn search_page_docs_build_refuses_a_result_of_another_pack_or_document_an_invalid_one_and_a_digest_that_differs()
 {
    let state = trusted_state("search-page-refusals");
    let at = scratch("search-page-refusals");
    let given = read_json(&failed_fixture());
    let cases: [(&str, Change); 4] = [
        ("another-pack", |r| r["pack"] = Value::from("zz_elsewhere")),
        ("another-document", |r| {
            r["document"] = Value::from("zz_nowhere/zz_none.yaml")
        }),
        ("invalid", |r| {
            r.as_object_mut().unwrap().remove("stop");
        }),
        ("digest", |r| {
            r["digest"] = Value::from(format!("sha256:{}", "0".repeat(64)))
        }),
    ];
    for (name, change) in cases {
        let mut result = given.clone();
        change(&mut result);
        let file = at.join(format!("zz_{name}.json"));
        std::fs::write(&file, serde_json::to_string_pretty(&result).unwrap()).unwrap();
        let out = at.join(format!("out-{name}"));
        let run = docs(
            &state,
            &packs(),
            &out,
            &["--result", file.to_str().unwrap()],
        );
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert_eq!(run.status.code(), Some(1), "{name}: {stderr}");
        assert!(
            stderr.contains(&*file.to_string_lossy()),
            "{name}: the refusal names the file: {stderr}"
        );
        assert!(files(&out).is_empty(), "{name}: nothing written");
    }

    // Two results for one document: the second is refused, naming it.
    let first = failed_fixture();
    let second = page_fixture("stop-budget");
    let out = at.join("out-twice");
    let run = docs(
        &state,
        &packs(),
        &out,
        &[
            "--result",
            first.to_str().unwrap(),
            "--result",
            second.to_str().unwrap(),
        ],
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(1), "twice: {stderr}");
    assert!(
        stderr.contains(&*second.to_string_lossy()),
        "twice: {stderr}"
    );
}
