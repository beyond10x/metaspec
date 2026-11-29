//! Both fixture packs load with the counts their expectation names, no warning, and a report
//! that follows `metaspec-pack-check/1`.

use super::common::{
    block_names, codes, expected, load_changed, load_pack, load_with_aliases, packs, repo,
    schema_errors, scratch,
};
use metaspec_core::report::ToolState;
use metaspec_core::words::{Kind, words};
use std::collections::BTreeMap;

#[test]
fn every_fixture_pack_loads_with_its_expected_counts() {
    for (name, dir) in packs() {
        let (report, pack) = load_pack(&dir);
        assert!(report.valid, "{name}: {:?}", report.errors);
        assert!(pack.is_some(), "{name}");
        assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);
        let want = expected(&name);
        let got = serde_json::to_value(report.counts.as_ref().expect("counts")).unwrap();
        assert_eq!(got, want["counts"], "{name}");
        assert_eq!(report.level, want["level"].as_str(), "{name}");
        let state = serde_json::to_value(report.tool.as_ref().expect("a tool row").state).unwrap();
        assert_eq!(state, want["tool_state"], "{name}");
    }
}

#[test]
fn the_fixture_packs_differ_in_containment_and_kpi_fields() {
    let manifests: Vec<_> = packs()
        .into_iter()
        .map(|(_, dir)| load_pack(&dir).1.expect("loads").manifest)
        .collect();
    let contains: Vec<_> = manifests
        .iter()
        .flat_map(|m| m.documents.iter().filter_map(|c| c.contain.clone()))
        .map(|c| (c.inside.is_some(), c.per.is_some()))
        .collect();
    assert!(
        contains.iter().any(|&(inside, _)| inside)
            && contains.iter().any(|&(inside, per)| !inside && per),
        "one pack contains with `in`, another with `per` only: {contains:?}"
    );
    let measures: Vec<_> = manifests
        .iter()
        .filter_map(|m| m.kpis.as_ref().map(|k| k.fields.measure.clone()))
        .collect();
    assert!(measures.windows(2).all(|w| w[0] != w[1]), "{measures:?}");
    let with_families = manifests
        .iter()
        .filter(|m| {
            m.presentation
                .as_ref()
                .is_some_and(|p| !p.families.is_empty())
        })
        .count();
    assert!(with_families >= 1 && with_families < manifests.len());
}

