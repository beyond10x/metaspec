//! Whether a pack carries meaningful metadata: seven shares, each the items with a description
//! over the items, and behind it every item without one (no cap: each is a text the pack's
//! owner writes).
//!
//! A text describes an item when it is not blank after trimming and its ASCII letters and
//! digits, lower case, are not those of the item's own short name ([`describes`]): a summary
//! that repeats the name says nothing more. Placeholders and length are not judged. A name with
//! no ASCII letter or digit (a link without `carries`, a part id in another script) matches no
//! text, so any text that is not blank describes it; a repeat of such a name is not found
//! (D577).
//!
//! - `metadata.blocks`: the domains of the compiled model ([`Pack::model`]), by `naming.summary`;
//!   behind, the block's name (kind `block`). The short name is the domain's last segment.
//! - `metadata.declarations`: its entities, commands, events and authored types (every type but
//!   the `state_type` an entity names), by `naming.summary`; behind, the qualified name as
//!   compiled (kind `declaration`). The short name is the last segment.
//! - `metadata.fields`: the fields of its entities, by `naming.summary`; behind,
//!   `<entity>.<field>` (kind `field`). The short name is the field's.
//! - `metadata.documents`: the documents whose value is a mapping, by their top-level `summary`;
//!   behind, the path (kind `document`). The short name is the document's name, read as the
//!   graph reads it (`graph::name_of`, else `graph::stem`).
//! - `metadata.parts` and `metadata.links`: the parts and the links a `parts-links/1` document
//!   writes (no link a `refs` field adds), read by [`graph::read_with_aliases`], by the first
//!   field of the class's [`DocumentClass::describe_fields`] they hold as a text that is not
//!   blank; behind, `<document>#<part>` and `<document>#<link id>` (kinds `part`, `link`). The
//!   short name is the part's id and the link's `carries`. A marked place is read as its value;
//!   a mapping of `value` and `vary` that [`graph::marked`] takes as no marker stays a mapping,
//!   so it is no text (D576).
//! - `metadata.kpis`: the rows of the KPI catalogues, by `summary` and `how` both; behind, the
//!   KPI's id (kind `kpi`), against which both are held. The id is read as `graph::name_of`
//!   reads a name, a number or a boolean as its text (D575); a row whose id is none or blank is
//!   named `#<index>`, its place among the rows of every catalogue.
//!
//! The classes whose `expect` is `invalid` take no part (D570): their documents are broken
//! examples. A manifest without a `kpis` section makes `metadata.kpis` a gap that needs L1; one
//! without a class makes `metadata.documents`, `metadata.parts` and `metadata.links` gaps that
//! need L2, and so does a share over nothing. Nothing runs: no tool, no `ess` beyond the
//! compile the pack loading did.

use crate::graph;
use crate::manifest::{DocumentClass, Expect, Shape};
use crate::pack::{Document, Pack};
use crate::quality::registry::{Input, Module};
use crate::quality::report::{Behind, Outcome};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// The measures of this file.
pub const MODULE: Module = Module {
    file: "spec/metadata.rs",
    measure,
    built,
};

const BLOCKS: &str = "metadata.blocks";
const DECLARATIONS: &str = "metadata.declarations";
const FIELDS: &str = "metadata.fields";
const DOCUMENTS: &str = "metadata.documents";
const PARTS: &str = "metadata.parts";
const LINKS: &str = "metadata.links";
const KPIS: &str = "metadata.kpis";

/// The kinds of declarations of a compiled model `metadata.declarations` reads.
const DECLARED: [&str; 4] = ["entities", "commands", "events", "types"];

fn built(id: &str) -> bool {
    [BLOCKS, DECLARATIONS, FIELDS, DOCUMENTS, PARTS, LINKS, KPIS].contains(&id)
}

fn measure(id: &str, input: &Input<'_>) -> Outcome {
    let pack = input.pack;
    match id {
        BLOCKS => blocks(pack),
        DECLARATIONS => declarations(pack),
        FIELDS => fields(pack),
        DOCUMENTS => documents(pack),
        PARTS => parts_links(pack, false),
        LINKS => parts_links(pack, true),
        KPIS => kpis(pack),
        _ => Outcome::not_built(),
    }
}

/// Whether `text` describes an item of the short name `name`: a text that is not blank after
/// trimming, whose ASCII letters and digits, lower case, are not those of `name`. A name with no
/// ASCII letter or digit matches no text (D577).
pub fn describes(text: Option<&Value>, name: &str) -> bool {
    let name = letters(name);
    text.and_then(Value::as_str)
        .is_some_and(|t| !t.trim().is_empty() && (name.is_empty() || letters(t) != name))
}

/// The ASCII letters and digits of a text, lower case.
fn letters(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The last segment of a qualified name.
fn short(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The share of `items` (name, described) with a description; behind, the others.
fn share(kind: &str, items: Vec<(String, bool)>, needs: &str, empty: &str) -> Outcome {
    let whole = items.len();
    let behind: Vec<Behind> = items
        .into_iter()
        .filter(|(_, described)| !described)
        .map(|(name, _)| Behind::new(kind, name))
        .collect();
    Outcome::share(whole - behind.len(), whole, behind, Some(needs), empty)
}

/// The members of one table of a compiled model, by their key.
fn table<'a>(model: &'a Value, key: &str) -> impl Iterator<Item = (&'a str, &'a Value)> {
    model
        .get(key)
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(k, v)| (k.as_str(), v))
}

