//! The manifest: the schema and the decoder agree, and a manifest the schema refuses is
//! refused with the place named.

use super::common::{
    block_names, load_pack, load_with_aliases, load_with_aliases_and, manifest_of, packs, repo,
    schema_errors, scratch,
};
use metaspec_core::known;
use metaspec_core::manifest::{self, PALETTE, Visibility, parse};
use serde_json::Value;

fn minimal() -> String {
    String::from(
        "format: metaspec-pack/1\npack: sample\ntitle: Sample\nvisibility: public\nblocks: { path: b }\n",
    )
}

#[test]
fn every_fixture_manifest_follows_the_schema_and_decodes() {
    for (name, dir) in packs() {
        let text = std::fs::read_to_string(manifest_of(&dir)).unwrap();
        let value: Value = serde_yaml_ng::from_str(&text).unwrap();
        assert_eq!(
            schema_errors("metaspec-pack-1.schema.json", &value),
            Vec::<String>::new(),
            "{name}"
        );
        let m = parse(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(m.pack, name);
    }
}

#[test]
fn every_manifest_under_packs_is_known_public_and_named_after_its_pack() {
    let mut files: Vec<String> = std::fs::read_dir(repo().join("packs"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    let names: Vec<String> = files
        .iter()
        .map(|f| {
            f.strip_suffix(".yaml")
                .unwrap_or_else(|| panic!("packs/ holds manifests only: {f}"))
                .to_string()
        })
        .collect();
    assert!(!names.is_empty());
    assert_eq!(names, known::names());
    for name in &names {
        let text = std::fs::read_to_string(repo().join(format!("packs/{name}.yaml"))).unwrap();
        assert_eq!(known::manifest(name), Some(text.as_str()), "{name}");
        let m = parse(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(&m.pack, name);
        assert_eq!(
            m.visibility,
            Visibility::Public,
            "{name}: packs/ holds public packs only"
        );
    }
    assert_eq!(known::manifest("no-such-pack"), None);
}

#[test]
fn a_check_adapter_takes_each_subject_rule_alone() {
    let with = |subject: &str| {
        format!(
            "{}tool:\n  run: [t]\n  verbs:\n    check:\n      findings:\n        - {{ at: /f, rule: \"{{/r}}\", gate: true, message: m, subject: {subject} }}\n",
            minimal()
        )
    };
    assert!(parse(&with("document")).is_ok());
    assert!(parse(&with("{ id: \"{/s}\" }")).is_ok());
    assert!(
        parse(&with(
            "{ id: \"{/s}\", link_when_contains: \"->\", unknown: document }"
        ))
        .is_ok()
    );
    assert!(
        parse(&with(
            "{ id: \"{/s}\", kind: \"{/k}\", kinds: { a: part, b: link } }"
        ))
        .is_ok()
    );
    assert!(
        parse(&with("part")).is_err(),
        "a fixed subject is the document"
    );
    assert!(
        parse(&with(
            "{ id: \"{/s}\", link_when_contains: \"->\", kind: \"{/k}\", kinds: { a: part } }"
        ))
        .is_err(),
        "two rules at once"
    );
    assert!(
        parse(&with("{ id: \"{/s}\", kind: \"{/k}\" }")).is_err(),
        "kind without kinds"
    );
    assert!(parse(&with("{ id: \"{/s}\", kinds: { a: elsewhere } }")).is_err());
    assert!(parse(&with("{ id: \"{/s}\", unknown: drop }")).is_err());
    let m = parse(&format!(
        "{}tool:\n  run: [t]\n  verbs:\n    check: {{}}\n",
        minimal()
    ))
    .unwrap();
    assert_eq!(m.level(), "L3");
    assert_eq!(m.tool.unwrap().verbs.check.unwrap().exit_codes(), vec![0]);
    let m = parse(&format!("{}tool:\n  run: [t]\n", minimal())).unwrap();
    assert_eq!(m.level(), "L0", "a tool without a verb adds no level");
    assert!(
        parse(&format!(
            "{}tool:\n  run: [t]\n  verbs:\n    describe: {{}}\n",
            minimal()
        ))
        .is_err(),
        "a verb metaspec does not offer"
    );
    assert!(
        parse(&format!(
            "{}tool:\n  run: [t]\n  verbs:\n    check: {{ at: \"0\" }}\n",
            minimal()
        ))
        .is_err(),
        "a pointer starts with a slash"
    );
}

#[test]
fn the_embedded_schema_is_the_file_in_schema() {
    let file = std::fs::read_to_string(repo().join("schema/metaspec-pack-1.schema.json")).unwrap();
    assert_eq!(file, manifest::SCHEMA);
}

#[test]
fn the_palette_is_the_colour_list_of_the_schema() {
    let schema: Value = serde_json::from_str(manifest::SCHEMA).unwrap();
    let colours: Vec<&str> = schema["$defs"]["colour"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(colours, PALETTE);
}

#[test]
fn a_minimal_manifest_is_level_zero_with_default_kpi_fields() {
    let m = parse(&minimal()).expect("minimal manifest");
    assert_eq!(m.level(), "L0");
    assert!(m.kpis.is_none());
    let m = parse(&format!("{}kpis: {{ path: k.yaml }}\n", minimal())).unwrap();
    assert_eq!(m.level(), "L1");
    let fields = &m.kpis.unwrap().fields;
    assert_eq!(
        (fields.measure.as_str(), fields.modes.as_str()),
        ("measure", "modes")
    );
}

#[test]
fn extends_names_another_pack() {
    let m = parse(&format!("{}extends: base-pack\n", minimal())).unwrap();
    assert_eq!(m.extends.as_deref(), Some("base-pack"));
    assert!(parse(&format!("{}extends: ../base\n", minimal())).is_err());
}

#[test]
fn inherit_blocks_may_be_omitted_only_with_extends() {
    let without = minimal().replace("blocks: { path: b }\n", "");
    let issues = parse(&without).unwrap_err();
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].code, "manifest_invalid");
    assert!(issues[0].message.contains("blocks"), "{issues:?}");
    let value: Value = serde_yaml_ng::from_str(&without).unwrap();
    assert_eq!(
        schema_errors("metaspec-pack-1.schema.json", &value),
        Vec::<String>::new(),
        "the schema leaves the rule to the loader"
    );
    let m = parse(&format!("{without}extends: base-pack\n")).expect("an extending manifest");
    assert!(m.blocks.is_none());
    assert!(m.tool.is_none() && m.kpis.is_none());
}

#[test]
fn contain_takes_in_per_or_both() {
    let class = |contain: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, contain: {contain} }}\n",
            minimal()
        )
    };
    let written = |contain: &str| {
        let m = parse(&class(contain)).unwrap_or_else(|e| panic!("{contain}: {e:?}"));
        serde_json::to_value(&m.documents[0].contain).unwrap()
    };
    assert_eq!(
        written("{ in: holder }"),
        serde_json::json!({ "in": "holder" })
    );
    assert_eq!(
        written("{ per: owner }"),
        serde_json::json!({ "per": "owner" })
    );
    assert_eq!(
        written("{ in: holder, per: owner }"),
        serde_json::json!({ "in": "holder", "per": "owner" })
    );
    assert!(parse(&class("{}")).is_err());
    assert!(parse(&class("{ field: in }")).is_err());
    assert!(parse(&class("{ in: a, per: b, each: c }")).is_err());
    assert!(parse(&class("{ in: '', per: b }")).is_err());
}

