//! `metaspec diff` (story:graph-variant-diff, D490 to D499): two documents of one pack, the
//! difference as `metaspec-diff/1` with the marked scenes of both. On the two invented packs
//! under `fixtures/nests/`, each extending one fixture pack, and on a copy of each in the target
//! directory with a variant of the nested document written beside it. No word of a pack is
//! written here: the part that nests is the one with `nests` in the graph.

use super::{metaspec_with, repo, schema, scratch};
use metaspec_core::search::result::digest;
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Each pack under `fixtures/nests/`: its name, directory and manifest, and the directory and
/// manifest of the fixture pack it extends.
fn nesting_packs() -> Vec<(String, [PathBuf; 4])> {
    let root = repo().join("fixtures/nests");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root.join("manifests")).unwrap().flatten() {
        let path = entry.path();
        let value: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let name = value["pack"].as_str().unwrap().to_string();
        let base = value["extends"].as_str().unwrap();
        out.push((
            name.clone(),
            [
                root.join(&name),
                path,
                repo().join(format!("fixtures/packs/{base}")),
                repo().join(format!("fixtures/manifests/{base}.yaml")),
            ],
        ));
    }
    out.sort();
    assert!(out.len() >= 2, "{out:?}");
    out
}

fn args(
    head: &[&str],
    [dir, manifest, base_dir, base_manifest]: &[PathBuf; 4],
    tail: &[&str],
) -> Vec<OsString> {
    let mut args: Vec<OsString> = head.iter().map(OsString::from).collect();
    args.extend([
        "--manifest".into(),
        manifest.into(),
        "--pack".into(),
        dir.into(),
        "--extends".into(),
        base_manifest.into(),
        "--base-pack".into(),
        base_dir.into(),
    ]);
    args.extend(tail.iter().map(OsString::from));
    args
}

/// The documents of a pack directory (YAML files under it), relative to it, sorted.
fn documents(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = super::files(dir)
        .into_iter()
        .filter(|f| f.ends_with(".yaml"))
        .collect();
    out.sort();
    out
}

/// The document that nests another of the pack by the digest of its bytes, the nested one, the
/// part that nests and the digest.
fn outer_inner(dir: &Path) -> (String, String, String, String) {
    let docs = documents(dir);
    let digests: Vec<(String, String)> = docs
        .iter()
        .map(|d| (d.clone(), digest(&std::fs::read(dir.join(d)).unwrap())))
        .collect();
    for d in &docs {
        let value: Value =
            serde_yaml_ng::from_str(&std::fs::read_to_string(dir.join(d)).unwrap()).unwrap();
        for (part, fields) in value["parts"].as_object().unwrap() {
            for v in fields.as_object().unwrap().values() {
                let Some(text) = v.as_str() else { continue };
                if let Some((inner, _)) = digests.iter().find(|(_, h)| h == text) {
                    return (d.clone(), inner.clone(), part.clone(), text.to_string());
                }
            }
        }
    }
    panic!("no document of {} nests another", dir.display());
}

