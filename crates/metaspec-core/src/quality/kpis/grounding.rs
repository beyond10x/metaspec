//! grounding and coverage.lifecycles: the events the KPIs read against the events the compiled
//! blocks declare.
//!
//! - `grounding`: KPIs whose `reads` name only events the compiled blocks declare, over the KPIs
//!   with a non-empty `reads`; a KPI with an empty `reads` is left out of the share. Behind: the
//!   KPIs that name an undeclared event (kind `kpi`), then each such event once (kind `event`).
//! - `coverage.lifecycles`: entity lifecycles of the compiled blocks with an event some KPI
//!   reads, over the lifecycles. Behind: the lifecycles no KPI reads (kind `lifecycle`). A
//!   lifecycle of one state and no transition is none (D405).
//!
//! `reads` is a shared column name, read as the KPI pages read it: a list of event names, or
//! one name. A blank name is no event, and a `reads` that is null, empty or of blank names only
//! is no `reads`. A catalogue with no `reads` on any row, and a pack without a `kpis` section,
//! is a gap for both; a share over nothing is a gap, never 0 (D400, D404). The compiled blocks
//! are read in [`model`].

mod model;

use crate::quality::registry::{Input, Module};
use crate::quality::report::{Behind, Outcome};
use serde_json::Value;
use std::collections::BTreeSet;

/// The measures of this file.
pub const MODULE: Module = Module {
    file: "kpis/grounding.rs",
    measure,
    built,
};

const GROUNDING: &str = "grounding";
const COVERAGE_LIFECYCLES: &str = "coverage.lifecycles";

/// The shared column of the events a KPI reads.
const READS: &str = "reads";

fn built(id: &str) -> bool {
    [GROUNDING, COVERAGE_LIFECYCLES].contains(&id)
}

fn measure(id: &str, input: &Input<'_>) -> Outcome {
    let pack = input.pack;
    if pack.manifest.kpis.is_none() {
        return Outcome::gap(
            Some("L1"),
            "the manifest names no KPI catalogue (no section `kpis`)",
        );
    }
    let rows = &pack.kpis;
    if rows.iter().all(|row| reads_of(row).is_empty()) {
        return Outcome::gap(
            Some("L1"),
            "no row of the KPI catalogue names an event in its column `reads`: no KPI names the events it reads",
        );
    }
    match id {
        GROUNDING => {
            let declared = model::events(&pack.model);
            let mut reading = 0;
            let mut kpis = Vec::new();
            let mut events: Vec<String> = Vec::new();
            for (index, row) in rows.iter().enumerate() {
                let reads = reads_of(row);
                if reads.is_empty() {
                    continue;
                }
                reading += 1;
                let undeclared: Vec<String> = reads
                    .into_iter()
                    .filter(|e| !declared.contains(e))
                    .collect();
                if undeclared.is_empty() {
                    continue;
                }
                kpis.push(Behind::new("kpi", id_of(row, index)));
                for event in undeclared {
                    if !events.contains(&event) {
                        events.push(event);
                    }
                }
            }
            let grounded = reading - kpis.len();
            let mut behind = kpis;
            behind.extend(events.into_iter().map(|e| Behind::new("event", e)));
            Outcome::share(
                grounded,
                reading,
                behind,
                Some("L1"),
                "no KPI of the catalogue reads an event: every `reads` is empty",
            )
        }
        COVERAGE_LIFECYCLES => {
            let read: BTreeSet<String> = rows.iter().flat_map(reads_of).collect();
            let lifecycles = model::lifecycles(&pack.model);
            let behind: Vec<Behind> = lifecycles
                .iter()
                .filter(|l| l.events.is_disjoint(&read))
                .map(|l| Behind::new("lifecycle", l.entity.clone()))
                .collect();
            Outcome::share(
                lifecycles.len() - behind.len(),
                lifecycles.len(),
                behind,
                Some("L0"),
                "the compiled blocks have no entity lifecycle of two states or a transition",
            )
        }
        _ => Outcome::not_built(),
    }
}

/// The events a row reads, in its order, each once: a list of names or one name; a blank name
/// is no event.
fn reads_of(row: &Value) -> Vec<String> {
    let names: Vec<&str> = match row.get(READS) {
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
        Some(Value::String(one)) => vec![one.as_str()],
        _ => Vec::new(),
    };
    let mut out: Vec<String> = Vec::new();
    for name in names.into_iter().map(str::trim).filter(|n| !n.is_empty()) {
        if !out.iter().any(|o| o == name) {
            out.push(name.to_string());
        }
    }
    out
}

/// The id of a row as the pack writes it; `#<index>` for a row without one, or with one that is
/// empty or blank: a name behind a value is never blank.
fn id_of(row: &Value, index: usize) -> String {
    row.get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.trim().is_empty())
        .map(String::from)
        .unwrap_or_else(|| format!("#{index}"))
}