#[test]
fn the_report_of_every_fixture_pack_follows_its_schema() {
    for (name, dir) in packs() {
        let (report, _) = load_pack(&dir);
        let value = serde_json::to_value(&report).unwrap();
        assert_eq!(
            schema_errors("metaspec-pack-check-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
    }
}

#[test]
fn a_refused_report_follows_the_schema() {
    let (_, dir) = packs().remove(0);
    let (report, pack) = load_changed(&dir, |m| {
        m.blocks.as_mut().unwrap().path = String::from("../elsewhere")
    });
    assert!(!report.valid);
    assert!(pack.is_none());
    let value = serde_json::to_value(&report).unwrap();
    assert_eq!(
        schema_errors("metaspec-pack-check-1.schema.json", &value),
        Vec::<String>::new()
    );
}

#[test]
fn a_block_left_out_of_every_family_is_named() {
    for (name, dir) in packs() {
        let (_, pack) = load_pack(&dir);
        let pack = pack.expect("loads");
        let Some(first) = pack
            .manifest
            .presentation
            .as_ref()
            .and_then(|p| p.families.keys().next().cloned())
        else {
            continue;
        };
        let (report, _) = load_changed(&dir, |m| {
            let families = &mut m.presentation.as_mut().unwrap().families;
            families.get_mut(&first).unwrap().blocks.remove(0);
        });
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            vec!["block_in_no_family"],
            "{name}"
        );
    }
}

#[test]
fn a_block_in_two_families_and_an_unknown_block_are_named() {
    for (name, dir) in packs() {
        let (_, pack) = load_pack(&dir);
        let pack = pack.expect("loads");
        let Some(presentation) = pack.manifest.presentation.clone() else {
            continue;
        };
        if presentation.families.len() < 2 {
            continue;
        }
        let keys: Vec<String> = presentation.families.keys().cloned().collect();
        let (report, _) = load_changed(&dir, |m| {
            let families = &mut m.presentation.as_mut().unwrap().families;
            let moved = families[&keys[0]].blocks[0].clone();
            families.get_mut(&keys[1]).unwrap().blocks.push(moved);
            families
                .get_mut(&keys[1])
                .unwrap()
                .blocks
                .push(String::from("no_such_block_anywhere"));
        });
        let mut got = codes(&report.warnings);
        got.sort();
        assert_eq!(
            got,
            vec!["block_in_two_families", "family_unknown_block"],
            "{name}"
        );
    }
}

#[test]
fn a_tool_that_cannot_be_started_is_named_and_nothing_is_run() {
    for (name, dir) in packs() {
        let (report, _) = load_changed(&dir, |m| {
            m.tool.as_mut().expect("a fixture tool").run[0] =
                String::from("no-such-program-on-any-path");
        });
        assert!(report.valid, "{name}");
        assert_eq!(
            report.tool.as_ref().unwrap().state,
            ToolState::NotFound,
            "{name}"
        );
        assert_eq!(codes(&report.warnings), vec!["tool_not_started"], "{name}");

        let (report, _) = load_changed(&dir, |m| {
            m.tool.as_mut().unwrap().run = vec![String::from("./blocks/system.yaml")];
        });
        assert_eq!(
            report.tool.as_ref().unwrap().state,
            ToolState::NotFound,
            "{name}: not executable"
        );
    }
}

#[test]
fn an_empty_class_and_a_view_of_an_unknown_block_are_named() {
    for (name, dir) in packs() {
        let mut had_view = false;
        let (report, _) = load_changed(&dir, |m| {
            m.documents[0].paths = vec![String::from("nowhere/*.yaml")];
            if let Some(view) = m.documents[0].views.first_mut() {
                view.blocks.push(String::from("no_such_block_anywhere"));
                had_view = true;
            }
        });
        assert!(report.valid, "{name}");
        let mut want = vec!["class_empty"];
        if had_view {
            want.push("view_unknown_block");
        }
        assert_eq!(codes(&report.warnings), want, "{name}");
    }
}

#[test]
fn hub_block_the_blocks_do_not_have_is_named_like_a_view_block() {
    for (name, dir) in packs() {
        let (report, _) = load_changed(&dir, |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.hubs = Some(metaspec_core::manifest::Hubs {
                blocks: vec![String::from("no_such_block_anywhere")],
                ..Default::default()
            });
        });
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            vec!["view_unknown_block"],
            "{name}"
        );
        assert!(
            report.warnings[0]
                .message
                .contains("no_such_block_anywhere"),
            "{name}: {:?}",
            report.warnings
        );
    }
}

#[test]
fn region_collapse_block_the_blocks_do_not_have_is_named_like_a_view_block() {
    for (name, dir) in packs() {
        let (report, _) = load_changed(&dir, |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.collapse = Some(metaspec_core::manifest::Collapse::Blocks(
                metaspec_core::manifest::CollapseBlocks {
                    blocks: vec![String::from("no_such_block_anywhere")],
                    groups: Vec::new(),
                },
            ));
        });
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            vec!["view_unknown_block"],
            "{name}"
        );
        assert!(
            report.warnings[0]
                .message
                .contains("no_such_block_anywhere"),
            "{name}: {:?}",
            report.warnings
        );
    }
}