#[test]
fn a_records_class_takes_no_views_and_a_graph_class_takes_tables_of_its_focus_pages() {
    let records = format!(
        "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: records/1, name: n, views: [{{ id: v, title: V, layout: rows }}] }}\n",
        minimal()
    );
    assert!(parse(&records).is_err());
    let graph = format!(
        "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, tables: [{{ title: T, at: x, columns: [a] }}] }}\n",
        minimal()
    );
    // D201 (story:part-structured-fields): `at` names a part field of the focus page.
    assert!(parse(&graph).is_ok());
}

#[test]
fn a_refusal_names_the_place_and_every_violation() {
    let text = format!(
        "{}presentation:\n  families:\n    f: {{ blocks: [b], colour: '#ff0000', icon: i }}\nunknown_key: 1\n",
        minimal()
    );
    let issues = parse(&text).unwrap_err();
    assert!(issues.len() >= 2, "{issues:?}");
    assert!(
        issues
            .iter()
            .any(|i| i.message.contains("/presentation/families/f/colour"))
    );
    assert!(issues.iter().all(|i| i.code == "manifest_invalid"));
}

#[test]
fn another_format_version_is_refused_with_both_versions_named() {
    let text = minimal().replace("metaspec-pack/1", "metaspec-pack/2");
    let issues = parse(&text).unwrap_err();
    assert_eq!(issues.len(), 1);
    assert!(issues[0].message.contains("metaspec-pack/1"));
    assert!(issues[0].message.contains("metaspec-pack/2"));
}

#[test]
fn a_manifest_path_with_dot_dot_is_refused_by_the_schema() {
    let text = minimal().replace("path: b", "path: ../b");
    assert!(parse(&text).is_err());
    let text = minimal().replace("path: b", "path: /b");
    assert!(parse(&text).is_err());
    let text = minimal().replace("path: b", "path: a..b/c");
    assert!(parse(&text).is_ok());
}

#[test]
fn exclude_takes_globs_inside_the_pack() {
    let class = |extra: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n{extra} }}\n",
            minimal()
        )
    };
    let m = parse(&class("")).unwrap();
    assert!(m.documents[0].exclude.is_empty(), "no exclude by default");
    let m = parse(&class(", exclude: [d/*.side.yaml, d/other.yaml]")).unwrap();
    assert_eq!(
        m.documents[0].exclude,
        vec!["d/*.side.yaml", "d/other.yaml"]
    );
    assert!(parse(&class(", exclude: [../d/*.yaml]")).is_err());
    assert!(parse(&class(", exclude: [/d/*.yaml]")).is_err());
    assert!(parse(&class(", exclude: d/*.yaml")).is_err());
    assert!(parse(&class(", exclude: ['']")).is_err());
}

#[test]
fn describe_names_the_fields_whose_text_describes_a_part_or_link() {
    let class = |extra: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n{extra} }}\n",
            minimal()
        )
    };
    // without the key: summary, then description; not written back
    let m = parse(&class("")).unwrap();
    assert_eq!(m.documents[0].describe, None);
    assert_eq!(
        m.documents[0].describe_fields(),
        vec!["summary", "description"]
    );
    let written = serde_json::to_value(&m.documents[0]).unwrap();
    assert!(written.get("describe").is_none(), "{written}");
    // with the key: the list, in its order, written back as it is
    let m = parse(&class(", describe: [zz_purpose, summary]")).unwrap();
    assert_eq!(
        m.documents[0].describe,
        Some(vec![String::from("zz_purpose"), String::from("summary")])
    );
    assert_eq!(
        m.documents[0].describe_fields(),
        vec!["zz_purpose", "summary"]
    );
    let written = serde_json::to_value(&m.documents[0]).unwrap();
    assert_eq!(
        written["describe"],
        serde_json::json!(["zz_purpose", "summary"])
    );
    // refused: an empty list, a blank or empty name, a repeat, no list
    for bad in [
        ", describe: []",
        ", describe: ['']",
        ", describe: ['  ']",
        ", describe: [zz_purpose, zz_purpose]",
        ", describe: zz_purpose",
        ", describe: [1]",
    ] {
        let issues = parse(&class(bad)).expect_err(bad);
        assert!(
            issues.iter().all(
                |i| i.code == "manifest_invalid" && i.message.contains("/documents/0/describe")
            ),
            "{bad}: {issues:?}"
        );
    }
}

