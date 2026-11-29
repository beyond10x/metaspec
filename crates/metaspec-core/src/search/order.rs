//! The order of candidates (answer A of `decision-blocker:kpi-order`): dominance, every KPI
//! and every figure with a direction at least as good and one better, read from
//! [`score::compare`] and the KPIs and figures each score answers, and nothing else. No weight, no priority list and no
//! tie-break: candidates neither of which dominates the other are all kept, as the front.
//!
//! A search with a reference orders by [`Order::Distance`] instead (`story:reference-ranking`):
//! dominance over the `distance` of each comparable entry of a score ([`dominates_on_distance`]),
//! the KPIs and figures left out.
//!
//! [`dominates`] compares two scores by their KPI values; [`better`] is the whole order, the
//! gate test included ([`score::feasible`]); [`front`] is the non-dominated set of a list, and
//! [`rank`] the `front` and `best` of a result. [`better_by`], [`front_by`] and [`rank_by`] are
//! the same in either [`Order`].

use crate::adapter::Distance;
use crate::search::result::Variant;
use crate::search::score::{self, Direction, Score, Verdict};
use crate::tool::CheckState;
use serde::{Deserialize, Serialize};
use serde_json::Number;
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// The id of the baseline as a member of a result's `front`; no variant id is this word.
pub const BASELINE: &str = "baseline";

/// What two feasible candidates are compared by: the member `order` of `metaspec-result/1`,
/// whose absence reads as [`Order::Kpis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// Dominance over the KPI values and the figures ([`dominates`]).
    Kpis,
    /// Dominance over the distance from a reference ([`dominates_on_distance`]).
    Distance,
}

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

/// The key of a figure of a score's `distance`: its group, subject and id.
type DistanceKey<'a> = (&'a str, Option<&'a str>, &'a str);

/// The comparable entries of a score's `distance`, each by its key with its distance.
fn comparable(score: &Score) -> BTreeMap<DistanceKey<'_>, &Number> {
    score
        .distance
        .iter()
        .flatten()
        .filter_map(|d: &Distance| {
            let n = d.distance.as_ref().filter(|_| d.comparable())?;
            Some(((d.group.as_str(), d.subject.as_deref(), d.id.as_str()), n))
        })
        .collect()
}

/// Whether `a` dominates `b` on distance (D307): over the keys (group, subject, id) both have a
/// comparable entry of, the distance of `a` is nowhere higher and somewhere lower. An entry that
/// is not comparable, and a key one of them lacks, take no part; two scores without a key in
/// common have no order.
pub fn dominates_on_distance(a: &Score, b: &Score) -> bool {
    let (ours, theirs) = (comparable(a), comparable(b));
    let mut lower = false;
    for (key, mine) in &ours {
        let Some(other) = theirs.get(key) else {
            continue;
        };
        match score::order(other, mine) {
            Some(Ordering::Less) => lower = true,
            Some(Ordering::Equal) => {}
            _ => return false,
        }
    }
    lower
}

/// Whether `a` is better than `b`. A feasible score beats an infeasible one; two feasible
/// scores compare by [`dominates`]. Among infeasible scores, one whose state is `ran` beats one
/// that did not run; of two that ran, fewer gated findings win, then fewer failed gates
/// (`gate_failed`). Anything else is no order, and neither is better.
pub fn better(a: &Score, b: &Score) -> bool {
    better_by(Order::Kpis, a, b)
}

/// Whether a score takes part in the order as a feasible candidate: [`score::feasible`], and by
/// [`Order::Distance`] also a compare that answered (a `distance`). A score whose compare failed
/// is not feasible in either order, since its state is not `ran`.
pub fn feasible_by(order: Order, s: &Score) -> bool {
    score::feasible(s) && (order == Order::Kpis || s.distance.is_some())
}

/// Whether `a` is better than `b` in `order`: as [`better`], with [`feasible_by`] for feasible
/// and, by [`Order::Distance`], [`dominates_on_distance`] between two feasible scores.
pub fn better_by(order: Order, a: &Score, b: &Score) -> bool {
    match (feasible_by(order, a), feasible_by(order, b)) {
        (true, false) => true,
        (false, true) => false,
        (true, true) => match order {
            Order::Kpis => dominates(a, b),
            Order::Distance => dominates_on_distance(a, b),
        },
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
    front_by(Order::Kpis, candidates)
}

/// The front of a list of scored candidates in `order`, as [`front`] with [`feasible_by`] and
/// [`better_by`].
pub fn front_by(order: Order, candidates: &[&Score]) -> Vec<usize> {
    (0..candidates.len())
        .filter(|&n| feasible_by(order, candidates[n]))
        .filter(|&n| {
            !candidates
                .iter()
                .any(|c| better_by(order, c, candidates[n]))
        })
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
    rank_by(Order::Kpis, baseline, variants)
}

/// The `front` and `best` of a result in `order`, as [`rank`] with [`front_by`] and
/// [`better_by`].
pub fn rank_by(order: Order, baseline: &Score, variants: &[Variant]) -> Ranking {
    let scores: Vec<&Score> = std::iter::once(baseline)
        .chain(variants.iter().map(|v| &v.score))
        .collect();
    let places = front_by(order, &scores);
    let best = match places[..] {
        [n] if n > 0 && better_by(order, &variants[n - 1].score, baseline) => {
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
