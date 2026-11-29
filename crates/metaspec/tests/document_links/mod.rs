//! Links to pages outside the pack (story:document-links, D327 to D330, D376, D377), on the
//! fixture packs as their manifests name them: the root `links` on the pack's index, each class's
//! `links` with `{document}` and `{path}` put in on each document page of the class and beside the
//! document in the index, on the static page and on the docs site alike, each with
//! `rel="noopener"` and its title escaped, a relative `href` prefixed for the page that draws it.
//! A fixture pack without `links` draws no such link. What each page must carry is written out
//! below, not derived from the code under test.

use super::{committed_site, files, manifest_of, packs, page_data, render_with, scratch};
use serde_json::{Value, json};

/// One link as `(title, href)`.
type L = (&'static str, &'static str);

const NOTES: L = ("Notes <b>draft</b>", "https://example.org/orchard/notes");
const SURVEY: L = ("Survey", "https://example.org/survey/hillside");
const CARD: L = ("Card", "https://example.org/cards/russet");

/// One static page that carries links: `(pack, page, in its header, in its index row, in its
/// data)`.
type StaticPage = (
    &'static str,
    &'static str,
    &'static [L],
    &'static [L],
    &'static [L],
);

/// The static pages of each fixture pack that carry links. `index.html` has no row and no data
/// of links. Every other page of every fixture pack carries none.
const STATIC: &[StaticPage] = &[
    (
        "orchard",
        "index.html",
        &[NOTES, ("Overview", "drawings/index.html")],
        &[],
        &[],
    ),
    (
        "orchard",
        "layout/hillside.html",
        &[
            (
                "Interim drawing",
                "../drawings/orchards/hillside/index.html",
            ),
            SURVEY,
        ],
        &[
            ("Interim drawing", "drawings/orchards/hillside/index.html"),
            SURVEY,
        ],
        &[
            ("Interim drawing", "drawings/orchards/hillside/index.html"),
            SURVEY,
        ],
    ),
];

/// The pages of the committed docs site that carry links, each with the links of each of its
/// `PageLinks` tags in order. Every other page carries none.
const SITE: &[(&str, &str, &[&[L]])] = &[
    (
        "orchard",
        "index",
        &[&[NOTES, ("Overview", "/orchard/drawings/index.html")]],
    ),
    (
        "orchard",
        "layout/index",
        &[&[
            (
                "Interim drawing",
                "/orchard/drawings/orchards/hillside/index.html",
            ),
            SURVEY,
        ]],
    ),
    (
        "orchard",
        "layout/hillside",
        &[&[
            (
                "Interim drawing",
                "/orchard/drawings/orchards/hillside/index.html",
            ),
            SURVEY,
        ]],
    ),
    ("orchard", "variety/index", &[&[CARD]]),
    ("orchard", "variety/russet", &[&[CARD]]),
];

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The anchor of one link on the static page.
fn anchor(l: &L) -> String {
    format!("<a href=\"{}\" rel=\"noopener\">{}</a>", esc(l.1), esc(l.0))
}

/// Every anchor with `rel="noopener"` in `html`, as written, in order.
fn anchors(html: &str) -> Vec<String> {
    html.split("<a href=\"")
        .skip(1)
        .filter(|p| {
            p.split_once('"')
                .is_some_and(|(_, r)| r.starts_with(" rel=\"noopener\">"))
        })
        .map(|p| format!("<a href=\"{}</a>", p.split("</a>").next().unwrap()))
        .collect()
}

fn as_json(links: &[L]) -> Value {
    Value::Array(
        links
            .iter()
            .map(|(t, h)| json!({ "title": t, "href": h }))
            .collect(),
    )
}

#[test]
fn the_static_pages_carry_the_root_and_class_links_with_the_document_put_in() {
    let mut met = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let root = scratch(&format!("document-links-static-{name}"));
        let out = root.join("pages");
        let run = render_with(&root.join("state"), &dir, &manifest_of(&dir), &out, &[]);
        assert_eq!(run.status.code(), Some(0), "{name}: {run:?}");
        let want = |page: &str| STATIC.iter().find(|w| w.0 == name && w.1 == page);
        let index = std::fs::read_to_string(out.join("index.html")).unwrap();
        let header = index.split("</header>").next().unwrap();
        let root_want: Vec<String> = want("index.html")
            .map(|w| w.2.iter().map(anchor).collect())
            .unwrap_or_default();
        assert_eq!(anchors(header), root_want, "{name}: the index's header");
        met += usize::from(want("index.html").is_some());
        assert!(
            !index.contains("Notes <b>"),
            "{name}: a title is drawn escaped"
        );
        for rel in files(&out) {
            if !rel.ends_with(".html") || rel == "index.html" {
                continue;
            }
            let html = std::fs::read_to_string(out.join(&rel)).unwrap();
            let Some(w) = want(&rel) else {
                assert!(!html.contains("rel=\"noopener\""), "{name} {rel}: no link");
                if !rel.contains("/focus/") && rel != "quality.html" {
                    let data = page_data(&html);
                    assert!(
                        data.get("links").is_none(),
                        "{name} {rel}: no links in the data"
                    );
                }
                continue;
            };
            met += 1;
            let head = html.split("</header>").next().unwrap();
            let on_page: Vec<String> = w.2.iter().map(anchor).collect();
            assert_eq!(anchors(head), on_page, "{name} {rel}: the header");
            let row = index
                .lines()
                .find(|l| l.contains(&format!("<a href=\"{}\">", esc(&rel))))
                .unwrap_or_else(|| panic!("{name}: the index row of {rel}"));
            let in_row: Vec<String> = w.3.iter().map(anchor).collect();
            assert_eq!(anchors(row), in_row, "{name} {rel}: the index row");
            assert_eq!(
                page_data(&html)["links"],
                as_json(w.4),
                "{name} {rel}: the links in the page's data"
            );
        }
    }
    assert_eq!(met, STATIC.len(), "every page written out above was drawn");
}

/// The data of the `PageLinks` tags of one page of the committed site, in their order.
fn page_links(page: &Value) -> Vec<Value> {
    let markdown = page["markdown"].as_str().unwrap();
    let mut out = Vec::new();
    for part in markdown.split("<PageLinks data={page.data[").skip(1) {
        let key: String = serde_json::from_str(part.split(']').next().unwrap()).unwrap();
        out.push(page["data"][&key]["links"].clone());
    }
    out
}

#[test]
fn the_docs_site_carries_the_root_and_class_links_with_the_document_put_in() {
    let site = committed_site();
    let mut met = 0;
    for dir in packs() {
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let pages = site.join(&name).join("pages");
        for rel in files(&pages) {
            let id = rel.trim_end_matches(".json");
            let page: Value =
                serde_json::from_str(&std::fs::read_to_string(pages.join(&rel)).unwrap()).unwrap();
            let want: Vec<Value> = match SITE.iter().find(|w| w.0 == name && w.1 == id) {
                Some(w) => {
                    met += 1;
                    w.2.iter().map(|l| as_json(l)).collect()
                }
                None => Vec::new(),
            };
            assert_eq!(page_links(&page), want, "{name} {id}");
        }
        let mdx = std::fs::read_to_string(site.join(&name).join("docs/index.mdx")).unwrap();
        assert!(
            !mdx.contains("Notes <b>"),
            "{name}: the title is data, not MDX"
        );
    }
    assert_eq!(met, SITE.len(), "every page written out above was built");
}