#[test]
fn region_collapse_of_no_region_and_of_a_region_named_edges_are_named() {
    use metaspec_core::manifest::{Collapse, Every};
    let mut tested = 0;
    for (name, fixture) in packs() {
        let manifest = metaspec_core::pack::read_manifest(&super::common::manifest_of(&fixture))
            .expect("manifest");
        let class = &manifest.documents[0];
        let Some(inside) = class.contain.as_ref().and_then(|c| c.inside.clone()) else {
            continue;
        };
        let per = class.contain.as_ref().and_then(|c| c.per.clone());
        let dir = super::common::scratch(&format!("region-warnings-{name}")).join(&name);
        super::common::copy_dir(&fixture, &dir);
        // One document more: a region `edges` with one part in it, and a part another part is
        // only `per` (when the class has `per`).
        let mut parts = serde_json::json!({
            "edges": { "block": "zz_kilo" },
            "zz_inner": { "block": "zz_kilo", inside.as_str(): "edges" },
            "zz_host": { "block": "zz_kilo" },
        });
        if let Some(per) = &per {
            parts["zz_each"] = serde_json::json!({ "block": "zz_kilo", per.as_str(): "zz_host" });
        }
        let doc = serde_json::json!({ class.name.as_str(): "zz", "parts": parts, "links": [] });
        let path = class.paths[0].replace('*', "zz-region-edges");
        std::fs::write(dir.join(&path), doc.to_string()).unwrap();

        let with = |collapse: Collapse| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.blocks.clear();
                view.collapse = Some(collapse);
            })
            .0
        };
        let ids = |list: &[&str]| Collapse::Parts(list.iter().map(|s| s.to_string()).collect());
        let report = with(ids(&["edges", "zz_host", "zz_nowhere"]));
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            vec![
                "view_unknown_collapse",
                "view_unknown_collapse",
                "view_region_edges"
            ],
            "{name}: {:?}",
            report.warnings
        );
        assert!(report.warnings[0].message.contains("zz_host"), "{name}");
        assert!(report.warnings[1].message.contains("zz_nowhere"), "{name}");
        assert!(
            report.warnings[2].message.contains("edges")
                && report.warnings[2].message.contains(&path),
            "{name}: {}",
            report.warnings[2].message
        );
        let report = with(Collapse::Every(Every::All));
        assert_eq!(codes(&report.warnings), vec!["view_region_edges"], "{name}");
        let report = with(ids(&["zz_inner"]));
        assert_eq!(
            codes(&report.warnings),
            vec!["view_unknown_collapse"],
            "{name}: a part no part sits in is no region"
        );
        let (report, _) = load_changed(&fixture, |m| {
            let view = m.documents[0].views.first_mut().expect("a view");
            view.blocks.clear();
            view.collapse = Some(Collapse::Every(Every::All));
        });
        assert!(
            report.warnings.is_empty(),
            "{name}: no region named edges in the fixture: {:?}",
            report.warnings
        );
        tested += 1;
    }
    assert!(tested >= 1, "a fixture class contains by `in`");
}

/// `collapse: { groups: [...] }` of `(block, by)` entries.
fn groups(entries: &[(&str, Option<&str>)]) -> metaspec_core::manifest::Collapse {
    use metaspec_core::manifest::{Collapse, CollapseBlocks, CollapseGroup};
    Collapse::Blocks(CollapseBlocks {
        blocks: Vec::new(),
        groups: entries
            .iter()
            .map(|(block, by)| CollapseGroup {
                block: block.to_string(),
                by: by.map(String::from),
            })
            .collect(),
    })
}

