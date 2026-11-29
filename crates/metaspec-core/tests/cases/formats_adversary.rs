//! Adversary cases for a class's `formats` (D285): a file whose `format` cannot be read as a
//! text, and a file that is no YAML document, are broken documents of the class; neither may
//! leave the pack without a trace. The fixture packs are copied; no word of a pack is written.

use super::common::{copy_dir, load_changed, manifest_of, packs, scratch};
use std::path::PathBuf;

/// A copy of the first fixture pack, the directory of its first class, the text of its first
/// document and the `format` of that document.
fn copy_of_first(test: &str) -> (PathBuf, String, String, String) {
    let (name, fixture) = packs().remove(0);
    let dir = scratch(&format!("formats-adversary-{test}")).join(&name);
    copy_dir(&fixture, &dir);
    let manifest = metaspec_core::pack::read_manifest(&manifest_of(&dir)).expect("manifest");
    let pattern = manifest.documents[0].paths[0].clone();
    let (folder, _) = pattern.rsplit_once('/').expect("a glob inside a directory");
    let first = std::fs::read_dir(dir.join(folder))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .min()
        .expect("a document of the first class");
    let text = std::fs::read_to_string(&first).unwrap();
    let own = text
        .lines()
        .find_map(|l| l.strip_prefix("format: "))
        .expect("the first document names its format")
        .to_string();
    (dir, folder.to_string(), text, own)
}

/// The first document with its `format` line replaced by `format: <value>`.
fn with_format(text: &str, value: &str) -> String {
    text.lines()
        .map(|l| {
            if l.starts_with("format: ") {
                format!("format: {value}\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

/// A file whose top-level `format` is no text (null, a number, a list, a mapping) is no file
/// "whose format is another value": its format cannot be read. cloudspec, the pack `formats`
/// was made for, reads such a value as no format at all. metaspec must keep the file as a
/// document of the class or name it in a finding; leaving it out without a word hides a broken
/// document.
#[test]
fn a_format_that_is_no_text_does_not_vanish_without_a_word() {
    let (dir, folder, text, own) = copy_of_first("no-text");
    let values = [
        ("null", "~"),
        ("number", "2"),
        ("list", "[x]"),
        ("mapping", "{ a: b }"),
    ];
    for (tag, value) in values {
        std::fs::write(
            dir.join(&folder).join(format!("zz-{tag}.yaml")),
            with_format(&text, value),
        )
        .unwrap();
    }
    let (report, pack) = load_changed(&dir, |m| {
        m.documents[0].formats = vec![own.clone()];
    });
    let pack = pack.expect("the pack loads");
    let read: Vec<String> = pack.documents[0].iter().map(|d| d.path.clone()).collect();
    let said = serde_json::to_string(&report).unwrap();
    let vanished: Vec<&str> = values
        .iter()
        .map(|(tag, _)| *tag)
        .filter(|tag| {
            let file = format!("{folder}/zz-{tag}.yaml");
            !read.contains(&file) && !said.contains(&file)
        })
        .collect();
    assert!(
        vanished.is_empty(),
        "files whose `format` is no text left the class without a page or a finding: {vanished:?}; read {read:?}"
    );
}

/// A file that is no YAML document, and an empty file, have no `format` metaspec can read:
/// they stay documents of the class and are named (`document_unreadable` or
/// `document_without_name`), as without `formats`.
#[test]
fn a_file_that_is_no_yaml_or_empty_stays_a_broken_document_of_the_class() {
    let (dir, folder, _, own) = copy_of_first("unreadable");
    std::fs::write(
        dir.join(&folder).join("zz-broken.yaml"),
        "format: [unclosed\n",
    )
    .unwrap();
    std::fs::write(dir.join(&folder).join("zz-empty.yaml"), "").unwrap();
    let (report, pack) = load_changed(&dir, |m| {
        m.documents[0].formats = vec![own.clone()];
    });
    let read: Vec<String> = pack.expect("the pack loads").documents[0]
        .iter()
        .map(|d| d.path.clone())
        .collect();
    for stem in ["zz-broken", "zz-empty"] {
        let file = format!("{folder}/{stem}.yaml");
        assert!(read.contains(&file), "{file} is read: {read:?}");
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.subject == format!("document:{file}")),
            "{file} is named: {:?}",
            report.warnings
        );
    }
}