#[test]
fn hub_view_takes_an_in_degree_named_parts_or_blocks() {
    let view = |hubs: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{hubs} }}] }}\n",
            minimal()
        )
    };
    let hubs_of = |hubs: &str| {
        let m = parse(&view(hubs)).unwrap_or_else(|e| panic!("{hubs}: {e:?}"));
        m.documents[0].views[0].hubs.clone()
    };
    assert_eq!(hubs_of(""), None, "no hubs by default");
    let h = hubs_of(", hubs: { in_degree: 3 }").unwrap();
    assert_eq!(h.in_degree, Some(3));
    assert!(h.parts.is_empty() && h.blocks.is_empty());
    let h = hubs_of(", hubs: { parts: [p1, 'p-2'], blocks: [b1] }").unwrap();
    assert_eq!(h.in_degree, None);
    assert_eq!(h.parts, vec!["p1", "p-2"]);
    assert_eq!(h.blocks, vec!["b1"]);
    let h = hubs_of(", hubs: { in_degree: 2, parts: [p1] }").unwrap();
    assert_eq!((h.in_degree, h.parts.len()), (Some(2), 1));
    for bad in [
        ", hubs: {}",
        ", hubs: { in_degree: 0 }",
        ", hubs: { in_degree: -1 }",
        ", hubs: { in_degree: two }",
        ", hubs: { parts: [''] }",
        ", hubs: { blocks: ['../b'] }",
        ", hubs: { degree: 3 }",
        ", hubs: 3",
    ] {
        assert!(parse(&view(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&view("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("hubs"),
        "a view without hubs writes none, so a manifest's digest stays"
    );
}

#[test]
fn hub_view_refuses_hubs_that_name_no_hub() {
    let view = |hubs: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{hubs} }}] }}\n",
            minimal()
        )
    };
    for bad in [
        ", hubs: { parts: [] }",
        ", hubs: { blocks: [] }",
        ", hubs: { parts: [], blocks: [] }",
    ] {
        assert!(
            parse(&view(bad)).is_err(),
            "{bad} has a key and names no hub; it is refused like `hubs: {{}}`"
        );
    }
}