#[test]
fn group_unknown_block_and_field_are_named() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        // A block with a part in a document of the first class.
        let block = pack.documents[0]
            .iter()
            .filter_map(|d| d.value.as_ref())
            .flat_map(|v| metaspec_core::graph::read(class, "d.yaml", v).parts)
            .find_map(|p| p.block)
            .expect("a part with a block");
        let with = |entries: &[(&str, Option<&str>)], hub: bool| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.blocks.clear();
                view.hubs = hub.then(|| metaspec_core::manifest::Hubs {
                    blocks: vec![block.clone()],
                    ..Default::default()
                });
                view.collapse = Some(groups(entries));
            })
            .0
        };
        let report = with(&[("no_such_block_anywhere", None)], false);
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            vec!["view_unknown_block"],
            "{name}"
        );
        assert!(
            report.warnings[0]
                .message
                .contains("no_such_block_anywhere")
        );

        let report = with(&[(block.as_str(), Some("zz_no_such_field"))], false);
        assert_eq!(
            codes(&report.warnings),
            vec!["view_unknown_group_field"],
            "{name}: {:?}",
            report.warnings
        );
        assert!(
            report.warnings[0].message.contains("zz_no_such_field")
                && report.warnings[0].message.contains(&block),
            "{name}: {}",
            report.warnings[0].message
        );

        let report = with(&[(block.as_str(), None)], true);
        assert_eq!(
            codes(&report.warnings),
            vec!["view_group_hub"],
            "{name}: {:?}",
            report.warnings
        );
        assert!(report.warnings[0].message.contains(&block), "{name}");

        let report = with(&[(block.as_str(), None)], false);
        assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);

        let (report, _) =
            super::common::load_with_aliases_and(&dir, &[("zz_alias_word", block.as_str())], |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.blocks.clear();
                view.collapse = Some(groups(&[("zz_alias_word", None)]));
            });
        assert_eq!(
            codes(&report.warnings),
            vec!["view_alias_block"],
            "{name}: {:?}",
            report.warnings
        );
    }
}

/// D352: `view_unknown_group_field` reads `by` as the layout does, a path: it fires when no part
/// of the block resolves the path (a key at every segment; an empty list and a mapping count;
/// on a list only a position written as `Marker.path` writes it, D357).
/// On a copy of each fixture pack with a document of invented words beside a document of the
/// first class.
#[test]
fn group_by_path_is_known_when_a_part_resolves_it() {
    for (name, fixture) in packs() {
        let pack = load_pack(&fixture).1.expect("loads");
        let class = &pack.manifest.documents[0];
        let block = pack.documents[0]
            .iter()
            .filter_map(|d| d.value.as_ref())
            .flat_map(|v| metaspec_core::graph::read(class, "d.yaml", v).parts)
            .find_map(|p| p.block)
            .expect("a part with a block");
        let field = pack.manifest.blocks().fields()[0].clone();
        let folder = pack.documents[0][0]
            .path
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .expect("a folder");
        let key = class.name.clone();
        let dir = scratch(&format!("group-by-path-{name}")).join(&name);
        super::common::copy_dir(&fixture, &dir);
        std::fs::write(
            dir.join(&folder).join("zz_path.yaml"),
            format!(
                "{key}: zz_path\nparts:\n  zz_one: {{ {field}: {block}, zz_nest: {{ zz_list: [zz_a, zz_b], zz_empty: [] }} }}\n  zz_two: {{ {field}: {block}, zz_nest: {{ zz_list: [zz_a] }} }}\n"
            ),
        )
        .unwrap();
        let warned = |by: &str| {
            let (report, _) = load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.blocks.clear();
                view.hubs = None;
                view.collapse = Some(groups(&[(block.as_str(), Some(by))]));
            });
            assert!(report.valid, "{name}: {:?}", report.errors);
            report
                .warnings
                .iter()
                .filter(|w| w.code == "view_unknown_group_field")
                .count()
        };
        for by in [
            "zz_nest.zz_list",
            "zz_nest.zz_list.0",
            "zz_nest.zz_list.1",
            "zz_nest.zz_empty",
            "zz_nest",
        ] {
            assert_eq!(warned(by), 0, "{name}: a part resolves {by}");
        }
        for by in [
            "zz_nest.zz_nope",
            "zz_nest.zz_list.2",
            "zz_nest.zz_list.zz_a",
            "zz_nest.zz_list.01",
            "zz_nest.zz_list.+0",
        ] {
            assert_eq!(warned(by), 1, "{name}: no part resolves {by}");
        }
    }
}