/// A copy of the pack `paths` names in the target directory, with a variant of the nested
/// document (its first part has one field more, `zz_variant`) and a variant of the outer
/// document that nests it: the paths of both variants, the first part's id and the copy's
/// paths.
fn with_variant(
    name: &str,
    paths: &[PathBuf; 4],
) -> (String, String, String, String, [PathBuf; 4]) {
    let copy = scratch(&format!("diff-pack-{name}"));
    for d in documents(&paths[0]) {
        let to = copy.join(&d);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(paths[0].join(&d), to).unwrap();
    }
    let (outer, inner, _, old) = outer_inner(&copy);
    let mut value: Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(copy.join(&inner)).unwrap()).unwrap();
    let parts = value["parts"].as_object_mut().unwrap();
    let first = parts.keys().next().unwrap().clone();
    parts[&first]["zz_variant"] = Value::from(1);
    let text = serde_yaml_ng::to_string(&value).unwrap();
    let dir = Path::new(&inner).parent().unwrap();
    let inner2 = dir
        .join("zz-inner-variant.yaml")
        .to_string_lossy()
        .into_owned();
    std::fs::write(copy.join(&inner2), &text).unwrap();
    let new = digest(text.as_bytes());
    let outer_text = std::fs::read_to_string(copy.join(&outer)).unwrap();
    assert_eq!(outer_text.matches(&old).count(), 1);
    let outer2 = dir
        .join("zz-outer-variant.yaml")
        .to_string_lossy()
        .into_owned();
    std::fs::write(copy.join(&outer2), outer_text.replace(&old, &new)).unwrap();
    let mut copied = paths.clone();
    copied[0] = copy;
    (outer, outer2, first, inner2, copied)
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn vdiff_cli_one_nested_change_is_one_changed_part_inside_its_nesting_part() {
    for (name, paths) in nesting_packs() {
        let (outer, outer2, first, _, copied) = with_variant(&name, &paths);
        let (_, _, part, _) = outer_inner(&paths[0]);
        let state = scratch(&format!("diff-state-variant-{name}"));
        assert_eq!(
            metaspec_with(&state, &args(&["trust"], &copied, &[]))
                .status
                .code(),
            Some(0)
        );
        let out = scratch(&format!("diff-out-variant-{name}")).join("diff.json");
        let run = metaspec_with(
            &state,
            &args(
                &["diff"],
                &copied,
                &[&outer, &outer2, "--out", out.to_str().unwrap()],
            ),
        );
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let diff = read(&out);
        assert_eq!(diff["format"], "metaspec-diff/1");
        assert_eq!(
            diff["changes"],
            serde_json::json!([
                { "kind": "part", "path": [part], "change": "inside", "fields": [] },
                { "kind": "part", "path": [part, first], "change": "changed", "fields": ["zz_variant"] }
            ]),
            "{name}"
        );
        assert_eq!(
            diff["summary"],
            serde_json::json!({ "added": 0, "removed": 0, "changed": 1, "inside": 1 })
        );
        assert_eq!(diff["base"]["document"], outer.as_str());
        assert_eq!(diff["other"]["document"], outer2.as_str());
        // Both scenes of each side are marked: the part inside, the inner part changed.
        for side in ["base", "other"] {
            let scenes = diff["scenes"][side].as_array().unwrap();
            assert!(!scenes.is_empty(), "{name} {side}");
            for s in scenes.iter().filter(|s| s.get("matrix").is_none()) {
                let b = s["boxes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|b| b["id"] == part.as_str())
                    .unwrap();
                if b.get("nested").is_none() {
                    continue;
                }
                assert_eq!(b["change"], "inside", "{name} {side}");
                let inner: Vec<&Value> = b["nested"]["boxes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|c| c.get("change").is_some())
                    .collect();
                assert_eq!(inner.len(), 1, "{name} {side}");
                assert_eq!(inner[0]["id"], first.as_str());
                assert_eq!(inner[0]["change"], "changed");
            }
        }
    }
}

#[test]
fn vdiff_cli_writes_the_file_on_both_packs_and_follows_the_schemas_in_the_same_bytes_twice() {
    for (name, paths) in nesting_packs() {
        let state = scratch(&format!("diff-state-{name}"));
        assert_eq!(
            metaspec_with(&state, &args(&["trust"], &paths, &[]))
                .status
                .code(),
            Some(0)
        );
        let docs = documents(&paths[0]);
        let (outer, _, _, _) = outer_inner(&paths[0]);
        let other = docs.iter().find(|d| **d != outer).unwrap().clone();
        let dir = scratch(&format!("diff-out-{name}"));
        let mut bytes = Vec::new();
        for n in 0..2 {
            let out = dir.join(format!("diff-{n}.json"));
            let run = metaspec_with(
                &state,
                &args(
                    &["diff"],
                    &paths,
                    &[&outer, &other, "--out", out.to_str().unwrap()],
                ),
            );
            assert_eq!(
                run.status.code(),
                Some(0),
                "{name}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            bytes.push(std::fs::read(&out).unwrap());
        }
        assert_eq!(bytes[0], bytes[1], "{name}: two runs give the same bytes");
        let diff: Value = serde_json::from_slice(&bytes[0]).unwrap();
        assert_eq!(
            schema("metaspec-diff-1.schema.json", &diff),
            Vec::<String>::new(),
            "{name}"
        );
        let mut scenes = 0;
        for side in ["base", "other"] {
            for s in diff["scenes"][side].as_array().unwrap() {
                assert_eq!(
                    schema("metaspec-scene-1.schema.json", s),
                    Vec::<String>::new(),
                    "{name} {side}"
                );
                scenes += 1;
            }
        }
        assert!(scenes >= 4, "{name}: {scenes}");
        assert!(
            !diff["changes"].as_array().unwrap().is_empty(),
            "{name}: two documents differ"
        );
        // Without --out the file goes to stdout, the same bytes.
        let run = metaspec_with(&state, &args(&["diff"], &paths, &[&outer, &other]));
        assert_eq!(run.status.code(), Some(0));
        assert_eq!(run.stdout, bytes[0], "{name}: stdout");
        // A document against itself: no change, every count 0, no scene with a change.
        let same = metaspec_with(&state, &args(&["diff"], &paths, &[&outer, &outer]));
        assert_eq!(same.status.code(), Some(0));
        let same: Value = serde_json::from_slice(&same.stdout).unwrap();
        assert_eq!(same["changes"], serde_json::json!([]));
        assert_eq!(
            same["summary"],
            serde_json::json!({ "added": 0, "removed": 0, "changed": 0, "inside": 0 })
        );
        assert!(
            !String::from_utf8(serde_json::to_vec(&same["scenes"]).unwrap())
                .unwrap()
                .contains("\"change\"")
        );
    }
}

#[test]
fn vdiff_cli_a_document_outside_the_pack_is_exit_2_and_an_untrusted_tool_exit_1() {
    let (name, paths) = nesting_packs().remove(0);
    let (outer, _, _, _) = outer_inner(&paths[0]);
    let state = scratch(&format!("diff-state-refused-{name}"));
    assert_eq!(
        metaspec_with(&state, &args(&["trust"], &paths, &[]))
            .status
            .code(),
        Some(0)
    );
    for (base, other) in [
        (outer.as_str(), "../zz-outside.yaml"),
        ("../zz-outside.yaml", outer.as_str()),
        (outer.as_str(), "zz-no-such-document.yaml"),
    ] {
        let run = metaspec_with(&state, &args(&["diff"], &paths, &[base, other]));
        assert_eq!(
            run.status.code(),
            Some(2),
            "{base} {other}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(run.stdout.is_empty());
    }
    // Bad usage: one document only.
    assert_eq!(
        metaspec_with(&state, &args(&["diff"], &paths, &[&outer]))
            .status
            .code(),
        Some(2)
    );
    // No trust in this state directory: the check's state is printed, exit 1, nothing written.
    let untrusted = scratch(&format!("diff-state-untrusted-{name}"));
    let out = scratch(&format!("diff-out-untrusted-{name}")).join("diff.json");
    let run = metaspec_with(
        &untrusted,
        &args(
            &["diff"],
            &paths,
            &[&outer, &outer, "--out", out.to_str().unwrap()],
        ),
    );
    assert_eq!(run.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("not_trusted"),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(!out.exists());
}

/// D547: an `--out` that cannot be written (here: in a directory that does not exist) is exit 1,
/// its path named on stderr, nothing on stdout.
#[test]
fn vdiff_cli_an_out_that_cannot_be_written_is_exit_1() {
    let (name, paths) = nesting_packs().remove(0);
    let (outer, _, _, _) = outer_inner(&paths[0]);
    let state = scratch(&format!("diff-state-unwritable-{name}"));
    assert_eq!(
        metaspec_with(&state, &args(&["trust"], &paths, &[]))
            .status
            .code(),
        Some(0)
    );
    let out = scratch(&format!("diff-out-unwritable-{name}"))
        .join("zz-missing")
        .join("diff.json");
    let run = metaspec_with(
        &state,
        &args(
            &["diff"],
            &paths,
            &[&outer, &outer, "--out", out.to_str().unwrap()],
        ),
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert_eq!(run.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("cannot be written"), "{stderr}");
    assert!(stderr.contains("diff.json"), "{stderr}");
    assert!(run.stdout.is_empty());
    assert!(!out.exists());
}