#[test]
fn region_collapse_takes_part_ids_all_or_blocks() {
    use metaspec_core::manifest::{Collapse, CollapseBlocks, Every};
    let view = |collapse: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{collapse} }}] }}\n",
            minimal()
        )
    };
    let collapse_of = |collapse: &str| {
        let m = parse(&view(collapse)).unwrap_or_else(|e| panic!("{collapse}: {e:?}"));
        m.documents[0].views[0].collapse.clone()
    };
    assert_eq!(collapse_of(""), None, "nothing collapsed by default");
    assert_eq!(
        collapse_of(", collapse: [r1, 'r-2']"),
        Some(Collapse::Parts(vec![
            String::from("r1"),
            String::from("r-2")
        ]))
    );
    assert_eq!(
        collapse_of(", collapse: all"),
        Some(Collapse::Every(Every::All))
    );
    assert_eq!(
        collapse_of(", collapse: { blocks: [b1, b2] }"),
        Some(Collapse::Blocks(CollapseBlocks {
            blocks: vec![String::from("b1"), String::from("b2")],
            groups: Vec::new(),
        }))
    );
    for bad in [
        ", collapse: []",
        ", collapse: ['']",
        ", collapse: none",
        ", collapse: {}",
        ", collapse: { blocks: [] }",
        ", collapse: { blocks: ['../b'] }",
        ", collapse: { parts: [r1] }",
        ", collapse: 3",
    ] {
        assert!(parse(&view(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&view("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("collapse"),
        "a view without collapse writes none, so a manifest's digest stays"
    );
}

#[test]
fn group_manifest_takes_blocks_and_groups() {
    use metaspec_core::manifest::{Collapse, CollapseBlocks, CollapseGroup};
    let view = |collapse: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows, collapse: {collapse} }}] }}\n",
            minimal()
        )
    };
    let collapse_of = |collapse: &str| {
        let m = parse(&view(collapse)).unwrap_or_else(|e| panic!("{collapse}: {e:?}"));
        m.documents[0].views[0].collapse.clone()
    };
    let group = |block: &str, by: Option<&str>| CollapseGroup {
        block: block.to_string(),
        by: by.map(String::from),
    };
    let groups = vec![group("lima", Some("draught")), group("mike", None)];
    assert_eq!(
        collapse_of("{ groups: [{ block: lima, by: draught }, { block: mike }] }"),
        Some(Collapse::Blocks(CollapseBlocks {
            blocks: Vec::new(),
            groups: groups.clone(),
        }))
    );
    assert_eq!(
        collapse_of("{ blocks: [kilo], groups: [{ block: lima, by: draught }, { block: mike }] }"),
        Some(Collapse::Blocks(CollapseBlocks {
            blocks: vec![String::from("kilo")],
            groups,
        }))
    );
    for bad in [
        "{ groups: [] }",
        "{}",
        "{ groups: [{ by: draught }] }",
        "{ groups: [{ block: lima }, { block: lima }] }",
        "{ groups: [{ block: lima, by: draught }, { block: lima, by: draught }] }",
        "{ groups: [{ block: lima, by: draught }, { block: lima }] }",
        "{ groups: [{ block: lima, by: '' }] }",
        "{ groups: [{ block: lima, size: 2 }] }",
    ] {
        assert!(parse(&view(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&view("{ blocks: [kilo] }")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("groups"),
        "a collapse without groups writes none, so a manifest's digest stays"
    );
}

#[test]
fn wrap_manifest_takes_an_integer_of_two_or_more() {
    let view = |wrap: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{wrap} }}] }}\n",
            minimal()
        )
    };
    let wrap_of = |wrap: &str| {
        let m = parse(&view(wrap)).unwrap_or_else(|e| panic!("{wrap}: {e:?}"));
        m.documents[0].views[0].wrap
    };
    assert_eq!(wrap_of(""), None, "no wrap by default");
    assert_eq!(wrap_of(", wrap: 6"), Some(6));
    assert_eq!(wrap_of(", wrap: 2"), Some(2));
    for bad in [
        ", wrap: 1",
        ", wrap: 0",
        ", wrap: '6'",
        ", wrap: 2.5",
        ", wrap: -3",
    ] {
        assert!(parse(&view(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&view("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("wrap"),
        "a view without wrap writes none, so a manifest's digest stays"
    );
}

/// A word no fixture pack has as a block.
const ALIAS: &str = "zz_alias_word";

#[test]
fn alias_target_not_a_block_is_refused() {
    let target = "zz_no_block_word";
    for (name, dir) in packs() {
        assert!(!block_names(&dir).iter().any(|b| b == target), "{name}");
        let (report, pack) = load_with_aliases(&dir, &[(ALIAS, target)]);
        assert!(!report.valid && pack.is_none(), "{name}: taken");
        assert!(
            report.errors.iter().any(|e| e.code == "manifest_invalid"
                && e.subject == format!("alias:{ALIAS}")
                && e.message.contains(target)),
            "{name}: {:?}",
            report.errors
        );
    }
}

#[test]
fn alias_key_that_is_a_domain_name_is_refused() {
    let mut prefixed = 0;
    for (name, dir) in packs() {
        let pack = load_pack(&dir).1.expect("loads");
        let (domain, target) = (pack.blocks[0].domain.as_str(), pack.blocks[1].name.as_str());
        if domain == pack.blocks[0].name {
            continue;
        }
        prefixed += 1;
        let (report, pack) = load_with_aliases(&dir, &[(domain, target)]);
        assert!(!report.valid && pack.is_none(), "{name}: taken");
        assert!(
            report.errors.iter().any(|e| e.code == "manifest_invalid"
                && e.subject == format!("alias:{domain}")
                && e.message.contains(domain)),
            "{name}: {:?}",
            report.errors
        );
    }
    assert!(prefixed >= 1, "a fixture pack strips a prefix");
}

#[test]
fn alias_named_in_a_view_is_a_warning_naming_its_block() {
    let mut seen = 0;
    for (name, dir) in packs() {
        let blocks = block_names(&dir);
        let target = blocks[0].as_str();
        let (report, pack) = load_with_aliases_and(&dir, &[(ALIAS, target)], |m| {
            let Some(class) = m.documents.iter_mut().find(|c| !c.views.is_empty()) else {
                return;
            };
            let view = &mut class.views[0];
            view.blocks.push(ALIAS.to_string());
            view.hubs
                .get_or_insert_with(Default::default)
                .blocks
                .push(ALIAS.to_string());
        });
        assert!(
            report.valid && pack.is_some(),
            "{name}: {:?}",
            report.errors
        );
        let named: Vec<_> = report
            .warnings
            .iter()
            .filter(|w| w.message.contains(ALIAS))
            .collect();
        if named.is_empty() {
            continue;
        }
        seen += 1;
        assert_eq!(
            named.len(),
            2,
            "{name}: one for blocks, one for hubs.blocks: {named:?}"
        );
        for w in named {
            assert_eq!(w.code, "view_alias_block", "{name}: {w:?}");
            assert!(
                w.message
                    .contains(&format!("{ALIAS} is an alias of {target}; name {target}")),
                "{name}: {w:?}"
            );
        }
    }
    assert!(seen >= 1, "a fixture pack has a view");
}

/// The other place a manifest names a block by its name, a family's `blocks`, says the same.
#[test]
fn alias_named_in_a_family_is_a_warning_naming_its_block() {
    let mut seen = 0;
    for (name, dir) in packs() {
        let blocks = block_names(&dir);
        let target = blocks[0].as_str();
        let (report, _) = load_with_aliases_and(&dir, &[(ALIAS, target)], |m| {
            if let Some(family) = m
                .presentation
                .as_mut()
                .and_then(|p| p.families.values_mut().next())
            {
                family.blocks.push(ALIAS.to_string());
            }
        });
        assert!(report.valid, "{name}: {:?}", report.errors);
        let named: Vec<_> = report
            .warnings
            .iter()
            .filter(|w| w.message.contains(ALIAS))
            .collect();
        if named.is_empty() {
            continue;
        }
        seen += 1;
        assert_eq!(named.len(), 1, "{name}: {named:?}");
        assert_eq!(
            named[0].code, "family_alias_block",
            "{name}: {:?}",
            named[0]
        );
        assert!(
            named[0]
                .message
                .contains(&format!("{ALIAS} is an alias of {target}; name {target}")),
            "{name}: {:?}",
            named[0]
        );
    }
    assert!(seen >= 1, "a fixture pack has families");
}

#[test]
fn alias_key_that_is_a_block_is_refused() {
    for (name, dir) in packs() {
        let blocks = block_names(&dir);
        let (key, target) = (blocks[0].as_str(), blocks[1].as_str());
        let (report, pack) = load_with_aliases(&dir, &[(key, target)]);
        assert!(!report.valid && pack.is_none(), "{name}: taken");
        assert!(
            report.errors.iter().any(|e| e.code == "manifest_invalid"
                && e.subject == format!("alias:{key}")
                && e.message.contains(key)),
            "{name}: {:?}",
            report.errors
        );
    }
}

#[test]
fn view_selector_manifest_takes_prefix_patterns_and_where() {
    use std::collections::BTreeMap;
    let view = |extra: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: rows{extra} }}] }}\n",
            minimal()
        )
    };
    let view_of = |extra: &str| {
        let m = parse(&view(extra)).unwrap_or_else(|e| panic!("{extra}: {e:?}"));
        m.documents[0].views[0].clone()
    };
    assert_eq!(
        view_of(", carries: [zulu.alpha, 'zulu.*', yankee_x, 'x*']").carries,
        vec!["zulu.alpha", "zulu.*", "yankee_x", "x*"]
    );
    assert!(view_of("").r#where.is_empty(), "no where by default");
    let mut want = BTreeMap::new();
    want.insert(
        String::from("sort"),
        vec![String::from("p"), String::from("q")],
    );
    want.insert(String::from("tier"), vec![String::from("one")]);
    assert_eq!(
        view_of(", where: { sort: [p, q], tier: [one] }").r#where,
        want
    );
    for bad in [
        ", carries: ['*']",
        ", carries: ['a*b']",
        ", carries: ['a**']",
        ", carries: ['']",
        ", where: {}",
        ", where: { sort: [] }",
        ", where: { sort: p }",
        ", where: { sort: [''] }",
        ", where: { sort: [1] }",
        ", where: { block: [p] }",
    ] {
        assert!(parse(&view(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&view("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("where"),
        "a view without where writes none, so a manifest's digest stays"
    );
}

#[test]
fn view_carries_prefix_pattern_selects_exactly_the_links_whose_name_starts_with_it() {
    use metaspec_core::manifest::carries_selects;
    let names = [
        "zulu.alpha",
        "zulu.beta",
        "zulu",
        "zulux",
        "xzulu.alpha",
        "yankee",
        "yankee.zulu.alpha",
    ];
    let carries = |c: &[&str]| c.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let selected = |c: &[&str]| {
        names
            .iter()
            .copied()
            .filter(|n| carries_selects(&carries(c), Some(n)))
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&["zulu.*"]), vec!["zulu.alpha", "zulu.beta"]);
    assert_eq!(
        selected(&["zulu*"]),
        vec!["zulu.alpha", "zulu.beta", "zulu", "zulux"]
    );
    assert_eq!(
        selected(&["zulu"]),
        vec!["zulu"],
        "an exact name stays exact"
    );
    assert_eq!(
        selected(&["zulu.*", "yankee"]),
        vec!["zulu.alpha", "zulu.beta", "yankee"]
    );
    assert_eq!(
        selected(&[]),
        names.to_vec(),
        "no carries selects every link"
    );
    assert!(
        carries_selects(&[], None),
        "no carries selects a link without a name"
    );
    assert!(
        !carries_selects(&carries(&["zulu*"]), None),
        "a pattern selects no link without a name"
    );
}

#[test]
fn view_where_selects_exactly_the_parts_whose_field_holds_one_of_the_values() {
    use metaspec_core::manifest::where_selects;
    use std::collections::BTreeMap;
    let parts: Vec<(&str, Value)> = vec![
        ("p_text", serde_json::json!({ "sort": "p", "tier": "one" })),
        ("q_text", serde_json::json!({ "sort": "q", "tier": "two" })),
        ("r_text", serde_json::json!({ "sort": "r", "tier": "one" })),
        ("no_field", serde_json::json!({ "tier": "one" })),
        ("number", serde_json::json!({ "sort": 3, "tier": "one" })),
        (
            "boolean",
            serde_json::json!({ "sort": true, "tier": "one" }),
        ),
        ("list", serde_json::json!({ "sort": ["p"], "tier": "one" })),
        (
            "mapping",
            serde_json::json!({ "sort": { "p": 1 }, "tier": "one" }),
        ),
        ("null", serde_json::json!({ "sort": null, "tier": "one" })),
        ("empty", serde_json::json!({ "sort": "", "tier": "one" })),
    ];
    let selected = |w: &[(&str, &[&str])]| {
        let w: BTreeMap<String, Vec<String>> = w
            .iter()
            .map(|(k, vs)| (k.to_string(), vs.iter().map(|v| v.to_string()).collect()))
            .collect();
        parts
            .iter()
            .filter(|(_, fields)| where_selects(&w, fields.as_object().unwrap()))
            .map(|(id, _)| *id)
            .collect::<Vec<_>>()
    };
    assert_eq!(selected(&[("sort", &["p"])]), vec!["p_text"]);
    assert_eq!(selected(&[("sort", &["p", "q"])]), vec!["p_text", "q_text"]);
    assert_eq!(selected(&[("sort", &["3"])]), vec!["number"]);
    assert_eq!(selected(&[("sort", &["true"])]), vec!["boolean"]);
    assert_eq!(
        selected(&[("sort", &["p", "r"]), ("tier", &["one"])]),
        vec!["p_text", "r_text"],
        "every field of where holds"
    );
    assert_eq!(
        selected(&[("tier", &["one"])]),
        vec![
            "p_text", "r_text", "no_field", "number", "boolean", "list", "mapping", "null", "empty"
        ]
    );
    assert!(
        selected(&[("absent", &["p"])]).is_empty(),
        "a part without the field is not selected"
    );
    assert_eq!(
        selected(&[]).len(),
        parts.len(),
        "no where selects every part"
    );
}

/// D350, D351: a group's `by` is a path, keys joined with `.` and a number a list position; an
/// exact key wins. A scalar is its text, a list of scalars its items joined with `, `; a mapping,
/// null, an empty text and an empty list resolve and give no value; a path that is not there at
/// every segment does not resolve.
#[test]
fn group_by_value_reads_a_path_and_a_list_of_scalars() {
    use metaspec_core::manifest::group_by_value;
    let fields = serde_json::json!({
        "sort": "p",
        "count": 3,
        "on": true,
        "nest": {
            "two": ["zz_a", "zz_b"],
            "one": ["zz_a"],
            "none": [],
            "maps": [{ "k": "zz_a" }],
            "blank": ["zz_a", ""],
            "numbers": [1, 2],
            "deep": { "leaf": "zz_c" },
            "0": "zz_key",
        },
        "dotted.key": "zz_exact",
        "dotted": { "key": "zz_path" },
        "null": null,
        "empty": "",
        "items": [{ "name": "zz_d" }, "zz_e"],
    });
    let fields = fields.as_object().unwrap();
    let at = |path: &str| group_by_value(fields, path);
    assert_eq!(at("sort").as_deref(), Some("p"), "a plain key, as before");
    assert_eq!(at("count").as_deref(), Some("3"));
    assert_eq!(at("on").as_deref(), Some("true"));
    assert_eq!(at("nest.two").as_deref(), Some("zz_a, zz_b"));
    assert_eq!(
        at("nest.one").as_deref(),
        Some("zz_a"),
        "one item is the item"
    );
    assert_eq!(
        at("nest.none").as_deref(),
        Some(""),
        "an empty list resolves, no value"
    );
    assert_eq!(at("nest.numbers").as_deref(), Some("1, 2"));
    assert_eq!(
        at("nest.maps").as_deref(),
        Some(""),
        "a list of mappings has no value"
    );
    assert_eq!(
        at("nest.blank").as_deref(),
        Some(""),
        "a list with an empty text"
    );
    assert_eq!(
        at("nest.two.0").as_deref(),
        Some("zz_a"),
        "a number is a position"
    );
    assert_eq!(at("nest.two.1").as_deref(), Some("zz_b"));
    assert_eq!(at("nest.two.2"), None, "a position past the end");
    assert_eq!(at("nest.two.x"), None, "a word on a list");
    assert_eq!(at("nest.deep.leaf").as_deref(), Some("zz_c"));
    assert_eq!(
        at("nest.0").as_deref(),
        Some("zz_key"),
        "a number on a mapping is its key"
    );
    assert_eq!(
        at("nest").as_deref(),
        Some(""),
        "a mapping resolves, no value"
    );
    assert_eq!(at("nest.nope"), None);
    assert_eq!(at("nest.deep.leaf.more"), None, "below a scalar");
    assert_eq!(
        at("dotted.key").as_deref(),
        Some("zz_exact"),
        "an exact key wins"
    );
    assert_eq!(at("items.0.name").as_deref(), Some("zz_d"));
    assert_eq!(at("items.1").as_deref(), Some("zz_e"));
    assert_eq!(at("null").as_deref(), Some(""));
    assert_eq!(at("empty").as_deref(), Some(""));
    assert_eq!(at("absent"), None);
}

/// D358: a list of scalars is a set: its items' texts deduplicated and sorted by their bytes
/// make the value, so the order and the repeats of a list do not change it. A position (D357)
/// still reads the list in document order.
#[test]
fn group_by_value_takes_a_list_of_scalars_as_a_sorted_set() {
    use metaspec_core::manifest::group_by_value;
    let fields = serde_json::json!({
        "ab": ["zz_a", "zz_b"],
        "ba": ["zz_b", "zz_a"],
        "bab": ["zz_b", "zz_a", "zz_b"],
        "aa": ["zz_a", "zz_a"],
        "upper": ["zz_b", "Zz_c"],
        "numbers": [10, 9, 10],
        "number": 9,
        "same": [9, "9"],
        "mixed": [true, 2, "zz_a"],
    });
    let fields = fields.as_object().unwrap();
    let at = |path: &str| group_by_value(fields, path);
    for path in ["ab", "ba", "bab"] {
        assert_eq!(at(path).as_deref(), Some("zz_a, zz_b"), "{path}");
    }
    assert_eq!(at("aa").as_deref(), Some("zz_a"), "a repeat is one item");
    assert_eq!(at("upper").as_deref(), Some("Zz_c, zz_b"), "byte order");
    assert_eq!(at("numbers").as_deref(), Some("10, 9"), "by text");
    assert_eq!(at("number").as_deref(), Some("9"));
    assert_eq!(at("same").as_deref(), Some("9"), "9 and \"9\" are one text");
    assert_eq!(at("mixed").as_deref(), Some("2, true, zz_a"));
    assert_eq!(
        at("ba.0").as_deref(),
        Some("zz_b"),
        "a position, document order"
    );
    assert_eq!(at("numbers.2").as_deref(), Some("10"));
    let items = |path: &str| metaspec_core::manifest::group_by_items(fields, path);
    assert_eq!(items("bab"), Some(vec!["zz_a".into(), "zz_b".into()]));
    assert_eq!(items("aa"), Some(vec!["zz_a".into()]));
    assert_eq!(items("number"), Some(vec!["9".into()]));
    assert_eq!(items("absent"), None);
}

#[test]
fn view_where_narrows_the_shown_parts_of_collapse_warnings() {
    // A view that collapses a region its `where` takes away names it, `view_unknown_collapse`,
    // and says that its `where` leaves the region, or every part inside it, out; the same view
    // without `where` names nothing, and an id that is no region keeps the text it had. On a
    // copy of each fixture pack with a document of invented words, in the directory of a
    // document of the first class with `contain: { in: ... }`.
    let mut seen = 0;
    for (name, fixture) in packs() {
        let Some(pack) = load_pack(&fixture).1 else {
            panic!("{name}: loads");
        };
        let Some((c, inside, folder)) =
            pack.manifest
                .documents
                .iter()
                .enumerate()
                .find_map(|(c, class)| {
                    let inside = class.contain.as_ref()?.inside.clone()?;
                    let path = &pack.documents.get(c)?.first()?.path;
                    let folder = path.rsplit_once('/').map(|(d, _)| d.to_string())?;
                    Some((c, inside, folder))
                })
        else {
            continue;
        };
        let key = pack.manifest.documents[c].name.clone();
        let dir = scratch(&format!("view-where-collapse-{name}")).join(&name);
        super::common::copy_dir(&fixture, &dir);
        // zz_hold holds zz_in and zz_out; only zz_hold writes zz_mark.
        std::fs::write(
            dir.join(&folder).join("zz_where.yaml"),
            format!(
                "{key}: zz_where\nparts:\n  zz_hold: {{ zz_mark: zz_on }}\n  zz_in: {{ {inside}: zz_hold, zz_tag: zz_a }}\n  zz_out: {{ {inside}: zz_hold }}\n"
            ),
        )
        .unwrap();
        let warned = |r#where: &[(&str, &str)]| -> Vec<String> {
            let r#where: Vec<(String, String)> = r#where
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            let (report, _) = super::common::load_changed(&dir, move |m| {
                let view = &mut m.documents[c].views;
                let mut v = view.first().cloned().expect("a view");
                v.id = String::from("zz_selected");
                v.blocks = Vec::new();
                v.carries = Vec::new();
                v.hubs = None;
                v.wrap = None;
                v.collapse = Some(manifest::Collapse::Parts(vec![
                    String::from("zz_hold"),
                    String::from("zz_no_part"),
                ]));
                for (field, value) in r#where {
                    v.r#where.insert(field, vec![value]);
                }
                view.push(v);
            });
            report
                .warnings
                .iter()
                .filter(|w| {
                    w.code == "view_unknown_collapse" && w.subject.ends_with("/zz_selected")
                })
                .map(|w| w.message.clone())
                .collect()
        };
        let no_region = "the view collapses zz_no_part, which is a region (a part other parts sit in) of no document of the class";
        assert_eq!(
            warned(&[]),
            vec![no_region.to_string()],
            "{name}: zz_hold is a region; zz_no_part keeps its text"
        );
        assert_eq!(
            warned(&[("zz_tag", "zz_a")]),
            vec![
                String::from(
                    "the view collapses zz_hold, a region (a part other parts sit in) of a document of the class; zz_hold is left out by the view's where"
                ),
                no_region.to_string(),
            ],
            "{name}: where shows zz_in but not its holder"
        );
        assert_eq!(
            warned(&[("zz_mark", "zz_on")]),
            vec![
                String::from(
                    "the view collapses zz_hold, a region (a part other parts sit in) of a document of the class; the parts inside zz_hold are left out by the view's where"
                ),
                no_region.to_string(),
            ],
            "{name}: where shows zz_hold but no part inside it"
        );
        assert!(
            warned(&[("zz_mark", "zz_on"), ("zz_tag", "zz_a")])
                .iter()
                .any(|m| m.contains("zz_hold is left out")),
            "{name}: both fields hold for no part, so zz_hold is left out"
        );
        seen += 1;
    }
    assert!(seen >= 1, "a fixture pack has a class with contain in");
}

#[test]
fn matrix_manifest_takes_layout_matrix_and_targets() {
    let view = |rest: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n, views: [{{ id: v, title: V, layout: matrix{rest} }}] }}\n",
            minimal()
        )
    };
    let view_of = |rest: &str| {
        let m = parse(&view(rest)).unwrap_or_else(|e| panic!("{rest}: {e:?}"));
        m.documents[0].views[0].clone()
    };
    let v = view_of("");
    assert_eq!(v.layout, manifest::Layout::Matrix);
    assert_eq!(v.layout.as_str(), "matrix");
    assert_eq!(v.targets, None, "no targets: the default in_degree applies");
    let t = view_of(", targets: { in_degree: 2 }").targets.unwrap();
    assert_eq!((t.in_degree, t.parts.len()), (Some(2), 0));
    let t = view_of(", targets: { parts: [p1, 'p-2'] }")
        .targets
        .unwrap();
    assert_eq!(t.in_degree, None);
    assert_eq!(t.parts, vec!["p1", "p-2"]);
    let t = view_of(", targets: { in_degree: 4, parts: [p1] }")
        .targets
        .unwrap();
    assert_eq!((t.in_degree, t.parts.len()), (Some(4), 1));
    for bad in [
        ", targets: {}",
        ", targets: { in_degree: 0 }",
        ", targets: { in_degree: two }",
        ", targets: { parts: [] }",
        ", targets: { parts: [''] }",
        ", targets: { blocks: [b1] }",
        ", targets: 2",
    ] {
        assert!(parse(&view(bad)).is_err(), "{bad} is refused");
    }
    let m = parse(&view("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("targets"),
        "a view without targets writes none, so a manifest's digest stays"
    );
}

