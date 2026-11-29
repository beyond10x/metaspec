//! Links to pages outside the pack (story:document-links, D327 to D330, D376, D377): `links` at
//! the root of a manifest and on a document class, each `{title, href}`. In a class's `href`,
//! `{document}` stands for the document's id as its page path names it (given by the caller) and
//! `{path}` for its path inside the pack without `.yaml`, each path segment URL-encoded and `/`
//! kept. An `href` is an absolute `http://` or `https://` URL or a relative path; anything else
//! refuses the pack, naming the key. A relative `href` that starts with none of `/`, `#`, `?` is
//! relative to the output root and is prefixed for the page that draws it.

use super::common::{codes, load_changed, packs, schema_errors};
use metaspec_core::links::{self, Link};
use metaspec_core::manifest::parse;
use serde_json::Value;

fn link(title: &str, href: &str) -> Link {
    Link {
        title: title.to_string(),
        href: href.to_string(),
    }
}

#[test]
fn document_and_path_are_put_in_with_each_segment_encoded() {
    assert_eq!(
        links::put_in(
            "https://example.org/see/{document}",
            "cluster-a/env-1.yaml",
            "env-1"
        ),
        "https://example.org/see/env-1"
    );
    assert_eq!(
        links::put_in("{path}/index.html", "cluster-a/env-1.yaml", "env-1"),
        "cluster-a/env-1/index.html"
    );
    assert_eq!(
        links::put_in("{path}.html#{document}", "top.yaml", "top"),
        "top.html#top"
    );
    // `{document}` is the id the page names, not the file name (D377): `index.yaml` is drawn on
    // `index-2`, `v1.2.yaml` on `v1-2`.
    assert_eq!(
        links::put_in("x/{document}/{path}", "d/index.yaml", "index-2"),
        "x/index-2/d/index"
    );
    assert_eq!(
        links::put_in("x/{document}", "d/v1.2.yaml", "v1-2"),
        "x/v1-2"
    );
    // Every character but the unreserved ones is encoded in a segment; `/` between segments stays.
    assert_eq!(
        links::put_in("x/{path}?d={document}", "a b/c:d#e?f%g.yaml", "c:d"),
        "x/a%20b/c%3Ad%23e%3Ff%25g?d=c%3Ad"
    );
    assert_eq!(
        links::put_in("x/{path}", "dir/caf\u{e9}~_-.v1.yaml", "x"),
        "x/dir/caf%C3%A9~_-.v1"
    );
    // Only `.yaml` is cut; another extension stays a part of the path.
    assert_eq!(
        links::put_in("x/{path}", "d/note.json", "note"),
        "x/d/note.json"
    );
    // An href without a placeholder is the href.
    assert_eq!(
        links::put_in("https://example.org/a", "d/x.yaml", "x"),
        "https://example.org/a"
    );
}

#[test]
fn a_class_link_is_put_in_for_each_document_and_keeps_its_title() {
    let class = [
        link("Drawing <b>", "drawings/{path}/index.html"),
        link("Elsewhere", "https://example.org/{document}"),
    ];
    assert_eq!(
        links::of_document(&class, "cluster-a/env-1.yaml", "env-1"),
        vec![
            link("Drawing <b>", "drawings/cluster-a/env-1/index.html"),
            link("Elsewhere", "https://example.org/env-1"),
        ]
    );
}

#[test]
fn a_relative_href_is_drawn_from_the_output_root_and_every_other_href_as_written() {
    // D376: a relative href without a leading `/`, `#` or `?` gets the page's way to the root.
    for (href, up, want) in [
        ("drawings/a/index.html", "", "drawings/a/index.html"),
        ("drawings/a/index.html", "../", "../drawings/a/index.html"),
        (
            "drawings/a/index.html",
            "../../",
            "../../drawings/a/index.html",
        ),
        ("drawings/a/index.html", "/p/", "/p/drawings/a/index.html"),
        ("./a:b", "../", ".././a:b"),
        ("../up.html", "../", "../../up.html"),
        ("/abs/x", "../", "/abs/x"),
        ("#top", "../", "#top"),
        ("?q=1", "../", "?q=1"),
        ("https://example.org/a", "../", "https://example.org/a"),
        ("HTTP://example.org/a", "/p/", "HTTP://example.org/a"),
    ] {
        assert_eq!(links::from_root(href, up), want, "{href:?} from {up:?}");
    }
    assert_eq!(
        links::drawn_from(
            &[link("A", "x.html"), link("B", "https://example.org/")],
            "../"
        ),
        vec![link("A", "../x.html"), link("B", "https://example.org/")]
    );
}

