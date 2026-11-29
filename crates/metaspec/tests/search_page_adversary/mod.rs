//! Adversarial cases of `metaspec docs build ... --result <FILE>`: a result whose own top-level
//! pack, document and digest are those of a document of the site while its scores are of another
//! document. No word of a pack is written here: the pack and the document come from the
//! hand-written result under `fixtures/expected/search/page/`.

use super::{docs, files, packs, repo, scratch, trusted_state};
use serde_json::Value;

/// The hand-written result with a better, a worse and a failed variant.
fn failed_fixture() -> Value {
    let dir = repo().join("fixtures/expected/search/page");
    let names: Vec<String> = files(&dir)
        .into_iter()
        .filter(|n| n.ends_with(".json") && !n.starts_with("stop-"))
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    serde_json::from_str(&std::fs::read_to_string(dir.join(&names[0])).unwrap()).unwrap()
}

#[test]
fn search_page_adv_a_result_whose_scores_are_of_another_document_is_refused() {
    let state = trusted_state("search-page-adv-scores");
    let at = scratch("search-page-adv-scores");
    let mut result = failed_fixture();
    // The scores of the baseline and of every variant name another document of the pack; the
    // result's own pack, document and digest are unchanged.
    result["baseline"]["score"]["document"] = Value::from("zz_dir/zz_other.yaml");
    for v in result["variants"].as_array_mut().unwrap() {
        v["score"]["document"] = Value::from("zz_dir/zz_other.yaml");
    }
    let file = at.join("zz_scores_elsewhere.json");
    std::fs::write(&file, serde_json::to_string_pretty(&result).unwrap()).unwrap();
    let out = at.join("out");
    let run = docs(
        &state,
        &packs(),
        &out,
        &["--result", file.to_str().unwrap()],
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(
        run.status.code(),
        Some(1),
        "a result whose scores are of another document is refused: {stderr}"
    );
    assert!(stderr.contains(&*file.to_string_lossy()), "{stderr}");
}
