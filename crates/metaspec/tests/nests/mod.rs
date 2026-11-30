//! A part that nests a document by its digest (story:graph-nested-expand): each invented pack
//! under `fixtures/nests/`, extending one fixture pack, passes `metaspec pack check`, and its
//! render draws the nested document inside the part's box on the page of the document that
//! nests it; a part whose digest no document has is a plain box with one finding that does not
//! gate. No word of a pack is written here.

use super::{files, metaspec_with, page_data, repo, schema, scratch};
use serde_json::Value;
use std::ffi::OsString;
use std::path::PathBuf;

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

fn args(head: &[&str], [dir, manifest, base_dir, base_manifest]: &[PathBuf; 4]) -> Vec<OsString> {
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
    args
}

#[test]
fn each_pack_that_nests_passes_pack_check() {
    for (name, paths) in nesting_packs() {
        let state = scratch(&format!("nests-check-{name}"));
        let out = metaspec_with(&state, &args(&["pack", "check", "--json"], &paths));
        let report: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{name}: {e}: {}", String::from_utf8_lossy(&out.stderr)));
        assert_eq!(out.status.code(), Some(0), "{name}: {report}");
        assert_eq!(report["errors"], Value::Array(Vec::new()), "{name}");
    }
}

#[test]
fn the_render_draws_the_nested_document_in_the_part_and_a_stray_digest_as_a_finding() {
    for (name, paths) in nesting_packs() {
        let state = scratch(&format!("nests-state-{name}"));
        let out = scratch(&format!("nests-pages-{name}"));
        let trust = metaspec_with(&state, &args(&["trust"], &paths));
        assert_eq!(trust.status.code(), Some(0), "{name}");
        let mut head = vec![String::from("render")];
        head.extend(["--out".into(), out.to_string_lossy().into_owned()]);
        let head: Vec<&str> = head.iter().map(String::as_str).collect();
        let run = metaspec_with(&state, &args(&head, &paths));
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let (mut nested, mut stray) = (0, 0);
        for rel in files(&out)
            .into_iter()
            .filter(|f| f.ends_with(".html") && f.matches('/').count() == 1)
        {
            let data = page_data(&std::fs::read_to_string(out.join(&rel)).unwrap());
            for scene in data["scenes"].as_array().unwrap() {
                assert_eq!(
                    schema("metaspec-scene-1.schema.json", scene),
                    Vec::<String>::new(),
                    "{rel}"
                );
            }
            assert_eq!(
                schema("metaspec-graph-1.schema.json", &data["graph"]),
                Vec::<String>::new()
            );
            let parts = data["graph"]["parts"].as_array().unwrap();
            let Some(part) = parts.iter().find(|p| p.get("nests").is_some()) else {
                continue;
            };
            let id = part["id"].as_str().unwrap();
            let boxes: Vec<&Value> = data["scenes"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|s| s["boxes"].as_array().unwrap())
                .filter(|b| b["id"] == id)
                .collect();
            assert!(!boxes.is_empty(), "{rel}");
            let unknown: Vec<&Value> = data["findings"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|f| f["rule"] == "nest_unknown")
                .collect();
            if boxes.iter().any(|b| b.get("nested").is_some()) {
                nested += 1;
                assert!(unknown.is_empty(), "{rel}");
            } else {
                stray += 1;
                assert_eq!(unknown.len(), 1, "{rel}");
                assert_eq!(unknown[0]["gate"], false);
                assert_eq!(unknown[0]["subject"], format!("part:{id}"));
                assert_eq!(data["check"]["result"]["valid"], true, "{rel}");
            }
        }
        assert!(nested >= 1 && stray >= 1, "{name}: {nested} {stray}");
    }
}