#[test]
fn a_manifest_with_links_follows_the_schema_and_decodes() {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\nlinks:\n  - { title: Home, href: \"https://example.org/\" }\ndocuments:\n  - class: c\n    title: C\n    paths: [c/*.yaml]\n    shape: parts-links/1\n    name: name\n    links:\n      - { title: Drawing, href: \"../{path}/index.html\" }\n";
    let value: Value = serde_yaml_ng::from_str(text).unwrap();
    assert_eq!(
        schema_errors("metaspec-pack-1.schema.json", &value),
        Vec::<String>::new()
    );
    let m = parse(text).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(m.links, vec![link("Home", "https://example.org/")]);
    assert_eq!(
        m.documents[0].links,
        vec![link("Drawing", "../{path}/index.html")]
    );
}

#[test]
fn the_schema_refuses_a_link_without_a_title_or_with_another_key() {
    for bad in [
        "links: [{ href: \"https://example.org/\" }]",
        "links: [{ title: Home }]",
        "links: [{ title: Home, href: \"https://example.org/\", target: _blank }]",
        "links: [{ title: \"\", href: \"https://example.org/\" }]",
        "links: [{ title: Home, href: \"\" }]",
    ] {
        let text = format!(
            "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\n{bad}\n"
        );
        let errors = parse(&text).expect_err(bad);
        assert!(
            errors
                .iter()
                .all(|i| i.code == "manifest_invalid" && i.message.contains("/links")),
            "{bad}: {errors:?}"
        );
    }
}

/// The refusals of a fixture pack whose root and first class carry `root` and `class` links.
fn refusals(root: Vec<Link>, class: Vec<Link>) -> Vec<metaspec_core::Issue> {
    let (_, dir) = &packs()[0];
    let (report, pack) = load_changed(dir, |m| {
        m.links = root;
        m.documents[0].links = class;
    });
    assert!(pack.is_none() == !report.errors.is_empty());
    report.errors
}

#[test]
fn pack_check_refuses_an_href_of_another_scheme_naming_the_key() {
    for href in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "data:text/html,<b>x</b>",
        "file:///etc/passwd",
        "ftp://example.org/x",
        "mailto:someone@example.org",
        " javascript:alert(1)",
        "java\tscript:alert(1)",
        "java\nscript:alert(1)",
        "//example.org/x",
        "\\\\example.org\\x",
        "https:example.org",
        "{document}:x",
        "{path}:x/y",
    ] {
        let errors = refusals(
            vec![link("Fine", "https://example.org/"), link("Bad", href)],
            vec![link("Fine", "../{path}.html"), link("Bad", href)],
        );
        assert_eq!(
            codes(&errors),
            vec!["link_href_refused", "link_href_refused"],
            "{href:?}: {errors:?}"
        );
        assert!(
            errors[0].message.starts_with("at /links/1/href: "),
            "{href:?}: {errors:?}"
        );
        assert!(
            errors[1]
                .message
                .starts_with("at /documents/0/links/1/href: "),
            "{href:?}: {errors:?}"
        );
    }
}

#[test]
fn pack_check_refuses_a_placeholder_at_the_root_or_one_it_does_not_know() {
    let errors = refusals(
        vec![link("Root", "https://example.org/{document}")],
        vec![link("Typo", "https://example.org/{documents}")],
    );
    assert_eq!(
        codes(&errors),
        vec!["link_href_refused", "link_href_refused"],
        "{errors:?}"
    );
    assert!(errors[0].message.starts_with("at /links/0/href: "));
    assert!(
        errors[1]
            .message
            .starts_with("at /documents/0/links/0/href: ")
    );
}

#[test]
fn http_https_and_relative_hrefs_load() {
    for href in [
        "https://example.org/a/{document}?x=1#y",
        "http://example.org/{path}",
        "HTTPS://example.org/",
        "../{path}/index.html",
        "{path}.html",
        "{document}",
        "drawings/{document}.svg",
        "./a:b",
        "#top",
        "?q=1",
        "/abs/{path}",
    ] {
        let errors = refusals(
            vec![link("Root", "https://example.org/")],
            vec![link("Class", href)],
        );
        assert_eq!(codes(&errors), Vec::<&str>::new(), "{href:?}: {errors:?}");
    }
}
