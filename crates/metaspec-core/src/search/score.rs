//! The score of one document, `metaspec-score/1`: the state of the check the pack's tool ran on
//! it and, when the tool answered, its validity, the number of gated findings, the findings and
//! each KPI value the check answered, with the direction and the gate of the KPI's row in the
//! pack's catalogue. The direction is the row's `direction` word mapped through the manifest's
//! `kpis.directions` ([`crate::manifest::Kpis::direction_words`]); a KPI id the catalogue does not
//! have, or a word in neither list, has no direction.
//!
//! [`compare`] gives the verdict per KPI of a candidate's score against a reference's. How the
//! verdicts of whole scores combine is not decided here.

use crate::graph::{self, Graph};
use crate::manifest::{KpiDirections, Shape};
use crate::pack::Pack;
use crate::paths::{relative_inside, resolved_inside, shown};
use crate::tool::{self, Check, CheckState, Findings};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

/// The format of a score.
pub const FORMAT: &str = "metaspec-score/1";

/// The schema of a score.
pub const SCHEMA: &str = include_str!("../../../../schema/metaspec-score-1.schema.json");

/// Which way a KPI value is better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Higher,
    Lower,
    /// No direction: the catalogue has no row of the id, or its word is in neither list.
    #[serde(rename = "none")]
    Unordered,
}

/// The verb a KPI value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Check,
    Simulate,
}

/// One KPI value the check or the simulation answered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KpiScore {
    pub id: String,
    pub value: Number,
    pub direction: Direction,
    /// The `gate` of the catalogue row; false without a row. Shown, not tested.
    pub gate: bool,
    /// The verb the value came from; only in a score with the simulation
    /// ([`crate::search::simulate`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// The value per part, by part name, as the simulation answered it; none when it answered
    /// none for this KPI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_part: Option<BTreeMap<String, Number>>,
}

/// The score of one document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub format: String,
    pub pack: String,
    /// The path of the document relative to the pack.
    pub document: String,
    /// The state of the check; in a score with the simulation, that of the simulation when the
    /// check ran and the simulation did not answer.
    pub state: CheckState,
    /// Why the check, or the simulation, did not run or answer; none when it ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid: Option<bool>,
    /// The number of gated findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gated: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub findings: Option<Findings>,
    /// One entry per KPI value the check (or the simulation) answered, in the order of the ids.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kpis: Option<Vec<KpiScore>>,
    /// The verdict per KPI id against the baseline ([`verdicts`]); only in the score of a
    /// variant of a search whose check ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdicts: Option<BTreeMap<String, Verdict>>,
}

/// The verdict of one KPI of a candidate against a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Better,
    Worse,
    Same,
    /// The KPI has no direction, is in one score only, or the two scores give it different
    /// directions.
    NotOrdered,
}

/// The verdict of one KPI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KpiVerdict {
    pub id: String,
    pub verdict: Verdict,
}

/// Scores one document of a loaded pack: checks it with the pack's tool, as a page does (the
/// tool runs only for a pack trusted in `state`), and reads the catalogue for each KPI value.
/// `document` is a path relative to the pack; a path that leaves the pack, links followed, or
/// names no file is refused.
pub fn score(
    pack: &Pack,
    document: &str,
    state: Option<&Path>,
    deadline: Duration,
) -> Result<Score, String> {
    let path = inside(pack, document)?;
    let graph = graph_of(pack, &path);
    let check = tool::check(pack, &path, graph.as_ref(), state, deadline);
    Ok(of_check(pack, &path, check))
}

/// The path of a document relative to the pack, with forward slashes, or why it is refused.
fn inside(pack: &Pack, document: &str) -> Result<String, String> {
    relative_inside(document).map_err(|why| format!("the document is refused: {why}"))?;
    let resolved = resolved_inside(&pack.root, &pack.root.join(document))
        .map_err(|_| format!("the document is refused: {document} is no file inside the pack"))?;
    if !resolved.is_file() {
        return Err(format!(
            "the document is refused: {document} is no file inside the pack"
        ));
    }
    Ok(shown(&pack.root, &resolved))
}

/// The graph of a document of a `parts-links/1` class of the pack, as a page draws it.
fn graph_of(pack: &Pack, path: &str) -> Option<Graph> {
    let blocks = pack.manifest.blocks();
    pack.manifest
        .documents
        .iter()
        .zip(&pack.documents)
        .filter(|(class, _)| class.shape == Shape::PartsLinks)
        .find_map(|(class, documents)| {
            let value = documents.iter().find(|d| d.path == path)?.value.as_ref()?;
            Some(graph::read_with_aliases(
                class,
                path,
                value,
                &blocks.fields(),
                &blocks.aliases,
            ))
        })
}

