//! The score of one document, `metaspec-score/1`: the state of the check the pack's tool ran on
//! it and, when the tool answered, its validity, the number of gated findings, the findings and
//! each KPI value the check answered, with the direction and the gate of the KPI's row in the
//! pack's catalogues. The direction is the row's `direction` word mapped through the manifest's
//! `kpis.directions` ([`crate::manifest::Kpis::direction_words`]); a KPI id no catalogue has,
//! or a word in neither list, has no direction. An id the manifest lists in `counts` is no KPI
//! and is left out ([`is_count`]).
//!
//! [`compare`] gives the verdict per KPI of a candidate's score against a reference's. How the
//! verdicts of whole scores combine is not decided here.
//!
//! [`gate_failed`] is the gate test of a KPI value: the gated KPIs a candidate fails against the
//! baseline, the original document being the floor. [`feasible`] is whether a candidate ran, is
//! valid and fails no gate.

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
    /// The `gate` of the catalogue row; false without a row. Read by the gate test, [`gate_failed`].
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
    /// The gated KPI ids this score fails against the baseline ([`gate_failed`]); only in the
    /// score of a variant of a search whose check ran, omitted when it fails none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate_failed: Option<Vec<String>>,
    /// Whether the candidate is feasible ([`feasible`]); in the score of every variant of a
    /// search, never in the baseline's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feasible: Option<bool>,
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
        gate_failed: None,
        feasible: None,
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
        .filter(|(id, _)| !is_count(pack, id))
        .map(|(id, value)| kpi(pack, id, value))
        .collect();
    score.valid = Some(result.valid);
    score.gated = Some(result.findings.iter().filter(|f| f.gate).count());
    score.findings = Some(result);
    score.kpis = Some(kpis);
    score
}

/// Whether the manifest lists `id` in `counts`: an id the tools answer that is no KPI and
/// enters no score.
pub fn is_count(pack: &Pack, id: &str) -> bool {
    pack.manifest.counts.iter().any(|c| c == id)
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

/// The gated KPI ids a candidate's score fails against the baseline's, in the order of the ids:
/// the original document is the floor. A KPI fails when an entry of it in either score has
/// `gate` true and the verdict of [`compare`] is `worse`, or when the baseline answered it with
/// `gate` true and a direction and the candidate does not answer it: a missing value cannot show
/// that the candidate is no worse. A KPI without a direction never fails.
pub fn gate_failed(baseline: &Score, candidate: &Score) -> Vec<String> {
    let of = |s: &Score| s.kpis.clone().unwrap_or_default();
    let (before, after) = (of(baseline), of(candidate));
    compare(baseline, candidate)
        .into_iter()
        .filter(|v| {
            let a = before.iter().find(|k| k.id == v.id);
            let b = after.iter().find(|k| k.id == v.id);
            let gated = a.into_iter().chain(b).any(|k| k.gate);
            let missing =
                matches!(a, Some(a) if a.direction != Direction::Unordered) && b.is_none();
            gated && (v.verdict == Verdict::Worse || missing)
        })
        .map(|v| v.id)
        .collect()
}

/// Whether a candidate is feasible: its check ran, found it valid, and it fails no gate (its
/// `gate_failed` is absent or empty).
pub fn feasible(score: &Score) -> bool {
    score.state == CheckState::Ran
        && score.valid == Some(true)
        && score.gate_failed.as_ref().is_none_or(Vec::is_empty)
}

/// Writes what a search writes beside the verdicts into the score of a variant: `gate_failed`
/// against the baseline when its check ran, omitted when empty, and `feasible`.
pub fn gate(baseline: &Score, score: &mut Score) {
    let failed = if score.state == CheckState::Ran {
        gate_failed(baseline, score)
    } else {
        Vec::new()
    };
    score.gate_failed = (!failed.is_empty()).then_some(failed);
    score.feasible = Some(feasible(score));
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
