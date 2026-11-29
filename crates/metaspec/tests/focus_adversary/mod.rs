//! Adversarial cases of the focus pages (story:focus-pages): file names the docs site or a disk
//! treats as something else, a long part id, a matrix first view, odd ids, a second render into
//! the same directory, and the parts drawn on a document page.

use super::{copy, files, metaspec_with, page_data, render_with, scratch};
use serde_json::Value;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The harbor fixture pack, copied under `root` with one more plan document `harbors/<stem>.yaml`
/// of the given parts and links (YAML text), and its manifest copied with `edit` applied to the
/// plan class. Returns the pack directory and the manifest.
fn harbor_with(
    root: &Path,
    stem: &str,
    parts: &str,
    links: &str,
    edit: &dyn Fn(&mut Value),
) -> (PathBuf, PathBuf) {
    let dir = super::packs()
        .into_iter()
        .find(|p| p.file_name().unwrap() == "harbor")
        .expect("the harbor fixture pack");
    let pack = root.join("pack");
    copy(&dir, &pack);
    if !stem.is_empty() {
        std::fs::write(
            pack.join("harbors").join(format!("{stem}.yaml")),
            format!("harbor: {stem}\nparts:\n{parts}links:\n{links}"),
        )
        .unwrap();
    }
    let text = std::fs::read_to_string(super::manifest_of(&dir)).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    for class in manifest["documents"].as_array_mut().unwrap() {
        if class["class"] == "plan" {
            edit(class);
        }
    }
    let path = root.join("harbor.yaml");
    std::fs::write(&path, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    (pack, path)
}

/// Renders untrusted into `<root>/pages`; asserts exit 0.
fn render_ok(root: &Path, pack: &Path, manifest: &Path) -> PathBuf {
    let out = root.join("pages");
    let run = render_with(&root.join("state"), pack, manifest, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    out
}

/// `metaspec docs build --pack <manifest>=<pack> --out <root>/site`, untrusted; asserts exit 0.
fn docs_ok(root: &Path, pack: &Path, manifest: &Path) -> PathBuf {
    let out = root.join("site");
    let mut spec = OsString::from(manifest);
    spec.push("=");
    spec.push(pack);
    let args: Vec<OsString> = vec![
        "docs".into(),
        "build".into(),
        "--pack".into(),
        spec,
        "--out".into(),
        out.clone().into(),
    ];
    let run = metaspec_with(&root.join("state"), &args);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    out
}

/// The ids of the docs-site focus pages of one document, `plan/<stem>/focus/<name>`.
fn docs_focus_ids(site: &Path, stem: &str) -> Vec<String> {
    let text = std::fs::read_to_string(site.join("harbor/site.json")).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    json["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "focus")
        .map(|e| e["id"].as_str().unwrap().to_string())
        .filter(|id| id.starts_with(&format!("plan/{stem}/focus/")))
        .collect()
}

/// The docs-site page of a part named `Index`, `README` or `focus` must not get a file name
/// that Docusaurus takes for the index of its directory (`index`, `readme` in any case, or the
/// directory's own name, `focus`): such a doc gets the directory's route, not the route
/// `site.json` gives it. The implementation appends `-<n>` to `index` for this very reason.
#[test]
fn focus_adversary_docs_focus_names_avoid_docusaurus_index_names() {
    let root = scratch("focus-adversary-index-names");
    let (pack, manifest) = harbor_with(
        &root,
        "zz_idx",
        "  Index: {}\n  README: {}\n  focus: {}\n  zz_hub: {}\n",
        "  - { from: zz_hub, to: Index }\n  - { from: zz_hub, to: README }\n  - { from: zz_hub, to: focus }\n",
        &|_| {},
    );
    let site = docs_ok(&root, &pack, &manifest);
    let ids = docs_focus_ids(&site, "zz_idx");
    assert_eq!(ids.len(), 4, "a focus page per part: {ids:?}");
    let bad: Vec<&String> = ids
        .iter()
        .filter(|id| {
            let name = id.rsplit('/').next().unwrap().to_lowercase();
            name == "index" || name == "readme" || name == "focus"
        })
        .collect();
    assert!(
        bad.is_empty(),
        "focus pages Docusaurus routes as their directory's index: {bad:?}"
    );
}

/// A part id that starts with `_` must not give a docs-site file `_<name>.mdx`: Docusaurus's
/// docs plugin leaves out every file whose name starts with `_` by default, so the page is not
/// built and the document page's link to it is broken (`onBrokenMarkdownLinks: throw`).
#[test]
fn focus_adversary_docs_focus_names_do_not_start_with_an_underscore() {
    let root = scratch("focus-adversary-underscore");
    let (pack, manifest) = harbor_with(
        &root,
        "zz_under",
        "  _zz_part: {}\n  zz_other: {}\n",
        "  - { from: zz_other, to: _zz_part }\n",
        &|_| {},
    );
    let site = docs_ok(&root, &pack, &manifest);
    let ids = docs_focus_ids(&site, "zz_under");
    assert_eq!(ids.len(), 2, "a focus page per part: {ids:?}");
    let hidden: Vec<&String> = ids
        .iter()
        .filter(|id| id.rsplit('/').next().unwrap().starts_with('_'))
        .collect();
    assert!(
        hidden.is_empty(),
        "focus pages Docusaurus does not build: {hidden:?}"
    );
}

/// Two part ids that differ in case only give two focus files whose names differ in case only:
/// on a disk that ignores case (the default of macOS and Windows) the second overwrites the
/// first, and both table links open one page.
#[test]
fn focus_adversary_case_only_different_ids_get_distinct_files_ignoring_case() {
    let root = scratch("focus-adversary-case");
    let (pack, manifest) = harbor_with(
        &root,
        "zz_case",
        "  zz_A: {}\n  zz_a: {}\n",
        "  - { from: zz_A, to: zz_a }\n",
        &|_| {},
    );
    let out = render_ok(&root, &pack, &manifest);
    let names: Vec<String> = files(&out)
        .into_iter()
        .filter_map(|f| f.strip_prefix("plan/zz_case/focus/").map(|n| n.to_string()))
        .collect();
    assert_eq!(names.len(), 2, "a focus page per part: {names:?}");
    let folded: BTreeSet<String> = names.iter().map(|n| n.to_lowercase()).collect();
    assert_eq!(
        folded.len(),
        names.len(),
        "focus file names that are one file on a disk that ignores case: {names:?}"
    );
}

/// A part id longer than a file name may be (255 bytes on common file systems) still renders:
/// the document page was written before focus pages existed, and a focus page's name must not
/// make the whole render fail.
#[test]
fn focus_adversary_a_long_part_id_does_not_fail_the_render() {
    let root = scratch("focus-adversary-long");
    let long = format!("zz_{}", "z".repeat(300));
    let (pack, manifest) = harbor_with(
        &root,
        "zz_long",
        &format!("  {long}: {{}}\n  zz_short: {{}}\n"),
        &format!("  - {{ from: zz_short, to: {long} }}\n"),
        &|_| {},
    );
    let out = root.join("pages");
    let run = render_with(&root.join("state"), &pack, &manifest, &out, &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "render with a part id of {} bytes: {}",
        long.len(),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(out.join("plan/zz_long.html").is_file());
}

/// With a matrix as the first view and a target part named in `targets.parts`, a focus page
/// draws only the part and its neighbours: a named target outside the neighbourhood is not a
/// head of the focus page's matrix.
#[test]
fn focus_adversary_matrix_first_view_draws_no_part_outside_the_neighbourhood() {
    let root = scratch("focus-adversary-matrix");
    let (pack, manifest) = harbor_with(&root, "", "", "", &|class| {
        let views = class["views"].as_array_mut().unwrap();
        let at = views.iter().position(|v| v["layout"] == "matrix").unwrap();
        let mut matrix = views.remove(at);
        matrix["targets"] = serde_json::json!({ "in_degree": 2, "parts": ["north_quay"] });
        views.insert(0, matrix);
    });
    let out = render_ok(&root, &pack, &manifest);
    let mut checked = 0;
    for f in files(&out)
        .into_iter()
        .filter(|f| f.starts_with("plan/") && f.contains("/focus/"))
    {
        let data = page_data(&std::fs::read_to_string(out.join(&f)).unwrap());
        let near: BTreeSet<String> = data["graph"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["id"].as_str().unwrap().to_string())
            .collect();
        let m = &data["scenes"][0]["matrix"];
        assert!(m.is_object(), "{f}: a matrix");
        for key in ["targets", "callers", "parts"] {
            for head in m[key].as_array().unwrap() {
                let id = head["id"].as_str().unwrap();
                assert!(near.contains(id), "{f}: {key} {id} outside {near:?}");
            }
        }
        checked += 1;
    }
    assert!(checked >= 10, "{checked} focus pages");
}

/// Part ids with `/`, `..`, non-ASCII letters and markup, a self-link and a link to a name no
/// part has: every focus page lies directly in the document's focus folder, one per part, the
/// self-link is on its part's page and the name no part has is not.
#[test]
fn focus_adversary_odd_ids_self_link_and_ghost_stay_in_the_focus_folder() {
    let root = scratch("focus-adversary-odd");
    let (pack, manifest) = harbor_with(
        &root,
        "zz_odd",
        "  \"zz/../../zz_up\": {}\n  \"..\": {}\n  \"zz_\u{e4}\": {}\n  \"zz_\u{f6}\": {}\n  \"zz<b>\": {}\n",
        "  - { from: \"zz_\u{e4}\", to: \"zz_\u{e4}\" }\n  - { from: \"..\", to: \"zz_\u{f6}\" }\n  - { from: \"zz_\u{e4}\", to: zz_ghost }\n  - { from: \"zz<b>\", to: \"zz/../../zz_up\" }\n",
        &|_| {},
    );
    let out = render_ok(&root, &pack, &manifest);
    let all = files(&out);
    let focus: Vec<&String> = all.iter().filter(|f| f.contains("/focus/")).collect();
    let mine: Vec<&String> = focus
        .iter()
        .copied()
        .filter(|f| f.starts_with("plan/zz_odd/focus/"))
        .collect();
    assert_eq!(mine.len(), 5, "one focus page per part: {mine:?}");
    for f in &mine {
        let name = f.strip_prefix("plan/zz_odd/focus/").unwrap();
        assert!(!name.contains('/'), "{f}: directly in the folder");
    }
    // Every drawn class of the manifest has its own folder (story:part-structured-fields added
    // a second one to the fixture).
    let text = std::fs::read_to_string(&manifest).unwrap();
    let drawn: Vec<String> = serde_yaml_ng::from_str::<Value>(&text).unwrap()["documents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["shape"] == "parts-links/1")
        .map(|c| format!("{}/", c["class"].as_str().unwrap()))
        .collect();
    for f in &focus {
        assert!(
            f.matches('/').count() == 3 && drawn.iter().any(|c| f.starts_with(c.as_str())),
            "{f}: below a document's focus folder"
        );
    }
    let mut self_page = 0;
    for f in &mine {
        let html = std::fs::read_to_string(out.join(f)).unwrap();
        assert!(!html.contains("zz<b>"), "{f}: the id is escaped");
        let data = page_data(&html);
        let parts: Vec<&str> = data["graph"]["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["id"].as_str().unwrap())
            .collect();
        assert!(!parts.contains(&"zz_ghost"), "{f}: no part zz_ghost");
        if html.contains("<h1>Focus on <code>zz_\u{e4}</code></h1>") {
            self_page += 1;
            let links: Vec<(&str, &str)> = data["graph"]["links"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| (l["from"].as_str().unwrap(), l["to"].as_str().unwrap()))
                .collect();
            assert_eq!(
                links,
                vec![("zz_\u{e4}", "zz_\u{e4}")],
                "{f}: the self-link"
            );
        }
    }
    assert_eq!(self_page, 1, "the focus page of the part with a self-link");
}

/// A second render into the same directory: focus pages of a class now `focus: false` are gone,
/// a file beside the focus folder stays, and the focus pages of a document whose stem is
/// `focus` are written and kept.
#[test]
fn focus_adversary_a_second_render_removes_only_stale_focus_pages() {
    let root = scratch("focus-adversary-rerender");
    let (pack, on) = harbor_with(
        &root,
        "focus",
        "  zz_p: {}\n  zz_q: {}\n",
        "  - { from: zz_p, to: zz_q }\n",
        &|_| {},
    );
    let out = render_ok(&root, &pack, &on);
    assert!(out.join("plan/focus.html").is_file());
    assert!(out.join("plan/focus/focus/zz_p.html").is_file());
    assert!(out.join("plan/cove/focus/skiff.html").is_file());
    std::fs::write(out.join("plan/cove/zz_note.txt"), "kept").unwrap();
    let run = render_with(&root.join("state"), &pack, &on, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    assert!(out.join("plan/focus/focus/zz_p.html").is_file());
    assert!(out.join("plan/cove/focus/skiff.html").is_file());
    assert!(out.join("plan/cove/zz_note.txt").is_file());
    let off = root.join("off.yaml");
    let text = std::fs::read_to_string(&on).unwrap();
    let mut manifest: Value = serde_yaml_ng::from_str(&text).unwrap();
    // Every drawn class, so no focus page of any class is left (story:part-structured-fields
    // added a second drawn class to the fixture).
    for class in manifest["documents"].as_array_mut().unwrap() {
        if class["shape"] == "parts-links/1" {
            class["focus"] = Value::Bool(false);
        }
    }
    std::fs::write(&off, serde_yaml_ng::to_string(&manifest).unwrap()).unwrap();
    let run = render_with(&root.join("state"), &pack, &off, &out, &[]);
    assert_eq!(run.status.code(), Some(0), "{run:?}");
    let left: Vec<String> = files(&out)
        .into_iter()
        .filter(|f| f.contains("/focus/"))
        .collect();
    assert!(left.is_empty(), "stale focus pages: {left:?}");
    assert!(out.join("plan/cove/zz_note.txt").is_file());
    assert!(out.join("plan/focus.html").is_file());
}

/// The story: "Each part on a document page links to its focus page" and "the docs site shows
/// the focus page of the part clicked". A part is on the document page as a box of its first
/// drawing too; that box opens the part's focus page.
#[test]
fn focus_adversary_the_box_of_a_part_in_the_drawing_links_its_focus_page() {
    let root = scratch("focus-adversary-box");
    let (pack, manifest) = harbor_with(&root, "", "", "", &|_| {});
    let out = render_ok(&root, &pack, &manifest);
    let html = std::fs::read_to_string(out.join("plan/cove.html")).unwrap();
    for part in ["north_quay", "berth_a", "berth_b", "skiff", "tug_one"] {
        let at = html
            .find(&format!("data-id=\"{part}\""))
            .unwrap_or_else(|| panic!("a box of {part}"));
        let before = &html[..at];
        let open = before.rfind("<a href=").unwrap_or(0);
        let close = before.rfind("</a>").unwrap_or(0);
        assert!(
            open > close
                && before[open..].starts_with(&format!("<a href=\"cove/focus/{part}.html\"")),
            "the box of {part} in the first drawing links cove/focus/{part}.html"
        );
    }
}
