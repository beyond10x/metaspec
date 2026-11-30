//! What grounding and coverage.lifecycles read of the compiled blocks, the model of
//! `ess specify compile --format json` that pack loading keeps (`Pack::model`): the events the
//! blocks declare, and each entity lifecycle with the events of the outcomes that change it.
//!
//! The events of a lifecycle are those emitted by an outcome that creates, updates or moves its
//! entity (`subject.effect` `creates`, `updates`, `moves`), or that changes it as one of the
//! outcome's `affects`. An outcome that deletes or preserves its subject changes no lifecycle
//! (D401). An entity whose lifecycle has one state and no transition has no lifecycle (D405).

use serde_json::Value;
use std::collections::BTreeSet;

/// One entity lifecycle: the entity as the blocks name it, and its events.
pub struct Lifecycle {
    pub entity: String,
    pub events: BTreeSet<String>,
}

/// The effects of a subject that change its lifecycle.
const CHANGES: [&str; 3] = ["creates", "updates", "moves"];

/// The events the compiled blocks declare.
pub fn events(model: &Value) -> BTreeSet<String> {
    names(model.get("events"))
}

/// The entities of the compiled blocks that have a lifecycle, in the order of the model, each
/// with its events.
pub fn lifecycles(model: &Value) -> Vec<Lifecycle> {
    let mut out: Vec<Lifecycle> = entries(model.get("entities"))
        .filter(|(_, entity)| entity.get("lifecycle").is_some_and(changes))
        .map(|(name, _)| Lifecycle {
            entity: name,
            events: BTreeSet::new(),
        })
        .collect();
    for (_, command) in entries(model.get("commands")) {
        let outcomes = command.get("outcomes").and_then(Value::as_array);
        for outcome in outcomes.into_iter().flatten() {
            let emits: Vec<&str> = outcome
                .get("emits")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            if emits.is_empty() {
                continue;
            }
            for entity in changed(outcome) {
                if let Some(lifecycle) = out.iter_mut().find(|l| l.entity == entity) {
                    lifecycle.events.extend(emits.iter().map(|e| e.to_string()));
                }
            }
        }
    }
    out
}

/// Whether a `lifecycle` is one to cover: a mapping with two states or more, or a transition.
/// The compiled blocks give every entity a lifecycle; one of one state and no transition
/// (`transitions` empty or absent) has no state to change (D405).
fn changes(lifecycle: &Value) -> bool {
    let count = |key: &str| match lifecycle.get(key) {
        Some(Value::Array(list)) => list.len(),
        Some(Value::Object(map)) => map.len(),
        _ => 0,
    };
    lifecycle.is_object() && (count("states") > 1 || count("transitions") > 0)
}

/// The entities an outcome changes: its subject when it creates, updates or moves it, and every
/// entity of its `affects`.
fn changed(outcome: &Value) -> Vec<&str> {
    let subject = outcome.get("subject").filter(|s| {
        s.get("effect")
            .and_then(Value::as_str)
            .is_some_and(|e| CHANGES.contains(&e))
    });
    let affects = outcome
        .get("affects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    subject
        .into_iter()
        .chain(affects)
        .filter_map(|e| e.get("entity").and_then(Value::as_str))
        .collect()
}

/// The names of a section of the model: the keys of a mapping, or the `name` of each entry of
/// a list.
fn names(section: Option<&Value>) -> BTreeSet<String> {
    entries(section).map(|(name, _)| name).collect()
}

/// The entries of a section of the model with their names: a mapping by its keys, a list by
/// the `name` of each entry.
fn entries(section: Option<&Value>) -> Box<dyn Iterator<Item = (String, &Value)> + '_> {
    match section {
        Some(Value::Object(map)) => Box::new(map.iter().map(|(k, v)| (k.clone(), v))),
        Some(Value::Array(list)) => Box::new(list.iter().filter_map(|v| {
            v.get("name")
                .and_then(Value::as_str)
                .map(|n| (n.to_string(), v))
        })),
        _ => Box::new(std::iter::empty()),
    }
}