#[test]
fn wrap_on_nested_is_named() {
    use metaspec_core::manifest::Layout;
    for (name, dir) in packs() {
        let with = |layout: Layout| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.wrap = Some(4);
            })
            .0
        };
        let report = with(Layout::Nested);
        assert!(report.valid, "{name}");
        assert_eq!(
            codes(&report.warnings),
            vec!["view_wrap_nested"],
            "{name}: {:?}",
            report.warnings
        );
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        assert_eq!(
            report.warnings[0].subject,
            format!("view:{}/{}", class.class, class.views[0].id),
            "{name}: the warning names the view"
        );
        let report = with(Layout::Rows);
        assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);
    }
}

/// A copy of the fixture pack with a block `edges` more and one document more of three parts
/// `zz_e1`..`zz_e3` of that block, in no region, each with a field `zone`. Returns the copy and
/// the path of the new document.
fn pack_with_edges_parts(
    name: &str,
    fixture: &std::path::Path,
    tag: &str,
) -> (std::path::PathBuf, String) {
    let manifest =
        metaspec_core::pack::read_manifest(&super::common::manifest_of(fixture)).expect("manifest");
    let class = &manifest.documents[0];
    let dir = super::common::scratch(&format!("{tag}-{name}")).join(name);
    super::common::copy_dir(fixture, &dir);
    // A block `edges` more: one domain of the blocks, in the layer of the last block.
    let blocks = dir.join(&manifest.blocks().path);
    let prefix = manifest.blocks().strip_prefix.clone().unwrap_or_default();
    let inputs = std::fs::read_to_string(blocks.join("ess-inputs.yaml")).unwrap();
    let last = inputs
        .lines()
        .filter_map(|l| l.trim().strip_prefix("- "))
        .rfind(|l| l.contains('/'))
        .expect("a block file in a layer");
    let layer = last.rsplit_once('/').unwrap().0;
    std::fs::write(
            blocks.join(layer).join("edges.yaml"),
            format!(
                "domain: {prefix}edges\n\nsummary: A block named edges.\n\nnaming:\n  wire: edges\n  display: Edges\n"
            ),
        )
        .unwrap();
    std::fs::write(
        blocks.join("ess-inputs.yaml"),
        inputs.replace(
            &format!("  - {last}\n"),
            &format!("  - {last}\n  - {layer}/edges.yaml\n"),
        ),
    )
    .unwrap();
    let system = std::fs::read_to_string(blocks.join("system.yaml")).unwrap();
    let system = system.replacen("domains:\n", &format!("domains:\n  - {prefix}edges\n"), 1);
    std::fs::write(blocks.join("system.yaml"), system).unwrap();
    // One document more: three parts of the block `edges`, in no region, each with a field
    // `zone`.
    let parts = serde_json::json!({
        "zz_e1": { "block": "edges", "zone": "a" },
        "zz_e2": { "block": "edges", "zone": "a" },
        "zz_e3": { "block": "edges", "zone": "b" },
    });
    let doc = serde_json::json!({ class.name.as_str(): "zz", "parts": parts, "links": [] });
    let path = class.paths[0].replace('*', "zz-group-edges");
    std::fs::write(dir.join(&path), doc.to_string()).unwrap();
    (dir, path)
}

/// Makes the first view group the block `edges` (without `by` when `by` is `None`), with the
/// view's blocks cleared and `edges` added to the first family.
fn group_edges(m: &mut metaspec_core::manifest::Manifest, by: Option<&str>) {
    let view = m.documents[0].views.first_mut().expect("a view");
    view.blocks.clear();
    view.hubs = None;
    view.collapse = Some(groups(&[("edges", by)]));
    if let Some(family) = m
        .presentation
        .as_mut()
        .and_then(|p| p.families.values_mut().next())
    {
        family.blocks.push(String::from("edges"));
    }
}

