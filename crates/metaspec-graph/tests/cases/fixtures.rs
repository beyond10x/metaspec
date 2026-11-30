//! Every committed `fixtures/expected/<pack>/graphs/*.json` reads in and each predicate equals
//! its oracle on it (acceptance row 4). The edge types and the layers (each part's `block`) come
//! from the files; a mismatch is named `<pack>/<file>`.

use crate::cases::compare::{
    assert_none, cycles_case, diff_case, layers_case, project_case, reach_case, tree_case,
};
use metaspec_graph::{EdgeTypes, Graph, Parent};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// `(<pack>/<file>, path)` of every committed fixture graph, sorted.
fn fixture_graphs() -> Vec<(String, PathBuf)> {
    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/expected");
    let mut out = Vec::new();
    for pack in std::fs::read_dir(&expected).expect("fixtures/expected") {
        let pack = pack.expect("an entry").path();
        let graphs = pack.join("graphs");
        if !graphs.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&graphs).expect("a graphs directory") {
            let file = file.expect("an entry").path();
            if file.extension().is_some_and(|e| e == "json") {
                let name = |p: &Path| p.file_name().unwrap().to_string_lossy().into_owned();
                out.push((format!("{}/{}", name(&pack), name(&file)), file));
            }
        }
    }
    out.sort();
    out
}

/// Every mismatch of every predicate on one fixture graph, each prefixed with its name.
fn fixture_mismatches(name: &str, text: &str) -> Vec<String> {
    let (g, document) = match (
        serde_json::from_str::<Graph>(text),
        serde_json::from_str::<Value>(text),
    ) {
        (Ok(g), Ok(v)) => (g, v),
        (Err(e), _) | (_, Err(e)) => return vec![format!("{name}: does not read in: {e}")],
    };
    let types: Vec<String> = g
        .links
        .iter()
        .filter_map(|l| l.carries.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut choices = vec![EdgeTypes::All, EdgeTypes::Only(BTreeSet::new())];
    choices.extend(types.iter().map(|t| EdgeTypes::only([t.clone()])));

    let mut found = Vec::new();
    for types in &choices {
        found.extend(cycles_case(&g, types));
        found.extend(reach_case(&g, types));
        found.extend(project_case(&g, types));
        for parent in [Parent::From, Parent::To] {
            found.extend(tree_case(&g, types, parent));
        }
    }

    let mut layer_of = BTreeMap::new();
    for part in document["parts"].as_array().into_iter().flatten() {
        if let (Some(id), Some(block)) = (part["id"].as_str(), part["block"].as_str()) {
            layer_of.insert(id.to_string(), block.to_string());
        }
    }
    let mut allowed: BTreeSet<(String, String)> =
        layer_of.values().map(|l| (l.clone(), l.clone())).collect();
    for link in &g.links {
        if let (Some(f), Some(t)) = (&link.from, &link.to)
            && link.carries.as_ref() == types.first()
            && let (Some(a), Some(b)) = (layer_of.get(f), layer_of.get(t))
        {
            allowed.insert((a.clone(), b.clone()));
        }
    }
    found.extend(layers_case(&g, &layer_of, &allowed));
    found.extend(layers_case(&g, &layer_of, &BTreeSet::new()));

    let mut edited = g.clone();
    if !edited.links.is_empty() {
        edited.links.remove(0);
    }
    if !edited.parts.is_empty() {
        edited.parts.remove(0);
    }
    found.extend(diff_case(&g, &g));
    found.extend(diff_case(&g, &edited));
    found.extend(diff_case(&edited, &g));

    found.into_iter().map(|m| format!("{name}: {m}")).collect()
}

#[test]
fn every_committed_fixture_graph_passes_every_predicate() {
    let graphs = fixture_graphs();
    assert!(
        !graphs.is_empty(),
        "no fixtures/expected/<pack>/graphs/*.json"
    );
    let packs: BTreeSet<&str> = graphs
        .iter()
        .filter_map(|(name, _)| name.split('/').next())
        .collect();
    let mut mismatches = Vec::new();
    for (name, path) in &graphs {
        let text = std::fs::read_to_string(path).expect("a fixture graph");
        for m in fixture_mismatches(name, &text) {
            mismatches.push(m);
        }
    }
    println!(
        "checked {} fixture graph(s) of {} pack(s)",
        graphs.len(),
        packs.len()
    );
    assert_none(mismatches);
}

#[test]
fn a_mismatch_names_the_pack_and_the_file() {
    let found = fixture_mismatches("zz_pack/zz_file.json", r#"{"parts": 1}"#);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("zz_pack/zz_file.json: "),
        "{}",
        found[0]
    );
}
