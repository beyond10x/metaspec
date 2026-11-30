//! alive, discrimination and redundancy: the KPI values of the check of every document.
//!
//! The value of a KPI on a document is what the pack's tool reports for the KPI id there, read
//! by the check adapter (D415): the entry of the check's KPI values (the adapter's `kpis`) whose
//! key equals the KPI id or, where those have none, the entry of its `counts`. A value of 0 is a
//! value. The values come from the check of every document of every `parts-links/1` class
//! ([`crate::quality::check_pass`]) that is not marked `expect: invalid` (D416: a broken
//! example counts only in `broken_documents`); a document whose check did not answer, or
//! answered neither, gives no KPI a value.
//!
//! - `alive`: KPIs with a value on at least one document, over KPIs; behind: the others.
//! - `discrimination`: alive KPIs with at least two values over the documents, over alive
//!   KPIs; behind: the flat KPIs (one value on every document that has one). No alive KPI is a
//!   gap.
//! - `redundancy`: pairs of KPIs, each with at least two values, whose values are equal on every
//!   document checked (no value on a document agrees only with no value); behind: the two KPIs
//!   of each pair, pair after pair, in the order of the catalogue.
//!
//! What the pack cannot supply is a gap naming the missing input, needing L3: no KPI catalogue
//! (L1), no check adapter, a check adapter that reads neither `counts` nor `kpis`, a tool the
//! user has not trusted, or no document whose check answered.

use crate::quality::check_pass::Checked;
use crate::quality::registry::{Input, Module};
use crate::quality::report::{Behind, Outcome};
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// The measures of this file.
pub const MODULE: Module = Module {
    file: "kpis/values.rs",
    measure,
    built,
};

const ALIVE: &str = "alive";
const DISCRIMINATION: &str = "discrimination";
const REDUNDANCY: &str = "redundancy";

/// The level of adoption whose input the measures read: the check.
const CHECK: Option<&str> = Some("L3");

/// The gap of a check adapter that reads neither counts nor KPI values.
pub const NO_COUNTS: &str = "the check adapter reads no `counts` and no `kpis` \
(`tool.verbs.check.counts`, `tool.verbs.check.kpis`), so the check gives no KPI a value";

fn built(id: &str) -> bool {
    [ALIVE, DISCRIMINATION, REDUNDANCY].contains(&id)
}

fn measure(id: &str, input: &Input<'_>) -> Outcome {
    let pack = input.pack;
    if pack.manifest.kpis.is_none() {
        return Outcome::gap(
            Some("L1"),
            "the manifest names no KPI catalogue (no section `kpis`)",
        );
    }
    let adapter = pack
        .manifest
        .tool
        .as_ref()
        .and_then(|t| t.verbs.check.as_ref());
    if adapter.is_some_and(|a| a.counts.is_none() && a.kpis.is_none()) {
        return Outcome::gap(CHECK, NO_COUNTS);
    }
    let pass = match input.check_pass() {
        Ok(pass) => pass,
        Err(why) => return Outcome::gap(CHECK, why.clone()),
    };
    // D416: a broken example enters none of the three measures.
    let examples: Vec<&Checked> = pass
        .documents
        .iter()
        .filter(|d| d.expect.is_none())
        .collect();
    let checked: Vec<&Checked> = pass.ran().filter(|d| d.expect.is_none()).collect();
    if checked.is_empty() {
        let why = examples
            .first()
            .map(|d| {
                format!(
                    "; the check of {} answered: {}",
                    d.path,
                    d.check.message.as_deref().unwrap_or("nothing")
                )
            })
            .unwrap_or_else(|| {
                String::from(
                    "; the pack has no document of a parts-links/1 class not marked \
                     `expect: invalid`",
                )
            });
        return Outcome::gap(
            CHECK,
            format!("the check of no document answered, so no KPI has a value{why}"),
        );
    }
    let kpis: Vec<Kpi> = pack
        .kpis
        .iter()
        .enumerate()
        .map(|(index, row)| Kpi::of(row, index, &checked))
        .collect();
    match id {
        ALIVE => {
            let behind: Vec<Behind> = kpis
                .iter()
                .filter(|k| !k.alive())
                .map(|k| Behind::new("kpi", &k.name))
                .collect();
            Outcome::share(
                kpis.len() - behind.len(),
                kpis.len(),
                behind,
                Some("L1"),
                "the KPI catalogue has no rows",
            )
        }
        DISCRIMINATION => {
            let alive: Vec<&Kpi> = kpis.iter().filter(|k| k.alive()).collect();
            let behind: Vec<Behind> = alive
                .iter()
                .filter(|k| !k.discriminates())
                .map(|k| Behind::new("kpi", &k.name))
                .collect();
            Outcome::share(
                alive.len() - behind.len(),
                alive.len(),
                behind,
                CHECK,
                "no KPI has a value on any document checked: the KPI values and counts of the \
                 check name no KPI id",
            )
        }
        REDUNDANCY => {
            let varied: Vec<&Kpi> = kpis.iter().filter(|k| k.discriminates()).collect();
            let mut behind = Vec::new();
            let mut pairs = 0;
            for (i, a) in varied.iter().enumerate() {
                for b in &varied[i + 1..] {
                    if a.values == b.values {
                        pairs += 1;
                        behind.push(Behind::new("kpi", &a.name));
                        behind.push(Behind::new("kpi", &b.name));
                    }
                }
            }
            Outcome::count(pairs, behind)
        }
        _ => Outcome::not_built(),
    }
}

/// The value of a KPI on a document: a count or a KPI value as a number, `0` and `0.0` one
/// value, ordered totally so that values form a set.
#[derive(Debug, Clone, Copy)]
struct Amount(f64);

impl Amount {
    fn of(value: f64) -> Amount {
        // `-0.0 + 0.0` is `0.0`: one zero.
        Amount(value + 0.0)
    }
}

impl PartialEq for Amount {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Amount {}

impl PartialOrd for Amount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Amount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// One KPI of the catalogue with its value on each document checked.
struct Kpi {
    /// The id as the pack writes it; `#<index>` for a row without one (no value then).
    name: String,
    values: Vec<Option<Amount>>,
}

impl Kpi {
    fn of(row: &Value, index: usize, checked: &[&Checked]) -> Kpi {
        let id = row
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty());
        let values = checked
            .iter()
            .map(|d| {
                let id = id?;
                let result = d.check.result.as_ref()?;
                let reported = result
                    .kpis
                    .as_ref()
                    .and_then(|kpis| kpis.get(id))
                    .and_then(serde_json::Number::as_f64);
                let counted = || {
                    result
                        .counts
                        .as_ref()
                        .and_then(|counts| counts.get(id))
                        .map(|&n| n as f64)
                };
                reported.or_else(counted).map(Amount::of)
            })
            .collect();
        Kpi {
            name: id.map(String::from).unwrap_or_else(|| format!("#{index}")),
            values,
        }
    }

    /// A value on at least one document.
    fn alive(&self) -> bool {
        self.values.iter().any(Option::is_some)
    }

    /// At least two values over the documents.
    fn discriminates(&self) -> bool {
        self.values.iter().flatten().collect::<BTreeSet<_>>().len() >= 2
    }
}