#[test]
fn group_named_edges_is_named() {
    let mut tested = 0;
    for (name, fixture) in packs() {
        let (dir, path) = pack_with_edges_parts(&name, &fixture, "group-warnings");
        let with = |by: Option<&str>| load_changed(&dir, |m| group_edges(m, by)).0;
        let report = with(None);
        assert!(report.valid, "{name}: {:?}", report.errors);
        assert_eq!(
            codes(&report.warnings),
            vec!["view_region_edges"],
            "{name}: {:?}",
            report.warnings
        );
        assert!(
            report.warnings[0].message.contains("edges")
                && report.warnings[0].message.contains(&path),
            "{name}: {}",
            report.warnings[0].message
        );
        let report = with(Some("zone"));
        assert_eq!(
            codes(&report.warnings),
            Vec::<&str>::new(),
            "{name}: {:?}",
            report.warnings
        );
        tested += 1;
    }
    assert!(tested >= 2, "both fixture packs");
}

/// Two of the three `edges` parts are hubs. Layout rows leaves them out of the group, which then
/// has one member and makes no box; a matrix drops `hubs`, so all three are members and the group
/// would take the id `edges`.
#[test]
fn matrix_group_named_edges_counts_hub_parts() {
    use metaspec_core::manifest::{Hubs, Layout};
    let mut tested = 0;
    for (name, fixture) in packs() {
        let (dir, _) = pack_with_edges_parts(&name, &fixture, "matrix-group-edges");
        let with = |layout: Layout| {
            load_changed(&dir, |m| {
                group_edges(m, None);
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.wrap = None;
                view.targets = None;
                view.hubs = Some(Hubs {
                    parts: vec![String::from("zz_e1"), String::from("zz_e2")],
                    ..Default::default()
                });
            })
            .0
        };
        let report = with(Layout::Rows);
        assert!(report.valid, "{name}: {:?}", report.errors);
        assert_eq!(
            codes(&report.warnings),
            Vec::<&str>::new(),
            "{name}: {:?}",
            report.warnings
        );
        let report = with(Layout::Matrix);
        let mut got = codes(&report.warnings);
        got.sort_unstable();
        assert_eq!(
            got,
            vec!["view_hubs_matrix", "view_region_edges"],
            "{name}: {:?}",
            report.warnings
        );
        tested += 1;
    }
    assert!(tested >= 2, "both fixture packs");
}

#[test]
fn a_kpi_without_the_measure_field_is_named() {
    for (name, dir) in packs() {
        let (report, _) = load_changed(&dir, |m| {
            m.kpis.as_mut().expect("a catalogue").fields.measure = String::from("not_a_field");
        });
        let kpis = report.counts.as_ref().unwrap().kpis;
        let got = codes(&report.warnings);
        assert_eq!(got.len(), kpis, "{name}");
        assert!(got.iter().all(|c| *c == "kpi_without_measure"), "{name}");
    }
}

#[test]
fn the_words_of_every_fixture_pack_are_counted_by_kind() {
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for (kind, _) in words(&pack) {
            *counts.entry(kind.as_str()).or_default() += 1;
        }
        let want = expected(&name);
        for kind in [Kind::Block, Kind::Layer, Kind::Link, Kind::Kpi, Kind::Rule] {
            assert_eq!(
                counts.get(kind.as_str()).copied().unwrap_or(0) as u64,
                want["words"][kind.as_str()].as_u64().unwrap(),
                "{name}: {}",
                kind.as_str()
            );
        }
    }
}

#[test]
fn the_fixture_packs_share_no_word() {
    let all: Vec<_> = packs()
        .into_iter()
        .map(|(_, dir)| {
            words(&load_pack(&dir).1.expect("loads"))
                .into_iter()
                .map(|(_, w)| w)
                .collect::<std::collections::BTreeSet<_>>()
        })
        .collect();
    let shared: Vec<_> = all[0].intersection(&all[1]).collect();
    assert!(shared.is_empty(), "{shared:?}");
}

