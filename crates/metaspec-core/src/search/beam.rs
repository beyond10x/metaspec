//! Beam search (`story:search-beam`): the beam starts as the original document, point 0. Each
//! round scores the neighbours ([`neighbours::of`]) of the beam's members not scored yet, in
//! ascending point order and each point once, through [`run::score_points`], the one scoring path
//! of every strategy. The points scored in the round are its candidates, and one rule makes the
//! next beam from them:
//!
//! - when one of them is feasible, the [`order::front`] of the candidates in the order scored;
//!   a front wider than the width is put in the order of [`rng::shuffle`] on the run's stream and
//!   its first members are kept;
//! - when none is, the candidates are put in the order of [`rng::shuffle`], then, up to the width,
//!   the first remaining candidate that no other remaining one is [`order::better`] than is taken,
//!   so ties stay in the seeded order.
//!
//! A round with a candidate makes a move; one without makes none. After each round
//! [`run::stop_reason`] decides whether the search stops. A point is scored once, so the baseline
//! and the members of earlier beams are never candidates again; every scored point is a variant,
//! in the order scored. The front, feasible and better are those of the run's order
//! ([`Run::order`], [`order::front_by`], [`order::better_by`]): with a reference, dominance over
//! the distance (`story:reference-ranking`).

use crate::pack::Pack;
use crate::search::neighbours;
use crate::search::order;
use crate::search::result::{SearchResult, Strategy};
use crate::search::rng;
use crate::search::run::{self, Options, Run};
use crate::search::score::{self, Score};
use std::collections::HashMap;
use std::path::Path;

/// The width of a beam when none is given.
pub const WIDTH: u64 = 4;

/// A finished beam search.
#[derive(Debug, Clone, PartialEq)]
pub struct Beam {
    /// The result, `strategy` `beam` and its `beam_width`.
    pub result: SearchResult,
    /// The beams from the start, `[0]`, then the one each round with a candidate made.
    pub beams: Vec<Vec<u64>>,
}

/// Beam search over `document` (a path inside the pack) with at most `width` members per beam:
/// refused when `width` is 0, and as [`Run::start`] refuses.
pub fn beam_search(
    pack: &Pack,
    document: &str,
    state: Option<&Path>,
    options: &Options,
    width: u64,
) -> Result<Beam, String> {
    if width == 0 {
        return Err(String::from("the beam width is at least 1"));
    }
    let mut run = Run::start(pack, document, state, options)?;
    let baseline = run.baseline();
    // The score of each scored point with its gate test against the baseline, as ranked.
    let mut known: HashMap<u64, Score> = HashMap::from([(0, baseline.clone())]);
    let mut scored = Vec::new();
    let mut beam = vec![0];
    let mut beams = vec![beam.clone()];
    let at = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    let reason = loop {
        let mut fresh: Vec<u64> = beam
            .iter()
            .flat_map(|&member| neighbours::of(&run.space, member))
            .filter(|p| !known.contains_key(p))
            .collect();
        fresh.sort_unstable();
        fresh.dedup();
        let mut round = Vec::new();
        for s in run::score_points(&mut run, &fresh) {
            let mut judged = s.score.clone();
            score::gate(&baseline, &mut judged);
            known.insert(s.point, judged);
            round.push(s.point);
            scored.push(s);
        }
        let moved = !round.is_empty();
        if moved {
            beam = next_beam(&mut run, &known, &round, at(width));
            beams.push(beam.clone());
        }
        if let Some(reason) = run::stop_reason(
            run.deadline_hit,
            at(run.scored),
            at(options.budget),
            moved,
            at(run.unscored()),
        ) {
            break reason;
        }
    };
    let mut result = run.result(baseline, scored, reason);
    result.strategy = Some(Strategy::Beam);
    result.beam_width = Some(width);
    Ok(Beam { result, beams })
}

/// The next beam from the candidates of a round, `round` in the order scored, each with its
/// score in `known`, in the run's order ([`Run::order`]); a shuffle that draws sets
/// [`Run::drew`].
fn next_beam(run: &mut Run, known: &HashMap<u64, Score>, round: &[u64], width: usize) -> Vec<u64> {
    let by = run.order();
    let scores: Vec<&Score> = round.iter().map(|p| &known[p]).collect();
    if scores.iter().any(|s| order::feasible_by(by, s)) {
        let mut front: Vec<u64> = order::front_by(by, &scores)
            .into_iter()
            .map(|n| round[n])
            .collect();
        if front.len() > width {
            run.drew |= front.len() > 1;
            rng::shuffle(&mut run.rng, &mut front);
            front.truncate(width);
        }
        return front;
    }
    let mut left = round.to_vec();
    run.drew |= left.len() > 1;
    rng::shuffle(&mut run.rng, &mut left);
    let mut next = Vec::new();
    while next.len() < width {
        let top = left.iter().position(|p| {
            !left
                .iter()
                .any(|q| order::better_by(by, &known[q], &known[p]))
        });
        let Some(top) = top else { break };
        next.push(left.remove(top));
    }
    next
}
