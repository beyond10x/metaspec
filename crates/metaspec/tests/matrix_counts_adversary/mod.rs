//! Adversary cases of `cells: count` on pages (story:region-matrix-counts, D236, D237): a
//! document whose first view is a counted matrix draws its focus pages counted too (design,
//! "Decided: matrix counts": "a focus page's view of a document whose first view has it count
//! the same"), each with a total of the links of its neighbourhood and the CSS of the shades.

use super::{files, manifest_of, packs, page_data, render_with, scratch, trust_with};
use serde_json::{Value, json};

#[test]
fn matrix_counts_adv_focus_pages_of_a_counted_first_view_count() {
    let dir = packs()
        .into_iter()
        .find(|p| p.file_name().unwrap() == "harbor")
        .expect("the harbor fixture pack");
    let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    let class = manifest["documents"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| {
            c["views"]
                .as_array()
                .is_some_and(|v| v.iter().any(|x| x["layout"] == "matrix"))
        })
        .expect("a class with a matrix view");
    let class_name = class["class"].as_str().unwrap().to_string();
    let views = class["views"].as_array_mut().unwrap();
    let at = views.iter().position(|v| v["layout"] == "matrix").unwrap();
    let mut matrix = views.remove(at);
    matrix["targets"] = json!({ "in_degree": 1 });
    matrix["collapse"] = json!("all");
    matrix["cells"] = json!("count");
    views.insert(0, matrix);

    let root = scratch("matrix-counts-adv-focus");
    let changed = root.join("harbor.yaml");
    std::fs::write(&changed, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let state = root.join("state");
    let out = root.join("pages");
    assert_eq!(trust_with(&state, &dir, &changed).status.code(), Some(0));
    let run = render_with(&state, &dir, &changed, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");

    let mut checked = 0;
    for f in files(&out)
        .into_iter()
        .filter(|f| f.starts_with(&format!("{class_name}/")) && f.contains("/focus/"))
    {
        let html = std::fs::read_to_string(out.join(&f)).unwrap();
        let data = page_data(&html);
        let m = &data["scenes"][0]["matrix"];
        assert!(m.is_object(), "{f}: a matrix");
        let links = data["graph"]["links"].as_array().unwrap().len() as u64;
        assert_eq!(
            m["total"].as_u64(),
            Some(links),
            "{f}: the focus page's matrix totals the links of the neighbourhood"
        );
        for cell in m["cells"].as_array().unwrap() {
            let n = cell["links"].as_array().unwrap().len() as u64;
            assert_eq!(cell["count"].as_u64(), Some(n), "{f}: {cell}");
            assert!(cell["shade"].as_u64().is_some(), "{f}: {cell}");
        }
        assert!(
            html.contains("td.shade-4{"),
            "{f}: the focus page carries the CSS of the shades"
        );
        checked += 1;
    }
    assert!(checked >= 10, "{checked} focus pages");
}
