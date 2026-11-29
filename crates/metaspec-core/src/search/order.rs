//! The order of candidates (answer A of `decision-blocker:kpi-order`): dominance, every KPI
//! and every figure with a direction at least as good and one better, read from
//! [`score::compare`] and the KPIs and figures each score answers, and nothing else. No weight, no priority list and no
//! tie-break: candidates neither of which dominates the other are all kept, as the front.
//!
//! [`dominates`] compares two scores by their KPI values; [`better`] is the whole order, the
//! gate test included ([`score::feasible`]); [`front`] is the non-dominated set of a list, and
//! [`rank`] the `front` and `best` of a result.

use crate::search::result::Variant;
use crate::search::score::{self, Direction, Score, Verdict};
use crate::tool::CheckState;
use std::cmp::Ordering;

/// The id of the baseline as a member of a result's `front`; no variant id is this word.
pub const BASELINE: &str = "baseline";

/// Whether `a` dominates `b`: every KPI with a direction is at least as good in `a` and one is
/// better. The verdicts of `a` against `b` ([`score::compare`]) have no `worse` and at least one
/// `better`, and `a` answers every KPI that `b` answers with a direction: a missing value cannot
/// show that `a` is no worse, as in the gate test ([`score::gate_failed`]). Any other KPI that is
/// `not_ordered` (no direction, answered by `a` only, or with different directions) is left out.
/// A figure ([`score::FigureScore`]) counts as a KPI of its own, by its id, axis and subject.
pub fn dominates(a: &Score, b: &Score) -> bool {
    let theirs = score::entries(a);
    let answered = |key: &score::Key| theirs.iter().any(|k| &k.key == key);
    let missing = score::entries(b)
        .iter()
        .any(|k| k.direction != Direction::Unordered && !answered(&k.key));
    let verdicts = score::compare(b, a);
    !missing
        && verdicts.iter().all(|v| v.verdict != Verdict::Worse)
        && verdicts.iter().any(|v| v.verdict == Verdict::Better)
}

/// Whether `a` is better than `b`. A feasible score beats an infeasible one; two feasible
/// scores compare by [`dominates`]. Among infeasible scores, one whose state is `ran` beats one
/// that did not run; of two that ran, fewer gated findings win, then fewer failed gates
/// (`gate_failed`). Anything else is no order, and neither is better.
pub fn better(a: &Score, b: &Score) -> bool {
    match (score::feasible(a), score::feasible(b)) {
        (true, false) => true,
        (false, true) => false,
        (true, true) => dominates(a, b),
        (false, false) => infeasible(a, b) == Some(Ordering::Greater),
    }
}

/// How the infeasible `a` ranks against the infeasible `b`; none when neither ranks above.
fn infeasible(a: &Score, b: &Score) -> Option<Ordering> {
    let ran = |s: &Score| s.state == CheckState::Ran;
    match (ran(a), ran(b)) {
        (true, false) => return Some(Ordering::Greater),
        (false, true) => return Some(Ordering::Less),
        (false, false) => return None,
        (true, true) => {}
    }
    let failed = |s: &Score| s.gate_failed.as_ref().map_or(0, Vec::len);
    let fewer = b
        .gated
        .unwrap_or(0)
        .cmp(&a.gated.unwrap_or(0))
        .then(failed(b).cmp(&failed(a)));
    (fewer != Ordering::Equal).then_some(fewer)
}

/// The front of a list of scored candidates: the places, in list order, of the feasible ones
/// that no candidate of the list is [`better`] than. Two with equal values are both in it.
pub fn front(candidates: &[&Score]) -> Vec<usize> {
    (0..candidates.len())
        .filter(|&n| score::feasible(candidates[n]))
        .filter(|&n| !candidates.iter().any(|c| better(c, candidates[n])))
        .collect()
}

/// The `front` and `best` of a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ranking {
    /// The front over the baseline followed by every variant: a variant by its id, the baseline
    /// by [`BASELINE`].
    pub front: Vec<String>,
    /// The id of the one variant of a front of exactly one variant that is [`better`] than the
    /// baseline; none otherwise.
    pub best: Option<String>,
}

/// The `front` and `best` of a result whose variants carry the gate test against `baseline`
/// ([`score::gate`]).
pub fn rank(baseline: &Score, variants: &[Variant]) -> Ranking {
    let scores: Vec<&Score> = std::iter::once(baseline)
        .chain(variants.iter().map(|v| &v.score))
        .collect();
    let places = front(&scores);
    let best = match places[..] {
        [n] if n > 0 && better(&variants[n - 1].score, baseline) => {
            Some(variants[n - 1].id.clone())
        }
        _ => None,
    };
    let front = places
        .into_iter()
        .map(|n| match n {
            0 => BASELINE.to_string(),
            n => variants[n - 1].id.clone(),
        })
        .collect();
    Ranking { front, best }
}