#[test]
fn alias_keys_are_words_of_the_pack() {
    for (name, dir) in packs() {
        let blocks = block_names(&dir);
        let (report, pack) = load_with_aliases(&dir, &[("zz_alias_word", &blocks[0])]);
        assert!(report.valid, "{name}: {:?}", report.errors);
        let words = words(&pack.expect("loads"));
        assert!(
            words.contains(&(Kind::Block, String::from("zz_alias_word"))),
            "{name}: a key of blocks.aliases is a block word of the pack, so the vocabulary check sees it"
        );
    }
}

/// Every subject prefix the loader writes into an issue of `metaspec pack check` (a literal
/// `format!("<prefix>:{…}")` in `pack.rs`) is named by the schema's description of a subject.
#[test]
fn every_subject_prefix_of_the_loader_is_named_in_the_pack_check_schema() {
    let source =
        std::fs::read_to_string(repo().join("crates/metaspec-core/src/pack.rs")).expect("pack.rs");
    let schema: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json")).unwrap(),
    )
    .unwrap();
    let described = schema["$defs"]["issue"]["properties"]["subject"]["description"]
        .as_str()
        .expect("a description of the subject");
    let mut prefixes = std::collections::BTreeSet::new();
    for piece in source.split("format!(\"").skip(1) {
        let head: String = piece
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_')
            .collect();
        if !head.is_empty() && piece[head.len()..].starts_with(":{") {
            prefixes.insert(head);
        }
    }
    assert!(prefixes.len() >= 5, "{prefixes:?}");
    let missing: Vec<_> = prefixes
        .iter()
        .filter(|p| !described.contains(&format!("{p}:<")))
        .collect();
    assert!(missing.is_empty(), "not named in the schema: {missing:?}");
}

#[test]
fn matrix_wrap_hubs_and_targets_elsewhere_are_named() {
    use metaspec_core::manifest::{Hubs, Layout, Targets};
    let schema = std::fs::read_to_string(repo().join("schema/metaspec-pack-check-1.schema.json"))
        .expect("the pack check schema");
    for code in [
        "view_wrap_matrix",
        "view_hubs_matrix",
        "view_targets_not_matrix",
    ] {
        assert!(schema.contains(code), "the schema names {code}");
    }
    for (name, dir) in packs() {
        let with = |layout: Layout, wrap: Option<usize>, hubs: bool, targets: bool| {
            load_changed(&dir, |m| {
                let view = m.documents[0].views.first_mut().expect("a view");
                view.layout = layout;
                view.wrap = wrap;
                view.hubs = hubs.then(|| Hubs {
                    in_degree: Some(2),
                    ..Hubs::default()
                });
                view.collapse = None;
                view.targets = targets.then(|| Targets {
                    in_degree: Some(2),
                    parts: Vec::new(),
                });
            })
            .0
        };
        let pack = load_pack(&dir).1.expect("loads");
        let class = &pack.manifest.documents[0];
        let subject = format!("view:{}/{}", class.class, class.views[0].id);

        let report = with(Layout::Matrix, None, false, true);
        assert!(report.valid, "{name}");
        assert!(report.warnings.is_empty(), "{name}: {:?}", report.warnings);

        for (wrap, hubs, want) in [
            (Some(3), false, vec!["view_wrap_matrix"]),
            (None, true, vec!["view_hubs_matrix"]),
            (Some(3), true, vec!["view_hubs_matrix", "view_wrap_matrix"]),
        ] {
            let report = with(Layout::Matrix, wrap, hubs, false);
            assert!(report.valid, "{name}");
            let mut got = codes(&report.warnings);
            got.sort_unstable();
            assert_eq!(got, want, "{name}: {:?}", report.warnings);
            assert!(
                report.warnings.iter().all(|w| w.subject == subject),
                "{name}: the warning names the view"
            );
        }

        for layout in [Layout::Rows, Layout::Nested] {
            let report = with(layout, None, false, true);
            assert_eq!(
                codes(&report.warnings),
                vec!["view_targets_not_matrix"],
                "{name}: {:?}",
                report.warnings
            );
            assert_eq!(report.warnings[0].subject, subject, "{name}");
        }
    }
}