/// `minimal()` with `blocks` written as `blocks`.
fn with_blocks(blocks: &str) -> String {
    minimal().replace("blocks: { path: b }", &format!("blocks: {blocks}"))
}

/// Whether a refusal is `manifest_invalid` at `/blocks/field`.
fn refused_at_block_field(text: &str) -> bool {
    match parse(text) {
        Ok(_) => false,
        Err(issues) => {
            !issues.is_empty()
                && issues
                    .iter()
                    .all(|i| i.code == "manifest_invalid" && i.message.contains("at /blocks/field"))
        }
    }
}

#[test]
fn block_field_default_is_not_serialized() {
    let m = parse(&minimal()).unwrap();
    let blocks = serde_json::to_value(m.blocks()).unwrap();
    assert!(blocks.get("field").is_none(), "{blocks}");
    assert_eq!(m.blocks().fields(), ["block"]);
}

#[test]
fn block_field_takes_one_name_or_a_list() {
    let one = parse(&with_blocks("{ path: b, field: zz_field_a }")).unwrap();
    assert_eq!(one.blocks().fields(), ["zz_field_a"]);
    let list = parse(&with_blocks("{ path: b, field: [zz_field_a, zz_field_b] }")).unwrap();
    assert_eq!(list.blocks().fields(), ["zz_field_a", "zz_field_b"]);
    let again = serde_json::to_value(list.blocks()).unwrap();
    assert_eq!(
        again["field"],
        serde_json::json!(["zz_field_a", "zz_field_b"])
    );
}

