//! Links to pages outside the pack (D327 to D330): `links` at the root of a manifest, drawn on
//! the pack's index, and on a document class, drawn on each document page of the class and
//! beside the document in the index.
//!
//! In a class's `href`, `{document}` stands for the document's id as its page path names it (the
//! caller gives it, from the one function that names the page; D377) and `{path}` for its path
//! inside the pack without `.yaml`; each is URL-encoded per path segment and `/` kept. A root
//! `href` names no placeholder. An `href` is an absolute `http://` or `https://` URL or a
//! relative reference; anything else refuses the pack (`link_href_refused`). A relative `href`
//! that starts with none of `/`, `#` and `?` is relative to the pack's output root, and each
//! renderer prefixes it for the page that draws it (D376, [`from_root`]).

use crate::manifest::Manifest;
use crate::report::Issue;
use serde::{Deserialize, Serialize};

/// One link of a manifest: its text and where it leads.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub title: String,
    pub href: String,
}

/// The placeholders of a class's `href`.
const PLACEHOLDERS: &[&str] = &["{document}", "{path}"];

/// `href` with `{document}` and `{path}` put in for the document at `path`, relative to the pack,
/// whose page names it `id` (the last segment of its page path, without an extension).
pub fn put_in(href: &str, path: &str, id: &str) -> String {
    let stem = path.strip_suffix(".yaml").unwrap_or(path);
    let encoded: Vec<String> = stem.split('/').map(encode).collect();
    href.replace("{document}", &encode(id))
        .replace("{path}", &encoded.join("/"))
}

/// The links of a class for the document at `path` whose page names it `id`, each `href` put
/// in; a relative `href` stays relative to the output root (D376).
pub fn of_document(links: &[Link], path: &str, id: &str) -> Vec<Link> {
    links
        .iter()
        .map(|l| Link {
            title: l.title.clone(),
            href: put_in(&l.href, path, id),
        })
        .collect()
}

/// Whether `href` is relative to the pack's output root (D376): no scheme, and it starts with
/// none of `/`, `#` and `?`.
pub fn is_from_root(href: &str) -> bool {
    let lower = href.to_ascii_lowercase();
    !(lower.starts_with("https://")
        || lower.starts_with("http://")
        || href.is_empty()
        || href.starts_with(['/', '#', '?'])
        || href
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .contains(':'))
}

/// `href` as a page draws it whose way to the output root is `up` (D376): `up` put before an
/// `href` relative to the output root, every other `href` unchanged. `up` is `""` at the output
/// root, `"../"` once per directory level of a page below it, or a route base ending in `/`.
pub fn from_root(href: &str, up: &str) -> String {
    if is_from_root(href) {
        format!("{up}{href}")
    } else {
        href.to_string()
    }
}

/// `links` as a page draws them whose way to the output root is `up` ([`from_root`]).
pub fn drawn_from(links: &[Link], up: &str) -> Vec<Link> {
    links
        .iter()
        .map(|l| Link {
            title: l.title.clone(),
            href: from_root(&l.href, up),
        })
        .collect()
}

/// One path segment URL-encoded: every byte but the unreserved characters of RFC 3986.
fn encode(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for b in segment.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Why `href` is refused, or none. `class`: the href of a class, which may name the
/// placeholders.
pub fn refusal(href: &str, class: bool) -> Option<String> {
    if href
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return Some(String::from(
            "holds a space, a control character or a backslash, which a browser may drop or read as a slash",
        ));
    }
    let mut rest = href.to_string();
    if class {
        for p in PLACEHOLDERS {
            rest = rest.replace(p, "x");
        }
    }
    if rest.contains(['{', '}']) {
        return Some(if class {
            String::from("names a placeholder other than {document} and {path}")
        } else {
            String::from("names a placeholder; only the links of a document class have them")
        });
    }
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return None;
    }
    if href.starts_with("//") {
        return Some(String::from(
            "starts with //, a link to another host without a scheme; write https://",
        ));
    }
    let first = href.split(['/', '?', '#']).next().unwrap_or("");
    if first.contains(':') {
        let scheme = first.split(':').next().unwrap_or("");
        return Some(format!(
            "uses the scheme {scheme}:; a link is an absolute http:// or https:// URL or a relative path"
        ));
    }
    None
}

/// The refusals of the `links` of a manifest, each naming its key.
pub fn issues(manifest: &Manifest) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut check = |at: String, link: &Link, class: bool| {
        if let Some(why) = refusal(&link.href, class) {
            issues.push(Issue::new(
                "link_href_refused",
                "manifest",
                format!("at {at}: the href {:?} {why}", link.href),
            ));
        }
    };
    for (i, link) in manifest.links.iter().enumerate() {
        check(format!("/links/{i}/href"), link, false);
    }
    for (c, class) in manifest.documents.iter().enumerate() {
        for (i, link) in class.links.iter().enumerate() {
            check(format!("/documents/{c}/links/{i}/href"), link, true);
        }
    }
    issues
}
