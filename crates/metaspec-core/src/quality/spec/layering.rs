//! layering: dependency edges that point to a higher layer or form a cycle inside one.
//!
//! The dependencies between blocks are read from the compiled model of the blocks
//! (`ess specify compile --format json`, [`Pack::model`]). Block A depends on block B when a
//! member of A (an entity, command, event, view, error or type of its domain):
//!
//! - names a declared type of B, directly or through the declared types it names;
//! - names the identity type of an entity of B, wherever that type is declared;
//! - is an entity with a relation to an entity of B.
//!
//! One edge per pair of blocks, with the number of references behind it (one per member of A,
//! one per relation). A name belongs to the domain whose entity it identifies, else to the
//! domain that lists it among its members, else to the longest domain of the model it starts
//! with followed by a dot; never to a fixed number of its segments.
//!
//! `layering` counts the edges whose block depended on is in a higher layer, plus the edges
//! between two blocks of one layer that lie on a cycle inside that layer; behind: those edges,
//! kind `edge`, `<from>-><to>` by the blocks' names, in the order of the blocks. Layers are
//! compared by their number. A block in no numbered layer directory makes the measure a gap
//! naming it: its edges have no layer to be held against. A compiled model with a table or list
//! of its members missing or of another shape makes it a gap naming that table ([`unreadable`]):
//! fewer edges read would be a silent zero.

use crate::pack::{Block, Pack};
use crate::quality::registry::{Input, Module};
use crate::quality::report::{Behind, Outcome};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The measures of this file.
pub const MODULE: Module = Module {
    file: "spec/layering.rs",
    measure,
    built,
};

const LAYERING: &str = "layering";

/// The kinds of members of a domain whose declared types make a dependency.
const MEMBERS: [&str; 6] = ["entities", "commands", "events", "views", "errors", "types"];

/// One dependency between two blocks: the domain that depends, the domain it depends on, and
/// the references from the one to the other (at least 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub from: String,
    pub to: String,
    pub count: usize,
}

fn built(id: &str) -> bool {
    id == LAYERING
}

fn measure(id: &str, input: &Input<'_>) -> Outcome {
    match id {
        LAYERING => layering(input.pack),
        _ => Outcome::not_built(),
    }
}

/// The dependencies between the domains of a compiled model, one per pair, sorted by the two
/// domains.
pub fn dependencies(model: &Value) -> Vec<Dependency> {
    let domains: BTreeSet<&str> = model
        .get("domains")
        .and_then(Value::as_object)
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    let entities = members(model, "entities");
    let mut identity: BTreeMap<&str, &str> = BTreeMap::new();
    for (_, entity) in &entities {
        if let (Some(ty), Some(domain)) = (
            entity
                .pointer("/identity/type_ref/name")
                .and_then(Value::as_str),
            entity.get("domain").and_then(Value::as_str),
        ) {
            identity.insert(ty, domain);
        }
    }
    // name -> the domain that lists it among its members
    let mut listed: BTreeMap<&str, &str> = BTreeMap::new();
    for (domain, value) in model
        .get("domains")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        for kind in MEMBERS {
            for name in value
                .get(kind)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                listed.insert(name, domain.as_str());
            }
        }
    }
    let home = |name: &str| -> Option<&str> {
        listed
            .get(name)
            .copied()
            .or_else(|| domain_of(&domains, name))
    };
    let owner = |name: &str| -> Option<String> {
        identity
            .get(name)
            .copied()
            .or_else(|| home(name))
            .map(String::from)
    };
    let mut direct: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (key, ty) in members(model, "types") {
        let mut names = BTreeSet::new();
        declared(ty, &mut names);
        direct.insert(key, names);
    }

    let mut references: BTreeSet<(String, String, String)> = BTreeSet::new();
    for kind in MEMBERS {
        for (key, member) in members(model, kind) {
            let from = member
                .get("domain")
                .and_then(Value::as_str)
                .or_else(|| home(key));
            let Some(from) = from else { continue };
            let mut names = BTreeSet::new();
            declared(member, &mut names);
            loop {
                let mut more = names.clone();
                for name in &names {
                    if let Some(next) = direct.get(name.as_str()) {
                        more.extend(next.iter().cloned());
                    }
                }
                if more.len() == names.len() {
                    break;
                }
                names = more;
            }
            for name in &names {
                if let Some(to) = owner(name)
                    && to != from
                {
                    references.insert((from.to_string(), to, key.to_string()));
                }
            }
        }
    }
    for (key, entity) in &entities {
        let Some(from) = entity
            .get("domain")
            .and_then(Value::as_str)
            .or_else(|| home(key))
        else {
            continue;
        };
        for relation in entity
            .get("relations")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let target = relation.get("target").and_then(Value::as_str).unwrap_or("");
            let to = entities
                .iter()
                .find(|(k, _)| *k == target)
                .and_then(|(_, e)| e.get("domain").and_then(Value::as_str))
                .or_else(|| home(target));
            if let Some(to) = to
                && to != from
            {
                let name = relation.get("name").and_then(Value::as_str).unwrap_or("");
                references.insert((from.to_string(), to.to_string(), format!("{key}.{name}")));
            }
        }
    }

    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (from, to, _) in references {
        *counts.entry((from, to)).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .map(|((from, to), count)| Dependency { from, to, count })
        .collect()
}

/// The members of one kind of a compiled model, by their key.
fn members<'a>(model: &'a Value, kind: &str) -> Vec<(&'a str, &'a Value)> {
    model
        .get(kind)
        .and_then(Value::as_object)
        .map(|o| o.iter().map(|(k, v)| (k.as_str(), v)).collect())
        .unwrap_or_default()
}