#[test]
fn block_field_empty_list_is_refused() {
    assert!(refused_at_block_field(&with_blocks(
        "{ path: b, field: [] }"
    )));
}

#[test]
fn block_field_repeated_name_is_refused() {
    assert!(refused_at_block_field(&with_blocks(
        "{ path: b, field: [zz_field_a, zz_field_a] }"
    )));
}

#[test]
fn block_field_that_is_no_key_is_refused() {
    assert!(refused_at_block_field(&with_blocks(
        "{ path: b, field: \"\" }"
    )));
    assert!(refused_at_block_field(&with_blocks(
        "{ path: b, field: [zz.a] }"
    )));
    assert!(refused_at_block_field(&with_blocks(
        "{ path: b, field: { zz_key: zz_field_a } }"
    )));
}

#[test]
fn focus_manifest_takes_false_true_or_min_links_on_a_graph_class() {
    let class = |shape: &str, extra: &str| {
        format!(
            "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: {shape}, name: n{extra} }}\n",
            minimal()
        )
    };
    let graph = |extra: &str| class("parts-links/1", extra);
    let focus_of = |extra: &str| {
        let m = parse(&graph(extra)).unwrap_or_else(|e| panic!("{extra}: {e:?}"));
        serde_json::to_value(&m).unwrap()["documents"][0]
            .get("focus")
            .cloned()
    };
    assert_eq!(focus_of(""), None, "no focus key by default");
    assert_eq!(focus_of(", focus: false"), Some(Value::Bool(false)));
    assert_eq!(focus_of(", focus: true"), Some(Value::Bool(true)));
    assert_eq!(
        focus_of(", focus: { min_links: 3 }"),
        Some(serde_json::json!({ "min_links": 3 }))
    );
    for bad in [
        ", focus: { min_links: 0 }",
        ", focus: { min_links: -1 }",
        ", focus: { min_links: 1.5 }",
        ", focus: {}",
        ", focus: { min_links: 2, zz_other: 1 }",
        ", focus: 2",
        ", focus: 'no'",
    ] {
        assert!(parse(&graph(bad)).is_err(), "{bad} is refused");
    }
    let records = class(
        "records/1",
        ", focus: false, tables: [{ title: T, at: x, columns: [a] }]",
    );
    assert!(
        parse(&records).is_err(),
        "a records/1 class draws no part and takes no focus"
    );
    let m = parse(&graph("")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("focus"),
        "a class without focus writes none, so a manifest's digest stays"
    );
}

