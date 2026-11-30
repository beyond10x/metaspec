//! Adversarial pass over `metaspec quality ratchet` (`story:quality-ratchet`).

use super::{metaspec, repo, scratch};
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

/// Every file under `dir`, relative to it.
fn files(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(read) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.push(
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// The story: "Where the files live, by the manifest's `visibility`" and "Nothing of a private
/// pack is written under the checkout." A private manifest that keeps the name of a pack
/// metaspec holds in the checkout (a fixture here; the same holds for a public pack of
/// `packs/`, made private with `yq '.visibility = "private"'`, the acceptance row's own method
/// without its rename) yields a report that does not say it is private, and the ratchet,
/// deciding by the name alone, writes the private pack's values and source digest under the
/// checkout's `quality/baselines/`. Red on the tree.
#[test]
fn adversary_quality_ratchet_keeps_a_private_manifest_out_of_the_checkout_whatever_its_name() {
    let dir = scratch("quality-ratchet-adv-private-name");
    let fixture = repo().join("fixtures/manifests/harbor.yaml");
    let text = std::fs::read_to_string(&fixture).unwrap();
    let private: String = text
        .lines()
        .map(|l| {
            if l.starts_with("visibility: ") {
                "visibility: private\n".to_string()
            } else {
                format!("{l}\n")
            }
        })
        .collect();
    assert!(private.contains("visibility: private\n") && private != text);
    let manifest = dir.join("private.yaml");
    std::fs::write(&manifest, &private).unwrap();

    let kpis = metaspec(&[
        OsString::from("quality"),
        "kpis".into(),
        "--manifest".into(),
        manifest.clone().into(),
        "--pack".into(),
        repo().join("fixtures/packs/harbor").into(),
        "--json".into(),
    ]);
    assert_eq!(
        kpis.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&kpis.stderr)
    );
    let report = dir.join("private-kpis.json");
    std::fs::write(&report, &kpis.stdout).unwrap();

    // A checkout as the ratchet finds one: the catalogue, the baseline schema, the fixture
    // manifests; no baselines.
    let checkout = dir.join("checkout");
    for sub in ["kpis", "schema", "fixtures/manifests", "quality/baselines"] {
        std::fs::create_dir_all(checkout.join(sub)).unwrap();
    }
    for file in [
        "kpis/catalogue.yaml",
        "schema/metaspec-quality-baseline-1.schema.json",
    ] {
        std::fs::copy(repo().join(file), checkout.join(file)).unwrap();
    }
    for entry in std::fs::read_dir(repo().join("fixtures/manifests"))
        .unwrap()
        .flatten()
    {
        std::fs::copy(
            entry.path(),
            checkout.join("fixtures/manifests").join(entry.file_name()),
        )
        .unwrap();
    }
    let state = dir.join("state");
    let held = Command::new(env!("CARGO_BIN_EXE_metaspec"))
        .current_dir(&checkout)
        .env("XDG_STATE_HOME", &state)
        .args([
            OsString::from("quality"),
            "ratchet".into(),
            report.clone().into(),
        ])
        .output()
        .unwrap();
    let under = files(&checkout.join("quality/baselines"));
    assert!(
        under.is_empty(),
        "a report of a manifest with `visibility: private` wrote under the checkout: {under:?}; exit {:?}; {}",
        held.status.code(),
        String::from_utf8_lossy(&held.stdout)
    );
}
