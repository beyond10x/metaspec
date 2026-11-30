//! `text::fit` against the shared cases of `fixtures/text/fit.json` (D326): the docs site's port
//! (`web/ui/src/text.ts`) reads the same file, so a label is cut alike on the static page and on
//! the site. `METASPEC_BLESS=1` rewrites each case's `drawn` from this function.

use super::common::repo;
use metaspec_layout::text;
use serde_json::Value;

#[test]
fn text_fit_draws_each_shared_case_as_the_vector_file_says() {
    let path = repo().join("fixtures/text/fit.json");
    let raw = std::fs::read_to_string(&path).unwrap();
    let mut file: Value = serde_json::from_str(&raw).unwrap();
    let bless = std::env::var("METASPEC_BLESS").as_deref() == Ok("1");
    let cases = file["cases"].as_array_mut().unwrap();
    assert!(cases.len() >= 10, "{} cases", cases.len());
    let mut cut = 0;
    for c in cases.iter_mut() {
        let label = c["label"].as_str().unwrap().to_string();
        let room = c["room"].as_f64().unwrap();
        let size = c["size"].as_f64().unwrap();
        let bold = c["bold"].as_bool().unwrap();
        let got = text::fit(&label, room, size, bold);
        if got != label {
            cut += 1;
            assert!(
                got.ends_with('…') && label.starts_with(got.trim_end_matches('…')),
                "{label:?} in {room}: {got:?} is a beginning of the label and …"
            );
            assert!(
                text::width(&got, size, bold) <= room.max(text::width("…", size, bold)) + 0.01,
                "{label:?} in {room}: {got:?} fits"
            );
        }
        if bless {
            c["drawn"] = Value::String(got);
        } else {
            assert_eq!(
                c["drawn"].as_str().unwrap(),
                got,
                "{label:?} in {room} px at {size} px (METASPEC_BLESS=1 rewrites fixtures/text/fit.json)"
            );
        }
    }
    assert!(cut >= 5, "{cut} cases cut");
    if bless {
        let mut text = serde_json::to_string_pretty(&file).unwrap();
        text.push('\n');
        std::fs::write(&path, text).unwrap();
    }
}