/// A `parts-links/1` class of the minimal manifest with `extra` after its keys.
fn graph_class(extra: &str) -> String {
    format!(
        "{}documents:\n  - {{ class: c, title: C, paths: [d/*.yaml], shape: parts-links/1, name: n{extra} }}\n",
        minimal()
    )
}

#[test]
fn sides_manifest_takes_by_order_label_card_and_group_over_beside_min_links() {
    let m = parse(&graph_class(
        ", focus: { min_links: 2, sides: { by: zz_kind, order: [zz_lamp, zz_horn], label: [zz_signal, zz_name], card: [zz_depth, zz_crew], group_over: 3 } }",
    ))
    .unwrap_or_else(|e| panic!("{e:?}"));
    let class = &m.documents[0];
    assert_eq!(class.focus_min_links(), Some(2));
    let sides = class.focus_sides().expect("sides is read");
    assert_eq!(sides.by.as_deref(), Some("zz_kind"));
    assert_eq!(sides.order, ["zz_lamp", "zz_horn"]);
    assert_eq!(sides.label, ["zz_signal", "zz_name"]);
    assert_eq!(sides.card, ["zz_depth", "zz_crew"]);
    assert_eq!(sides.group_over(), 3);

    // `min_links` is optional beside `sides`: every part has a page; `group_over` is 8 by default.
    let m = parse(&graph_class(", focus: { sides: { by: zz_kind } }"))
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(m.documents[0].focus_min_links(), Some(0));
    let sides = m.documents[0].focus_sides().expect("sides is read");
    assert_eq!(sides.group_over(), 8);
    assert!(sides.order.is_empty() && sides.label.is_empty() && sides.card.is_empty());
    let written = serde_json::to_value(&m).unwrap()["documents"][0]["focus"].clone();
    assert_eq!(
        written,
        serde_json::json!({ "sides": { "by": "zz_kind" } }),
        "a manifest writes back what it read"
    );

    // Without `sides` a focus page draws as before.
    for plain in ["", ", focus: true", ", focus: { min_links: 3 }"] {
        let m = parse(&graph_class(plain)).unwrap_or_else(|e| panic!("{plain}: {e:?}"));
        assert!(m.documents[0].focus_sides().is_none(), "{plain}");
    }
}

