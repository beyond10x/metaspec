//! A class's `formats` (D285): a file its `paths` match belongs to the class when its top-level
//! `format` is one of the values or it has no `format`; any other file is left out as `exclude`
//! leaves it out. Without `formats` every matched file is read, as before.

use super::common::{copy_dir, load_changed, load_pack, manifest_of, packs, scratch};
use metaspec_core::manifest::parse;
use std::path::PathBuf;

/// A copy of a fixture pack with two files beside the documents of its first class, both copies
/// of its first document: `zz-other.yaml` with `format: invented-other/1` and `zz-bare.yaml`
/// without `format`. Returns the copy, the directory of the first class and the format of the
/// first document.
fn pack_with_other_formats(
    test: &str,
    name: &str,
    fixture: &std::path::Path,
) -> (PathBuf, String, String) {
    let dir = scratch(&format!("formats-{test}-{name}")).join(name);
    copy_dir(fixture, &dir);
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
    let other: String = text
        .lines()
        .map(|l| {
            if l.starts_with("format: ") {
                String::from("format: invented-other/1\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    let bare: String = text
        .lines()
        .filter(|l| !l.starts_with("format: "))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(dir.join(folder).join("zz-other.yaml"), other).unwrap();
    std::fs::write(dir.join(folder).join("zz-bare.yaml"), bare).unwrap();
    (dir, folder.to_string(), own)
}

fn read_paths(pack: &metaspec_core::Pack) -> Vec<String> {
    pack.documents[0].iter().map(|d| d.path.clone()).collect()
}

#[test]
fn formats_leaves_out_a_file_of_another_format_and_keeps_one_without_format() {
    for (name, fixture) in packs() {
        let (_, base) = load_pack(&fixture);
        let base = base.expect("the fixture pack loads").documents[0].len();
        let (dir, folder, own) = pack_with_other_formats("left-out", &name, &fixture);
        let (report, pack) = load_changed(&dir, |m| {
            m.documents[0].formats = vec![own.clone(), String::from("invented-retired/1")];
        });
        assert!(report.valid, "{name}: {:?}", report.errors);
        let read = read_paths(&pack.expect("the pack loads"));
        assert_eq!(read.len(), base + 1, "{name}: {read:?}");
        assert!(
            read.contains(&format!("{folder}/zz-bare.yaml")),
            "{name}: {read:?}"
        );
        assert!(
            !read.contains(&format!("{folder}/zz-other.yaml")),
            "{name}: {read:?}"
        );
        let text = serde_json::to_string(&report).unwrap();
        assert!(
            !text.contains("zz-other"),
            "{name}: the left-out file is in no row and no finding: {text}"
        );
        let row = report.documents.as_ref().expect("class rows");
        assert_eq!(
            serde_json::to_value(&row[0]).unwrap()["documents"],
            serde_json::json!(base + 1),
            "{name}: the left-out file is not counted"
        );
    }
}

#[test]
fn without_formats_every_matched_file_is_read_as_before() {
    for (name, fixture) in packs() {
        let (_, base) = load_pack(&fixture);
        let base = base.expect("the fixture pack loads").documents[0].len();
        let (dir, folder, _) = pack_with_other_formats("absent", &name, &fixture);
        let (report, pack) = load_changed(&dir, |m| {
            assert!(m.documents.iter().all(|c| c.formats.is_empty()), "{name}");
        });
        assert!(report.valid, "{name}: {:?}", report.errors);
        let read = read_paths(&pack.expect("the pack loads"));
        assert_eq!(read.len(), base + 2, "{name}: {read:?}");
        assert!(read.contains(&format!("{folder}/zz-other.yaml")), "{name}");
        let manifest = metaspec_core::pack::read_manifest(&manifest_of(&dir)).unwrap();
        let written = serde_json::to_value(&manifest.documents[0]).unwrap();
        assert!(
            written.get("formats").is_none(),
            "{name}: a class without formats writes none: {written}"
        );
    }
}

#[test]
fn formats_that_leave_out_every_file_say_so() {
    let (name, fixture) = packs().remove(0);
    let (dir, folder, _) = pack_with_other_formats("all-left-out", &name, &fixture);
    let only = |m: &mut metaspec_core::Manifest| {
        m.documents[0].formats = vec![String::from("invented-none/1")];
    };
    let (_, pack) = load_changed(&dir, only);
    assert_eq!(
        read_paths(&pack.expect("the pack loads")),
        vec![format!("{folder}/zz-bare.yaml")],
        "{name}: only the file without format stays"
    );
    std::fs::remove_file(dir.join(&folder).join("zz-bare.yaml")).unwrap();
    let (report, _) = load_changed(&dir, only);
    let empty: Vec<&metaspec_core::Issue> = report
        .warnings
        .iter()
        .filter(|w| w.code == "class_empty")
        .collect();
    assert_eq!(empty.len(), 1, "{name}: {:?}", report.warnings);
    assert!(
        empty[0].message.contains("formats"),
        "{:?}",
        empty[0].message
    );
}

#[test]
fn formats_takes_a_list_of_texts() {
    let class = |extra: &str| {
        format!(
            "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: {{ path: b }}\ndocuments:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n{extra} }}\n"
        )
    };
    let m = parse(&class("")).unwrap();
    assert!(m.documents[0].formats.is_empty(), "no formats by default");
    let m = parse(&class(", formats: [invented-a/2, invented-a/1]")).unwrap();
    assert_eq!(m.documents[0].formats, vec!["invented-a/2", "invented-a/1"]);
    assert!(parse(&class(", formats: []")).is_err(), "an empty list");
    assert!(parse(&class(", formats: ['']")).is_err(), "an empty text");
    assert!(parse(&class(", formats: invented-a/2")).is_err(), "no list");
    assert!(parse(&class(", formats: [1]")).is_err(), "no text");
    assert!(
        parse(&class(", formats: [invented-a/2, invented-a/2]")).is_err(),
        "a value twice"
    );
}
