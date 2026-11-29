//! Adversary cases of story:journey-lanes (D217, D218). Invented words only: blocks `lock`,
//! a key `trips` of entries `{label, rider, route}`, link names `flow` and `drain`, finding
//! fields `trip`, `stop`, `why`.

use super::common::{compiled, copy_dir, repo, scratch};
use metaspec_core::graph;
use metaspec_core::manifest::parse;
use metaspec_core::pack::{BaseArgs, load_extending, read_manifest};
use serde_json::json;

/// D218 and the pack schema: a `findings.by`, `part` or `reason` that no finding list maps in
/// its `fields` refuses the manifest (`manifest_invalid`). `sequence_issues` skips a manifest
/// that inherits its tool through `extends`, and its comment says the inherited tool is checked
/// when the pack is loaded. The extending pack of `fixtures/extends/` inherits a tool whose one
/// finding list maps no field; its class gains a binding to three names nothing maps.
#[test]
fn lane_adversary_extending_manifest_binding_no_inherited_list_maps_is_refused() {
    let root = scratch("lane-adversary-extends-binding");
    copy_dir(&repo().join("fixtures/extends"), &root);
    let mut base = None;
    let mut extending = None;
    for entry in std::fs::read_dir(root.join("manifests")).unwrap() {
        let path = entry.unwrap().path();
        let m = read_manifest(&path).expect("a manifest of the pair");
        let dir = root.join(&m.pack);
        if m.extends.is_some() {
            extending = Some((dir, path, m));
        } else {
            base = Some((dir, path));
        }
    }
    let (base_dir, base_manifest) = base.expect("a base pack");
    let (dir, path, m) = extending.expect("an extending pack");
    assert!(m.tool.is_none(), "the extending pack inherits its tool");
    let mut value: serde_json::Value =
        serde_yaml_ng::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    value["documents"][0]["sequences"] = json!({
        "at": "trips", "name": "label", "steps": "route",
        "findings": {"by": "zz_trip", "part": "zz_stop", "reason": "zz_why"}
    });
    std::fs::write(&path, serde_yaml_ng::to_string(&value).unwrap()).unwrap();

    let refusal = match read_manifest(&path) {
        Err(issues) => issues,
        Ok(manifest) => {
            let (report, _) = load_extending(
                &dir,
                manifest,
                BaseArgs {
                    manifest: Some(&base_manifest),
                    dir: Some(&base_dir),
                },
                &compiled,
            );
            report.errors
        }
    };
    assert!(
        refusal
            .iter()
            .any(|i| i.code == "manifest_invalid" && i.message.contains("zz_trip")),
        "a binding to a field the inherited tool does not map is taken: {:?}",
        refusal
            .iter()
            .map(|i| format!("{} {}", i.code, i.message))
            .collect::<Vec<_>>()
    );
}

/// The consumer's grammar of a step (cloudspec 7a52ba1, `arch/journeys.rs`, `named`):
/// `from->to:carries` names the links from `from` to `to` that carry `carries`. A step that
/// names a `carries` no such link has names no link; `Graph::steps_of` resolves it to the link
/// of another name between the same ends, so the lane draws a solid edge labelled `flow` for a
/// step written `drain`, and `pack check` says nothing (`sequence_unknown_step` stays silent).
#[test]
fn lane_adversary_a_step_whose_carries_no_link_has_names_no_link() {
    let text = "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\ndocuments:\n  - { class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, sequences: { at: trips, name: label, start: rider, steps: route } }\n";
    let class = parse(text).unwrap().documents.remove(0);
    let doc = json!({
        "n": "canal",
        "parts": {"r1": {"block": "lock"}, "l1": {"block": "lock"}, "b1": {"block": "lock"}},
        "links": [
            {"from": "r1", "to": "l1", "carries": "flow"},
            {"from": "l1", "to": "b1", "carries": "flow"},
        ],
        "trips": [{"label": "t1", "rider": "r1", "route": ["r1->l1:flow", "l1->b1:drain"]}],
    });
    let g = graph::read(&class, "d/x.yaml", &doc);
    let resolved: Vec<Option<&str>> = g
        .steps_of(&g.sequences[0])
        .into_iter()
        .map(|l| l.map(|l| l.id.as_str()))
        .collect();
    assert_eq!(
        resolved,
        [Some("r1->l1:flow"), None],
        "the step l1->b1:drain names no link: no link from l1 to b1 carries drain"
    );
}