#[test]
fn sides_manifest_refuses_an_empty_sides_and_keeps_its_old_refusals() {
    for bad in [
        ", focus: { sides: {} }",
        ", focus: {}",
        ", focus: { min_links: 0 }",
        ", focus: { min_links: 0, sides: { by: zz_kind } }",
        ", focus: { sides: { order: [zz_lamp] } }",
        ", focus: { sides: { by: zz_kind, group_over: 0 } }",
        ", focus: { sides: { by: zz_kind, label: [] } }",
        ", focus: { sides: { by: zz_kind, card: [] } }",
        ", focus: { sides: { by: zz_kind, zz_other: 1 } }",
        ", focus: { sides: true }",
    ] {
        assert!(parse(&graph_class(bad)).is_err(), "{bad} is refused");
    }
}

/// `focus.fold` (D262, D263): the tables of a focus page the class folds, `parts`, `links` or
/// both; the schema refuses any other name, an empty list and a name twice.
#[test]
fn focus_fold_manifest_takes_parts_and_links_and_the_schema_refuses_an_unknown_name() {
    use metaspec_core::manifest::FocusTable;
    let folds = |extra: &str| {
        let m = parse(&graph_class(extra)).unwrap_or_else(|e| panic!("{extra}: {e:?}"));
        let class = &m.documents[0];
        (
            class.focus_folds(FocusTable::Parts, 1),
            class.focus_folds(FocusTable::Links, 1),
        )
    };
    assert_eq!(folds(", focus: { fold: [links] }"), (false, true));
    assert_eq!(folds(", focus: { fold: [parts] }"), (true, false));
    assert_eq!(folds(", focus: { fold: [parts, links] }"), (true, true));
    assert_eq!(
        folds(", focus: { min_links: 2, fold: [links, parts], sides: { by: zz_kind } }"),
        (true, true)
    );
    for plain in [
        "",
        ", focus: true",
        ", focus: false",
        ", focus: { min_links: 3 }",
    ] {
        assert_eq!(folds(plain), (false, false), "{plain}: nothing folds");
    }
    // A listed table without rows is written as without `fold` (D293).
    let m = parse(&graph_class(", focus: { fold: [parts, links] }")).unwrap();
    let class = &m.documents[0];
    for table in [FocusTable::Parts, FocusTable::Links] {
        assert!(
            !class.focus_folds(table, 0),
            "{table:?}: 0 rows, not folded"
        );
        assert!(class.focus_folds(table, 1), "{table:?}: 1 row, folded");
        assert!(class.focus_folds(table, 40), "{table:?}: 40 rows, folded");
    }
    let m = parse(&graph_class(", focus: { min_links: 2, fold: [links] }")).unwrap();
    assert_eq!(m.documents[0].focus_min_links(), Some(2));
    assert_eq!(
        serde_json::to_value(&m).unwrap()["documents"][0]["focus"],
        serde_json::json!({ "min_links": 2, "fold": ["links"] }),
        "a manifest writes back what it read"
    );
    let m = parse(&graph_class(", focus: { min_links: 2 }")).unwrap();
    assert!(
        !serde_json::to_string(&m).unwrap().contains("fold"),
        "a class without fold writes none, so a manifest's digest stays"
    );

    for bad in [
        ", focus: { fold: [tables] }",
        ", focus: { fold: [zz_other] }",
        ", focus: { fold: [parts, zz_other] }",
        ", focus: { fold: [] }",
        ", focus: { fold: [links, links] }",
        ", focus: { fold: links }",
        ", focus: { fold: true }",
    ] {
        let text = graph_class(bad);
        let value: Value = serde_yaml_ng::from_str(&text).unwrap();
        assert!(
            !schema_errors("metaspec-pack-1.schema.json", &value).is_empty(),
            "{bad}: the pack schema refuses it"
        );
        let issues = parse(&text).expect_err(bad);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "manifest_invalid"
                    && i.message.starts_with("at /documents/0/focus")),
            "{bad}: refused at the place, by the schema: {issues:?}"
        );
    }
}