fn summary(member: &Value) -> Option<&Value> {
    member.pointer("/naming/summary")
}

fn blocks(pack: &Pack) -> Outcome {
    let items = table(&pack.model, "domains")
        .map(|(domain, value)| {
            let name = pack
                .blocks
                .iter()
                .find(|b| b.domain == domain)
                .map(|b| b.name.as_str())
                .filter(|n| !n.trim().is_empty())
                .unwrap_or(domain);
            (name.to_string(), describes(summary(value), short(domain)))
        })
        .collect();
    share("block", items, "L0", "the compiled blocks have no domain")
}

fn declarations(pack: &Pack) -> Outcome {
    let states: BTreeSet<&str> = table(&pack.model, "entities")
        .filter_map(|(_, e)| e.get("state_type").and_then(Value::as_str))
        .collect();
    let items = DECLARED
        .iter()
        .flat_map(|kind| table(&pack.model, kind))
        .filter(|(key, _)| !states.contains(key))
        .map(|(key, value)| (key.to_string(), describes(summary(value), short(key))))
        .collect();
    share(
        "declaration",
        items,
        "L0",
        "the compiled blocks declare no entity, command, event or type",
    )
}

fn fields(pack: &Pack) -> Outcome {
    let items = table(&pack.model, "entities")
        .flat_map(|(entity, value)| {
            value
                .get("fields")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(move |field| {
                    let name = field.get("name").and_then(Value::as_str).unwrap_or("");
                    (format!("{entity}.{name}"), describes(summary(field), name))
                })
        })
        .collect();
    share(
        "field",
        items,
        "L0",
        "the entities of the compiled blocks have no field",
    )
}

/// The classes the measures read, with their documents: every class but those of broken
/// examples (`expect: invalid`, D570).
fn classes(pack: &Pack) -> Vec<(&DocumentClass, &Vec<Document>)> {
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.expect != Some(Expect::Invalid))
        .collect()
}

/// The documents of a class whose value is a mapping, with that value.
fn mappings(documents: &[Document]) -> impl Iterator<Item = (&Document, &Value)> {
    documents.iter().filter_map(|d| match &d.value {
        Some(value @ Value::Object(_)) => Some((d, value)),
        _ => None,
    })
}

/// A document's name, as the graph reads it (`graph::name_of`, `graph::stem`): the text,
/// number or boolean of the key the class names, else the file's stem.
fn document_name(class: &DocumentClass, path: &str, value: &Value) -> String {
    graph::name_of(value.get(&class.name)).unwrap_or_else(|| graph::stem(path))
}

fn documents(pack: &Pack) -> Outcome {
    let classes = classes(pack);
    if classes.is_empty() {
        return Outcome::gap(
            Some("L2"),
            "the manifest has no document class, apart from classes of broken examples",
        );
    }
    let items = classes
        .iter()
        .flat_map(|(class, documents)| {
            mappings(documents).map(|(d, value)| {
                let name = document_name(class, &d.path, value);
                (d.path.clone(), describes(value.get("summary"), &name))
            })
        })
        .collect();
    share(
        "document",
        items,
        "L2",
        "the document classes hold no document",
    )
}

/// The description of a part or a link: the first of `describe` it holds as a text that is not
/// blank.
fn description<'a>(fields: &'a Map<String, Value>, describe: &[String]) -> Option<&'a Value> {
    describe.iter().find_map(|field| {
        fields
            .get(field)
            .filter(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
    })
}

fn parts_links(pack: &Pack, links: bool) -> Outcome {
    let classes: Vec<_> = classes(pack)
        .into_iter()
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .collect();
    if classes.is_empty() {
        return Outcome::gap(
            Some("L2"),
            "the manifest has no document class of shape parts-links/1, apart from classes of broken examples",
        );
    }
    let blocks = pack.manifest.blocks();
    let block_fields = blocks.fields();
    let mut items = Vec::new();
    for (class, documents) in classes {
        let describe = class.describe_fields();
        for (d, value) in mappings(documents) {
            let graph =
                graph::read_with_aliases(class, &d.path, value, &block_fields, &blocks.aliases);
            if links {
                for link in graph.links.iter().filter(|l| l.added_by.is_none()) {
                    let name = link.carries.as_deref().unwrap_or("");
                    items.push((
                        format!("{}#{}", d.path, link.id),
                        describes(description(&link.fields, &describe), name),
                    ));
                }
            } else {
                for part in &graph.parts {
                    items.push((
                        format!("{}#{}", d.path, part.id),
                        describes(description(&part.fields, &describe), &part.id),
                    ));
                }
            }
        }
    }
    if links {
        share(
            "link",
            items,
            "L2",
            "the documents of the classes of shape parts-links/1 write no link",
        )
    } else {
        share(
            "part",
            items,
            "L2",
            "the documents of the classes of shape parts-links/1 hold no part",
        )
    }
}

fn kpis(pack: &Pack) -> Outcome {
    if pack.manifest.kpis.is_none() {
        return Outcome::gap(
            Some("L1"),
            "the manifest names no KPI catalogue (no section `kpis`)",
        );
    }
    let items = pack
        .kpis
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let id = graph::name_of(row.get("id")).unwrap_or_default();
            let name = if id.trim().is_empty() {
                format!("#{index}")
            } else {
                id.clone()
            };
            let described = describes(row.get("summary"), &id) && describes(row.get("how"), &id);
            (name, described)
        })
        .collect();
    share("kpi", items, "L1", "the KPI catalogue has no rows")
}