/// The score of a document from the check of it.
pub fn of_check(pack: &Pack, document: &str, check: Check) -> Score {
    let mut score = Score {
        format: FORMAT.to_string(),
        pack: pack.manifest.pack.clone(),
        document: document.to_string(),
        state: check.state,
        message: None,
        valid: None,
        gated: None,
        findings: None,
        kpis: None,
        verdicts: None,
    };
    let result = match check.result {
        Some(result) if check.state == CheckState::Ran => result,
        _ => {
            score.message = Some(
                check
                    .message
                    .unwrap_or_else(|| String::from("the tool gave no answer")),
            );
            return score;
        }
    };
    let kpis = result
        .kpis
        .iter()
        .flatten()
        .map(|(id, value)| kpi(pack, id, value))
        .collect();
    score.valid = Some(result.valid);
    score.gated = Some(result.findings.iter().filter(|f| f.gate).count());
    score.findings = Some(result);
    score.kpis = Some(kpis);
    score
}

/// One KPI value of the pack, with the direction and the gate of its catalogue row, without a
/// source.
pub fn kpi(pack: &Pack, id: &str, value: &Number) -> KpiScore {
    let words = pack
        .manifest
        .kpis
        .as_ref()
        .map(|k| k.direction_words())
        .unwrap_or_default();
    let row = pack
        .kpis
        .iter()
        .find(|r| r.get("id").and_then(Value::as_str) == Some(id));
    KpiScore {
        id: id.to_string(),
        value: value.clone(),
        direction: direction(&words, row),
        gate: row.and_then(|r| r.get("gate")) == Some(&Value::Bool(true)),
        source: None,
        per_part: None,
    }
}

/// The direction of a catalogue row: its `direction` word in one of the lists of `words`.
fn direction(words: &KpiDirections, row: Option<&Value>) -> Direction {
    let Some(word) = row.and_then(|r| r.get("direction")).and_then(Value::as_str) else {
        return Direction::Unordered;
    };
    if words.higher.iter().any(|w| w == word) {
        Direction::Higher
    } else if words.lower.iter().any(|w| w == word) {
        Direction::Lower
    } else {
        Direction::Unordered
    }
}

/// The verdicts of a candidate's score against a reference's: one per KPI id of either score,
/// in the order of the ids. A KPI in both with the same direction is `better`, `worse` or `same`
/// in that direction; any other is `not_ordered`.
pub fn compare(reference: &Score, candidate: &Score) -> Vec<KpiVerdict> {
    let of = |s: &Score| s.kpis.clone().unwrap_or_default();
    let (before, after) = (of(reference), of(candidate));
    let ids: BTreeSet<&str> = before.iter().chain(&after).map(|k| k.id.as_str()).collect();
    ids.into_iter()
        .map(|id| {
            let a = before.iter().find(|k| k.id == id);
            let b = after.iter().find(|k| k.id == id);
            KpiVerdict {
                id: id.to_string(),
                verdict: match (a, b) {
                    (Some(a), Some(b)) if a.direction == b.direction => {
                        verdict(a.direction, &a.value, &b.value)
                    }
                    _ => Verdict::NotOrdered,
                },
            }
        })
        .collect()
}

/// The verdicts of [`compare`] as the mapping a score carries, from a KPI id to its verdict.
pub fn verdicts(reference: &Score, candidate: &Score) -> BTreeMap<String, Verdict> {
    compare(reference, candidate)
        .into_iter()
        .map(|k| (k.id, k.verdict))
        .collect()
}

/// The verdict of the value `after` against `before` in a direction.
fn verdict(direction: Direction, before: &Number, after: &Number) -> Verdict {
    if direction == Direction::Unordered {
        return Verdict::NotOrdered;
    }
    match order(before, after) {
        Some(Ordering::Equal) => Verdict::Same,
        Some(o) if (o == Ordering::Greater) == (direction == Direction::Higher) => Verdict::Better,
        Some(_) => Verdict::Worse,
        None => Verdict::NotOrdered,
    }
}

/// How `after` compares with `before`: exactly when both are integers (an i64 or a u64, as
/// serde_json keeps them), else as f64.
fn order(before: &Number, after: &Number) -> Option<Ordering> {
    let integer = |n: &Number| n.as_i64().map(i128::from).or(n.as_u64().map(i128::from));
    if let (Some(before), Some(after)) = (integer(before), integer(after)) {
        return Some(after.cmp(&before));
    }
    after.as_f64()?.partial_cmp(&before.as_f64()?)
}