/// The domain a qualified name belongs to: the longest domain of the model the name starts
/// with, followed by a dot.
fn domain_of<'a>(domains: &BTreeSet<&'a str>, name: &str) -> Option<&'a str> {
    domains
        .iter()
        .copied()
        .filter(|d| name.len() > d.len() && name.starts_with(d) && name.as_bytes()[d.len()] == b'.')
        .max_by_key(|d| d.len())
}

/// Every name of a declared type a value names, at any depth.
fn declared(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(o) => {
            if o.get("kind").and_then(Value::as_str) == Some("declared")
                && let Some(name) = o.get("name").and_then(Value::as_str)
            {
                out.insert(name.to_string());
            }
            o.values().for_each(|v| declared(v, out));
        }
        Value::Array(values) => values.iter().for_each(|v| declared(v, out)),
        _ => {}
    }
}

/// What of the compiled model [`dependencies`] cannot read, if anything: every table and list
/// it walks, missing where the model needs it or of another shape (D424). ess writes all of
/// them; a model without one would read as fewer edges, a silent zero. The domains and each
/// domain are maps, a domain's member lists are lists of names, a member table is a map when
/// it is there and is there when a domain lists a member of its kind, each member a domain
/// lists is in its table, each member is a map, the relations of an entity are a list when they
/// are there, and each relation is a map with a target.
pub fn unreadable(model: &Value) -> Option<String> {
    let Some(domains) = model.get("domains").and_then(Value::as_object) else {
        return Some(match model.get("domains") {
            None => "it has no `domains`".to_string(),
            Some(_) => "its `domains` is no map".to_string(),
        });
    };
    for (domain, value) in domains {
        let Some(value) = value.as_object() else {
            return Some(format!("its domain `{domain}` is no map"));
        };
        for kind in MEMBERS {
            let Some(list) = value.get(kind) else {
                continue;
            };
            let Some(names) = list
                .as_array()
                .and_then(|l| l.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
            else {
                return Some(format!(
                    "the `{kind}` of its domain `{domain}` are no list of names"
                ));
            };
            let table = model.get(kind).and_then(Value::as_object);
            if let Some(name) = names
                .iter()
                .find(|n| !table.is_some_and(|t| t.contains_key(**n)))
            {
                return Some(format!(
                    "its domain `{domain}` lists `{name}` among its {kind}, and its `{kind}` has no such member"
                ));
            }
        }
    }
    for kind in MEMBERS {
        let Some(table) = model.get(kind) else {
            continue;
        };
        let Some(table) = table.as_object() else {
            return Some(format!("its `{kind}` is no map"));
        };
        for (key, member) in table {
            let Some(member) = member.as_object() else {
                return Some(format!("the member `{key}` of its `{kind}` is no map"));
            };
            if kind != "entities" {
                continue;
            }
            let Some(relations) = member.get("relations") else {
                continue;
            };
            let Some(relations) = relations.as_array() else {
                return Some(format!("the relations of its entity `{key}` are no list"));
            };
            if relations
                .iter()
                .any(|r| r.get("target").and_then(Value::as_str).is_none())
            {
                return Some(format!(
                    "a relation of its entity `{key}` is no map with a target"
                ));
            }
        }
    }
    None
}

/// The edges that point to a higher layer or lie on a cycle inside one layer.
fn layering(pack: &Pack) -> Outcome {
    if let Some(why) = unreadable(&pack.model) {
        return Outcome::gap(
            Some("L0"),
            format!("the compiled model of the blocks cannot be read for its dependencies: {why}"),
        );
    }
    let unlayered: Vec<&str> = pack
        .blocks
        .iter()
        .filter(|b| b.layer.is_none())
        .map(|b| b.name.as_str())
        .collect();
    if !unlayered.is_empty() {
        return Outcome::gap(
            Some("L0"),
            format!(
                "the file of the block(s) {} is in no numbered layer directory directly under blocks.path, so their edges have no layer to be held against",
                unlayered.join(", ")
            ),
        );
    }
    let index: BTreeMap<&str, usize> = pack
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.domain.as_str(), i))
        .collect();
    let edges: Vec<(usize, usize)> = dependencies(&pack.model)
        .iter()
        .filter_map(|d| Some((*index.get(d.from.as_str())?, *index.get(d.to.as_str())?)))
        .collect();
    let number = |i: usize| pack.blocks[i].layer.as_ref().map_or(0, |l| l.number);
    let inside: Vec<(usize, usize)> = edges
        .iter()
        .copied()
        .filter(|(a, b)| number(*a) == number(*b))
        .collect();
    let mut counted: Vec<(usize, usize)> = edges
        .iter()
        .copied()
        .filter(|&(a, b)| {
            number(b) > number(a) || (number(a) == number(b) && reaches(&inside, b, a))
        })
        .collect();
    counted.sort();
    let behind: Vec<Behind> = counted
        .iter()
        .map(|&(a, b)| Behind::new("edge", edge_name(&pack.blocks[a], &pack.blocks[b])))
        .collect();
    Outcome::count(behind.len(), behind)
}

/// Whether `to` is reached from `from` along `edges`.
fn reaches(edges: &[(usize, usize)], from: usize, to: usize) -> bool {
    let mut seen = BTreeSet::from([from]);
    let mut next = vec![from];
    while let Some(at) = next.pop() {
        if at == to {
            return true;
        }
        for &(a, b) in edges {
            if a == at && seen.insert(b) {
                next.push(b);
            }
        }
    }
    false
}

fn edge_name(from: &Block, to: &Block) -> String {
    format!("{}->{}", from.name, to.name)
}
