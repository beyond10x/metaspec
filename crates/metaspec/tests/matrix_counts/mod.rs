//! `cells: count` on the static page and the docs site (story:region-matrix-counts, D237): a
//! matrix view of each fixture pack, derived in scratch with `collapse: all`, `targets:
//! { in_degree: 1 }` and `cells: count`, draws in every cell its count and its shade, the
//! links inside a collapsed region in its diagonal cell, and says the total; the committed
//! pages of the views without `cells` stay as they are (the fixture goldens).

use super::{
    files, manifest_of, matrix_view, metaspec_with, packs, page_data, render_with, scratch,
    svg_of_view, trust_with,
};
use serde_json::{Value, json};
use std::ffi::OsString;

/// The sentence a counted matrix says of its total.
fn total_words(total: u64) -> String {
    if total == 1 {
        String::from("1 link in total")
    } else {
        format!("{total} links in total")
    }
}

#[test]
fn matrix_counts_page_and_docs_draw_counts_shades_and_the_total() {
    let mut drawn = 0;
    let mut diagonal = 0;
    let mut documented = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
        let (c, view) = matrix_view(&manifest).expect("a view of layout matrix");
        let k = manifest["documents"][c]["views"]
            .as_array()
            .unwrap()
            .iter()
            .position(|v| v["id"] == view["id"])
            .unwrap();
        // A part's field that names its region also makes a link to it (`refs`), so a collapsed
        // region holds links inside it: the fixture's documents link no two parts of one region.
        let inside = manifest["documents"][c]["contain"]["in"]
            .as_str()
            .map(String::from);
        if let Some(field) = &inside {
            assert!(manifest["documents"][c].get("refs").is_none(), "{name}");
            manifest["documents"][c]["refs"] = json!([{ "field": field }]);
        }
        let v = &mut manifest["documents"][c]["views"][k];
        v["collapse"] = json!("all");
        v["targets"] = json!({ "in_degree": 1 });
        v["cells"] = json!("count");
        let id = view["id"].as_str().unwrap().to_string();
        let title = view["title"].as_str().unwrap().to_string();

        let root = scratch(&format!("matrix-counts-{name}"));
        let changed = root.join(format!("{name}.yaml"));
        std::fs::write(&changed, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
        let state = root.join("state");
        let out = root.join("pages");
        assert_eq!(trust_with(&state, &dir, &changed).status.code(), Some(0));
        let run = render_with(&state, &dir, &changed, &out, &[]);
        assert_eq!(run.status.code(), Some(0), "{run:?}");

        let mut pages: Vec<(String, u64)> = Vec::new();
        for rel in files(&out).into_iter().filter(|f| f != "index.html") {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            let data = page_data(&html);
            let Some(scene) = data["scenes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["view"]["id"] == id.as_str())
            else {
                continue;
            };
            let m = &scene["matrix"];
            let cells = m["cells"].as_array().unwrap();
            let listed: u64 = m["links"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| l["count"].as_u64().unwrap_or(1))
                .sum();
            let counts: Vec<u64> = cells
                .iter()
                .map(|x| x["count"].as_u64().unwrap_or_else(|| panic!("{rel}: {x}")))
                .collect();
            let max = counts.iter().copied().max().unwrap_or(0);
            let total = m["total"]
                .as_u64()
                .unwrap_or_else(|| panic!("{rel}: the matrix has a total"));
            assert_eq!(total, counts.iter().sum::<u64>() + listed, "{rel}");
            let section = svg_of_view(&html, &id);
            assert!(
                section.contains(&total_words(total)),
                "{rel}: the page says the total"
            );
            let mut at = 0;
            for (x, &n) in cells.iter().zip(&counts) {
                assert_eq!(x["links"].as_array().unwrap().len() as u64, n, "{rel}: {x}");
                let shade = (4 * n).div_ceil(max);
                assert_eq!(x["shade"].as_u64(), Some(shade), "{rel}: {x}");
                // The cells in the page's order: the next one carries this shade and count.
                let td = format!("<td class=\"cell shade-{shade}");
                let from = at
                    + section[at..]
                        .find("<td class=\"cell")
                        .unwrap_or_else(|| panic!("{rel}: a cell for {x}"));
                let count = format!("<strong class=\"count\">{n}</strong>");
                assert!(
                    section[from..].starts_with(&td)
                        && section[from..from + section[from..].find("</td>").unwrap()]
                            .contains(&count),
                    "{rel}: the cell draws its shade {shade} and its count {n}"
                );
                at = from + td.len();
                if x["caller"] == x["target"] {
                    let field = inside.as_deref().expect("a region needs contain in");
                    let made = data["graph"]["links"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|l| l["added_by"] == field && l["to"] == x["caller"])
                        .count() as u64;
                    assert_eq!(n, made, "{rel}: the diagonal counts the links inside");
                    diagonal += 1;
                }
            }
            assert!(
                html.contains("td.shade-4{"),
                "{rel}: the page carries the CSS of the shades"
            );
            pages.push((rel, total));
            drawn += 1;
        }
        assert!(!pages.is_empty(), "{name}: a page draws the view");

        let site = root.join("site");
        let built = metaspec_with(
            &state,
            &[
                OsString::from("docs"),
                "build".into(),
                "--manifest".into(),
                changed.clone().into(),
                "--pack".into(),
                dir.clone().into(),
                "--out".into(),
                site.clone().into(),
            ],
        );
        assert_eq!(
            built.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        for (rel, total) in &pages {
            let mdx = site
                .join(&name)
                .join("docs")
                .join(rel.replace(".html", ".mdx"));
            let text =
                std::fs::read_to_string(&mdx).unwrap_or_else(|e| panic!("{}: {e}", mdx.display()));
            let heading = format!("## {title}\n");
            let from = text
                .find(&heading)
                .unwrap_or_else(|| panic!("{rel}: the docs page has the view"));
            let sentence = &text[from..from + text[from..].find("<GraphView").unwrap()];
            assert!(
                sentence.contains(&total_words(*total)) && sentence.contains("shaded"),
                "{rel}: the docs sentence says the counts and the total: {sentence}"
            );
            documented += 1;
        }
    }
    assert!(drawn >= 2, "{drawn} counted matrices drawn");
    assert_eq!(documented, drawn, "every counted matrix on the docs site");
    assert!(diagonal >= 1, "a diagonal cell of a collapsed region");
}

/// A page with a matrix without `cells` carries no CSS of the shades: the fixture pages draw
/// their matrices as before.
#[test]
fn matrix_counts_page_without_cells_has_no_shade_css() {
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let state = scratch(&format!("matrix-counts-plain-state-{name}"));
        let out = scratch(&format!("matrix-counts-plain-{name}"));
        let manifest = manifest_of(&dir);
        assert_eq!(trust_with(&state, &dir, &manifest).status.code(), Some(0));
        let run = render_with(&state, &dir, &manifest, &out, &[]);
        assert_eq!(run.status.code(), Some(0), "{run:?}");
        let mut matrices = 0;
        for rel in files(&out) {
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            assert!(!html.contains("shade-"), "{name}: {rel}");
            assert!(!html.contains("in total"), "{name}: {rel}");
            if html.contains("table.matrix") {
                matrices += 1;
            }
        }
        assert!(matrices >= 1, "{name}: a page with a matrix");
    }
}
