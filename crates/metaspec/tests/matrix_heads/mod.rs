//! The heads of a matrix table wrap (story:view-wrap-width, D271): on every committed static
//! page of the fixture packs that holds a matrix table, no rule of its CSS that reaches a head
//! (`th.head`: a column's or a row's part) keeps `white-space: nowrap`, so a table with long
//! part names narrows; the cells keep theirs. The committed pages equal a fresh render
//! (`render_of_a_trusted_fixture_pack_writes_the_committed_pages`), so this reads them.

use super::{files, packs, repo};

/// The rules of the `<style>` elements of `html`: (selectors, declarations).
fn rules(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for chunk in html.split("<style>").skip(1) {
        let css = chunk.split("</style>").next().unwrap_or_default();
        for rule in css.split('}') {
            if let Some((selectors, body)) = rule.split_once('{') {
                out.push((selectors.trim().to_string(), body.trim().to_string()));
            }
        }
    }
    out
}

/// Whether the selector of one compound list reaches a head cell `<th class="head ...">` of a
/// matrix: its last compound is `th` alone, `th.head` or `.head`.
fn reaches_head(selector: &str) -> bool {
    let last = selector
        .split([' ', '>', '+', '~'])
        .rfind(|s| !s.is_empty())
        .unwrap_or_default();
    selector.contains("matrix") && (last == "th" || last == "th.head" || last == ".head")
}

#[test]
fn matrix_heads_wrap_on_the_static_page() {
    let mut pages = 0;
    for pack in packs() {
        let pack = pack.file_name().unwrap().to_string_lossy().into_owned();
        let dir = repo().join(format!("fixtures/expected/{pack}/pages"));
        for rel in files(&dir) {
            let html = std::fs::read_to_string(dir.join(&rel)).unwrap();
            if !html.contains("<table class=\"matrix\">") {
                continue;
            }
            pages += 1;
            assert!(
                html.contains("<th scope=\"col\" class=\"head"),
                "{pack}/{rel}"
            );
            let css = rules(&html);
            let heads: Vec<&(String, String)> = css
                .iter()
                .filter(|(s, _)| s.split(',').any(reaches_head))
                .collect();
            assert!(!heads.is_empty(), "{pack}/{rel}: a rule of the heads");
            for (selectors, body) in heads {
                assert!(
                    !body.contains("nowrap"),
                    "{pack}/{rel}: {selectors} keeps nowrap: {body}"
                );
            }
            assert!(
                css.iter().any(
                    |(s, body)| s.split(',').any(|one| one.trim() == "table.matrix td")
                        && body.contains("white-space:nowrap")
                ),
                "{pack}/{rel}: the cells keep nowrap"
            );
        }
    }
    assert!(pages >= 2, "{pages} pages with a matrix table");
}
